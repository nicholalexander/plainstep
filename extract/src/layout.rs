//! `pdftotext -tsv` word boxes -> dictionary pages -> per-column visual lines.

/// One word box (TSV level 5).
#[derive(Clone, Debug)]
pub struct Word {
    pub page: u32,
    pub x: f64,
    pub top: f64,
    pub w: f64,
    pub h: f64,
    pub text: String,
}

impl Word {
    pub fn bottom(&self) -> f64 {
        self.top + self.h
    }
}

/// One visual line of one column on one page.
#[derive(Clone, Debug)]
pub struct Line {
    pub page: u32,
    /// Left edge of the first word.
    pub x: f64,
    /// Baseline-ish y (bottom of the first word box). Different font sizes share a bottom
    /// much better than a top, so rows are aligned on this.
    pub y: f64,
    pub text: String,
}

/// A dictionary page split into its four columns.
#[derive(Debug)]
pub struct Page {
    pub num: u32,
    /// Left x of each column header ("Word", "Approved", "STE", "Non-STE").
    pub col_x: [f64; 4],
    pub cols: [Vec<Line>; 4],
}

/// Words on the same visual line differ in bottom by less than this.
const LINE_TOL: f64 = 2.0;
/// Some table rows are shifted left of the column header by up to ~10pt. A word whose left
/// edge is at least `col_x[k] - COL_SLACK` is in column k, unless it sits left of the header
/// and is closer than `WORD_GAP` to the previous word on its line (then it is that word's
/// column wrapping into the gutter).
const COL_SLACK: f64 = 12.0;
const WORD_GAP: f64 = 5.0;

pub fn parse_tsv(tsv: &str) -> Result<Vec<Word>, String> {
    let mut out = Vec::new();
    for (i, row) in tsv.lines().enumerate() {
        if i == 0 {
            continue; // header
        }
        let f: Vec<&str> = row.split('\t').collect();
        if f.len() < 12 || f[0] != "5" {
            continue;
        }
        let text = f[11..].join(" ");
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        let num = |s: &str| s.parse::<f64>().map_err(|e| format!("tsv row {i}: bad number {s:?}: {e}"));
        out.push(Word {
            page: f[1].parse().map_err(|e| format!("tsv row {i}: bad page: {e}"))?,
            x: num(f[6])?,
            top: num(f[7])?,
            w: num(f[8])?,
            h: num(f[9])?,
            text: text.to_string(),
        });
    }
    Ok(out)
}

struct Header {
    col_x: [f64; 4],
    /// Everything with top below this is header.
    body_top: f64,
}

/// Find the four column titles at the top of a page: the words "Word", "Approved",
/// "ALTERNATIVES", "meaning/", "STE" + "EXAMPLE" and "Non-STE" that the code looks for.
fn find_header(words: &[&Word]) -> Option<Header> {
    let near_top = |w: &&Word| w.top < 100.0;
    let find = |t: &str| words.iter().copied().filter(near_top).find(|w| w.text == t);
    let word = find("Word")?;
    let approved = find("Approved")?;
    let alternatives = find("ALTERNATIVES")?;
    find("meaning/")?;
    let non_ste = find("Non-STE")?;
    // "STE" immediately followed by "EXAMPLE" on the same line.
    let ste = words.iter().copied().filter(near_top).find(|w| {
        w.text == "STE"
            && words.iter().any(|v| v.text == "EXAMPLE" && (v.top - w.top).abs() < 1.0 && v.x > w.x && v.x - w.x < 40.0)
    })?;
    let body_top =
        [word, approved, alternatives, ste, non_ste].iter().map(|w| w.bottom()).fold(f64::MIN, f64::max) + 0.5;
    Some(Header { col_x: [word.x, approved.x, ste.x, non_ste.x], body_top })
}

/// Top of the page footer (issue, "Part 2 - Dictionary", page number, date).
fn footer_top(words: &[&Word]) -> f64 {
    words
        .iter()
        .filter(|w| w.top > 650.0 && w.text == "Dictionary")
        .map(|w| w.top - 2.0)
        .fold(f64::MAX, f64::min)
        .min(715.0)
}

/// Group words of one column into visual lines.
fn lines_of(page: u32, mut ws: Vec<&Word>) -> Vec<Line> {
    ws.sort_by(|a, b| a.bottom().total_cmp(&b.bottom()).then(a.x.total_cmp(&b.x)));
    let mut groups: Vec<Vec<&Word>> = Vec::new();
    for w in ws {
        match groups.last_mut() {
            Some(g) if (w.bottom() - g[0].bottom()).abs() < LINE_TOL => g.push(w),
            _ => groups.push(vec![w]),
        }
    }
    groups
        .into_iter()
        .map(|mut g| {
            g.sort_by(|a, b| a.x.total_cmp(&b.x));
            let text = g.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
            Line { page, x: g[0].x, y: g[0].bottom(), text }
        })
        .collect()
}

/// The dictionary pages: from the page whose first entry is "A (art)" to the last page with the
/// dictionary column header.
pub fn dictionary_pages(words: &[Word]) -> Result<Vec<Page>, String> {
    let max_page = words.iter().map(|w| w.page).max().unwrap_or(0);
    let mut by_page: Vec<Vec<&Word>> = vec![Vec::new(); max_page as usize + 1];
    for w in words {
        by_page[w.page as usize].push(w);
    }
    let mut pages = Vec::new();
    let mut started = false;
    for (num, ws) in by_page.iter().enumerate() {
        let Some(h) = find_header(ws) else {
            if started {
                // The word list is contiguous; a page without the header ends it.
                break;
            }
            continue;
        };
        let foot = footer_top(ws);
        let body: Vec<&Word> = ws.iter().copied().filter(|w| w.top > h.body_top && w.top < foot).collect();
        let mut cols: [Vec<&Word>; 4] = Default::default();
        for w in &body {
            let mut c = (0..4).rev().find(|&k| w.x >= h.col_x[k] - COL_SLACK).unwrap_or(0);
            if c > 0 && w.x < h.col_x[c] - 0.5 {
                let prev_end = body
                    .iter()
                    .filter(|v| (v.bottom() - w.bottom()).abs() < LINE_TOL && v.x < w.x)
                    .map(|v| v.x + v.w)
                    .fold(f64::MIN, f64::max);
                if w.x - prev_end < WORD_GAP {
                    c -= 1;
                }
            }
            cols[c].push(w);
        }
        let cols = cols.map(|c| lines_of(num as u32, c));
        if !started {
            // Start at the first page whose first column-1 line is the "A (art)" entry.
            match cols[0].first() {
                Some(l) if l.text == "A (art)" => started = true,
                _ => continue,
            }
        }
        if cols.iter().flatten().all(|l| l.text == "Blank Page") {
            continue;
        }
        pages.push(Page { num: num as u32, col_x: h.col_x, cols });
    }
    if pages.is_empty() {
        return Err("no dictionary pages found (no page starts with \"A (art)\" under the column header)".into());
    }
    Ok(pages)
}
