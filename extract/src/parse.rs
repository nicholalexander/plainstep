//! Column lines -> dictionary entries.

use crate::layout::{Line, Page};

const ALT_POS: [&str; 10] = ["n", "v", "adj", "adv", "pron", "art", "prep", "conj", "TN", "TV"];

/// A line is in the same paragraph as the previous one if it is at most this far below it
/// (line pitch is 12pt, paragraph gaps are about 18.5pt).
const PARA_GAP: f64 = 15.0;
/// Lines of later columns belong to an entry if they are at most this far above its headword
/// baseline (the 15pt body font sits a little lower than the 10pt headword font).
const ENTRY_TOL: f64 = 4.0;
/// Column-1 lines indented more than this are help notes ("No other verb forms."), not forms.
const COL1_NOTE_INDENT: f64 = 15.0;
/// Column-2 lines indented more than this are help notes ("For other meanings, use:"). The
/// continuation lines of a numbered meaning are indented about 16pt; help text about 34pt.
const COL2_NOTE_INDENT: f64 = 25.0;
/// Vertical slack when pairing an STE example with the non-STE example on the same row.
const PAIR_TOL: f64 = 4.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alt {
    pub word: String,
    pub pos: String,
}

#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub headword: String,
    pub pos: String,
    pub approved: bool,
    pub forms: Vec<String>,
    pub alternatives: Vec<Alt>,
    pub meaning: String,
    pub note: String,
    /// (STE example, non-STE example); either can be empty.
    pub examples: Vec<(String, String)>,
    pub page: u32,
}

impl Entry {
    /// "FOLLOW (v)" / "follow (v)".
    pub fn display_name(&self) -> String {
        let w = if self.approved { self.headword.to_uppercase() } else { self.headword.clone() };
        format!("{w} ({})", self.pos)
    }
}

/// Parse a pos marker token: "(v)", "(v),", "(TN)" -> "v" / "TN".
fn marker<'a>(tok: &'a str, allowed: &[&str]) -> Option<&'a str> {
    let t = tok.trim_end_matches([',', ';', '.']);
    let inner = t.strip_prefix('(')?.strip_suffix(')')?;
    allowed.contains(&inner).then_some(inner)
}

pub fn normalize_quotes(s: &str) -> String {
    s.replace(['’', '‘'], "'")
}

fn is_wordish(tok: &str) -> bool {
    !tok.is_empty() && tok.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '\'' | '’' | '.' | '/'))
}

/// Parts of speech that can follow a column-1 headword. "prefix" occurs once ("re- (prefix)").
pub const HEAD_POS: [&str; 9] = ["n", "v", "adj", "adv", "pron", "art", "prep", "conj", "prefix"];

/// A parsed column-1 headword.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Head {
    /// The headword as printed, case kept, parentheticals resolved: "least (at least) (adv)" ->
    /// "at least", "prevent (from) (v)" -> "prevent from", "MATT (or MATTE) (adj)" -> "MATT".
    pub word: String,
    pub pos: String,
    /// Spelling variants from "(or ...)".
    pub variants: Vec<String>,
}

/// "FOLLOW (v)," -> FOLLOW/v. Multi-word headwords and parentheticals are allowed:
/// "least (at least) (adv)", "case (in case of) (conj)", "prevent (from) (v)", "MATT (or MATTE) (adj)".
pub fn parse_head(text: &str) -> Option<Head> {
    let text = text.trim().trim_end_matches(',').trim_end();
    let open = text.rfind('(')?;
    let pos = text[open..].strip_prefix('(')?.strip_suffix(')')?.trim();
    if !HEAD_POS.contains(&pos) {
        return None;
    }
    let body = text[..open].trim();
    // Split the body into base words and parenthetical groups.
    let mut base: Vec<&str> = Vec::new();
    let mut groups: Vec<String> = Vec::new();
    let mut rest = body;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('(') {
            let close = r.find(')')?;
            groups.push(clean(&r[..close]));
            rest = r[close + 1..].trim_start();
        } else {
            let end = rest.find([' ', '(']).unwrap_or(rest.len());
            base.push(&rest[..end]);
            rest = rest[end..].trim_start();
        }
    }
    if base.is_empty() || !base.iter().all(|t| is_wordish(t)) {
        return None;
    }
    // Base words are all upper case (approved) or all lower case (not approved).
    let upper = base.iter().all(|t| !t.chars().any(|c| c.is_lowercase()));
    let lower = base.iter().all(|t| !t.chars().any(|c| c.is_uppercase()));
    if !upper && !lower {
        return None;
    }
    let mut word = base.join(" ");
    let mut variants = Vec::new();
    for g in groups {
        if let Some(v) = g.strip_prefix("or ") {
            variants.push(v.trim().to_string());
        } else if g.contains(' ') {
            word = g; // the full phrase: "(at least)", "(in the process of)"
        } else if !g.is_empty() {
            word = format!("{word} {g}"); // "(from)", "(that)"
        }
    }
    Some(Head { word, pos: pos.to_string(), variants })
}

/// Column-1 lines joined for a wrapped headword: "INTERCHANGE-" + "ABLE (adj)" joins without
/// the hyphenation hyphen.
fn join_head(parts: &[&str]) -> String {
    let mut s = String::new();
    for p in parts {
        if s.ends_with('-') && s.chars().rev().nth(1).is_some_and(|c| c.is_alphabetic()) {
            s.pop();
        } else if !s.is_empty() {
            s.push(' ');
        }
        s.push_str(p.trim());
    }
    s
}

/// "acceptable (adj)" -> ("acceptable", "adj") (used for the reference tables).
pub fn headword_of(text: &str) -> Option<(String, String)> {
    parse_head(text).map(|h| (h.word, h.pos))
}

/// Parse a column-2 alternatives text ("REMAINING (adj), USED (adj)", "DO (v) … AGAIN",
/// "THUS (adv), AS A RESULT", "MORE THAN", or a prose instruction).
pub fn parse_alternatives(text: &str) -> Vec<Alt> {
    let text = normalize_quotes(text);
    let toks: Vec<&str> = text.split_whitespace().collect();
    let mut out: Vec<Alt> = Vec::new();
    let mut seg: Vec<&str> = Vec::new();
    // Whether the previous marker ended with a comma (so trailing text is a new alternative).
    let mut sep_after_last = true;
    for tok in &toks {
        if let Some(p) = marker(tok, &ALT_POS) {
            let word = seg.join(" ").trim_matches([',', ' ']).to_string();
            if !word.is_empty() {
                out.push(Alt { word, pos: p.to_string() });
            }
            seg.clear();
            sep_after_last = tok.ends_with(',') || tok.ends_with(';');
        } else {
            seg.push(tok);
        }
    }
    let rest = seg.join(" ").trim_matches([',', ' ']).to_string();
    if !rest.is_empty() {
        match out.last_mut() {
            Some(last) if !sep_after_last => {
                last.word = format!("{} {}", last.word, rest);
            }
            _ => out.push(Alt { word: rest, pos: String::new() }),
        }
    }
    out
}

/// Join wrapped lines with spaces; a line ending in "<letter>-" joins without a space.
fn join_lines<'a>(lines: impl IntoIterator<Item = &'a Line>) -> String {
    let mut s = String::new();
    for l in lines {
        let t = l.text.trim();
        if t.is_empty() {
            continue;
        }
        if !s.is_empty() {
            let mut chars = s.chars().rev();
            let hyphen_wrap = chars.next() == Some('-') && chars.next().is_some_and(|c| c.is_alphabetic());
            if !hyphen_wrap {
                s.push(' ');
            }
        }
        s.push_str(t);
    }
    clean(&s)
}

/// Collapse whitespace; no tabs or newlines inside fields.
pub fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A line with a global y (page order * 10000 + y) so entries can span pages.
#[derive(Clone, Debug)]
struct GLine {
    gy: f64,
    /// First line of this column on its page (a page break precedes it).
    page_first: bool,
    line: Line,
}

#[derive(Default)]
struct Raw {
    head: Head,
    page: u32,
    cols: [Vec<GLine>; 4],
    col_x: [f64; 4],
}

/// Group lines into paragraphs by vertical gap. A page break also breaks a paragraph unless
/// `merge_across_pages` says the previous paragraph clearly continues.
fn paragraphs(lines: &[GLine], merge_across_pages: impl Fn(&str) -> bool) -> Vec<Vec<&GLine>> {
    let mut out: Vec<Vec<&GLine>> = Vec::new();
    for l in lines {
        let new_para = match out.last() {
            None => true,
            Some(p) => {
                let prev = p.last().unwrap();
                if l.page_first && l.line.page != prev.line.page {
                    !merge_across_pages(&join_lines(p.iter().map(|g| &g.line)))
                } else {
                    l.gy - prev.gy > PARA_GAP
                }
            }
        };
        if new_para {
            out.push(vec![l]);
        } else {
            out.last_mut().unwrap().push(l);
        }
    }
    out
}

fn ends_sentence(s: &str) -> bool {
    s.ends_with(['.', '?', '!', ':']) || s.ends_with(".)") || s.ends_with(".”") || s.ends_with(".\"")
}

fn starts_numbered(s: &str) -> bool {
    let t = s.trim_start();
    let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
    digits > 0 && t[digits..].starts_with(". ")
}

pub fn parse(pages: &[Page], warnings: &mut Vec<String>) -> Vec<Entry> {
    let mut raws: Vec<Raw> = Vec::new();
    // Column-1 form lines still expected after the last headword: verbs list up to three
    // ("ABSORBS," "ABSORBED," "ABSORBED"; "IS, WAS," "(also ARE, WERE)"), adjectives two
    // ("(LARGER," "LARGEST)"). Trailing commas are not reliable ("OCCURS" / "OCCURRED").
    let mut forms_left = 0usize;
    for (pi, page) in pages.iter().enumerate() {
        let base = pi as f64 * 10000.0;
        // Entry starts in column 1.
        let c1 = &page.cols[0];
        let margin = |l: &Line| l.x < page.col_x[0] + COL1_NOTE_INDENT;
        let mut starts: Vec<(f64, Head)> = Vec::new();
        // Column-1 lines consumed by headwords.
        let mut consumed = vec![false; c1.len()];
        let mut i = 0;
        while i < c1.len() {
            let l = &c1[i];
            if !margin(l) {
                i += 1;
                continue;
            }
            let t = l.text.trim();
            if forms_left > 0 {
                let form_like = !t.replace("(also", "").chars().any(|c| c.is_lowercase()) && parse_head(t).is_none();
                if form_like {
                    forms_left -= 1;
                    i += 1;
                    continue;
                }
                forms_left = 0;
            }
            // A headword on one line, or wrapped over up to three lines.
            let mut found = None;
            for k in 0..3 {
                let Some(last) = c1.get(i + k) else { break };
                if k > 0 && (!margin(last) || last.y - c1[i + k - 1].y > PARA_GAP) {
                    break;
                }
                let parts: Vec<&str> = c1[i..=i + k].iter().map(|l| l.text.as_str()).collect();
                if let Some(h) = parse_head(&join_head(&parts)) {
                    found = Some((k, h));
                    break;
                }
            }
            if let Some((k, h)) = found {
                let next = c1.get(i + k + 1).map(|n| n.text.trim()).unwrap_or("");
                let approved = !h.word.chars().any(|c| c.is_lowercase());
                forms_left = match h.pos.as_str() {
                    "v" if approved => 3,
                    "adj" if approved && next.starts_with('(') => 2,
                    _ => 0,
                };
                starts.push((l.y, h));
                for c in &mut consumed[i..=i + k] {
                    *c = true;
                }
                i += k + 1;
                continue;
            }
            if !t.contains('(') {
                // A headword without a part of speech ("FOR EXAMPLE", "such as"); overrides.tsv
                // assigns one.
                warnings.push(format!("page {}: headword without part of speech: {t:?}", page.num));
                starts.push((l.y, Head { word: t.to_string(), pos: String::new(), variants: Vec::new() }));
                consumed[i] = true;
            }
            i += 1;
        }
        let first_new = raws.len();
        for (_, h) in &starts {
            raws.push(Raw { head: h.clone(), page: page.num, col_x: page.col_x, cols: Default::default() });
        }
        for (col, lines) in page.cols.iter().enumerate() {
            let mut seen_on_page = vec![false; raws.len()];
            for (li, l) in lines.iter().enumerate() {
                if col == 0 && consumed[li] {
                    continue;
                }
                let k = starts.iter().rposition(|(sy, _)| *sy - ENTRY_TOL <= l.y);
                let target = match k {
                    Some(k) => first_new + k,
                    None if first_new > 0 => first_new - 1, // continuation of the previous page's entry
                    None => {
                        warnings.push(format!("page {}: line before the first entry: {:?}", page.num, l.text));
                        continue;
                    }
                };
                let page_first = !seen_on_page[target];
                seen_on_page[target] = true;
                raws[target].cols[col].push(GLine { gy: base + l.y, page_first, line: l.clone() });
            }
        }
    }
    raws.into_iter().map(|r| build(r, warnings)).collect()
}

fn build(r: Raw, warnings: &mut Vec<String>) -> Entry {
    let approved = !r.head.word.chars().any(|c| c.is_lowercase());
    let mut e = Entry {
        headword: normalize_quotes(&r.head.word).to_lowercase(),
        pos: r.head.pos.clone(),
        approved,
        page: r.page,
        forms: r.head.variants.iter().map(|v| normalize_quotes(v).to_lowercase()).collect(),
        ..Default::default()
    };
    let mut notes: Vec<String> = Vec::new();

    // Column 1: forms (margin lines) and help notes (indented lines).
    let (forms, c1_notes): (Vec<&GLine>, Vec<&GLine>) =
        r.cols[0].iter().partition(|g| g.line.x < r.col_x[0] + COL1_NOTE_INDENT);
    for line in &forms {
        let t = line.line.text.replace("(also", ",").replace(['(', ')'], ",");
        for f in t.split(',') {
            let f = clean(f);
            if f.is_empty() {
                continue;
            }
            if f.chars().any(|c| c.is_lowercase()) {
                warnings.push(format!("{} ({}): column-1 text is not a form: {f:?}", r.head.word, r.head.pos));
                notes.push(f);
                continue;
            }
            e.forms.push(normalize_quotes(&f).to_lowercase());
        }
    }
    let c1_notes: Vec<GLine> = c1_notes.into_iter().cloned().collect();
    for p in paragraphs(&c1_notes, |_| false) {
        notes.push(join_lines(p.iter().map(|g| &g.line)));
    }

    // Column 2: meanings / alternatives (margin lines) and help notes (indented lines).
    let col2_x = r.col_x[1];
    // An indented line that starts in lower case right below a meaning line continues that
    // meaning (a line ending "... no longer ready for" and the next line "operation").
    let mut main: Vec<GLine> = Vec::new();
    let mut c2_notes: Vec<GLine> = Vec::new();
    let mut prev_main: Option<f64> = None;
    for g in &r.cols[1] {
        let indented = g.line.x >= col2_x + COL2_NOTE_INDENT;
        let continues = prev_main.is_some_and(|y| g.gy - y <= PARA_GAP)
            && g.line.text.chars().next().is_some_and(|c| c.is_lowercase());
        if !indented || continues {
            prev_main = Some(g.gy);
            main.push(g.clone());
        } else {
            prev_main = None;
            c2_notes.push(g.clone());
        }
    }
    // Help paragraphs. One that ends in "use:" ("For other meanings, use:", "For safety
    // instructions, use:", "You can use:") marks where an approved word's alternatives start.
    let mut marker_gy: Option<f64> = None;
    for p in paragraphs(&c2_notes, |_| false) {
        let text = join_lines(p.iter().map(|g| &g.line));
        if text.ends_with("use:") && marker_gy.is_none() {
            marker_gy = Some(p[0].gy);
        }
        if text != "For other meanings, use:" {
            notes.push(text);
        }
    }
    // Items: a new item at a paragraph gap, a numbered meaning, or a help note in between.
    let mut items: Vec<(f64, Vec<&GLine>)> = Vec::new();
    for g in &main {
        let new_item = match items.last() {
            None => true,
            Some((_, it)) => {
                let prev = it.last().unwrap();
                let note_between = c2_notes.iter().any(|n| n.gy > prev.gy && n.gy < g.gy);
                if g.page_first && g.line.page != prev.line.page {
                    warnings.push(format!(
                        "{} ({}): column 2 continues on page {}: {:?} + {:?}",
                        r.head.word, r.head.pos, g.line.page, prev.line.text, g.line.text
                    ));
                    starts_numbered(&g.line.text) || marker_gy.is_some_and(|m| m > prev.gy && m < g.gy)
                } else {
                    g.gy - prev.gy > PARA_GAP || starts_numbered(&g.line.text) || note_between
                }
            }
        };
        if new_item {
            items.push((g.gy, vec![g]));
        } else {
            items.last_mut().unwrap().1.push(g);
        }
    }
    let mut meanings: Vec<String> = Vec::new();
    for (gy, it) in &items {
        let text = join_lines(it.iter().map(|g| &g.line));
        let is_alt = !approved || marker_gy.is_some_and(|m| *gy > m);
        if is_alt {
            e.alternatives.extend(parse_alternatives(&text));
        } else {
            meanings.push(text);
        }
    }
    if approved && marker_gy.is_some() && e.alternatives.is_empty() {
        warnings.push(format!("{} ({}): \"For other meanings\" without alternatives", r.head.word, r.head.pos));
    }
    e.meaning = meanings.join(" ");
    e.note = notes.iter().map(|n| clean(n)).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(" | ");

    // Columns 3 and 4: examples, paired by the row they start on.
    let merge = |prev: &str| !ends_sentence(prev);
    let ste: Vec<(f64, String)> =
        paragraphs(&r.cols[2], merge).iter().map(|p| (p[0].gy, join_lines(p.iter().map(|g| &g.line)))).collect();
    let non: Vec<(f64, String)> =
        paragraphs(&r.cols[3], merge).iter().map(|p| (p[0].gy, join_lines(p.iter().map(|g| &g.line)))).collect();
    let (mut i, mut j) = (0, 0);
    while i < ste.len() || j < non.len() {
        match (ste.get(i), non.get(j)) {
            (Some(a), Some(b)) if (a.0 - b.0).abs() <= PAIR_TOL => {
                e.examples.push((a.1.clone(), b.1.clone()));
                i += 1;
                j += 1;
            }
            (Some(a), Some(b)) if a.0 < b.0 => {
                e.examples.push((a.1.clone(), String::new()));
                i += 1;
            }
            (Some(a), None) => {
                e.examples.push((a.1.clone(), String::new()));
                i += 1;
            }
            (_, Some(b)) => {
                e.examples.push((String::new(), b.1.clone()));
                j += 1;
            }
            (None, None) => unreachable!(),
        }
    }
    e
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
