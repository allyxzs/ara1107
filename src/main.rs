use ara1107::grafico::chart_svg;
use ara1107::json::parse_entries;
use ara1107::nucleo::{analyze, demo_entries, summary_json, Summary, MEALS};
use ara1107::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn pattern_label(code: &str, lang: &str) -> &'static str {
    match (code, lang) {
        ("frequent_discomfort", "pt") => "desconforto frequente — considere conversar com profissional de saúde/nutrição",
        ("frequent_discomfort", "es") => "malestar frecuente — considera hablar con un profesional de salud/nutrición",
        ("frequent_discomfort", _) => "frequent discomfort — consider talking with a health/nutrition professional",
        ("intense_discomfort", "pt") => "desconforto intenso relatado — sintomas persistentes ou intensos: procure profissional/serviço de saúde",
        ("intense_discomfort", "es") => "malestar intenso reportado — síntomas persistentes o intensos: busca un profesional/servicio de salud",
        ("intense_discomfort", _) => "intense discomfort reported — persistent or intense symptoms: seek a professional/health service",
        ("rushed_meals", "pt") => "muitas refeições rápidas — dê a uma refeição por dia minutos sem pressa",
        ("rushed_meals", "es") => "muchas comidas rápidas — da a una comida al día minutos sin prisa",
        ("rushed_meals", _) => "many rushed meals — give one meal a day a few unhurried minutes",
        ("arriving_very_hungry", "pt") => "chega às refeições com muita fome",
        ("arriving_very_hungry", "es") => "llega a las comidas con mucha hambre",
        ("arriving_very_hungry", _) => "often arriving at meals very hungry",
        ("leaving_very_full", "pt") => "sai da mesa muito saciado(a)",
        ("leaving_very_full", "es") => "se levanta de la mesa muy saciado(a)",
        ("leaving_very_full", _) => "often leaving the table very full",
        ("low_energy_after", "pt") => "energia baixa depois das refeições",
        ("low_energy_after", "es") => "energía baja después de comer",
        ("low_energy_after", _) => "low energy after meals",
        ("steady_rhythm", "pt") => "ritmo constante, baixo desconforto relatado",
        ("steady_rhythm", "es") => "ritmo constante, bajo malestar reportado",
        ("steady_rhythm", _) => "steady rhythm, low reported discomfort",
        (_, "pt") => "continue registrando",
        (_, "es") => "sigue registrando",
        _ => "keep logging",
    }
}

fn show(s: &Summary, lang: &str) {
    let (title, week, means, trend, pats, limits) = match lang {
        "pt" => ("ARA 1107 — Diário de Alimentação Consciente", "semana", "médias", "tendência (2ª metade − 1ª)", "padrões gentis",
            "Registro autorrelatado: não substitui profissional de saúde/nutrição, sem diagnóstico, sem dieta prescrita."),
        "es" => ("ARA 1107 — Diario de Alimentación Consciente", "semana", "medias", "tendencia (2ª mitad − 1ª)", "patrones amables",
            "Registro autorreportado: no sustituye a un profesional de salud/nutrición, sin diagnóstico, sin dieta prescrita."),
        _ => ("ARA 1107 — Mindful Eating Diary", "week", "means", "trend (2nd half − 1st)", "gentle patterns",
            "Self-reported log: does not replace a health/nutrition professional, no diagnosis, no prescribed diet."),
    };
    println!("{title} ({week} {} → {})", s.week_start, s.week_end);
    let mut days: Vec<String> = Vec::new();
    for c in &s.grid { if !days.contains(&c.date) { days.push(c.date.clone()); } }
    for date in &days {
        let cells: Vec<String> = MEALS.iter().map(|m| {
            let c = s.grid.iter().find(|c| &c.date == date && c.meal == *m).unwrap();
            if c.count == 0 { format!("{m}: —") }
            else { format!("{m}: full {:.0} dis {:.1} {:.0}min", c.fullness, c.discomfort, c.minutes) }
        }).collect();
        println!("- {date}  {}", cells.join(" · "));
    }
    println!("{} entries · {} days · streak {} · {means}: hunger {:.2} fullness {:.2} energy {:.2} discomfort {:.2} minutes {:.2}",
        s.count, s.days_logged, s.streak, s.mean_hunger, s.mean_fullness, s.mean_energy,
        s.mean_discomfort, s.mean_minutes);
    println!("{trend}: hunger {:+.2} fullness {:+.2} energy {:+.2} discomfort {:+.2}",
        s.trend_hunger, s.trend_fullness, s.trend_energy, s.trend_discomfort);
    for p in &s.patterns { println!("* {p}: {}", pattern_label(p, lang)); }
    let _ = pats;
    println!("{limits}");
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {code}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len());
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11070").expect("bind 127.0.0.1:11070");
    println!("ARA 1107 Mindful Eating Diary at http://127.0.0.1:11070");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1107\",\"porta\":11070}");
        } else if first.starts_with("GET /api/demo") {
            let s = analyze(&demo_entries()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/diary") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_entries(body).and_then(|e| analyze(&e)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1107::json::escape(&e))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    if !["en", "pt", "es"].contains(&lang) {
        eprintln!("--lang must be en|pt|es");
        std::process::exit(2);
    }
    let json_out = args.iter().any(|a| a == "--json");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1107 1.0.0"),
        "demo" => {
            let s = analyze(&demo_entries()).unwrap();
            if json_out { println!("{}", summary_json(&s)); } else { show(&s, lang); }
        }
        "diary" | "diario" => {
            let path = args.get(1).filter(|p| !p.starts_with("--"))
                .expect("usage: ara1107 diary exemplo/diario.json [--json] [--lang en|pt|es]");
            let raw = std::fs::read_to_string(path).expect("read diary file");
            let entries = parse_entries(&raw).unwrap_or_else(|e| { eprintln!("error: {e}"); std::process::exit(1) });
            let s = analyze(&entries).unwrap_or_else(|e| { eprintln!("error: {e}"); std::process::exit(1) });
            if json_out { println!("{}", summary_json(&s)); } else { show(&s, lang); }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_entries())).expect("write chart");
            println!("wrote {out}");
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | diary <file.json> [--json] | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
