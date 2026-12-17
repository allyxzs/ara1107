use ara1107::grafico::chart_svg;
use ara1107::json::parse_entries;
use ara1107::nucleo::{analyze, demo_entries, fmt_date, parse_date, summary_json, Entry};
use ara1107::web::PAGE;

fn entry(date: &str, meal: &str, discomfort: f64) -> Entry {
    Entry { date: date.into(), meal: meal.into(), hunger: 6.0, fullness: 7.0,
            energy: 4.0, discomfort, minutes: 20.0, note: String::new() }
}

#[test]
fn demo_week() {
    let s = analyze(&demo_entries()).unwrap();
    assert_eq!(s.week_start, "2026-12-11");
    assert_eq!(s.week_end, "2026-12-17");
    assert_eq!(s.count, 23);
    assert_eq!(s.days_logged, 7);
    assert_eq!(s.streak, 7);
    assert_eq!(s.grid.len(), 28);
    assert!(s.trend_discomfort < 0.0, "discomfort should ease: {}", s.trend_discomfort);
    assert!(s.trend_energy > 0.0);
    assert!(s.patterns.contains(&"steady_rhythm"));
}

#[test]
fn grid_cells_and_gaps() {
    let s = analyze(&demo_entries()).unwrap();
    let snack11 = s.grid.iter().find(|c| c.date == "2026-12-11" && c.meal == "snack").unwrap();
    assert_eq!(snack11.count, 0);
    let lunch17 = s.grid.iter().find(|c| c.date == "2026-12-17" && c.meal == "lunch").unwrap();
    assert_eq!(lunch17.count, 1);
    assert_eq!(lunch17.fullness, 7.0);
    assert_eq!(lunch17.minutes, 25.0);
}

#[test]
fn streak_breaks_on_gap() {
    let entries = vec![
        entry("2026-12-14", "lunch", 0.0),
        entry("2026-12-16", "lunch", 0.0),
        entry("2026-12-17", "lunch", 0.0),
    ];
    let s = analyze(&entries).unwrap();
    assert_eq!(s.days_logged, 3);
    assert_eq!(s.streak, 2);
    assert_eq!(s.week_start, "2026-12-11");
}

#[test]
fn gentle_patterns_never_diagnosis() {
    let entries: Vec<Entry> = (11..=17)
        .map(|d| entry(&format!("2026-12-{d}"), "lunch", 4.0)).collect();
    let s = analyze(&entries).unwrap();
    assert!(s.patterns.contains(&"frequent_discomfort"));
    let intense = analyze(&[entry("2026-12-17", "dinner", 5.0)]).unwrap();
    assert!(intense.patterns.contains(&"intense_discomfort"));
    for p in s.patterns.iter().chain(intense.patterns.iter()) {
        assert!(!p.contains("diagnos") && !p.contains("diet"));
    }
}

#[test]
fn validation_errors_are_clear() {
    assert!(analyze(&[]).unwrap_err().contains("empty"));
    let mut bad = entry("2026-12-17", "lunch", 0.0);
    bad.hunger = 11.0;
    assert!(analyze(&[bad]).unwrap_err().contains("hunger"));
    let mut bad = entry("2026-02-30", "lunch", 0.0);
    assert!(analyze(&[bad.clone()]).unwrap_err().contains("date"));
    bad.date = "2026-12-17".into(); bad.meal = "brunch".into();
    assert!(analyze(&[bad]).unwrap_err().contains("meal"));
    assert!(parse_entries("{}").is_err());
    assert!(parse_entries("{\"entries\":[{\"date\":\"2026-12-17\"}]}").is_err());
}

#[test]
fn date_roundtrip() {
    for d in ["2026-12-17", "2024-02-29", "2000-01-01", "2026-01-31"] {
        assert_eq!(fmt_date(parse_date(d).unwrap()), d);
    }
    assert!(parse_date("2026-13-01").is_err());
    assert!(parse_date("17/12/2026").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/diario.json").unwrap();
    let entries = parse_entries(&raw).unwrap();
    assert_eq!(entries.len(), 9);
    let s = analyze(&entries).unwrap();
    let json = summary_json(&s);
    assert!(json.contains("\"agent\":\"ara1107\""));
    assert!(json.contains("\"week_end\":\"2026-12-17\""));
    assert!(json.contains("\"streak\":3"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_entries()), chart_svg(&demo_entries()));
    assert!(chart_svg(&demo_entries()).contains("2026-12-11"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1107-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Same key set in the three dictionaries: each key appears exactly 3 times.
    for key in ["title", "subtitle", "week", "detail", "empty", "clickhint", "hunger",
                "fullness", "energy", "discomfort", "minutes", "days", "streak", "entries",
                "trend", "trendhint", "breakfast", "lunch", "dinner", "snack", "patterns",
                "frequent_discomfort", "intense_discomfort", "rushed_meals",
                "arriving_very_hungry", "leaving_very_full", "low_energy_after",
                "steady_rhythm", "keep_logging", "try", "tryhint", "analyze", "ok", "err",
                "limits", "note", "avg"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key} appears {n} times, expected 3 (en/pt/es)");
    }
    // Health limits present in all three languages.
    for needle in ["does not replace a health or nutrition professional",
                   "Não substitui profissional de saúde ou nutrição",
                   "No sustituye a un profesional de salud o nutrición"] {
        assert!(PAGE.contains(needle), "missing limits: {needle}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif",
                     "assets/print.png", "assets/grafico.svg", "11070"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
    let pt = std::fs::read_to_string("README.pt-BR.md").unwrap();
    assert!(pt.contains("Diário de Alimentação Consciente"));
    assert!(pt.contains("não substitui profissional de saúde"));
    let es = std::fs::read_to_string("README.es.md").unwrap();
    assert!(es.contains("Diario de Alimentación Consciente"));
    assert!(es.contains("No sustituye a un profesional de salud"));
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("Mindful Eating Diary"));
    assert!(en.contains("does not replace a health or nutrition professional"));
}
