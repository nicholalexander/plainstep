//! Small embedded word lists used by the tokenizer, segmenter and word counter:
//! units of measurement, dotted abbreviations, contractions, condition words.
//!
//! These are lexical facts, not STE dictionary data (that lives in `lexicon`).

/// Unit symbols, matched case-sensitively ("mA" is not "MA"). An ALL-CAPS candidate of
/// two or more letters also matches case-insensitively ("10 MM" in an all-caps warning).
pub const SYMBOL_UNITS: &[&str] = &[
    // length
    "mm", "cm", "dm", "m", "km", "µm", "μm", "nm", "in", "ft", "yd", "mil", // mass
    "kg", "g", "mg", "µg", "lb", "lbs", "lbm", "oz", "t", // force, torque
    "N", "kN", "daN", "lbf", "kgf", "Nm", "N·m", "N-m", "kNm", "lb-in", "in-lb", "lb-ft", "ft-lb", "lbf-in", "lbf-ft",
    "in-lbs", "ft-lbs", "lbf·in", "lbf·ft", // pressure
    "Pa", "kPa", "MPa", "GPa", "hPa", "psi", "psig", "psia", "psid", "bar", "mbar", "inHg", "mmHg", "atm",
    // electrical
    "V", "mV", "kV", "µV", "VAC", "VDC", "Vac", "Vdc", "A", "mA", "µA", "kA", "W", "mW", "kW", "MW", "VA", "kVA", "Ω",
    "kΩ", "MΩ", "mΩ", "ohm", "ohms", "Hz", "kHz", "MHz", "GHz", "Ah", "mAh", "Wh", "kWh", "µF", "nF", "pF", "mH",
    "µH", // temperature
    "°C", "°F", "°", "ºC", "ºF", "º", "℃", "℉", "K", // time
    "s", "ms", "µs", "ns", "min", "h", "hr", "hrs", // volume, flow
    "l", "L", "ml", "mL", "cl", "dl", "gal", "qt", "cc", "cm³", "m³", "mm³", "in³", "ft³", "cm2", "cm3", "m2", "m3",
    "mm2", "mm²", "cm²", "m²", "in²", "ft²", // other
    "%", "rpm", "dB", "dBA", "kt", "kts", "J", "kJ", "cal", "kcal", "lux", "lx", "mph", "kph",
];

/// Spelled-out units, matched case-insensitively (stored lowercase).
pub const WORD_UNITS: &[&str] = &[
    "millimeter",
    "millimeters",
    "millimetre",
    "millimetres",
    "centimeter",
    "centimeters",
    "centimetre",
    "centimetres",
    "meter",
    "meters",
    "metre",
    "metres",
    "kilometer",
    "kilometers",
    "kilometre",
    "kilometres",
    "micrometer",
    "micrometers",
    "micron",
    "microns",
    "inch",
    "inches",
    "foot",
    "feet",
    "yard",
    "yards",
    "mile",
    "miles",
    "gram",
    "grams",
    "kilogram",
    "kilograms",
    "milligram",
    "milligrams",
    "pound",
    "pounds",
    "ounce",
    "ounces",
    "ton",
    "tons",
    "tonne",
    "tonnes",
    "newton",
    "newtons",
    "newton-meter",
    "newton-meters",
    "newton-metre",
    "newton-metres",
    "pascal",
    "pascals",
    "kilopascal",
    "kilopascals",
    "megapascal",
    "megapascals",
    "volt",
    "volts",
    "millivolt",
    "millivolts",
    "kilovolt",
    "kilovolts",
    "ampere",
    "amperes",
    "amp",
    "amps",
    "milliampere",
    "milliamperes",
    "milliamp",
    "milliamps",
    "watt",
    "watts",
    "kilowatt",
    "kilowatts",
    "megawatt",
    "megawatts",
    "ohm",
    "ohms",
    "hertz",
    "kilohertz",
    "megahertz",
    "gigahertz",
    "second",
    "seconds",
    "millisecond",
    "milliseconds",
    "minute",
    "minutes",
    "hour",
    "hours",
    "liter",
    "liters",
    "litre",
    "litres",
    "milliliter",
    "milliliters",
    "millilitre",
    "millilitres",
    "gallon",
    "gallons",
    "quart",
    "quarts",
    "percent",
    "degree",
    "degrees",
    "knot",
    "knots",
    "joule",
    "joules",
    "kelvin",
    "calorie",
    "calories",
    "decibel",
    "decibels",
    "farad",
    "farads",
    "microfarad",
    "microfarads",
];

/// Multi-word units (lowercase words), matched longest first and before single words.
pub const MULTI_UNITS: &[&[&str]] = &[
    &["pounds", "per", "square", "inch"],
    &["pound", "per", "square", "inch"],
    &["degrees", "celsius"],
    &["degree", "celsius"],
    &["degrees", "centigrade"],
    &["degrees", "fahrenheit"],
    &["degree", "fahrenheit"],
    &["degrees", "kelvin"],
    &["degrees", "c"],
    &["degrees", "f"],
    &["per", "cent"],
    &["newton", "meters"],
    &["newton", "metres"],
    &["foot", "pounds"],
    &["inch", "pounds"],
    &["pound", "feet"],
    &["pound", "inches"],
];

/// Words that, after the unit "in" (inch), show that "in" is the preposition:
/// "Put 2 in the box" vs "0.24 in".
pub const DETERMINERS: &[&str] = &[
    "the", "a", "an", "this", "that", "these", "those", "each", "all", "its", "their", "his", "her", "your", "our",
    "my", "some", "any", "no", "every", "both", "which", "one", "two", "three", "four", "five", "position",
];

pub fn is_symbol_unit(s: &str) -> bool {
    if SYMBOL_UNITS.contains(&s) {
        return true;
    }
    // ALL-CAPS fallback: "MM", "KG", "PSI" in all-caps text.
    let letters = s.chars().filter(|c| c.is_alphabetic()).count();
    if letters >= 2 && s.chars().all(|c| !c.is_lowercase()) {
        let low = s.to_lowercase();
        return SYMBOL_UNITS.iter().any(|u| u.chars().count() >= 2 && u.to_lowercase() == low);
    }
    false
}

pub fn is_word_unit(lower: &str) -> bool {
    WORD_UNITS.contains(&lower)
}

/// Unit symbols that may be written directly after digits ("10mm", "5V", "20kg").
/// "s" is excluded so that "1990s" stays one token.
pub fn is_glued_unit(s: &str) -> bool {
    s != "s" && SYMBOL_UNITS.contains(&s)
}

/// Dotted abbreviations written as a word plus one period, keyed by the lowercase
/// stem. `true` = it can end a sentence ("etc."), `false` = it never does ("e.g.").
pub const DOTTED_STEMS: &[(&str, bool)] = &[
    ("etc", true),
    ("viz", false),
    ("cf", false),
    ("vs", false),
    ("approx", false),
    ("fig", false),
    ("figs", false),
    ("ref", false),
    ("refs", false),
    ("para", false),
    ("paras", false),
    ("mr", false),
    ("mrs", false),
    ("ms", false),
    ("dr", false),
    ("st", false),
    ("jr", true),
    ("sr", true),
    ("inc", true),
    ("ltd", true),
    ("corp", true),
    ("co", true),
    ("vol", false),
    ("dept", false),
    ("no", false),
    ("nos", false),
];

/// "No." and "Nos." are abbreviations only before a number ("No. 1"); "No." alone is a word.
pub fn needs_following_number(stem_lower: &str) -> bool {
    stem_lower == "no" || stem_lower == "nos"
}

pub fn dotted_stem(stem_lower: &str) -> Option<bool> {
    DOTTED_STEMS.iter().find(|(s, _)| *s == stem_lower).map(|(_, e)| *e)
}

/// Can this abbreviation (lowercase, with dots) end a sentence when a capitalized word follows?
pub fn abbrev_can_end(lower: &str) -> bool {
    const NEVER: &[&str] = &["e.g.", "i.e.", "n.b.", "q.v.", "c.f."];
    if NEVER.contains(&lower) {
        return false;
    }
    if let Some(stem) = lower.strip_suffix('.')
        && let Some(can) = dotted_stem(stem)
    {
        return can;
    }
    // Generic initialisms ("a.m.", "U.S.") and "et al." can end a sentence.
    lower.ends_with('.')
}

/// "'s" contractions that are NOT possessives.
pub const S_CONTRACTIONS: &[&str] = &[
    "it's",
    "that's",
    "there's",
    "here's",
    "what's",
    "let's",
    "who's",
    "where's",
    "how's",
    "he's",
    "she's",
    "when's",
    "why's",
    "everything's",
    "nothing's",
    "something's",
    "somebody's",
    "someone's",
];

/// Is this (lowercase, apostrophes normalised to ') a contraction?
pub fn is_contraction(lower: &str) -> bool {
    if S_CONTRACTIONS.contains(&lower) {
        return true;
    }
    let Some(pos) = lower.find('\'') else { return false };
    if pos == 0 {
        return false;
    }
    let tail = &lower[pos..];
    if lower.ends_with("n't") {
        return true;
    }
    matches!(tail, "'ll" | "'re" | "'ve" | "'d" | "'m") || lower == "y'all" || lower == "ma'am"
}

/// Words that start a leading condition or purpose clause ("If ..., do X").
pub const CONDITION_STARTERS: &[&str] = &[
    "if",
    "when",
    "whenever",
    "before",
    "after",
    "until",
    "till",
    "while",
    "unless",
    "to",
    "once",
    "as",
    "during",
    "for",
    "in",
    "on",
    "at",
    "with",
    "without",
    "where",
    "wherever",
    "because",
    "since",
    "following",
    "prior",
    "although",
    "though",
    "from",
    "between",
    "by",
    "within",
    "throughout",
    "upon",
    "should",
];

/// Leading words skipped before looking for the imperative verb ("Then, remove ...").
pub const LEADING_SKIPS: &[&str] =
    &["then", "also", "always", "again", "now", "next", "first", "only", "never", "finally", "immediately", "and"];

/// Lowercase words allowed between Capitalized words of a proper noun ("University of Leeds").
pub const PROPER_CONNECTORS: &[&str] = &["of", "and", "the", "for"];

/// Lowercase small words allowed in a Title Case line ("Removal of the Front Access Panel").
pub const TITLE_SMALL_WORDS: &[&str] = &[
    "a", "an", "the", "of", "and", "or", "nor", "for", "in", "on", "at", "to", "with", "by", "from", "into", "after",
    "before", "per", "via", "vs", "but", "as", "up", "off", "out", "over", "thru", "through",
];

/// Capitalized first words that never start a proper-noun run.
pub const NOT_PROPER_STARTERS: &[&str] = &[
    "the", "a", "an", "this", "that", "these", "those", "if", "when", "before", "after", "until", "while", "unless",
    "to", "for", "in", "on", "at", "with", "during", "do", "make", "it", "its", "there", "then", "also", "each", "all",
    "some", "no", "not", "and", "or", "but", "you", "we", "they", "he", "she", "i", "my", "your", "our", "their",
    "from", "by", "as", "of", "is", "are", "was", "were", "be", "use", "refer", "see", "set",
];

/// Math symbols that make a run of tokens a formula ("T = (L - K) + 0.25 mm").
pub const FORMULA_RELATIONS: &[&str] = &["=", "<", ">", "≤", "≥", "≠", "≈", "<=", ">="];
pub const FORMULA_OPERATORS: &[&str] = &["+", "-", "−", "*", "×", "÷", "/", "^", "±", "·"];
