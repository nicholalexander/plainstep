//! Dev-only dictionary extractor: ASD-STE100 Issue 9 PDF -> data/dictionary.tsv + data/examples.tsv.
//!
//! Usage: `cargo run -p extract -- <pdf> [--out data] [--overrides extract/overrides.tsv] [--debug]`
//!
//! Shells out to poppler's `pdftotext` (`-tsv` for word boxes, `-layout` for the two reference
//! tables). The hard assertions in `checks` must pass, or nothing is written and the process
//! exits non-zero.

mod checks;
mod layout;
mod output;
mod overrides;
mod parse;

use std::path::PathBuf;
use std::process::{Command, ExitCode};

struct Args {
    pdf: PathBuf,
    out: PathBuf,
    overrides: PathBuf,
    debug: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut pdf = None;
    let mut out = PathBuf::from("data");
    let mut overrides = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/overrides.tsv"));
    let mut debug = false;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--out" => out = it.next().ok_or("--out needs a directory")?.into(),
            "--overrides" => overrides = it.next().ok_or("--overrides needs a file")?.into(),
            "--debug" => debug = true,
            "-h" | "--help" => {
                return Err("usage: extract <ASD-STE100_ISSUE9.pdf> [--out data] [--overrides FILE] [--debug]".into());
            }
            _ if pdf.is_none() && !a.starts_with('-') => pdf = Some(PathBuf::from(a)),
            _ => return Err(format!("unexpected argument {a:?}")),
        }
    }
    Ok(Args { pdf: pdf.ok_or("missing PDF path")?, out, overrides, debug })
}

fn pdftotext(args: &[&str], pdf: &PathBuf) -> Result<String, String> {
    let out = Command::new("pdftotext")
        .args(args)
        .arg(pdf)
        .arg("-")
        .output()
        .map_err(|e| format!("cannot run pdftotext (install poppler): {e}"))?;
    if !out.status.success() {
        return Err(format!("pdftotext {args:?} failed: {}", String::from_utf8_lossy(&out.stderr)));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("pdftotext output is not UTF-8: {e}"))
}

fn run(args: &Args) -> Result<bool, String> {
    let tsv = pdftotext(&["-tsv"], &args.pdf)?;
    let words = layout::parse_tsv(&tsv)?;
    let pages = layout::dictionary_pages(&words)?;
    let mut warnings = Vec::new();
    let mut entries = parse::parse(&pages, &mut warnings);
    let n_overrides = overrides::apply(&mut entries, &args.overrides)?;
    let text = pdftotext(&["-layout"], &args.pdf)?;
    let report = checks::run(&entries, &text)?;

    eprintln!(
        "extract: {} pages (PDF {}..{}), {} entries, {} overrides applied",
        pages.len(),
        pages.first().map_or(0, |p| p.num),
        pages.last().map_or(0, |p| p.num),
        entries.len(),
        n_overrides
    );
    if args.debug {
        for w in &warnings {
            eprintln!("warning: {w}");
        }
    } else if !warnings.is_empty() {
        eprintln!("extract: {} layout warnings (see --debug)", warnings.len());
    }
    for line in &report.info {
        eprintln!("extract: {line}");
    }
    for f in &report.failures {
        eprintln!("FAIL: {f}");
    }
    let ok = report.failures.is_empty();
    if ok || args.debug {
        output::write(&args.out, &entries)?;
        eprintln!("extract: wrote {}/dictionary.tsv and {}/examples.tsv", args.out.display(), args.out.display());
    }
    if !ok {
        eprintln!("extract: {} assertion failure(s)", report.failures.len());
    }
    Ok(ok)
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("extract: {e}");
            return ExitCode::from(2);
        }
    };
    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("extract: {e}");
            ExitCode::from(2)
        }
    }
}
