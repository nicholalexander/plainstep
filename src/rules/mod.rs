//! Rules: trait, context, registry, and the full STE rule catalog.

use crate::config::Config;
use crate::diagnostic::{Diagnostic, RuleId, Severity};
use crate::lexicon::{Dictionary, TermList};
use crate::text::{Paragraph, Sentence};

mod clusters;
mod lexical;
mod paragraphs;
mod phrasal;
mod practices;
mod procedural;
mod punctuation;
mod safety;
mod sentences;
mod spelling;
mod verbs;

pub use lexical::{OverruledTerm, TermStatus, overruled_term, term_status};

/// How a rule is checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Exact, pattern- or dictionary-based check.
    Deterministic,
    /// Deterministic code, but the pattern can have false positives/negatives.
    Heuristic,
    /// Needs human judgment (meaning, topic, style). Listed for completeness.
    NotCheckable,
    /// Not a check in itself (e.g. word counting rules 8.4–8.7 feed 5.1/6.3).
    Supporting,
    /// Needs judgment, but `plainstep review` lists the candidates to judge.
    Review,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Deterministic => "deterministic",
            Status::Heuristic => "heuristic",
            Status::NotCheckable => "not checkable",
            Status::Supporting => "supporting",
            Status::Review => "review",
        }
    }
}

/// Static description of a rule, used by `plainstep rules` and `plainstep explain`.
#[derive(Debug)]
pub struct RuleMeta {
    pub id: RuleId,
    /// Short label for what the rule requires (this project's wording, not the text of the standard).
    pub title: &'static str,
    pub status: Status,
    pub default_severity: Option<Severity>,
    /// What the linter checks (or why it cannot).
    pub check: &'static str,
}

/// Everything a rule may look at besides the sentence/paragraph.
pub struct Ctx<'a> {
    pub dict: &'a Dictionary,
    pub terms: &'a TermList,
    pub cfg: &'a Config,
    pub src: &'a str,
}

impl Ctx<'_> {
    /// Configured severity for a rule, or `default`.
    pub fn severity(&self, id: &str, default: Severity) -> Severity {
        self.cfg.rule(id).and_then(|r| r.severity).unwrap_or(default)
    }
}

/// A check. Implement whichever hook fits; both default to no-ops.
/// `check_sentence` is called for every sentence, including parenthetical children.
pub trait Rule: Sync + Send {
    /// IDs this rule object can emit (one object may implement several related rules).
    fn ids(&self) -> &'static [RuleId];
    fn check_sentence(&self, _s: &Sentence, _ctx: &Ctx, _out: &mut Vec<Diagnostic>) {}
    fn check_paragraph(&self, _p: &Paragraph, _ctx: &Ctx, _out: &mut Vec<Diagnostic>) {}
}

/// All implemented rules.
pub fn all_rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(lexical::Lexical),
        Box::new(clusters::Clusters),
        Box::new(verbs::Verbs),
        Box::new(procedural::Length),
        Box::new(procedural::Procedural),
        Box::new(safety::Safety),
        Box::new(phrasal::Phrasal),
        Box::new(spelling::AmericanSpelling),
        Box::new(sentences::OmittedWords),
        Box::new(paragraphs::ParagraphLength),
        Box::new(punctuation::Semicolon),
        Box::new(practices::ConjunctionThat),
        Box::new(practices::LatinAbbreviations),
        Box::new(practices::InclusiveLanguage),
        Box::new(practices::PossessiveForm),
    ]
}

/// Catalog of every STE rule and general recommendation, implemented or not.
pub fn catalog() -> &'static [RuleMeta] {
    use Severity::*;
    use Status::*;
    macro_rules! r {
        ($id:literal, $title:literal, $status:expr, $sev:expr, $check:literal) => {
            RuleMeta { id: $id, title: $title, status: $status, default_severity: $sev, check: $check }
        };
    }
    static CATALOG: &[RuleMeta] = &[
        r!(
            "STE-1.1",
            "Words must be approved, or declared as technical terms",
            Deterministic,
            Some(Error),
            "Not-approved dictionary words are errors (with the approved alternatives). Words in neither the dictionary nor the term list are warnings, and so are words the dictionary lists only as not-approved verbs when they are used as nouns (possible technical nouns, e.g. 'the fuel pump'). Inside hyphenated groups, not-approved parts are warnings. A term-list entry of one word does not override the dictionary: a not-approved word stays an error, and an entry for an approved word is a warning (it gives the word a second meaning). An entry with a meaning (`charge<TAB>TV<TAB>to bill a payment card`) overrules the dictionary: lint accepts the word, and `plainstep review` asks about each use (rules 1.6, 1.12)."
        ),
        r!(
            "STE-1.2",
            "Approved words keep their listed part of speech",
            Heuristic,
            Some(Error),
            "Words approved as one part of speech only (e.g. CHECK (n), not check (v)) are checked against their sentence context. Error when the context decides, warning when it does not."
        ),
        r!(
            "STE-1.3",
            "Approved words keep their listed meaning",
            Review,
            Some(Info),
            "`plainstep review`: each approved word whose meaning is restricted (the dictionary lists other-meaning alternatives), with its approved meaning."
        ),
        r!(
            "STE-1.4",
            "Listed word forms only (comparatives, verb forms)",
            Deterministic,
            Some(Error),
            "Comparative/superlative and verb forms not listed in the dictionary."
        ),
        r!(
            "STE-1.5",
            "Technical nouns are allowed by category",
            NotCheckable,
            None,
            "Declare technical nouns in the term list."
        ),
        r!(
            "STE-1.6",
            "Unapproved words only as or inside technical nouns",
            Review,
            Some(Info),
            "Declare technical nouns in the term list. A one-word TN entry for a dictionary word needs a meaning (`backup<TAB>TN<TAB>a copy of the data`). `plainstep review`: each use of such an entry, with the entry's meaning and the dictionary's word or alternatives. Is this use the term?"
        ),
        r!(
            "STE-1.7",
            "Technical nouns are not verbs",
            Heuristic,
            Some(Warning),
            "Term-list TN used in a verb position."
        ),
        r!(
            "STE-1.8",
            "Technical nouns come from your field's accepted terminology",
            NotCheckable,
            None,
            "Organisational decision; encode it in the term list."
        ),
        r!("STE-1.9", "Prefer short, clear technical nouns", NotCheckable, None, "Needs judgment."),
        r!("STE-1.10", "No slang, jargon or regional terms as technical nouns", NotCheckable, None, "Needs judgment."),
        r!(
            "STE-1.11",
            "One technical noun per item",
            Review,
            Some(Info),
            "`plainstep review`: technical-noun names that occur inside longer names ('level sensor' / 'ultrasonic level sensor')."
        ),
        r!(
            "STE-1.12",
            "Technical verbs are allowed by category",
            Review,
            Some(Info),
            "Declare technical verbs (TV) in the term list. A TV entry for a dictionary verb needs a meaning (`charge<TAB>TV<TAB>to bill a payment card`). `plainstep review`: each use of such an entry, with the entry's meaning and the dictionary's meaning or alternatives. Which meaning does this use have?"
        ),
        r!(
            "STE-1.13",
            "Technical verbs are not nouns",
            Heuristic,
            Some(Warning),
            "Term-list TV used in a noun position."
        ),
        r!(
            "STE-1.14",
            "US spelling",
            Deterministic,
            Some(Error),
            "British spellings from an embedded list and -ise/-our/-tre patterns. Set `spelling = \"off\"` to disable."
        ),
        r!(
            "STE-2.1",
            "Noun clusters: three words maximum",
            Heuristic,
            Some(Warning),
            "Runs of 4+ noun/adjective/unknown words."
        ),
        r!(
            "STE-2.2",
            "Long technical nouns: give the full name before a short form",
            NotCheckable,
            None,
            "See STE-2.1."
        ),
        r!("STE-3.1", "Listed verb forms only", Deterministic, Some(Error), "Unlisted forms of approved verbs."),
        r!(
            "STE-3.2",
            "Simple tenses only (no progressive forms)",
            Deterministic,
            Some(Error),
            "Progressive (be + -ing) constructions."
        ),
        r!(
            "STE-3.3",
            "Past participles may act as adjectives",
            Supporting,
            None,
            "be/become/stay + past participle without an agent is accepted."
        ),
        r!(
            "STE-3.4",
            "No perfect tenses or other auxiliary-verb constructions",
            Deterministic,
            Some(Error),
            "have/has/had + participle, modal + be + participle, is/are to be."
        ),
        r!(
            "STE-3.5",
            "-ing forms only in technical nouns",
            Deterministic,
            Some(Error),
            "-ing forms that are not dictionary words or term-list entries: errors in verbal use (an object follows, e.g. 'before installing the unit'), warnings otherwise (possible technical-noun modifier, e.g. 'cleaning agent'). Headings are exempt."
        ),
        r!(
            "STE-3.6",
            "Active voice, unless the agent is unknown",
            Heuristic,
            Some(Warning),
            "be + past participle + by + agent (the agent is known)."
        ),
        r!(
            "STE-3.7",
            "Actions as verbs, not nouns",
            Review,
            Some(Info),
            "`plainstep review`: do/make/give + a noun of an approved verb ('make an adjustment' -> ADJUST)."
        ),
        r!("STE-4.1", "Short, clear sentences", Supporting, None, "Covered by STE-5.1 and STE-6.3."),
        r!(
            "STE-4.2",
            "Complete sentences: no dropped words, no contractions",
            Deterministic,
            Some(Error),
            "Contractions (error); 'If loosened,'-style omitted subjects (warning)."
        ),
        r!(
            "STE-4.3",
            "Complex content in vertical lists",
            Review,
            Some(Info),
            "`plainstep review`: sentences that list several items or actions."
        ),
        r!("STE-4.4", "Transitions between related sentences", NotCheckable, None, "Needs judgment."),
        r!(
            "STE-4.5",
            "Articles or demonstratives before nouns",
            Review,
            Some(Info),
            "`plainstep review`: an instruction verb directly followed by a singular noun (missing article?)."
        ),
        r!(
            "STE-5.1",
            "Procedural sentences: 20 words maximum",
            Deterministic,
            Some(Error),
            "Word count per rules 8.4–8.7."
        ),
        r!(
            "STE-5.2",
            "One instruction per sentence (simultaneous actions excepted)",
            Heuristic,
            Some(Warning),
            "A second imperative verb after 'and', 'then' or a comma."
        ),
        r!(
            "STE-5.3",
            "Instructions are commands (imperative)",
            Heuristic,
            Some(Warning),
            "Only with --mode procedural: sentences that do not start with an imperative."
        ),
        r!(
            "STE-5.4",
            "Comma after a leading condition",
            Heuristic,
            Some(Warning),
            "A leading condition word (If, When, Before, ...) and a command after it, with no comma between them."
        ),
        r!(
            "STE-5.5",
            "Notes inform; they do not instruct",
            Heuristic,
            Some(Warning),
            "NOTE blocks that contain an imperative sentence."
        ),
        r!("STE-6.1", "Introduce information in small steps", NotCheckable, None, "Needs judgment."),
        r!("STE-6.2", "Signal the structure of the text with key words", NotCheckable, None, "Needs judgment."),
        r!(
            "STE-6.3",
            "Descriptive sentences: 25 words maximum",
            Deterministic,
            Some(Error),
            "Word count per rules 8.4–8.7."
        ),
        r!("STE-6.4", "Group related information in paragraphs", NotCheckable, None, "Needs judgment."),
        r!(
            "STE-6.5",
            "One topic per paragraph",
            Review,
            Some(Info),
            "`plainstep review`: paragraphs of five or more sentences, with their topic sentence."
        ),
        r!(
            "STE-6.6",
            "Paragraphs: six sentences maximum",
            Deterministic,
            Some(Warning),
            "Sentences per paragraph (parenthetical sentences excluded)."
        ),
        r!(
            "STE-7.1",
            "Safety signal word that matches the level of risk",
            Heuristic,
            Some(Info),
            "Safety-like labels not in the configured set (e.g. DANGER:, IMPORTANT:)."
        ),
        r!(
            "STE-7.2",
            "Safety instructions open with a command or condition",
            Heuristic,
            Some(Warning),
            "WARNING/CAUTION whose first sentence is not a command or condition."
        ),
        r!(
            "STE-7.3",
            "Safety instructions state the risk or result",
            Review,
            Some(Info),
            "`plainstep review`: WARNING/CAUTION blocks that do not state a risk or result."
        ),
        r!("STE-8.1", "Standard punctuation, but no semicolons", Deterministic, Some(Error), "Semicolons."),
        r!("STE-8.2", "Hyphenate words that form one unit", NotCheckable, None, "Needs judgment."),
        r!(
            "STE-8.3",
            "Limited use of parentheses",
            Review,
            Some(Info),
            "`plainstep review`: parentheses that hold more than an identifier, reference or abbreviation."
        ),
        r!("STE-8.4", "Word count: a list colon counts like a period", Supporting, None, "Used by word counting."),
        r!("STE-8.5", "Word count: text in parentheses is one word", Supporting, None, "Used by word counting."),
        r!(
            "STE-8.6",
            "Word count: numbers, units, identifiers and names are one word each",
            Supporting,
            None,
            "Used by word counting."
        ),
        r!("STE-8.7", "Word count: a hyphenated word is one word", Supporting, None, "Used by word counting."),
        r!("STE-9.1", "Rewrite the sentence when a word swap is not enough", NotCheckable, None, "Needs judgment."),
        r!(
            "STE-9.2",
            "Approved words in their intended constructions",
            Review,
            Some(Info),
            "`plainstep review`: the restricted uses in the rule's examples (go down/up/through, turn + color, extend to, above/below + a value, see if)."
        ),
        r!(
            "STE-9.3",
            "No phrasal verbs",
            Heuristic,
            Some(Warning),
            "Verb + particle pairs and a list of common phrasal verbs."
        ),
        r!("STE-9.4", "Consistent terminology and wording", NotCheckable, None, "Needs judgment."),
        r!(
            "GR-1",
            "'that' after 'make sure' and 'recommend'",
            Deterministic,
            Some(Warning),
            "'make sure' / 'recommend' not followed by 'that'."
        ),
        r!(
            "GR-2",
            "Unambiguous 'with'",
            Review,
            Some(Info),
            "`plainstep review`: 'with' after an object noun in an instruction (the tool, or which item?)."
        ),
        r!(
            "GR-3",
            "Pronouns with a clear referent",
            Review,
            Some(Info),
            "`plainstep review`: pronouns with more than one possible item before them."
        ),
        r!(
            "GR-4",
            "'this' as a pronoun needs a clear referent",
            Review,
            Some(Info),
            "`plainstep review`: 'this', 'these', 'those' used as pronouns, with the possible items."
        ),
        r!("GR-5", "False friends (misleading cognates)", NotCheckable, None, "Needs judgment."),
        r!(
            "GR-6",
            "No Latin abbreviations",
            Deterministic,
            Some(Warning),
            "e.g., i.e., etc., viz., cf., vs., et al., N.B."
        ),
        r!(
            "GR-7",
            "Gender-neutral language",
            Deterministic,
            Some(Warning),
            "Gender-specific pronouns (he, she, his, her, ...) and man/woman/men/women."
        ),
        r!("GR-8", "Correct possessive forms", Deterministic, Some(Info), "'s / ’s possessives (informational)."),
    ];
    CATALOG
}

/// Look up a rule in the catalog (case-insensitive; "1.1" is accepted for "STE-1.1").
pub fn find(id: &str) -> Option<&'static RuleMeta> {
    let norm = normalize_id(id);
    catalog().iter().find(|m| m.id == norm)
}

/// "1.1" / "ste-1.1" / "gr6" -> "STE-1.1" / "GR-6".
pub fn normalize_id(id: &str) -> String {
    let up = id.trim().to_ascii_uppercase();
    if let Some(rest) = up.strip_prefix("GR") {
        return format!("GR-{}", rest.trim_start_matches('-'));
    }
    let rest = up.strip_prefix("STE").map(|r| r.trim_start_matches('-')).unwrap_or(&up);
    format!("STE-{rest}")
}
