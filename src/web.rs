//! Trilingual page for ARA 1107 (EN default, PT, ES) — olive/gold ship's log.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1107 — Mindful Eating Diary</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;background:radial-gradient(900px 520px at 10% -10%,#3d4a14,transparent),radial-gradient(820px 520px at 112% 112%,#4a3608,transparent),#10140a;color:#f5eeda}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:6px;background:rgba(245,238,218,.07);border:1px solid rgba(232,199,102,.28);border-radius:999px;padding:6px;backdrop-filter:blur(12px);font-family:system-ui,sans-serif}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e8dcc0;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#8fae4c,#d9a441);color:#1a2008}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px;font-style:italic}.sub{color:#d8c9a3;max-width:760px;line-height:1.6}
.card{background:rgba(245,238,218,.06);border:1px solid rgba(232,199,102,.22);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 18px 50px rgba(0,0,0,.35)}
.gridwrap{overflow-x:auto;padding-bottom:6px}
.week{display:grid;grid-template-columns:92px repeat(4,minmax(118px,1fr));gap:10px;min-width:640px}
.hcell{font-family:system-ui,sans-serif;font-size:13px;letter-spacing:.08em;text-transform:uppercase;color:#d9a441;padding:8px 4px;text-align:center}
.daylab{display:flex;flex-direction:column;justify-content:center;padding:6px 2px}
.daylab b{font-size:19px}.daylab span{color:#b7a67e;font-size:13px;font-family:system-ui,sans-serif}
.cell{border-radius:18px;padding:12px;min-height:86px;cursor:pointer;border:1px solid rgba(245,238,218,.16);background:rgba(245,238,218,.05);transition:transform .15s,border-color .15s}
.cell:hover{transform:translateY(-2px)}.cell.sel{border-color:#e8c766;box-shadow:0 0 0 2px rgba(232,199,102,.45)}
.cell.empty{border-style:dashed;color:#8d7f5c;display:flex;align-items:center;justify-content:center;font-size:22px}
.cell .big{font-size:32px;font-weight:700;line-height:1}.cell .meta{font-family:system-ui,sans-serif;font-size:12px;color:#e3d5ae;margin-top:6px;line-height:1.5}
.calm{background:linear-gradient(160deg,rgba(143,174,76,.34),rgba(143,174,76,.10))}
.mild{background:linear-gradient(160deg,rgba(217,164,65,.36),rgba(217,164,65,.10))}
.strong{background:linear-gradient(160deg,rgba(224,101,58,.40),rgba(224,101,58,.12))}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px}
.stat{border-radius:22px;padding:18px;background:rgba(245,238,218,.06);border:1px solid rgba(232,199,102,.2)}
.stat b{font-size:42px;display:block}.stat span{font-family:system-ui,sans-serif;font-size:13px;letter-spacing:.06em;text-transform:uppercase;color:#d9a441}
.trend{display:flex;flex-wrap:wrap;gap:10px}.tchip{border-radius:999px;padding:9px 16px;background:rgba(245,238,218,.07);border:1px solid rgba(232,199,102,.25);font-family:system-ui,sans-serif;font-size:14px}
ul{line-height:1.7}textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(232,199,102,.3);background:#141a08;color:#f5eeda;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#8fae4c,#d9a441);color:#1a2008;cursor:pointer;margin-top:12px;font-family:system-ui,sans-serif}
.note{color:#c9b98a;font-size:14px;line-height:1.6;margin-top:16px;font-family:system-ui,sans-serif}
.limits{border-left:4px solid #d9a441;padding:12px 16px;background:rgba(217,164,65,.08);border-radius:0 16px 16px 0}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1107 · ⚓</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2><span data-i18n="week"></span> · <span id="range">–</span></h2>
<p class="note" data-i18n="clickhint"></p>
<div class="gridwrap"><div class="week" id="week"></div></div>
<h3 data-i18n="detail"></h3><div id="detail"></div></section>
<section class="card"><div class="stats" id="stats"></div>
<h3 data-i18n="trend"></h3><p class="note" data-i18n="trendhint"></p><div class="trend" id="trend"></div>
<h3 data-i18n="patterns"></h3><ul id="patterns"></ul></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note limits" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Mindful Eating Diary",subtitle:"A ship's log for mindful eating: hunger, fullness, energy, discomfort and pace at each meal — your evolution and self-reported symptoms, private and offline.",week:"Week log",detail:"Log entry detail",empty:"No entry logged for this meal.",clickhint:"Each cell is one meal. The big number is fullness (1–10); colour follows self-reported discomfort. Click a cell to read the entry.",hunger:"Hunger before",fullness:"Fullness after",energy:"Energy after",discomfort:"Discomfort",minutes:"Minutes at table",days:"Days logged",streak:"Day streak",entries:"Entries",trend:"Trend: second half vs first half",trendhint:"Change between the first and second half of the logged entries. A gentle mirror, not a verdict.",breakfast:"Breakfast",lunch:"Lunch",dinner:"Dinner",snack:"Snack",patterns:"Gentle patterns noticed",frequent_discomfort:"Discomfort shows up often in this log — consider talking with a health or nutrition professional about it.",intense_discomfort:"An entry reports intense discomfort — if symptoms are persistent or intense, seek a professional or health service.",rushed_meals:"Many meals were very quick — try giving one meal a day a few unhurried minutes.",arriving_very_hungry:"You often arrive at meals very hungry — a planned snack may soften the landing.",leaving_very_full:"You often leave the table very full — pausing halfway can help notice the signal.",low_energy_after:"Energy after meals is often low in this log — worth mentioning to a professional if it persists.",steady_rhythm:"A steady rhythm: regular logging with low reported discomfort. Keep sailing.",keep_logging:"Keep logging — patterns emerge after a few days of entries.",try:"Analyze your diary",tryhint:"Paste JSON like {\"entries\":[{\"date\":\"2026-12-17\",\"meal\":\"lunch\",\"hunger\":6,\"fullness\":7,\"energy\":4,\"discomfort\":0,\"minutes\":25}]} and analyze locally.",analyze:"Analyze",ok:"Diary updated.",err:"Invalid JSON or values out of range.",limits:"Honest limits: this is a self-reported diary, not a medical tool. It does not replace a health or nutrition professional, makes no diagnosis and prescribes no diet. If symptoms are persistent or intense, seek a professional or health service.",note:"Note",avg:"avg"},
pt:{title:"Diário de Alimentação Consciente",subtitle:"Diário de bordo da alimentação consciente: fome, saciedade, energia, desconforto e ritmo em cada refeição — sua evolução e sintomas autorrelatados, privado e offline.",week:"Registro da semana",detail:"Detalhe do registro",empty:"Nenhum registro para esta refeição.",clickhint:"Cada célula é uma refeição. O número grande é a saciedade (1–10); a cor segue o desconforto autorrelatado. Clique numa célula para ler o registro.",hunger:"Fome antes",fullness:"Saciedade depois",energy:"Energia depois",discomfort:"Desconforto",minutes:"Minutos à mesa",days:"Dias registrados",streak:"Sequência de dias",entries:"Registros",trend:"Tendência: segunda metade vs primeira",trendhint:"Mudança entre a primeira e a segunda metade dos registros. Um espelho gentil, não um veredito.",breakfast:"Café da manhã",lunch:"Almoço",dinner:"Jantar",snack:"Lanche",patterns:"Padrões gentis percebidos",frequent_discomfort:"O desconforto aparece com frequência neste diário — considere conversar com um profissional de saúde ou nutrição sobre isso.",intense_discomfort:"Um registro relata desconforto intenso — se os sintomas forem persistentes ou intensos, procure um profissional ou serviço de saúde.",rushed_meals:"Muitas refeições foram bem rápidas — tente dar a uma refeição por dia alguns minutos sem pressa.",arriving_very_hungry:"Você costuma chegar às refeições com muita fome — um lanche planejado pode suavizar a chegada.",leaving_very_full:"Você costuma sair da mesa muito saciado(a) — pausar na metade ajuda a perceber o sinal.",low_energy_after:"A energia depois das refeições costuma ficar baixa neste diário — vale mencionar a um profissional se persistir.",steady_rhythm:"Ritmo constante: registros regulares com baixo desconforto relatado. Continue navegando.",keep_logging:"Continue registrando — padrões surgem após alguns dias de registros.",try:"Analise seu diário",tryhint:"Cole JSON como {\"entries\":[{\"date\":\"2026-12-17\",\"meal\":\"lunch\",\"hunger\":6,\"fullness\":7,\"energy\":4,\"discomfort\":0,\"minutes\":25}]} e analise localmente.",analyze:"Analisar",ok:"Diário atualizado.",err:"JSON inválido ou valores fora do intervalo.",limits:"Limites honestos: este é um diário autorrelatado, não uma ferramenta médica. Não substitui profissional de saúde ou nutrição, não faz diagnóstico e não prescreve dieta. Se os sintomas forem persistentes ou intensos, procure um profissional ou serviço de saúde.",note:"Nota",avg:"média"},
es:{title:"Diario de Alimentación Consciente",subtitle:"Diario de a bordo de la alimentación consciente: hambre, saciedad, energía, malestar y ritmo en cada comida — tu evolución y síntomas autorreportados, privado y sin conexión.",week:"Registro de la semana",detail:"Detalle del registro",empty:"Sin registro para esta comida.",clickhint:"Cada celda es una comida. El número grande es la saciedad (1–10); el color sigue el malestar autorreportado. Haz clic en una celda para leer el registro.",hunger:"Hambre antes",fullness:"Saciedad después",energy:"Energía después",discomfort:"Malestar",minutes:"Minutos en la mesa",days:"Días registrados",streak:"Racha de días",entries:"Registros",trend:"Tendencia: segunda mitad vs primera",trendhint:"Cambio entre la primera y la segunda mitad de los registros. Un espejo amable, no un veredicto.",breakfast:"Desayuno",lunch:"Almuerzo",dinner:"Cena",snack:"Merienda",patterns:"Patrones amables observados",frequent_discomfort:"El malestar aparece con frecuencia en este diario — considera hablar con un profesional de salud o nutrición sobre ello.",intense_discomfort:"Un registro reporta malestar intenso — si los síntomas son persistentes o intensos, busca un profesional o servicio de salud.",rushed_meals:"Muchas comidas fueron muy rápidas — intenta dar a una comida al día unos minutos sin prisa.",arriving_very_hungry:"Sueles llegar a las comidas con mucha hambre — una merienda planificada puede suavizar la llegada.",leaving_very_full:"Sueles levantarte de la mesa muy saciado(a) — pausar a mitad ayuda a notar la señal.",low_energy_after:"La energía después de comer suele ser baja en este diario — vale mencionarlo a un profesional si persiste.",steady_rhythm:"Ritmo constante: registros regulares con bajo malestar reportado. Sigue navegando.",keep_logging:"Sigue registrando — los patrones surgen tras unos días de registros.",try:"Analiza tu diario",tryhint:"Pega JSON como {\"entries\":[{\"date\":\"2026-12-17\",\"meal\":\"lunch\",\"hunger\":6,\"fullness\":7,\"energy\":4,\"discomfort\":0,\"minutes\":25}]} y analiza localmente.",analyze:"Analizar",ok:"Diario actualizado.",err:"JSON no válido o valores fuera de rango.",limits:"Límites honestos: este es un diario autorreportado, no una herramienta médica. No sustituye a un profesional de salud o nutrición, no hace diagnósticos ni prescribe dietas. Si los síntomas son persistentes o intensos, busca un profesional o servicio de salud.",note:"Nota",avg:"media"}};
let lang=localStorage.getItem("ara1107-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=null;
const MEALS=["breakfast","lunch","dinner","snack"];
function locale(){return lang==="pt"?"pt-BR":lang==="es"?"es-ES":"en-GB";}
function dow(date){return new Intl.DateTimeFormat(locale(),{weekday:"short"}).format(new Date(date+"T12:00:00"));}
function cls(d){return d>=3?"strong":d>=1.5?"mild":"calm";}
function signed(v){return (v>0?"+":"")+v.toFixed(2);}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("range").textContent=data.week_start+" → "+data.week_end;
 const days=[...new Set(data.grid.map(c=>c.date))];
 let html='<div class="hcell"></div>'+MEALS.map(m=>'<div class="hcell">'+t[m]+"</div>").join("");
 days.forEach(date=>{html+='<div class="daylab"><b>'+dow(date)+'</b><span>'+date.slice(5)+"</span></div>";
  MEALS.forEach(meal=>{const c=data.grid.find(x=>x.date===date&&x.meal===meal);
   const id=date+"|"+meal;
   if(!c||c.count===0){html+='<div class="cell empty'+(sel===id?" sel":"")+'" data-cell="'+id+'">·</div>';}
   else{html+='<div class="cell '+cls(c.discomfort)+(sel===id?" sel":"")+'" data-cell="'+id+'"><div class="big">'+c.fullness.toFixed(0)+'</div><div class="meta">'+t.discomfort+" "+c.discomfort.toFixed(1)+"/5<br>"+t.energy+" "+c.energy.toFixed(1)+"/5 · "+c.minutes.toFixed(0)+" min</div></div>";}});});
 document.getElementById("week").innerHTML=html;
 document.querySelectorAll("[data-cell]").forEach(e=>e.onclick=()=>{sel=e.dataset.cell;render();});
 const det=document.getElementById("detail");
 if(!sel){det.innerHTML='<p class="note">'+t.clickhint+"</p>";}
 else{const parts=sel.split("|"),date=parts[0],meal=parts[1];
  const rows=data.entries.filter(e=>e.date===date&&e.meal===meal);
  det.innerHTML=rows.length?rows.map(e=>"<p><strong>"+dow(date)+" "+date+" · "+t[meal]+"</strong><br>"+t.hunger+" "+e.hunger+"/10 · "+t.fullness+" "+e.fullness+"/10 · "+t.energy+" "+e.energy+"/5 · "+t.discomfort+" "+e.discomfort+"/5 · "+e.minutes+" min"+(e.note?'<br><em>'+t.note+": "+e.note+"</em>":"")+"</p>").join(""):'<p class="note">'+t.empty+"</p>";}
 document.getElementById("stats").innerHTML=
  [[data.days_logged,t.days],[data.streak,t.streak],[data.count,t.entries],
   [data.means.discomfort.toFixed(2),t.discomfort+" ("+t.avg+")"],
   [data.means.minutes.toFixed(0),t.minutes+" ("+t.avg+")"]]
  .map(x=>'<div class="stat"><span>'+x[1]+"</span><b>"+x[0]+"</b></div>").join("");
 document.getElementById("trend").innerHTML=["hunger","fullness","energy","discomfort"]
  .map(k=>'<span class="tchip">'+t[k]+" <strong>"+signed(data.trend[k])+"</strong></span>").join("");
 document.getElementById("patterns").innerHTML=data.patterns.map(p=>"<li>"+t[p]+"</li>").join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1107-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/diary",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=null; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({entries:[{date:"2026-12-17",meal:"lunch",hunger:6,fullness:7,energy:4,discomfort:0,minutes:25,"note":"slow and present"}]},null,2);
apply();
</script></body></html>
"#;
