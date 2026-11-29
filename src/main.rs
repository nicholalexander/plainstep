//! `plainstep` CLI.
//!
//! ```text
//! plainstep [PATHS|-]... [options]   lint files, directories or stdin (the default command)
//! plainstep rules                    list every rule: ID, status, default severity, title
//! plainstep explain <ID>             describe one rule ("8.1", "STE-8.1", "gr6")
//! ```
//! Exit codes: 0 = no offense at or above `--fail-level`; 1 = offenses at or above it;
//! 2 = usage, IO or config error. A file named like a subcommand can be passed as `./rules`.

use clap::{Args, Parser, Subcommand, ValueEnum};
use plainstep::config::{self, Config};
use plainstep::lexicon::TermList;
use plainstep::report::{self, FileReport};
use plainstep::rules::{self, RuleMeta, TermStatus};
use plainstep::text::TokenKind;
use plainstep::{InputFormat, Linter, Mode, Severity};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser, Debug)]
#[command(
    name = "plainstep",
    version,
    about = "Deterministic ASD-STE100 Issue 9 (Simplified Technical English) linter",
    long_about = "Deterministic ASD-STE100 Issue 9 (Simplified Technical English) linter.\n\n\
                  It reports what code can detect. It cannot certify that a text complies with STE: \
                  rules about meaning and style need a human reviewer (see `plainstep rules`).",
    args_conflicts_with_subcommands = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    #[command(flatten)]
    lint: LintArgs,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// List every rule with its status, default severity and title.
    Rules,
    /// Explain one rule: what it says and what the linter checks.
    Explain {
        /// Rule ID, e.g. "8.1", "STE-8.1", "GR-6", "gr6".
        id: String,
    },
    /// Look up a word in the STE dictionary: approval, part of speech, forms, alternatives.
    /// Exit code 0 if the word is in the dictionary, 1 if it is not.
    Word {
        /// The word or phrase, e.g. "ensure", "check", "make sure", "removed".
        #[arg(required = true, num_args = 1..)]
        words: Vec<String>,
    },
    /// List review points for the STE rules that code cannot decide (meaning, pronouns,
    /// terminology, topics, risks). Each point is a question to judge, not an offense; exit code 0.
    Review {
        #[command(flatten)]
        lint: LintArgs,
    },
    /// Show which term-list entries the files use, and which are unused (safe to remove).
    Terms {
        #[command(flatten)]
        lint: LintArgs,
    },
    /// Print the bundled AI agent skill (plainstep-fix), or install it for Claude Code.
    Skill {
        /// Install the skill into DIR/plainstep-fix/ (default DIR: .claude/skills).
        #[arg(long, value_name = "DIR", num_args = 0..=1, default_missing_value = ".claude/skills")]
        install: Option<PathBuf>,
        /// Overwrite an installed copy.
        #[arg(long, requires = "install")]
        force: bool,
    },
}

#[derive(Args, Debug)]
struct LintArgs {
    /// Files or directories to lint; `-` reads stdin (the default when no path is given).
    /// Directories are searched recursively for *.txt, *.md and *.markdown files.
    paths: Vec<PathBuf>,
    /// Output format.
    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,
    /// How sentence length limits are chosen (overrides the config file).
    #[arg(long, value_enum)]
    mode: Option<ModeArg>,
    /// Config file (default: the nearest .plainstep.toml in the current directory or a parent).
    #[arg(long, value_name = "FILE", conflicts_with = "no_config")]
    config: Option<PathBuf>,
    /// Ignore .plainstep.toml files.
    #[arg(long)]
    no_config: bool,
    /// Term list (technical nouns/verbs) to add to the config's term files. Repeatable.
    #[arg(long = "terms", value_name = "FILE")]
    terms: Vec<PathBuf>,
    /// Minimum severity that makes the exit code 1.
    #[arg(long, value_enum, default_value_t = Level::Error)]
    fail_level: Level,
    /// Run only these rules (comma-separated IDs, e.g. "8.1,GR-6").
    #[arg(long, value_name = "IDS", value_delimiter = ',')]
    only: Vec<String>,
    /// Do not run these rules (comma-separated IDs).
    #[arg(long, value_name = "IDS", value_delimiter = ',')]
    except: Vec<String>,
    /// Read every input as Markdown.
    #[arg(long, conflicts_with = "plain")]
    markdown: bool,
    /// Read every input as plain text.
    #[arg(long)]
    plain: bool,
    /// Report ALL-CAPS acronyms and mid-sentence proper nouns as unknown words.
    #[arg(long)]
    strict: bool,
    /// Do not print the summary line.
    #[arg(short, long)]
    quiet: bool,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Format {
    Text,
    Json,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ModeArg {
    Auto,
    Procedural,
    Descriptive,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Level {
    Error,
    Warning,
    Info,
}

impl From<Level> for Severity {
    fn from(l: Level) -> Severity {
        match l {
            Level::Error => Severity::Error,
            Level::Warning => Severity::Warning,
            Level::Info => Severity::Info,
        }
    }
}

/// Directories never searched. Hidden files and directories (names starting with '.') are skipped too.
const SKIP_DIRS: &[&str] = &["target", "node_modules"];
const EXTENSIONS: &[&str] = &["txt", "md", "markdown"];
const SUBCOMMANDS: &[&str] = &["rules", "explain", "word", "review", "terms", "skill"];

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Some(Command::Rules) => Ok(print_rules()),
        Some(Command::Explain { id }) => explain(&id),
        Some(Command::Word { words }) => Ok(word(&words.join(" "))),
        Some(Command::Skill { install: None, .. }) => {
            print!("{SKILL_MD}");
            Ok(ExitCode::SUCCESS)
        }
        Some(Command::Skill { install: Some(dir), force }) => install_skill(&dir, force),
        Some(Command::Review { lint: args }) => run(args, Mode2::Review),
        Some(Command::Terms { lint: args }) => run(args, Mode2::Terms),
        None => run(cli.lint, Mode2::Lint),
    };
    result.unwrap_or_else(|e| {
        eprintln!("plainstep: {e}");
        ExitCode::from(2)
    })
}

// ---------------------------------------------------------------------------------------------
// rules / explain

fn print_rules() -> ExitCode {
    let cat = rules::catalog();
    let w_id = cat.iter().map(|m| m.id.len()).max().unwrap_or(2).max(2);
    let w_status = cat.iter().map(|m| m.status.as_str().len()).max().unwrap_or(6);
    let w_sev = "severity".len();
    println!("{:<w_id$}  {:<w_status$}  {:<w_sev$}  TITLE", "ID", "STATUS", "SEVERITY");
    for m in cat {
        println!("{:<w_id$}  {:<w_status$}  {:<w_sev$}  {}", m.id, m.status.as_str(), severity_str(m), m.title);
    }
    ExitCode::SUCCESS
}

fn severity_str(m: &RuleMeta) -> &'static str {
    m.default_severity.map(Severity::as_str).unwrap_or("-")
}

fn explain(id: &str) -> Result<ExitCode, String> {
    let m = rules::find(id).ok_or_else(|| format!("unknown rule '{id}'. Run `plainstep rules` to list the rules."))?;
    println!("{}: {}", m.id, m.title);
    println!();
    println!("  Status:   {}", m.status.as_str());
    println!("  Severity: {}", severity_str(m));
    println!("  Checks:   {}", m.check);
    Ok(ExitCode::SUCCESS)
}

// ---------------------------------------------------------------------------------------------
// terms

/// Count how often each term-list entry matches in the sources (the same matching as STE-1.1:
/// multi-word terms first, then single words with TN plurals).
fn term_usage(linter: &Linter, sources: &[(String, String, InputFormat)]) -> ExitCode {
    use std::collections::BTreeMap;
    let terms = linter.terms();
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    for (_, src, fmt) in sources {
        let doc = linter.parse(src, *fmt);
        doc.for_each_sentence(&mut |s| {
            let toks = &s.tokens;
            let mut i = 0;
            while i < toks.len() {
                // A term starts at a word, or at an acronym or identifier ("USB port").
                let starts_term = toks[i].is_wordlike() || matches!(toks[i].kind, TokenKind::Abbrev | TokenKind::Alnum);
                if !starts_term {
                    i += 1;
                    continue;
                }
                let run: Vec<&str> = std::iter::once(&toks[i])
                    .chain(toks[i + 1..].iter().take_while(|t| t.is_wordlike()))
                    .take(6)
                    .map(|t| t.lower.as_str())
                    .collect();
                if let Some((n, key)) = terms.multiword_entry_at(&run) {
                    *used.entry(key).or_default() += 1;
                    i += n;
                    continue;
                }
                if !toks[i].is_wordlike() {
                    i += 1;
                    continue;
                }
                if let Some(key) = terms.entry_for(&toks[i].lower) {
                    *used.entry(key).or_default() += 1;
                } else {
                    for part in toks[i].hyphen_parts() {
                        if let Some(key) = terms.entry_for(part) {
                            *used.entry(key).or_default() += 1;
                        }
                    }
                }
                i += 1;
            }
        });
    }
    let entries = terms.entries();
    let unused: Vec<&str> = entries.iter().filter(|(t, _)| !used.contains_key(t)).map(|(t, _)| t.as_str()).collect();
    // The dictionary status of each single-word entry. A multi-word entry can contain any word
    // (rule 1.6), so it has no status.
    let mut hide_not_approved: Vec<&str> = Vec::new();
    let mut hide_approved: Vec<&str> = Vec::new();
    for (t, kind) in &entries {
        let k = match kind {
            plainstep::lexicon::TermKind::Noun => "TN",
            plainstep::lexicon::TermKind::Verb => "TV",
        };
        let status = if t.contains(' ') { TermStatus::Free } else { rules::term_status(linter.dictionary(), t, *kind) };
        let col = match status {
            TermStatus::Free => "",
            TermStatus::Approved(_) => {
                hide_approved.push(t);
                "dict:approved"
            }
            TermStatus::NotApproved => {
                hide_not_approved.push(t);
                "dict:not-approved"
            }
        };
        println!("{:>4}  {k}  {col:<17}  {t}", used.get(t).copied().unwrap_or(0));
    }
    println!();
    println!("{} terms, {} used, {} unused", entries.len(), entries.len() - unused.len(), unused.len());
    if !unused.is_empty() {
        println!("unused: {}", unused.join(", "));
    }
    if !hide_not_approved.is_empty() {
        let (n, verb) = match hide_not_approved.len() {
            1 => ("1 entry".to_string(), "hides a not-approved word"),
            n => (format!("{n} entries"), "hide not-approved words"),
        };
        println!("{n} {verb}: {}", hide_not_approved.join(", "));
    }
    if !hide_approved.is_empty() {
        let (n, verb) = match hide_approved.len() {
            1 => ("1 entry".to_string(), "gives an approved word a second meaning"),
            n => (format!("{n} entries"), "give approved words a second meaning"),
        };
        println!("{n} {verb}: {}", hide_approved.join(", "));
    }
    ExitCode::SUCCESS
}

// ---------------------------------------------------------------------------------------------
// word

fn word(query: &str) -> ExitCode {
    use plainstep::lexicon::Dictionary;
    let dict = Dictionary::embedded();
    let lower = query.trim().to_lowercase().replace(['’', '‘'], "'");
    // Entries whose headword is the query, else entries the surface form belongs to.
    let mut ids = dict.entries_for(&lower);
    let mut note = String::new();
    if ids.is_empty() {
        for s in dict.lookup(&lower) {
            if !ids.contains(&s.entry) {
                ids.push(s.entry);
            }
        }
        if !ids.is_empty() {
            note = format!("'{query}' is a listed form of:");
        }
    }
    if ids.is_empty() {
        let a = dict.analyze(&lower);
        for s in &a.senses {
            if !ids.contains(&s.entry) {
                ids.push(s.entry);
            }
        }
        if !ids.is_empty() {
            note = format!("'{query}' is not listed; it looks like an inflection of:");
        }
    }
    if ids.is_empty() {
        println!("'{query}' is not in the STE dictionary.");
        println!("If it is a technical noun or technical verb of your subject field, add it to the term list");
        println!("(rules 1.5, 1.12). Otherwise, use an approved word.");
        return ExitCode::from(1);
    }
    if !note.is_empty() {
        println!("{note}");
    }
    for (n, id) in ids.iter().enumerate() {
        let e = dict.entry(*id);
        if n > 0 {
            println!();
        }
        println!("{}  {}", e.display(), if e.approved { "approved" } else { "NOT approved" });
        if !e.forms.is_empty() {
            let forms: Vec<String> = e.forms.iter().map(|f| f.to_uppercase()).collect();
            println!("  forms:   {}", forms.join(", "));
        }
        if !e.meaning.is_empty() {
            println!("  meaning: {}", e.meaning);
        }
        if !e.alternatives.is_empty() {
            let label = if e.approved { "for other meanings, use" } else { "use" };
            println!("  {label}: {}", e.alternatives_display());
        }
        if !e.note.is_empty() {
            println!("  note:    {}", e.note);
        }
    }
    ExitCode::SUCCESS
}

// ---------------------------------------------------------------------------------------------
// skill

const SKILL_NAME: &str = "plainstep-fix";
const SKILL_MD: &str = include_str!("../plugin/skills/plainstep-fix/SKILL.md");
const SKILL_FILES: &[(&str, &str)] = &[
    ("SKILL.md", SKILL_MD),
    ("references/fixes.md", include_str!("../plugin/skills/plainstep-fix/references/fixes.md")),
    ("references/meaning.md", include_str!("../plugin/skills/plainstep-fix/references/meaning.md")),
];

fn install_skill(dir: &Path, force: bool) -> Result<ExitCode, String> {
    let root = dir.join(SKILL_NAME);
    if root.join("SKILL.md").exists() && !force {
        return Err(format!("{} already exists (use --force to overwrite)", root.join("SKILL.md").display()));
    }
    for (rel, text) in SKILL_FILES {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("wrote {}", path.display());
    }
    Ok(ExitCode::SUCCESS)
}

// ---------------------------------------------------------------------------------------------
// lint

enum Input {
    Stdin,
    File(PathBuf),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode2 {
    Lint,
    Review,
    Terms,
}

fn run(args: LintArgs, mode: Mode2) -> Result<ExitCode, String> {
    let review = mode == Mode2::Review;
    let cfg = build_config(&args)?;
    let terms = load_terms(&cfg, &args.terms)?;
    // A directory search must not lint the project's own term lists as prose.
    let term_files: Vec<PathBuf> =
        cfg.term_paths().iter().chain(&args.terms).filter_map(|p| std::fs::canonicalize(p).ok()).collect();
    let inputs = collect_inputs(&args.paths, &term_files)?;
    let forced = if args.markdown {
        Some(InputFormat::Markdown)
    } else if args.plain {
        Some(InputFormat::Plain)
    } else {
        None
    };

    // Read everything first, so an IO error stops the run before any output.
    let mut sources = Vec::new();
    for input in inputs {
        match input {
            Input::Stdin => {
                let mut s = String::new();
                std::io::stdin().read_to_string(&mut s).map_err(|e| format!("stdin: {e}"))?;
                sources.push(("<stdin>".to_string(), s, forced.unwrap_or(InputFormat::Plain)));
            }
            Input::File(p) => {
                let s = std::fs::read_to_string(&p).map_err(|e| read_error(&p, &e))?;
                let fmt = forced.unwrap_or_else(|| InputFormat::from_path(&p));
                sources.push((p.display().to_string(), s, fmt));
            }
        }
    }

    if mode == Mode2::Terms {
        return Ok(term_usage(&Linter::new(cfg, terms), &sources));
    }
    let linter = Linter::new(cfg, terms);
    let reports: Vec<FileReport> = sources
        .into_iter()
        .map(|(path, src, fmt)| {
            let diagnostics = if review { linter.review(&src, fmt) } else { linter.lint(&src, fmt) };
            FileReport { diagnostics, path }
        })
        .collect();
    let out = match args.format {
        Format::Json => report::json::render(&reports),
        Format::Text => report::text::render_with(&reports, &report::text::TextOptions { quiet: args.quiet, review }),
    };
    print!("{out}");
    if review {
        return Ok(ExitCode::SUCCESS); // review points are questions, never failures
    }
    let fail = Severity::from(args.fail_level);
    let failed = reports.iter().flat_map(|r| &r.diagnostics).any(|d| d.severity >= fail);
    Ok(if failed { ExitCode::from(1) } else { ExitCode::SUCCESS })
}

fn build_config(args: &LintArgs) -> Result<Config, String> {
    let mut cfg = if args.no_config {
        Config::default()
    } else if let Some(path) = &args.config {
        Config::load(path)?
    } else {
        let cwd = std::env::current_dir().map_err(|e| format!("current directory: {e}"))?;
        match config::discover(&cwd) {
            Some(path) => Config::load(&path)?,
            None => Config::default(),
        }
    };
    for id in cfg.unknown_rule_ids() {
        eprintln!("plainstep: warning: unknown rule '{id}' in config");
    }
    if let Some(m) = args.mode {
        cfg.mode = match m {
            ModeArg::Auto => Mode::Auto,
            ModeArg::Procedural => Mode::Procedural,
            ModeArg::Descriptive => Mode::Descriptive,
        };
    }
    if args.strict {
        cfg.strict = true;
    }
    if !args.only.is_empty() {
        let only = rule_ids(&args.only, "--only")?;
        for m in rules::catalog() {
            cfg.set_rule_enabled(m.id, only.contains(&m.id));
        }
    }
    for id in rule_ids(&args.except, "--except")? {
        cfg.set_rule_enabled(id, false);
    }
    Ok(cfg)
}

/// Normalise and check rule IDs given on the command line.
fn rule_ids(ids: &[String], flag: &str) -> Result<Vec<&'static str>, String> {
    ids.iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| rules::find(s).map(|m| m.id).ok_or_else(|| format!("{flag}: unknown rule '{s}'")))
        .collect()
}

fn load_terms(cfg: &Config, extra: &[PathBuf]) -> Result<TermList, String> {
    let mut terms = TermList::new();
    for path in cfg.term_paths().iter().chain(extra) {
        terms.merge(TermList::load(path).map_err(|e| format!("term list {e}"))?);
    }
    Ok(terms)
}

/// The message for a file that cannot be read. A missing file with the name of a subcommand
/// usually means that options came before the subcommand (`plainstep --no-config review FILE`).
fn read_error(path: &Path, e: &std::io::Error) -> String {
    let name = path.to_string_lossy();
    if e.kind() == std::io::ErrorKind::NotFound && SUBCOMMANDS.contains(&name.as_ref()) {
        return format!(
            "{name}: {e}. To run the `{name}` command, put it first: `plainstep {name} [OPTIONS] ...`. \
             To lint a file with this name, write `./{name}`."
        );
    }
    format!("{}: {e}", path.display())
}

/// Files and directories to lint. A directory is searched for files with a lint extension;
/// `skip` (canonical paths, the term lists) is left out of that search. A file that is named
/// on the command line is always linted.
fn collect_inputs(paths: &[PathBuf], skip: &[PathBuf]) -> Result<Vec<Input>, String> {
    if paths.is_empty() {
        return Ok(vec![Input::Stdin]);
    }
    let mut out = Vec::new();
    for p in paths {
        if p.as_os_str() == "-" {
            out.push(Input::Stdin);
        } else if p.is_dir() {
            let mut files = Vec::new();
            walk(p, &mut files).map_err(|e| format!("{}: {e}", p.display()))?;
            if !skip.is_empty() {
                files.retain(|f| std::fs::canonicalize(f).map_or(true, |c| !skip.contains(&c)));
            }
            files.sort();
            out.extend(files.into_iter().map(Input::File));
        } else {
            // Missing files are reported when they are read.
            out.push(Input::File(p.clone()));
        }
    }
    Ok(out)
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') {
            continue;
        }
        if entry.file_type()?.is_dir() {
            if !SKIP_DIRS.contains(&name.as_ref()) {
                walk(&path, out)?;
            }
        } else if path.is_file() && has_lint_extension(&path) {
            out.push(path);
        }
    }
    Ok(())
}

fn has_lint_extension(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)))
}
