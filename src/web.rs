//! Trilingual dashboard page (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2031 — Sidewalk Delivery Robot Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;color:#f8fafc;background:radial-gradient(900px 520px at 8%% -10%%,#a3e63555,transparent),radial-gradient(760px 520px at 108%% 112%%,#a3e63533,transparent),#070b14}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e2e8f0;font-weight:800;cursor:pointer}
.pill button.on{background:#a3e635;color:#0b0f1a}.brand{padding:8px 12px;font-weight:900;letter-spacing:.04em}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 6px;line-height:1.05}.sub{color:#cbd5e1;max-width:760px;line-height:1.55;font-size:17px}
.layout{display:grid;grid-template-columns:1fr;gap:18px}.hero{display:flex;flex-wrap:wrap;gap:18px;align-items:center}.hero-art{flex:1 1 300px}
@media(max-width:820px){.layout{grid-template-columns:1fr}.hero{grid-row:auto;order:0}}
.card{background:rgba(255,255,255,.065);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;min-width:0}
.hero-art{width:100%%;max-width:460px;height:auto}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
.kpi{border-radius:20px;padding:16px;background:linear-gradient(150deg,rgba(255,255,255,.1),rgba(255,255,255,.03));border:1px solid #a3e63566;min-width:0}
.kpi b{display:block;font-size:clamp(24px,4vw,38px);color:#a3e635;overflow-wrap:anywhere}.kpi span{color:#cbd5e1;font-size:13px;line-height:1.35;display:block}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;align-items:center;padding:14px 16px;border-radius:18px;background:rgba(255,255,255,.055);margin-top:10px}
.row .det{color:#cbd5e1;font-size:14px;flex:1 1 260px;line-height:1.45}
.badge{border-radius:999px;padding:5px 12px;font-weight:800;font-size:13px;background:rgba(255,255,255,.1)}
.badge.good{color:#4ade80}.badge.watch{color:#facc15}.badge.critical{color:#f87171}
.bar{height:10px;border-radius:99px;background:rgba(255,255,255,.14);overflow:hidden;flex:1 1 120px;min-width:90px}.bar i{display:block;height:100%%;background:linear-gradient(90deg,#a3e635,#fff)}
textarea{width:100%%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.22);background:#0a0f1c;color:#f1f5f9;padding:14px;font-family:ui-monospace,monospace;font-size:13px}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:900;background:#a3e635;color:#0b0f1a;cursor:pointer;margin:12px 8px 0 0}
.btn.ghost{background:rgba(255,255,255,.1);color:#f8fafc}.note{color:#a8b6c8;font-size:14px;line-height:1.6;margin-top:16px}
h2{margin:0 0 14px;font-size:22px}
</style></head><body><div class="wrap">
<header><div class="pill"><span class="brand">ARA 2031</span><span class="brand" data-i18n="local"></span></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="layout">
<section class="card hero"><svg viewBox="0 0 380 190" class="hero-art" aria-hidden="true"><rect x="30" y="128" width="66" height="16" rx="5" fill="#a3e635" opacity="0.35"/><rect x="96" y="106" width="66" height="16" rx="5" fill="#a3e635" opacity="0.51"/><rect x="162" y="84" width="66" height="16" rx="5" fill="#a3e635" opacity="0.6699999999999999"/><rect x="228" y="62" width="66" height="16" rx="5" fill="#a3e635" opacity="0.83"/><rect x="294" y="40" width="66" height="16" rx="5" fill="#a3e635" opacity="0.99"/><rect x="250" y="34" width="62" height="44" rx="16" fill="rgba(255,255,255,.1)" stroke="#a3e635" stroke-width="4"/><circle cx="270" cy="56" r="7" fill="#a3e635"/><circle cx="292" cy="56" r="7" fill="#a3e635"/><circle cx="264" cy="88" r="11" fill="#a3e635"/><circle cx="300" cy="88" r="11" fill="#a3e635"/><path d="M30 168 h320" stroke="#fff" stroke-width="5" stroke-dasharray="22 14"/></svg></section>
<section class="card"><h2 data-i18n="metrics"></h2><div class="kpis" id="kpis"></div></section>
<section class="card"><h2 data-i18n="items"></h2><div id="rows"></div></section>
</div>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input" spellcheck="false"></textarea><br>
<button class="btn" id="run" data-i18n="run"></button><button class="btn ghost" id="demoBtn" data-i18n="demo"></button>
<p id="msg" class="note" role="status"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"title": "Sidewalk Delivery Robot Planner", "subtitle": "Curb ramps, crossings and courtesy yields — a polite route, planned segment by segment.", "metrics": "Key numbers", "items": "Breakdown", "score": "score", "good": "good", "watch": "watch", "critical": "critical", "tryhint": "Paste JSON like the example file and run it locally — nothing leaves this machine.", "run": "Run scenario", "demo": "Reload demo", "limits": "Honest limits: a local route planner from segment data you supply. It does not authorize sidewalk operation and does not replace accessibility audits, city rules or pedestrian-safety validation.", "ok": "Scenario updated.", "err": "Invalid JSON or scenario.", "local": "Local only · 127.0.0.1", "try": "Try your own scenario", "m_distance_m": "Distance (m)", "m_eta_min": "ETA (min)", "m_battery_after_pct": "Battery after (%)", "m_courtesy_stops": "Courtesy stops", "m_blockers": "Blockers", "m_route_score": "Route score"}, "pt": {"title": "Planejador de Robô de Entrega em Calçada", "subtitle": "Rampas de meio-fio, travessias e paradas de cortesia — uma rota educada, planejada trecho a trecho.", "metrics": "Números-chave", "items": "Detalhamento", "score": "nota", "good": "bom", "watch": "atenção", "critical": "crítico", "tryhint": "Cole um JSON como o do arquivo de exemplo e rode localmente — nada sai desta máquina.", "run": "Rodar cenário", "demo": "Recarregar demo", "limits": "Limites honestos: planejador local de rotas a partir de dados de trechos fornecidos por você. Não autoriza operação em calçada e não substitui auditorias de acessibilidade, regras da cidade nem validação de segurança de pedestres.", "ok": "Cenário atualizado.", "err": "JSON ou cenário inválido.", "local": "Só local · 127.0.0.1", "try": "Teste seu próprio cenário", "m_distance_m": "Distância (m)", "m_eta_min": "Tempo estimado (min)", "m_battery_after_pct": "Bateria ao fim (%)", "m_courtesy_stops": "Paradas de cortesia", "m_blockers": "Bloqueios", "m_route_score": "Nota da rota"}, "es": {"title": "Planificador de Robot de Entrega en Acera", "subtitle": "Rampas de bordillo, cruces y cesiones de cortesía — una ruta educada, planificada tramo a tramo.", "metrics": "Cifras clave", "items": "Detalle", "score": "nota", "good": "bueno", "watch": "atención", "critical": "crítico", "tryhint": "Pega un JSON como el del archivo de ejemplo y ejecútalo localmente — nada sale de esta máquina.", "run": "Ejecutar escenario", "demo": "Recargar demo", "limits": "Límites honestos: planificador local de rutas a partir de datos de tramos que aportas. No autoriza operar en la acera y no sustituye auditorías de accesibilidad, normas de la ciudad ni validación de seguridad peatonal.", "ok": "Escenario actualizado.", "err": "JSON o escenario no válido.", "local": "Solo local · 127.0.0.1", "try": "Prueba tu propio escenario", "m_distance_m": "Distancia (m)", "m_eta_min": "Tiempo estimado (min)", "m_battery_after_pct": "Batería al final (%)", "m_courtesy_stops": "Cesiones de cortesía", "m_blockers": "Bloqueos", "m_route_score": "Nota de la ruta"}};
const DEMO_INPUT={"robot": {"speed_kmh": 5.5, "battery_pct": 88, "payload_kg": 9}, "segments": [{"name": "Bakery block", "distance_m": 180, "width_m": 2.4, "slope_pct": 2, "crossings": 1, "ramp": true, "pedestrians_per_hour": 140}, {"name": "Market front", "distance_m": 260, "width_m": 1.4, "slope_pct": 3, "crossings": 2, "ramp": true, "pedestrians_per_hour": 420}, {"name": "Old stairs corner", "distance_m": 120, "width_m": 0.9, "slope_pct": 9, "crossings": 1, "ramp": false, "pedestrians_per_hour": 90}, {"name": "Park edge", "distance_m": 340, "width_m": 3.0, "slope_pct": 1, "crossings": 0, "ramp": true, "pedestrians_per_hour": 200}, {"name": "Clinic door", "distance_m": 150, "width_m": 1.8, "slope_pct": 4, "crossings": 1, "ramp": true, "pedestrians_per_hour": 260}]};
let lang=localStorage.getItem("ara2031-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return String(s).replace(/[&<>"]/g,function(c){return {"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c];});}
function fmt(v){return (typeof v==="number")?(Math.round(v*100)/100).toString():String(v);}
function render(){if(!data)return;const t=I18N[lang];
 document.getElementById("kpis").innerHTML=Object.keys(data.metrics).map(function(k){
  return '<div class="kpi"><b>'+esc(fmt(data.metrics[k]))+'</b><span>'+esc(t["m_"+k]||k)+'</span></div>';}).join("");
 document.getElementById("rows").innerHTML=data.items.map(function(it){
  const sc=Math.max(0,Math.min(100,it.score));
  return '<div class="row"><strong>'+esc(it.name)+'</strong><span class="badge '+esc(it.status)+'">'+esc(t[it.status]||it.status)+' · '+t.score+' '+fmt(it.score)+'</span><span class="bar"><i style="width:'+sc+'%"></i></span><span class="det">'+esc(it.detail)+'</span></div>';}).join("");}
function apply(){document.documentElement.lang=(lang==="pt"?"pt-BR":lang);
 document.querySelectorAll("[data-i18n]").forEach(function(e){e.textContent=I18N[lang][e.dataset.i18n]||"";});
 document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.dataset.lang===lang);});
 render();}
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.dataset.lang;localStorage.setItem("ara2031-lang",lang);apply();};});
function loadDemo(){fetch("/api/demo").then(function(r){return r.json();}).then(function(d){data=d;apply();});}
document.getElementById("demoBtn").onclick=loadDemo;
document.getElementById("run").onclick=function(){
 fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value})
 .then(function(r){if(!r.ok)throw new Error("bad");return r.json();})
 .then(function(d){data=d;render();document.getElementById("msg").textContent=I18N[lang].ok;})
 .catch(function(){document.getElementById("msg").textContent=I18N[lang].err;});};
document.getElementById("input").value=JSON.stringify(DEMO_INPUT,null,2);
apply();loadDemo();
</script></body></html>
"##;
