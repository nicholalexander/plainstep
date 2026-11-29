//! Rubocop-style text output: `path:line:col: E: [STE-1.1] message`.
//! Suggestions follow on an indented line, so `grep '^path:'` still finds one line per offense.

use super::{FileReport, summarize};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, Default)]
pub struct TextOptions {
    /// Leave out the summary line.
    pub quiet: bool,
    /// Review points (`plainstep review`): marked `R:` and summarised as review points.
    pub review: bool,
}

pub fn render(reports: &[FileReport]) -> String {
    render_with(reports, &TextOptions::default())
}

pub fn render_with(reports: &[FileReport], opts: &TextOptions) -> String {
    let mut out = String::new();
    for r in reports {
        for d in &r.diagnostics {
            let letter = if opts.review { 'R' } else { d.severity.letter() };
            let _ = writeln!(out, "{}:{}:{}: {}: [{}] {}", r.path, d.line, d.col, letter, d.rule, d.message);
            if !d.suggestions.is_empty() {
                let label = if d.suggestions.len() == 1 { "suggestion" } else { "suggestions" };
                let list: Vec<String> = d.suggestions.iter().map(|s| format!("'{s}'")).collect();
                let _ = writeln!(out, "  {label}: {}", list.join(", "));
            }
        }
    }
    if opts.quiet {
        return out;
    }
    let s = summarize(reports);
    if opts.review {
        if s.offenses > 0 {
            out.push('\n');
        }
        let _ = writeln!(
            out,
            "{} file{} reviewed, {} review point{} (questions to judge; they are not offenses)",
            s.files,
            plural(s.files),
            s.offenses,
            plural(s.offenses)
        );
        return out;
    }
    if s.offenses > 0 {
        out.push('\n');
    }
    let _ = writeln!(
        out,
        "{} file{} inspected, {} offense{} ({} error{}, {} warning{}, {} info)",
        s.files,
        plural(s.files),
        s.offenses,
        plural(s.offenses),
        s.errors,
        plural(s.errors),
        s.warnings,
        plural(s.warnings),
        s.infos
    );
    out
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::{Diagnostic, Severity, Span};

    fn reports() -> Vec<FileReport> {
        let mut d = Diagnostic::new("STE-4.2", Severity::Error, Span::new(0, 5), "Do not use contractions.")
            .with_suggestions(["do not"]);
        d.line = 2;
        d.col = 7;
        vec![FileReport { path: "a.txt".into(), diagnostics: vec![d] }]
    }

    #[test]
    fn rubocop_lines() {
        let out = render(&reports());
        assert_eq!(
            out,
            "a.txt:2:7: E: [STE-4.2] Do not use contractions.\n  suggestion: 'do not'\n\n\
             1 file inspected, 1 offense (1 error, 0 warnings, 0 info)\n"
        );
    }

    #[test]
    fn quiet_has_no_summary() {
        let out = render_with(&reports(), &TextOptions { quiet: true, review: false });
        assert!(!out.contains("inspected"));
        assert!(out.starts_with("a.txt:2:7: E:"));
    }
}
