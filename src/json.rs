//! Minimal JSON helpers (no external crates): parse diary entries, escape strings.
use crate::nucleo::Entry;

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{key}\"");
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else { break; }
    }
    if end == 0 { return None; }
    rest[..end].parse().ok()
}

/// Parse {"entries":[{...}, ...]} (also accepts a bare array).
pub fn parse_entries(input: &str) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        if in_str {
            if esc { esc = false; }
            else if c == '\\' { esc = true; }
            else if c == '"' { in_str = false; }
            continue;
        }
        match c {
            '"' => in_str = true,
            '{' => { if depth == 1 { start = Some(i); } depth += 1; }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if obj.contains("\"date\"") {
                            let req = |k: &str| field_num(obj, k)
                                .ok_or_else(|| format!("missing or invalid '{k}' in entry"));
                            out.push(Entry {
                                date: field_str(obj, "date").ok_or("missing 'date'")?,
                                meal: field_str(obj, "meal").ok_or("missing 'meal'")?,
                                hunger: req("hunger")?,
                                fullness: req("fullness")?,
                                energy: req("energy")?,
                                discomfort: req("discomfort")?,
                                minutes: req("minutes")?,
                                note: field_str(obj, "note").unwrap_or_default(),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no entries found (expected {\"entries\":[{date,meal,hunger,fullness,energy,discomfort,minutes}]})".into());
    }
    Ok(out)
}
