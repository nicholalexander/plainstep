//! JSON output:
//! `{"files":[{"path", "offenses":[{"rule","severity","line","column","end_line","end_column",
//! "byte_start","byte_end","message","suggestions"}]}], "summary":{"files","offenses","errors","warnings","infos"}}`.
//! Lines and columns are 1-based (columns in chars); byte offsets index the original source.

use super::{FileReport, Summary, summarize};
use crate::diagnostic::Severity;
use serde::Serialize;

#[derive(Serialize)]
struct Output<'a> {
    files: Vec<File<'a>>,
    summary: Summary,
}

#[derive(Serialize)]
struct File<'a> {
    path: &'a str,
    offenses: Vec<Offense<'a>>,
}

#[derive(Serialize)]
struct Offense<'a> {
    rule: &'a str,
    severity: Severity,
    line: u32,
    column: u32,
    end_line: u32,
    end_column: u32,
    byte_start: usize,
    byte_end: usize,
    message: &'a str,
    suggestions: &'a [String],
}

pub fn render(reports: &[FileReport]) -> String {
    let files = reports
        .iter()
        .map(|r| File {
            path: &r.path,
            offenses: r
                .diagnostics
                .iter()
                .map(|d| Offense {
                    rule: d.rule,
                    severity: d.severity,
                    line: d.line,
                    column: d.col,
                    end_line: d.end_line,
                    end_column: d.end_col,
                    byte_start: d.span.start,
                    byte_end: d.span.end,
                    message: &d.message,
                    suggestions: &d.suggestions,
                })
                .collect(),
        })
        .collect();
    let out = Output { files, summary: summarize(reports) };
    let mut s = serde_json::to_string_pretty(&out).expect("JSON serialization cannot fail");
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::{Diagnostic, Span};

    #[test]
    fn schema() {
        let mut d =
            Diagnostic::new("STE-8.1", Severity::Error, Span::new(3, 4), "No semicolons.").with_suggestions(["x"]);
        d.line = 1;
        d.col = 4;
        d.end_line = 1;
        d.end_col = 5;
        let reports = vec![FileReport { path: "a.txt".into(), diagnostics: vec![d] }];
        let v: serde_json::Value = serde_json::from_str(&render(&reports)).unwrap();
        let o = &v["files"][0]["offenses"][0];
        assert_eq!(v["files"][0]["path"], "a.txt");
        assert_eq!(o["rule"], "STE-8.1");
        assert_eq!(o["severity"], "error");
        assert_eq!(o["column"], 4);
        assert_eq!(o["end_column"], 5);
        assert_eq!(o["byte_start"], 3);
        assert_eq!(o["byte_end"], 4);
        assert_eq!(o["suggestions"][0], "x");
        assert_eq!(v["summary"]["errors"], 1);
        assert_eq!(v["summary"]["files"], 1);
        assert_eq!(v["summary"]["infos"], 0);
    }
}
