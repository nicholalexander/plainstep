//! CLI integration tests. Every test passes `--no-config` (or runs in its own temp
//! directory) so a `.plainstep.toml` in the repository cannot change the results. Tests that
//! count offenses or expect exit 0 use `--only`, so rules added later do not change them.

use assert_cmd::Command;
use predicates::prelude::*;
use std::path::{Path, PathBuf};

fn ste() -> Command {
    Command::cargo_bin("plainstep").unwrap()
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

/// A fresh, empty directory under the target tmp dir.
fn temp_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, text).unwrap();
}

fn stdout_of(cmd: &mut Command) -> String {
    String::from_utf8(cmd.output().unwrap().stdout).unwrap()
}

#[test]
fn semicolon_on_stdin() {
    ste()
        .args(["--no-config", "--only", "STE-8.1", "-"])
        .write_stdin("Remove the bolt; keep the nut.\n")
        .assert()
        .code(1)
        .stdout(predicate::str::contains("<stdin>:1:16: E: [STE-8.1] Semicolons are not permitted in STE."))
        .stdout(predicate::str::contains("1 file inspected, 1 offense (1 error, 0 warnings, 0 info)"));
}

#[test]
fn stdin_is_the_default_input() {
    ste().arg("--no-config").write_stdin("Remove the bolt; keep the nut.\n").assert().code(1);
}

#[test]
fn clean_file_exits_zero() {
    ste()
        .arg("--no-config")
        .arg(fixture("clean.txt"))
        .assert()
        .success()
        .stdout(predicate::str::contains("1 file inspected"));
}

#[test]
fn contraction_with_suggestion() {
    ste()
        .arg("--no-config")
        .write_stdin("When the pump is hot, don't open the lid.\n")
        .assert()
        .code(1)
        .stdout(predicate::str::contains("<stdin>:1:23: E: [STE-4.2]"))
        .stdout(predicate::str::contains("  suggestion: 'do not'"));
}

#[test]
fn json_schema() {
    let out = stdout_of(
        ste().args(["--no-config", "--only", "8.1,4.2", "--format", "json"]).write_stdin("Do this; don't do that.\n"),
    );
    let v: serde_json::Value = serde_json::from_str(&out).expect("valid JSON");
    let files = v["files"].as_array().unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0]["path"], "<stdin>");
    let offenses = files[0]["offenses"].as_array().unwrap();
    assert_eq!(offenses.len(), 2);
    for o in offenses {
        for key in [
            "rule",
            "severity",
            "line",
            "column",
            "end_line",
            "end_column",
            "byte_start",
            "byte_end",
            "message",
            "suggestions",
        ] {
            assert!(o.get(key).is_some(), "missing {key} in {o}");
        }
    }
    let semi = offenses.iter().find(|o| o["rule"] == "STE-8.1").unwrap();
    assert_eq!(semi["severity"], "error");
    assert_eq!(semi["line"], 1);
    assert_eq!(semi["column"], 8);
    assert_eq!(semi["byte_start"], 7);
    assert_eq!(semi["byte_end"], 8);
    let contraction = offenses.iter().find(|o| o["rule"] == "STE-4.2").unwrap();
    assert_eq!(contraction["suggestions"][0], "do not");
    let s = &v["summary"];
    assert_eq!((s["files"].as_u64(), s["offenses"].as_u64()), (Some(1), Some(2)));
    assert_eq!((s["errors"].as_u64(), s["warnings"].as_u64(), s["infos"].as_u64()), (Some(2), Some(0), Some(0)));
}

#[test]
fn fail_level() {
    // Only a warning (GR-6).
    let warn = "Paint it red, blue, etc.\n";
    ste()
        .args(["--no-config", "--only", "GR-6"])
        .write_stdin(warn)
        .assert()
        .success()
        .stdout(predicate::str::contains("W: [GR-6]"));
    ste().args(["--no-config", "--only", "GR-6", "--fail-level", "warning"]).write_stdin(warn).assert().code(1);
    ste().args(["--no-config", "--only", "GR-6", "--fail-level", "info"]).write_stdin(warn).assert().code(1);
    // Only an info (GR-8).
    let info = "Read the manufacturer's manual.\n";
    ste().args(["--no-config", "--only", "GR-8", "--fail-level", "warning"]).write_stdin(info).assert().success();
    ste()
        .args(["--no-config", "--only", "GR-8", "--fail-level", "info"])
        .write_stdin(info)
        .assert()
        .code(1)
        .stdout(predicate::str::contains("I: [GR-8]"));
    ste().args(["--no-config", "--fail-level", "fatal"]).write_stdin(info).assert().code(2);
}

#[test]
fn only_and_except() {
    let text = "Do this; don't do that.\n";
    ste()
        .args(["--no-config", "--only", "8.1"])
        .write_stdin(text)
        .assert()
        .code(1)
        .stdout(predicate::str::contains("[STE-8.1]"))
        .stdout(predicate::str::contains("[STE-4.2]").not());
    ste()
        .args(["--no-config", "--except", "ste-8.1"])
        .write_stdin(text)
        .assert()
        .code(1)
        .stdout(predicate::str::contains("[STE-4.2]"))
        .stdout(predicate::str::contains("[STE-8.1]").not());
    ste()
        .args(["--no-config", "--except", "8.1,4.2"])
        .write_stdin(text)
        .assert()
        .success()
        .stdout(predicate::str::contains("[STE-8.1]").not());
    ste()
        .args(["--no-config", "--only", "8.1", "--only", "STE-4.2"])
        .write_stdin(text)
        .assert()
        .code(1)
        .stdout(predicate::str::contains("[STE-8.1]").and(predicate::str::contains("[STE-4.2]")));
    ste()
        .args(["--no-config", "--only", "STE-99.1"])
        .write_stdin(text)
        .assert()
        .code(2)
        .stderr(predicate::str::contains("unknown rule"));
}

#[test]
fn config_discovery_and_overrides() {
    let root = temp_dir("discovery");
    write(
        &root.join(".plainstep.toml"),
        "[rules.\"8.1\"]\nseverity = \"warning\"\n\n[rules.\"STE-4.2\"]\nenabled = false\n",
    );
    let sub = root.join("docs/deep");
    std::fs::create_dir_all(&sub).unwrap();
    let text = "Do this; don't do that.\n";

    // Found by walking up from the current directory.
    ste()
        .current_dir(&sub)
        .write_stdin(text)
        .assert()
        .success()
        .stdout(predicate::str::contains("W: [STE-8.1]"))
        .stdout(predicate::str::contains("[STE-4.2]").not());

    // --no-config ignores it.
    ste()
        .current_dir(&sub)
        .arg("--no-config")
        .write_stdin(text)
        .assert()
        .code(1)
        .stdout(predicate::str::contains("E: [STE-8.1]"))
        .stdout(predicate::str::contains("[STE-4.2]"));

    // --only re-enables a rule but keeps the configured severity.
    ste()
        .current_dir(&sub)
        .args(["--only", "8.1,4.2"])
        .write_stdin(text)
        .assert()
        .code(1)
        .stdout(predicate::str::contains("W: [STE-8.1]"))
        .stdout(predicate::str::contains("E: [STE-4.2]"));

    // An explicit --config wins over discovery.
    let other = root.join("other.toml");
    write(&other, "spelling = \"us\"\n");
    ste()
        .current_dir(&sub)
        .arg("--config")
        .arg(&other)
        .write_stdin(text)
        .assert()
        .code(1)
        .stdout(predicate::str::contains("E: [STE-8.1]"));
}

#[test]
fn config_terms_and_cli_terms() {
    let root = temp_dir("terms");
    // A British technical noun declared in the term list is accepted (rule 1.14).
    write(&root.join("terms/project.txt"), "colour\tTN\n");
    write(&root.join(".plainstep.toml"), "terms = [\"terms/project.txt\"]\n");
    write(&root.join("grey.txt"), "grey\tTN\n");
    let text = "Set the colour to grey.\n";
    ste()
        .current_dir(&root)
        .write_stdin(text)
        .assert()
        .code(1)
        .stdout(predicate::str::contains("'grey' is British spelling"))
        .stdout(predicate::str::contains("'colour'").not());
    ste().current_dir(&root).args(["--only", "1.14", "--terms", "grey.txt"]).write_stdin(text).assert().success();
    // A missing term file is an error.
    ste()
        .current_dir(&root)
        .args(["--terms", "missing.txt"])
        .write_stdin(text)
        .assert()
        .code(2)
        .stderr(predicate::str::contains("missing.txt"));
}

#[test]
fn bad_config_is_an_error() {
    let root = temp_dir("badconfig");
    write(&root.join(".plainstep.toml"), "mode = \"fast\"\n");
    ste().current_dir(&root).write_stdin("Remove the bolt.\n").assert().code(2);
    ste().args(["--config", "/nonexistent/plainstep.toml"]).write_stdin("x\n").assert().code(2);
}

#[test]
fn spelling_off_in_config() {
    let root = temp_dir("spelling");
    write(&root.join(".plainstep.toml"), "spelling = \"off\"\n");
    ste().current_dir(&root).args(["--only", "1.14"]).write_stdin("Change the colour.\n").assert().success();
    ste().args(["--no-config", "--only", "1.14"]).write_stdin("Change the colour.\n").assert().code(1);
}

#[test]
fn missing_file_exits_two() {
    ste()
        .args(["--no-config", "does-not-exist.txt"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("does-not-exist.txt"))
        .stdout(predicate::str::is_empty());
}

#[test]
fn rules_subcommand() {
    let out = stdout_of(ste().arg("rules"));
    let header = out.lines().next().unwrap();
    assert!(header.starts_with("ID") && header.contains("STATUS") && header.contains("SEVERITY"));
    assert!(out.lines().any(|l| l.starts_with("STE-1.1 ") && l.contains("deterministic") && l.contains("error")));
    assert!(out.lines().any(|l| l.starts_with("GR-8 ") && l.contains("info")));
    assert!(out.lines().any(|l| l.starts_with("STE-6.1 ") && l.contains("not checkable")));
    // Columns are aligned: the title starts at the same offset on every line.
    let col = header.find("TITLE").unwrap();
    assert!(out.lines().skip(1).all(|l| l.len() > col && l.as_bytes()[col - 1] == b' '));
}

#[test]
fn explain_subcommand() {
    for id in ["8.1", "STE-8.1", "ste-8.1"] {
        ste()
            .args(["explain", id])
            .assert()
            .success()
            .stdout(predicate::str::starts_with("STE-8.1: "))
            .stdout(predicate::str::contains("semicolon"))
            .stdout(predicate::str::contains("Severity: error"));
    }
    ste().args(["explain", "GR6"]).assert().success().stdout(predicate::str::contains("Latin abbreviations"));
    ste().args(["explain", "42.42"]).assert().code(2).stderr(predicate::str::contains("unknown rule"));
}

#[test]
fn file_named_like_a_subcommand() {
    let root = temp_dir("subcmd");
    write(&root.join("rules"), "Remove the bolt; keep the nut.\n");
    ste()
        .current_dir(&root)
        .args(["--no-config", "./rules"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("./rules:1:16: E: [STE-8.1]"));
    ste().current_dir(&root).arg("rules").assert().success().stdout(predicate::str::contains("GR-8"));
}

#[test]
fn options_before_a_subcommand_get_a_hint() {
    let root = temp_dir("subcmd-hint");
    write(&root.join("doc.txt"), "Remove the bolt.\n");
    ste()
        .current_dir(&root)
        .args(["--no-config", "review", "doc.txt"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("put it first: `plainstep review [OPTIONS] ...`"));
    // The same words in the documented order work.
    ste().current_dir(&root).args(["review", "--no-config", "doc.txt"]).assert().success();
}

#[test]
fn directory_search_skips_term_lists() {
    let root = temp_dir("walk-terms");
    write(&root.join(".plainstep.toml"), "terms = [\"terms.txt\"]\n");
    write(&root.join("terms.txt"), "torque wrench\tTN\nfuel pump\tTN\n");
    write(&root.join("extra.txt"), "relief valve\tTN\n");
    write(&root.join("doc.md"), "Remove the fuel pump and the relief valve with the torque wrench.\n");
    // Term lists from the config and from --terms are not linted as prose.
    ste()
        .current_dir(&root)
        .args(["--terms", "extra.txt", "."])
        .assert()
        .success()
        .stdout(predicate::str::contains("1 file inspected, 0 offenses"));
    // A term list that is named on the command line is linted, like any other file.
    ste()
        .current_dir(&root)
        .args(["--terms", "extra.txt", "terms.txt", "doc.md"])
        .assert()
        .stdout(predicate::str::contains("2 files inspected"));
}

#[test]
fn directory_walking() {
    let root = temp_dir("walk");
    let bad = "Remove the bolt; keep the nut.\n";
    for f in [
        "b.txt",
        "a.md",
        "sub/c.markdown",
        "sub/z.TXT",
        "notes.rst",
        ".hidden/d.md",
        ".e.md",
        "node_modules/e.md",
        "target/f.txt",
    ] {
        write(&root.join(f), bad);
    }
    let out = stdout_of(ste().current_dir(&root).args(["--no-config", "--only", "8.1", "."]));
    // Windows prints `.\sub\c.markdown`; compare with forward slashes.
    let files: Vec<String> = out
        .lines()
        .filter(|l| l.contains("[STE-8.1]"))
        .map(|l| l.split(':').next().unwrap().replace('\\', "/"))
        .collect();
    assert_eq!(files, vec!["./a.md", "./b.txt", "./sub/c.markdown", "./sub/z.TXT"]);
    assert!(out.contains("4 files inspected, 4 offenses"));
    // Files and stdin can be mixed.
    ste()
        .current_dir(&root)
        .args(["--no-config", "notes.rst", "-"])
        .write_stdin("Remove the bolt.\n")
        .assert()
        .code(1)
        .stdout(predicate::str::contains("notes.rst:1:16:"))
        .stdout(predicate::str::contains("2 files inspected"));
}

#[test]
fn quiet_hides_summary() {
    ste()
        .args(["--no-config", "-q"])
        .write_stdin("Do this; do that.\n")
        .assert()
        .code(1)
        .stdout(predicate::str::contains("[STE-8.1]"))
        .stdout(predicate::str::contains("inspected").not());
}

#[test]
fn format_flags() {
    // Forcing Markdown or plain text must not break linting.
    for flag in ["--markdown", "--plain"] {
        ste().args(["--no-config", flag]).write_stdin("Do this; do that.\n").assert().code(1);
    }
    ste().args(["--no-config", "--markdown", "--plain"]).write_stdin("x\n").assert().code(2);
    for mode in ["auto", "procedural", "descriptive"] {
        ste().args(["--no-config", "--mode", mode, "--strict"]).write_stdin("Remove the bolt.\n").assert().success();
    }
    ste().args(["--no-config", "--mode", "fast"]).write_stdin("x\n").assert().code(2);
}

// ---- word / skill ----------------------------------------------------------------------------

#[test]
fn word_lookup() {
    ste()
        .args(["word", "check"])
        .assert()
        .success()
        .stdout(predicate::str::contains("CHECK (n)  approved"))
        .stdout(predicate::str::contains("check (v)  NOT approved"))
        .stdout(predicate::str::contains("EXAMINE (v)"));
    ste().args(["word", "make", "sure"]).assert().success().stdout(predicate::str::contains("MADE SURE"));
    ste().args(["word", "ensured"]).assert().success().stdout(predicate::str::contains("inflection of"));
    ste().args(["word", "altimeter"]).assert().code(1).stdout(predicate::str::contains("not in the STE dictionary"));
}

#[test]
fn skill_prints_and_installs() {
    ste()
        .arg("skill")
        .assert()
        .success()
        .stdout(predicate::str::starts_with("---\nname: plainstep-fix\n"))
        .stdout(predicate::str::contains("references/fixes.md"));
    let dir = temp_dir("skill");
    ste().args(["skill", "--install"]).arg(&dir).assert().success();
    let skill = std::fs::read_to_string(dir.join("plainstep-fix/SKILL.md")).unwrap();
    assert!(skill.starts_with("---\nname: plainstep-fix\n"));
    assert!(dir.join("plainstep-fix/references/fixes.md").is_file());
    // A second install refuses to overwrite without --force.
    ste().args(["skill", "--install"]).arg(&dir).assert().code(2);
    ste().args(["skill", "--force", "--install"]).arg(&dir).assert().success();
    // Default directory is .claude/skills relative to the current directory.
    ste().current_dir(&dir).args(["skill", "--install"]).assert().success();
    assert!(dir.join(".claude/skills/plainstep-fix/SKILL.md").is_file());
}

#[test]
fn review_command() {
    ste()
        .args(["review", "--no-config", "-"])
        .write_stdin("WARNING: Do not touch the cable.\n")
        .assert()
        .success()
        .stdout(predicate::str::contains(": R: [STE-7.3]"))
        .stdout(predicate::str::contains("review point"));
    let out = ste()
        .args(["review", "--no-config", "--format", "json", "-"])
        .write_stdin("WARNING: Do not touch the cable.\n")
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["files"][0]["offenses"][0]["rule"], "STE-7.3");
}

#[test]
fn terms_command_reports_unused() {
    let dir = temp_dir("terms-usage");
    write(&dir.join("t.txt"), "pump\tTN\noutlet hose\tTN\ntechnician\tTN\n");
    write(&dir.join("doc.txt"), "Remove the pumps. Disconnect the outlet hoses.\n");
    ste()
        .current_dir(&dir)
        .args(["terms", "--no-config", "--terms", "t.txt", "doc.txt"])
        .assert()
        .success()
        .stdout(predicate::str::contains("3 terms, 2 used, 1 unused"))
        .stdout(predicate::str::contains("unused: technician"));
    // Entries that start with the same word are counted separately.
    write(&dir.join("t2.txt"), "outlet hose\tTN\noutlet port\tTN\noutlet valve\tTN\n");
    write(&dir.join("doc2.txt"), "Disconnect the outlet hose from the outlet port.\n");
    ste()
        .current_dir(&dir)
        .args(["terms", "--no-config", "--terms", "t2.txt", "doc2.txt"])
        .assert()
        .success()
        .stdout(predicate::str::contains("3 terms, 2 used, 1 unused"))
        .stdout(predicate::str::contains("unused: outlet valve"));
    // An entry that starts with an acronym is counted too.
    write(&dir.join("t3.txt"), "USB port\tTN\nprinter\tTN\n");
    write(&dir.join("doc3.txt"), "Connect the printer to the USB port.\n");
    ste()
        .current_dir(&dir)
        .args(["terms", "--no-config", "--terms", "t3.txt", "doc3.txt"])
        .assert()
        .success()
        .stdout(predicate::str::contains("2 terms, 2 used, 0 unused"));
}

#[test]
fn terms_command_shows_dictionary_status() {
    let dir = temp_dir("terms-dict");
    write(&dir.join("t.txt"), "option\tTN\narticle\tTN\nerror\tTN\nvalve\tTN\nfuel return line\tTN\n");
    write(&dir.join("doc.txt"), "Open the valve. Select the option.\n");
    let out = stdout_of(ste().current_dir(&dir).args(["terms", "--no-config", "--terms", "t.txt", "doc.txt"]));
    let line = |term: &str| {
        out.lines().find(|l| l.ends_with(&format!("  {term}"))).unwrap_or_else(|| panic!("no line for {term}:\n{out}"))
    };
    assert!(line("option").contains("TN  dict:not-approved"), "{out}");
    assert!(line("article").contains("dict:not-approved"), "{out}");
    assert!(line("error").contains("dict:approved"), "{out}");
    assert!(!line("valve").contains("dict:"), "{out}");
    assert!(!line("fuel return line").contains("dict:"), "{out}");
    assert!(out.contains("2 entries hide not-approved words: article, option"), "{out}");
    assert!(out.contains("1 entry gives an approved word a second meaning: error"), "{out}");
    // The term column lines up, whatever the status.
    assert_eq!(line("valve").find("valve"), line("option").find("option"), "{out}");
}

#[test]
fn terms_command_shows_meanings() {
    let dir = temp_dir("terms-meaning");
    write(
        &dir.join("t.txt"),
        "charge\tTV\tto bill a payment card\nbackup\tTN\ta copy of the data # comment\noption\tTN\nerror\tTN\nvalve\tTN\ta part that controls a flow\ncard\tTN\n",
    );
    write(&dir.join("doc.txt"), "Charge the card. Do the backup. Keep the backups. Open the valve.\n");
    let out = stdout_of(ste().current_dir(&dir).args(["terms", "--no-config", "--terms", "t.txt", "doc.txt"]));
    let line = |term: &str| {
        out.lines().find(|l| l.contains(&format!("  {term}"))).unwrap_or_else(|| panic!("no line for {term}:\n{out}"))
    };
    assert_eq!(line("charge"), "   1  TV  dict:meaning       charge  'to bill a payment card'", "{out}");
    assert_eq!(line("backup"), "   2  TN  dict:meaning       backup  'a copy of the data'", "{out}");
    // A meaning on an entry that the dictionary does not have is shown, with no status.
    assert_eq!(line("valve"), "   1  TN                     valve  'a part that controls a flow'", "{out}");
    assert!(line("option").contains("dict:not-approved"), "{out}");
    assert!(out.contains("\n2 entries overrule the dictionary with a meaning: backup, charge\n"), "{out}");
    // The other closing lines count only the entries without a meaning.
    assert!(out.contains("\n1 entry hides a not-approved word: option\n"), "{out}");
    assert!(out.contains("\n1 entry gives an approved word a second meaning: error\n"), "{out}");
    write(&dir.join("t2.txt"), "charge\tTV\tto bill a payment card\n");
    let out = stdout_of(ste().current_dir(&dir).args(["terms", "--no-config", "--terms", "t2.txt", "doc.txt"]));
    assert!(out.ends_with("\n1 entry overrules the dictionary with a meaning: charge\n"), "{out}");
    assert!(!out.contains("second meaning"), "{out}");
}

#[test]
fn unknown_command_counts_words() {
    let dir = temp_dir("unknown");
    write(
        &dir.join("doc.txt"),
        "Open the valve. Remove the valves.\nClean the gasket. Install the widget.\nThe valve and the gasket are in the bay. Keep the zeta-gizmo.\n",
    );
    let out = ste().current_dir(&dir).args(["unknown", "--no-config", "doc.txt"]).output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    // By count, highest first, then alphabetically. Plurals go into the singular. The position is
    // the first use. A hyphenated word with an unknown part counts as one word.
    assert_eq!(
        text,
        "   3  valve       1:10\n   2  gasket      2:11\n   1  bay         3:37\n   1  widget      2:31\n   1  zeta-gizmo  3:51\n\n5 unknown words, 8 uses\n"
    );
    // --min hides words used fewer than N times; the summary still counts them.
    let text = stdout_of(ste().current_dir(&dir).args(["unknown", "--no-config", "--min", "2", "doc.txt"]));
    assert_eq!(
        text,
        "   3  valve   1:10\n   2  gasket  2:11\n\n5 unknown words, 8 uses, 3 not shown (fewer than 2 uses)\n"
    );
    // The term list applies, as in lint.
    write(&dir.join("t.txt"), "valve\tTN\n");
    let text = stdout_of(ste().current_dir(&dir).args(["unknown", "--no-config", "--terms", "t.txt", "doc.txt"]));
    assert!(!text.contains("valve"), "{text}");
    assert!(text.ends_with("\n4 unknown words, 5 uses\n"), "{text}");
    // --only does not turn off the findings that the list comes from.
    let text = stdout_of(ste().current_dir(&dir).args(["unknown", "--no-config", "--only", "8.1", "doc.txt"]));
    assert!(text.ends_with("5 unknown words, 8 uses\n"), "{text}");
}

#[test]
fn unknown_command_merges_a_plural_only_into_an_unknown_singular() {
    // "gizmos" stays as it is when "gizmo" is not in the text.
    let text = stdout_of(ste().args(["unknown", "--no-config", "-"]).write_stdin("Remove the gizmos.\n"));
    assert!(text.starts_with("   1  gizmos  1:12\n"), "{text}");
    let text =
        stdout_of(ste().args(["unknown", "--no-config", "-"]).write_stdin("Remove the gizmos. Remove the gizmo.\n"));
    assert!(text.starts_with("   2  gizmo  1:12\n"), "{text}");
    let text = stdout_of(ste().args(["unknown", "--no-config", "-"]).write_stdin("Open the valve.\n"));
    assert!(text.ends_with("\n1 unknown word, 1 use\n"), "{text}");
    // "not in the STE dictionary as a noun" is an unknown word too.
    let text = stdout_of(
        ste().args(["unknown", "--no-config", "-"]).write_stdin("Clean the free of the shaft. The free is large.\n"),
    );
    assert!(text.starts_with("   2  free   1:11\n   1  shaft  1:23\n"), "{text}");
    let text = stdout_of(ste().args(["unknown", "--no-config", "-"]).write_stdin("Do the test.\n"));
    assert_eq!(text, "0 unknown words, 0 uses\n");
}

#[test]
fn unknown_command_json_and_several_files() {
    let dir = temp_dir("unknown-json");
    write(&dir.join("a.txt"), "Open the valve.\n");
    write(&dir.join("b.txt"), "Remove the valves. Clean the gasket.\n");
    let text = stdout_of(ste().current_dir(&dir).args(["unknown", "--no-config", "a.txt", "b.txt"]));
    // With more than one input, the position has the path.
    assert!(text.starts_with("   2  valve   a.txt:1:10\n   1  gasket  b.txt:1:30\n"), "{text}");
    let out = stdout_of(ste().current_dir(&dir).args([
        "unknown",
        "--no-config",
        "--format",
        "json",
        "--min",
        "2",
        "a.txt",
        "b.txt",
    ]));
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["words"].as_array().unwrap().len(), 1, "{v}");
    let w = &v["words"][0];
    assert_eq!(w["word"], "valve");
    assert_eq!(w["count"], 2);
    assert_eq!(w["forms"], serde_json::json!(["valve", "valves"]));
    assert_eq!(w["path"], "a.txt");
    assert_eq!((w["line"].as_u64(), w["column"].as_u64()), (Some(1), Some(10)));
    assert_eq!(v["summary"], serde_json::json!({"words": 2, "uses": 3, "shown": 1, "min": 2}));
}
