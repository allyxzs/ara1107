use crate::nucleo::{analyze, Entry, MEALS};

/// Daily mean discomfort (bars, 0-5) and mean fullness (gold line, 1-10),
/// deterministic byte-for-byte.
pub fn chart_svg(entries: &[Entry]) -> String {
    let s = analyze(entries).expect("demo entries are valid");
    let mut days: Vec<String> = Vec::new();
    for c in &s.grid { if !days.contains(&c.date) { days.push(c.date.clone()); } }
    let day_avg = |date: &str, pick: fn(&crate::nucleo::Cell) -> f64| -> f64 {
        let cells: Vec<_> = s.grid.iter().filter(|c| c.date == date && c.count > 0).collect();
        if cells.is_empty() { 0.0 } else {
            cells.iter().map(|c| pick(c) * c.count as f64).sum::<f64>()
                / cells.iter().map(|c| c.count as f64).sum::<f64>()
        }
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Daily discomfort and fullness\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#141a08\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#f5eeda\">ARA 1107 — Daily discomfort (bars 0-5) · fullness (line 1-10)</text>\n");
    out.push_str(&format!("<text x=\"40\" y=\"74\" font-family=\"monospace\" font-size=\"15\" fill=\"#c9b98a\">{} to {} · {} entries · {} days · streak {}</text>\n",
        s.week_start, s.week_end, s.count, s.days_logged, s.streak));
    let (x0, base, bw, gap) = (70.0f64, 390.0f64, 78.0f64, 34.0f64);
    let mut pts = String::new();
    for (i, date) in days.iter().enumerate() {
        let x = x0 + i as f64 * (bw + gap);
        let dis = day_avg(date, |c| c.discomfort);
        let ful = day_avg(date, |c| c.fullness);
        let h = dis / 5.0 * 260.0;
        let color = if dis >= 3.0 { "#e0653a" } else if dis >= 1.5 { "#d9a441" } else { "#8fae4c" };
        out.push_str(&format!("<rect x=\"{x:.0}\" y=\"{:.0}\" width=\"{bw:.0}\" height=\"{h:.0}\" rx=\"10\" fill=\"{color}\"/>", base - h));
        out.push_str(&format!("<text x=\"{:.0}\" y=\"{:.0}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#f5eeda\">{dis:.1}</text>",
            x + bw / 2.0, base - h - 10.0));
        out.push_str(&format!("<text x=\"{:.0}\" y=\"{:.0}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"14\" fill=\"#c9b98a\">{}</text>\n",
            x + bw / 2.0, base + 26.0, &date[5..]));
        let ly = base - (ful / 10.0) * 260.0;
        pts.push_str(&format!("{:.0},{ly:.0} ", x + bw / 2.0));
    }
    out.push_str(&format!("<polyline points=\"{}\" fill=\"none\" stroke=\"#e8c766\" stroke-width=\"4\" stroke-linejoin=\"round\"/>\n", pts.trim()));
    let _ = MEALS;
    out.push_str("</svg>\n");
    out
}
