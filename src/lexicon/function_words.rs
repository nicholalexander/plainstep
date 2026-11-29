//! Closed-class word sets used by the context heuristics (part of speech, verb patterns).
//! All entries are lowercase.

pub fn is_determiner(w: &str) -> bool {
    matches!(
        w,
        "the"
            | "a"
            | "an"
            | "this"
            | "these"
            | "that"
            | "those"
            | "each"
            | "all"
            | "no"
            | "its"
            | "your"
            | "their"
            | "our"
            | "his"
            | "her"
            | "my"
            | "some"
            | "any"
            | "every"
            | "another"
            | "other"
            | "more"
            | "less"
            | "one"
            | "two"
            | "three"
            | "four"
            | "five"
            | "six"
            | "seven"
            | "eight"
            | "nine"
            | "ten"
            | "first"
            | "second"
            | "third"
            | "last"
            | "next"
            | "same"
            | "applicable"
    )
}

/// Forms of BE plus BECOME/STAY (rule 3.3: past participle as adjective after these).
pub fn is_be_like(w: &str) -> bool {
    matches!(
        w,
        "be" | "is"
            | "are"
            | "was"
            | "were"
            | "been"
            | "being"
            | "become"
            | "becomes"
            | "became"
            | "stay"
            | "stays"
            | "stayed"
    )
}

pub fn is_be(w: &str) -> bool {
    matches!(w, "be" | "is" | "are" | "was" | "were" | "been" | "being" | "am")
}

pub fn is_have(w: &str) -> bool {
    matches!(w, "have" | "has" | "had" | "having")
}

/// Modal / auxiliary verbs, approved or not.
pub fn is_modal(w: &str) -> bool {
    matches!(w, "can" | "cannot" | "must" | "will" | "could" | "should" | "may" | "might" | "would" | "shall")
}

pub fn is_subject_pronoun(w: &str) -> bool {
    matches!(w, "you" | "we" | "they" | "i" | "it" | "he" | "she")
}

/// Words after which a verb follows ("to remove", "do not remove", "can remove", "you remove").
/// "do" is not a trigger: in STE it is a main verb ("Do the test"); "do not X" is caught via "not".
pub fn is_verb_trigger(w: &str) -> bool {
    matches!(w, "to" | "not") || is_modal(w) || is_subject_pronoun(w)
}

/// Fallback prepositions (the dictionary supplies more via Pos::Prep).
pub fn is_preposition(w: &str) -> bool {
    matches!(
        w,
        "of" | "in"
            | "on"
            | "at"
            | "for"
            | "with"
            | "from"
            | "by"
            | "into"
            | "onto"
            | "through"
            | "thru"
            | "during"
            | "between"
            | "below"
            | "above"
            | "about"
            | "after"
            | "before"
            | "around"
            | "along"
            | "against"
            | "near"
            | "under"
            | "over"
            | "without"
            | "until"
            | "behind"
            | "across"
            | "inside"
            | "outside"
    )
}

/// Words that start a leading condition clause (rule 5.4).
pub fn is_condition_word(w: &str) -> bool {
    matches!(w, "if" | "when" | "before" | "after" | "until" | "while" | "unless")
}

/// Spelled-out numbers (rule 8.6.1: numbers count as one word and are not vocabulary).
pub fn is_number_word(w: &str) -> bool {
    matches!(
        w,
        "zero"
            | "one"
            | "two"
            | "three"
            | "four"
            | "five"
            | "six"
            | "seven"
            | "eight"
            | "nine"
            | "ten"
            | "eleven"
            | "twelve"
            | "thirteen"
            | "fourteen"
            | "fifteen"
            | "sixteen"
            | "seventeen"
            | "eighteen"
            | "nineteen"
            | "twenty"
            | "thirty"
            | "forty"
            | "fifty"
            | "sixty"
            | "seventy"
            | "eighty"
            | "ninety"
            | "hundred"
            | "thousand"
            | "million"
    )
}
