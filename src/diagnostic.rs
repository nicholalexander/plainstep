//! Diagnostics (offenses) produced by rules.

use serde::{Deserialize, Serialize};

/// Byte range into the ORIGINAL source text (`start..end`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Span { start, end }
    }
    /// Smallest span covering both.
    pub fn join(self, other: Span) -> Span {
        Span { start: self.start.min(other.start), end: self.end.max(other.end) }
    }
    pub fn len(&self) -> usize {
        self.end - self.start
    }
    pub fn is_empty(&self) -> bool {
        self.end <= self.start
    }
}

/// Severity, ordered `Info < Warning < Error`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Error,
}

impl Severity {
    pub fn letter(self) -> char {
        match self {
            Severity::Info => 'I',
            Severity::Warning => 'W',
            Severity::Error => 'E',
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Info => "info",
            Severity::Warning => "warning",
            Severity::Error => "error",
        }
    }
    pub fn parse(s: &str) -> Option<Severity> {
        match s.to_ascii_lowercase().as_str() {
            "info" | "i" => Some(Severity::Info),
            "warning" | "warn" | "w" => Some(Severity::Warning),
            "error" | "e" => Some(Severity::Error),
            _ => None,
        }
    }
}

/// Rule identifier using STE numbering, e.g. `"STE-1.1"`, `"STE-8.1"`, `"GR-6"`.
pub type RuleId = &'static str;

/// One offense. Rules fill `rule`, `severity`, `span`, `message`, `suggestions`;
/// the linter fills the line/column fields from the span afterwards.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub rule: RuleId,
    pub severity: Severity,
    pub span: Span,
    /// 1-based line of `span.start`.
    pub line: u32,
    /// 1-based column of `span.start`, counted in Unicode scalar values (chars), not bytes.
    pub col: u32,
    pub end_line: u32,
    pub end_col: u32,
    pub message: String,
    pub suggestions: Vec<String>,
}

impl Diagnostic {
    pub fn new(rule: RuleId, severity: Severity, span: Span, message: impl Into<String>) -> Self {
        Diagnostic {
            rule,
            severity,
            span,
            line: 0,
            col: 0,
            end_line: 0,
            end_col: 0,
            message: message.into(),
            suggestions: Vec::new(),
        }
    }

    pub fn with_suggestions(mut self, s: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.suggestions = s.into_iter().map(Into::into).collect();
        self
    }
}
