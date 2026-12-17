//! Core of ARA 1107 Mindful Eating Diary: self-reported evolution & symptoms.
//! Gentle patterns only — never a diagnosis, never a prescribed diet.

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub date: String, // YYYY-MM-DD
    pub meal: String, // breakfast|lunch|dinner|snack
    pub hunger: f64,     // 1..=10 before eating
    pub fullness: f64,   // 1..=10 after eating
    pub energy: f64,     // 1..=5 after eating
    pub discomfort: f64, // 0..=5 self-reported
    pub minutes: f64,    // meal duration
    pub note: String,
}

pub const MEALS: [&str; 4] = ["breakfast", "lunch", "dinner", "snack"];

#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub date: String,
    pub meal: &'static str,
    pub count: usize,
    pub hunger: f64,
    pub fullness: f64,
    pub energy: f64,
    pub discomfort: f64,
    pub minutes: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub days_logged: usize,
    pub streak: usize,
    pub week_start: String,
    pub week_end: String,
    pub mean_hunger: f64,
    pub mean_fullness: f64,
    pub mean_energy: f64,
    pub mean_discomfort: f64,
    pub mean_minutes: f64,
    pub trend_hunger: f64,     // second half - first half
    pub trend_fullness: f64,
    pub trend_energy: f64,
    pub trend_discomfort: f64,
    pub grid: Vec<Cell>,       // 7 days x 4 meals, chronological
    pub patterns: Vec<&'static str>,
    pub entries: Vec<Entry>,   // sorted by date, then meal order
}

fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }
fn mean(v: &[f64]) -> f64 { if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 } }

/// Days since civil epoch (Howard Hinnant's algorithm).
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn parse_date(s: &str) -> Result<i64, String> {
    let p: Vec<&str> = s.split('-').collect();
    if p.len() != 3 || p[0].len() != 4 || p[1].len() != 2 || p[2].len() != 2 {
        return Err(format!("invalid date '{s}' (expected YYYY-MM-DD)"));
    }
    let (y, m, d): (i64, i64, i64) = (
        p[0].parse().map_err(|_| format!("invalid date '{s}'"))?,
        p[1].parse().map_err(|_| format!("invalid date '{s}'"))?,
        p[2].parse().map_err(|_| format!("invalid date '{s}'"))?,
    );
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(format!("invalid date '{s}'"));
    }
    let days = days_from_civil(y, m, d);
    if civil_from_days(days) != (y, m, d) {
        return Err(format!("invalid date '{s}' (not a real calendar day)"));
    }
    Ok(days)
}

pub fn fmt_date(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn meal_idx(meal: &str) -> usize { MEALS.iter().position(|m| *m == meal).unwrap_or(9) }

pub fn validate(entries: &[Entry]) -> Result<(), String> {
    if entries.is_empty() { return Err("no entries: diary is empty".into()); }
    if entries.len() > 2000 { return Err("too many entries (max 2000)".into()); }
    for e in entries {
        parse_date(&e.date)?;
        if !MEALS.contains(&e.meal.as_str()) {
            return Err(format!("invalid meal '{}' (breakfast|lunch|dinner|snack)", e.meal));
        }
        let checks = [
            ("hunger", e.hunger, 1.0, 10.0),
            ("fullness", e.fullness, 1.0, 10.0),
            ("energy", e.energy, 1.0, 5.0),
            ("discomfort", e.discomfort, 0.0, 5.0),
            ("minutes", e.minutes, 1.0, 240.0),
        ];
        for (name, v, lo, hi) in checks {
            if !v.is_finite() || v < lo || v > hi {
                return Err(format!("{name}={v} out of range {lo}..={hi} on {} {}", e.date, e.meal));
            }
        }
        if e.note.chars().count() > 280 {
            return Err(format!("note too long on {} {} (max 280 chars)", e.date, e.meal));
        }
    }
    Ok(())
}

pub fn patterns(entries: &[Entry], days_logged: usize) -> Vec<&'static str> {
    let n = entries.len() as f64;
    let mut out = Vec::new();
    let strong = entries.iter().filter(|e| e.discomfort >= 3.0).count();
    if (strong >= 3 && (strong as f64) / n >= 0.25) || (strong as f64) / n >= 0.4 {
        out.push("frequent_discomfort"); // -> consider talking to a professional
    }
    if entries.iter().any(|e| e.discomfort >= 5.0) {
        out.push("intense_discomfort"); // -> seek professional / health service
    }
    let rushed = entries.iter().filter(|e| e.minutes < 10.0).count();
    if (rushed as f64) / n >= 0.5 { out.push("rushed_meals"); }
    if mean(&entries.iter().map(|e| e.hunger).collect::<Vec<_>>()) >= 8.0 { out.push("arriving_very_hungry"); }
    if mean(&entries.iter().map(|e| e.fullness).collect::<Vec<_>>()) >= 9.0 { out.push("leaving_very_full"); }
    if mean(&entries.iter().map(|e| e.energy).collect::<Vec<_>>()) <= 2.0 { out.push("low_energy_after"); }
    if days_logged >= 5 && mean(&entries.iter().map(|e| e.discomfort).collect::<Vec<_>>()) < 1.5 {
        out.push("steady_rhythm");
    }
    if out.is_empty() { out.push("keep_logging"); }
    out
}

pub fn analyze(entries_in: &[Entry]) -> Result<Summary, String> {
    validate(entries_in)?;
    let mut entries = entries_in.to_vec();
    entries.sort_by(|a, b| a.date.cmp(&b.date).then(meal_idx(&a.meal).cmp(&meal_idx(&b.meal))));

    let mut days: Vec<i64> = entries.iter().map(|e| parse_date(&e.date).unwrap()).collect();
    days.sort_unstable(); days.dedup();
    let days_logged = days.len();
    let last = *days.last().unwrap();
    let mut streak = 0usize;
    let mut cur = last;
    while days.contains(&cur) { streak += 1; cur -= 1; }

    // Week = 7 days ending at the latest logged date.
    let week_end = last;
    let week_start = last - 6;
    let mut grid = Vec::new();
    for d in week_start..=week_end {
        let date = fmt_date(d);
        for meal in MEALS {
            let cell: Vec<&Entry> = entries.iter()
                .filter(|e| e.date == date && e.meal == meal).collect();
            let avg = |f: fn(&Entry) -> f64| round2(mean(&cell.iter().map(|e| f(e)).collect::<Vec<_>>()));
            grid.push(Cell {
                date: date.clone(), meal, count: cell.len(),
                hunger: avg(|e| e.hunger), fullness: avg(|e| e.fullness),
                energy: avg(|e| e.energy), discomfort: avg(|e| e.discomfort),
                minutes: avg(|e| e.minutes),
            });
        }
    }

    let col = |f: fn(&Entry) -> f64| entries.iter().map(f).collect::<Vec<_>>();
    let half = entries.len() / 2;
    let trend = |f: fn(&Entry) -> f64| -> f64 {
        if half == 0 { return 0.0; }
        let first: Vec<f64> = entries[..half].iter().map(f).collect();
        let second: Vec<f64> = entries[half..].iter().map(f).collect();
        round2(mean(&second) - mean(&first))
    };

    Ok(Summary {
        count: entries.len(),
        days_logged,
        streak,
        week_start: fmt_date(week_start),
        week_end: fmt_date(week_end),
        mean_hunger: round2(mean(&col(|e| e.hunger))),
        mean_fullness: round2(mean(&col(|e| e.fullness))),
        mean_energy: round2(mean(&col(|e| e.energy))),
        mean_discomfort: round2(mean(&col(|e| e.discomfort))),
        mean_minutes: round2(mean(&col(|e| e.minutes))),
        trend_hunger: trend(|e| e.hunger),
        trend_fullness: trend(|e| e.fullness),
        trend_energy: trend(|e| e.energy),
        trend_discomfort: trend(|e| e.discomfort),
        grid,
        patterns: patterns(&entries, days_logged),
        entries,
    })
}

fn e(date: &str, meal: &str, hunger: f64, fullness: f64, energy: f64, discomfort: f64, minutes: f64, note: &str) -> Entry {
    Entry { date: date.into(), meal: meal.into(), hunger, fullness, energy, discomfort, minutes, note: note.into() }
}

/// Deterministic fictional week ending 2026-12-17: slower meals, less discomfort.
pub fn demo_entries() -> Vec<Entry> {
    vec![
        e("2026-12-11","breakfast",8.0,9.0,2.0,3.0,6.0,"ate standing up, rushed"),
        e("2026-12-11","lunch",9.0,10.0,2.0,4.0,9.0,"very hungry, ate fast"),
        e("2026-12-11","dinner",7.0,9.0,2.0,3.0,12.0,"heavy feeling after"),
        e("2026-12-12","breakfast",7.0,8.0,3.0,2.0,10.0,"sat down this time"),
        e("2026-12-12","lunch",8.0,9.0,2.0,3.0,11.0,""),
        e("2026-12-12","dinner",6.0,8.0,3.0,2.0,15.0,"put the fork down between bites"),
        e("2026-12-13","breakfast",6.0,7.0,3.0,1.0,14.0,""),
        e("2026-12-13","lunch",7.0,8.0,3.0,2.0,16.0,"noticed flavours more"),
        e("2026-12-13","snack",4.0,5.0,4.0,0.0,8.0,"fruit, slowly"),
        e("2026-12-13","dinner",6.0,8.0,3.0,1.0,18.0,""),
        e("2026-12-14","breakfast",6.0,7.0,4.0,1.0,15.0,""),
        e("2026-12-14","lunch",7.0,7.0,4.0,1.0,20.0,"paused halfway"),
        e("2026-12-14","dinner",5.0,7.0,4.0,0.0,19.0,"comfortable"),
        e("2026-12-15","breakfast",5.0,6.0,4.0,0.0,16.0,""),
        e("2026-12-15","lunch",6.0,7.0,4.0,1.0,21.0,""),
        e("2026-12-15","snack",3.0,4.0,4.0,0.0,10.0,"tea, no phone"),
        e("2026-12-15","dinner",5.0,7.0,4.0,0.0,22.0,"ate with family, unhurried"),
        e("2026-12-16","breakfast",5.0,6.0,5.0,0.0,17.0,""),
        e("2026-12-16","lunch",6.0,7.0,4.0,0.0,23.0,""),
        e("2026-12-16","dinner",5.0,6.0,5.0,0.0,24.0,"left the table light"),
        e("2026-12-17","breakfast",5.0,6.0,5.0,0.0,18.0,""),
        e("2026-12-17","lunch",6.0,7.0,5.0,0.0,25.0,"slow and present"),
        e("2026-12-17","dinner",5.0,6.0,5.0,0.0,26.0,"a calm week in the log"),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let grid: Vec<String> = s.grid.iter().map(|c| format!(
        "{{\"date\":\"{}\",\"meal\":\"{}\",\"count\":{},\"hunger\":{},\"fullness\":{},\"energy\":{},\"discomfort\":{},\"minutes\":{}}}",
        c.date, c.meal, c.count, c.hunger, c.fullness, c.energy, c.discomfort, c.minutes)).collect();
    let entries: Vec<String> = s.entries.iter().map(|e| format!(
        "{{\"date\":\"{}\",\"meal\":\"{}\",\"hunger\":{},\"fullness\":{},\"energy\":{},\"discomfort\":{},\"minutes\":{},\"note\":\"{}\"}}",
        e.date, e.meal, e.hunger, e.fullness, e.energy, e.discomfort, e.minutes,
        crate::json::escape(&e.note))).collect();
    let pats: Vec<String> = s.patterns.iter().map(|p| format!("\"{p}\"")).collect();
    format!(
        "{{\"agent\":\"ara1107\",\"week_start\":\"{}\",\"week_end\":\"{}\",\"count\":{},\"days_logged\":{},\"streak\":{},\"means\":{{\"hunger\":{},\"fullness\":{},\"energy\":{},\"discomfort\":{},\"minutes\":{}}},\"trend\":{{\"hunger\":{},\"fullness\":{},\"energy\":{},\"discomfort\":{}}},\"patterns\":[{}],\"grid\":[{}],\"entries\":[{}]}}",
        s.week_start, s.week_end, s.count, s.days_logged, s.streak,
        s.mean_hunger, s.mean_fullness, s.mean_energy, s.mean_discomfort, s.mean_minutes,
        s.trend_hunger, s.trend_fullness, s.trend_energy, s.trend_discomfort,
        pats.join(","), grid.join(","), entries.join(","))
}
