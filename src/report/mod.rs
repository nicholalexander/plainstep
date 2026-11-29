//! Output formatters.

pub mod json;
pub mod text;

use crate::diagnostic::{Diagnostic, Severity};

/// Diagnostics for one input.
pub struct FileReport {
    /// Display path ("-" or "<stdin>" for stdin).
    pub path: String,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Summary {
    pub files: usize,
    pub offenses: usize,
    pub errors: usize,
    pub warnings: usize,
    pub infos: usize,
}

pub fn summarize(reports: &[FileReport]) -> Summary {
    let mut s = Summary { files: reports.len(), ..Summary::default() };
    for d in reports.iter().flat_map(|r| &r.diagnostics) {
        s.offenses += 1;
        match d.severity {
            Severity::Error => s.errors += 1,
            Severity::Warning => s.warnings += 1,
            Severity::Info => s.infos += 1,
        }
    }
    s
}
