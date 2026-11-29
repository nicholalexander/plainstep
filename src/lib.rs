//! plainstep: a deterministic linter for ASD-STE100 Issue 9 Simplified Technical English.
//!
//! It reports violations that can be detected with code (dictionary lookups,
//! patterns, word counts). It cannot certify that a text complies with STE: rules
//! about meaning, topic and style need a human reviewer (see `plainstep rules`).

pub mod config;
pub mod diagnostic;
pub mod lexicon;
pub mod report;
pub mod review;
pub mod rules;
pub mod source;
pub mod text;

pub use config::{Config, Mode};
pub use diagnostic::{Diagnostic, RuleId, Severity, Span};
pub use source::InputFormat;

use lexicon::{Dictionary, TermKind, TermList};
use rules::{Ctx, Rule};
use source::directives::Suppressions;
use source::line_index::LineIndex;

/// A configured linter. Build once, lint many sources.
pub struct Linter {
    dict: &'static Dictionary,
    terms: TermList,
    cfg: Config,
    rules: Vec<Box<dyn Rule>>,
}

impl Linter {
    pub fn new(cfg: Config, terms: TermList) -> Linter {
        Linter::with_dictionary(cfg, terms, Dictionary::embedded())
    }

    pub fn with_dictionary(cfg: Config, terms: TermList, dict: &'static Dictionary) -> Linter {
        let rules = rules::all_rules();
        Linter { dict, terms, cfg, rules }
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    pub fn dictionary(&self) -> &Dictionary {
        self.dict
    }

    pub fn terms(&self) -> &TermList {
        &self.terms
    }

    /// Parse a source into the text model (useful for debugging and tests).
    pub fn parse(&self, src: &str, format: InputFormat) -> text::Document {
        let dict = self.dict;
        let terms = &self.terms;
        let is_verb = |w: &str| dict.is_approved_verb_base(w) || terms.get(w) == Some(TermKind::Verb);
        let opts = text::ParseOptions { format, mode: self.cfg.mode, is_imperative_verb: &is_verb };
        text::parse(src, &opts)
    }

    /// Lint one source. Diagnostics are sorted by position and have line/column filled in.
    pub fn lint(&self, src: &str, format: InputFormat) -> Vec<Diagnostic> {
        let doc = self.parse(src, format);
        let ctx = Ctx { dict: self.dict, terms: &self.terms, cfg: &self.cfg, src };
        let mut out = Vec::new();
        for rule in &self.rules {
            if !rule.ids().iter().any(|id| self.cfg.rule_enabled(id)) {
                continue;
            }
            for p in &doc.paragraphs {
                rule.check_paragraph(p, &ctx, &mut out);
            }
            doc.for_each_sentence(&mut |s| rule.check_sentence(s, &ctx, &mut out));
        }
        // Rules apply configured severities themselves (via `Ctx::severity`), because one rule
        // can emit several severities (e.g. STE-1.1 not-approved vs unknown words).
        self.finish(src, out)
    }

    /// Review points for the rules that code cannot check (meaning, topic, references).
    /// Each point is a question for a person or an AI agent to judge, not an offense.
    /// Points have `Severity::Info`; inline directives suppress them like offenses.
    pub fn review(&self, src: &str, format: InputFormat) -> Vec<Diagnostic> {
        let doc = self.parse(src, format);
        let ctx = Ctx { dict: self.dict, terms: &self.terms, cfg: &self.cfg, src };
        let out = review::run(&doc, &ctx);
        self.finish(src, out)
    }

    /// Fill positions, drop disabled and suppressed findings, sort and de-duplicate.
    fn finish(&self, src: &str, mut out: Vec<Diagnostic>) -> Vec<Diagnostic> {
        let lines = LineIndex::new(src);
        let sup = Suppressions::parse(src);
        out.retain(|d| self.cfg.rule_enabled(d.rule));
        for d in &mut out {
            let (l, c) = lines.position(d.span.start);
            let (el, ec) = lines.position(d.span.end);
            d.line = l;
            d.col = c;
            d.end_line = el;
            d.end_col = ec;
        }
        out.retain(|d| !sup.is_suppressed(d.rule, d.line));
        out.sort_by(|a, b| (a.span.start, a.rule, a.span.end).cmp(&(b.span.start, b.rule, b.span.end)));
        out.dedup_by(|a, b| a.rule == b.rule && a.span == b.span && a.message == b.message);
        out
    }
}

/// Convenience: lint with the embedded dictionary.
pub fn lint(src: &str, format: InputFormat, cfg: &Config, terms: &TermList) -> Vec<Diagnostic> {
    Linter::new(cfg.clone(), terms.clone()).lint(src, format)
}
