pub const FIELD_KEYS: [&str;4] = ["amplitude1", "amplitude2", "phaseDeg", "wavelengthM"];
pub const OUTPUT_KEYS: [&str;5] = ["resultant", "maximum", "minimum", "frequency", "intensityRatio"];
pub const OUTPUT_UNITS: [&str;5] = ["cm", "cm", "cm", "Hz", "×"];
pub const DEFAULTS: [f64;4] = [3.0000, 2.0000, 60.0000, 0.5000];
pub const MINS: [f64;4] = [0.0000, 0.0000, 0.0000, 0.0010];
pub const MAXS: [f64;4] = [100.0000, 100.0000, 360.0000, 100.0000];
pub fn validate(v:&[f64;4])->Result<(),String>{ for i in 0..4 { if !v[i].is_finite()||v[i]<MINS[i]||v[i]>MAXS[i] { return Err(format!("input out of range: {}",FIELD_KEYS[i])); } } Ok(()) }
pub fn calculate(v:&[f64;4])->[f64;5]{ let r=(v[0]*v[0]+v[1]*v[1]+2.0*v[0]*v[1]*(v[2]*std::f64::consts::PI/180.0).cos()).sqrt(); let mx=v[0]+v[1]; [r,mx,(v[0]-v[1]).abs(),343.0/v[3],if mx>0.0{(r/mx)*(r/mx)}else{0.0}] }
pub fn demo_values()->[f64;5]{ calculate(&DEFAULTS) }
pub fn grafico_svg()->String{ let vals=demo_values(); let mut out=String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 420\"><rect width=\"760\" height=\"420\" fill=\"#070b14\"/>");
 out.push_str(&format!("<text x=\"36\" y=\"48\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#eef2ff\">ARA 1611 Wave Interference Lab</text>"));
 for i in 0..5 { let v=vals[i]; let w=(40.0+560.0*(1.0+v.abs()).log10()/3.0).min(640.0); let y=84+i*62;
  out.push_str(&format!("<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#aeb9d4\">{}</text><rect x=\"36\" y=\"{}\" width=\"{:.2}\" height=\"24\" rx=\"8\" fill=\"#f87171\"/><text x=\"{:.2}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#eef2ff\">{:.4} {}</text>",y,OUTPUT_KEYS[i],y+8,w,48.0+w,y+26,v,OUTPUT_UNITS[i])); }
 out.push_str("</svg>\n"); out }
pub fn parse_input(text:&str)->Result<[f64;4],String>{ let mut v=[0.0;4];
 for i in 0..4 { let pat=format!("\"{}\"",FIELD_KEYS[i]); let pos=text.find(&pat).ok_or_else(||format!("missing {}",FIELD_KEYS[i]))?;
  let rest=&text[pos+pat.len()..]; let colon=rest.find(':').ok_or("bad json")?; let num: String=rest[colon+1..].trim_start().chars().take_while(|c| c.is_ascii_digit()||*c=='-'||*c=='.'||*c=='e'||*c=='E'||*c=='+').collect();
  v[i]=num.parse().map_err(|_|"bad number".to_string())?; }
 validate(&v)?; Ok(v) }
pub fn page()->&'static str{ PAGE }
pub const PAGE: &str = r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1611 · Wave Interference Lab</title><style>
*{box-sizing:border-box}body{margin:0;font-family:Inter,system-ui,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#f8717133,transparent),#070b14;color:#eef2ff}
.wrap{max-width:1120px;margin:auto;padding:28px 18px 44px}header{display:flex;flex-wrap:wrap;gap:16px;justify-content:space-between;align-items:start}
h1{font-size:clamp(30px,5vw,54px);line-height:1.02;margin:6px 0} .kicker{color:#f87171;font-weight:800;letter-spacing:.16em}
.slogan{color:#aeb9d4;font-size:18px;max-width:680px}.langs{display:flex;gap:6px;background:#ffffff12;padding:5px;border-radius:999px}
.langs button,.actions button{border:0;border-radius:999px;padding:10px 16px;font-weight:800;cursor:pointer;background:transparent;color:#dbe4ff}
.langs button.on{background:#f87171;color:#071018}.grid{display:grid;gap:18px;margin-top:22px}
.layout-wide-top .grid,.layout-wide-bottom .grid{grid-template-columns:1fr} .layout-split-right .grid{grid-template-columns:minmax(300px,1fr) 1.25fr}
.layout-split-left .grid{grid-template-columns:1.25fr minmax(300px,1fr)} .layout-split-left .hero{order:-1} .layout-wide-bottom .hero{order:2}
@media(max-width:760px){.grid{grid-template-columns:1fr!important}}
.card{background:linear-gradient(160deg,#ffffff14,#ffffff07);border:1px solid #ffffff20;border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px #0008}
.hero svg{width:100%;height:auto;display:block} .pill{display:inline-block;color:#f87171;border:1px solid #f8717166;border-radius:999px;padding:5px 11px;font-weight:800}
label{display:block;margin:14px 0;color:#c4cee8;font-weight:700}input{width:100%;margin-top:7px;background:#0a1120;border:1px solid #ffffff2b;color:#fff;border-radius:14px;padding:13px;font-size:18px}
.actions{display:flex;flex-wrap:wrap;gap:10px;margin-top:18px}.actions .primary{background:#f87171;color:#071018}.actions .ghost{background:#ffffff14}
.outs{display:grid;grid-template-columns:repeat(auto-fit,minmax(165px,1fr));gap:12px}.out{background:#0a1120aa;border:1px solid #ffffff18;border-radius:18px;padding:15px;min-width:0}
.out span{color:#9fb0d0;font-size:13px}.out strong{display:block;font-size:clamp(24px,4vw,38px);margin-top:7px;color:#f87171;overflow-wrap:anywhere}
.note{color:#aeb9d4;line-height:1.55}footer{color:#7f8cab;margin-top:20px}
.pulse{animation:p 1.8s infinite alternate}@keyframes p{from{opacity:.45}to{opacity:1}}
.swing{transform-origin:280px 15px;animation:sw 2.4s ease-in-out infinite alternate}@keyframes sw{from{transform:rotate(-18deg)}to{transform:rotate(18deg)}}
.tilt{transform-origin:375px 108px;animation:sw 3s ease-in-out infinite alternate} .dash{stroke-dasharray:9 7;animation:d 2s linear infinite}@keyframes d{to{stroke-dashoffset:-32}}
.needle{transform-origin:280px 112px;animation:sw 2.8s ease-in-out infinite alternate}
</style></head><body class="layout-wide-top"><main class="wrap">
<header><div><div class="kicker">ARA 1611 · RIPPLE TANK WAVES</div><h1 data-i18n="title"></h1><p class="slogan" data-i18n="slogan"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="grid"><div class="card"><span class="pill" data-i18n="inputs"></span><label><span data-i18n="f0"></span><input id="in0" type="number" step="any" value="3" min="0" max="100"></label><label><span data-i18n="f1"></span><input id="in1" type="number" step="any" value="2" min="0" max="100"></label><label><span data-i18n="f2"></span><input id="in2" type="number" step="any" value="60" min="0" max="360"></label><label><span data-i18n="f3"></span><input id="in3" type="number" step="any" value="0.5" min="0.001" max="100"></label>
<div class="actions"><button class="primary" id="calc" data-i18n="calculate"></button><button class="ghost" id="demo" data-i18n="demo"></button></div></div>
<div class="card hero"><span class="pill" data-i18n="hero"></span><svg viewBox="0 0 560 220" role="img" aria-label="ripple tank waves"><circle cx="180" cy="110" r="18" fill="none" stroke="#f87171" stroke-width="3" opacity="0.86"/><circle cx="180" cy="110" r="38" fill="none" stroke="#f87171" stroke-width="3" opacity="0.71"/><circle cx="180" cy="110" r="58" fill="none" stroke="#f87171" stroke-width="3" opacity="0.55"/><circle cx="180" cy="110" r="78" fill="none" stroke="#f87171" stroke-width="3" opacity="0.40"/><circle cx="180" cy="110" r="98" fill="none" stroke="#f87171" stroke-width="3" opacity="0.25"/><circle cx="380" cy="110" r="14" fill="none" stroke="#e2e8f0" stroke-width="2" opacity="0.71"/><circle cx="380" cy="110" r="32" fill="none" stroke="#e2e8f0" stroke-width="2" opacity="0.60"/><circle cx="380" cy="110" r="50" fill="none" stroke="#e2e8f0" stroke-width="2" opacity="0.49"/><circle cx="380" cy="110" r="68" fill="none" stroke="#e2e8f0" stroke-width="2" opacity="0.38"/><circle cx="380" cy="110" r="86" fill="none" stroke="#e2e8f0" stroke-width="2" opacity="0.26"/><circle cx="280" cy="110" r="10" fill="#f87171" class="pulse"/></svg></div></section>
<section class="card" style="margin-top:18px"><span class="pill" data-i18n="results"></span><div class="outs" style="margin-top:14px"><div class="out"><span data-i18n="o0"></span><strong id="out0">—</strong></div><div class="out"><span data-i18n="o1"></span><strong id="out1">—</strong></div><div class="out"><span data-i18n="o2"></span><strong id="out2">—</strong></div><div class="out"><span data-i18n="o3"></span><strong id="out3">—</strong></div><div class="out"><span data-i18n="o4"></span><strong id="out4">—</strong></div></div>
<h3 data-i18n="note"></h3><p class="note" data-i18n="noteText"></p></section><footer data-i18n="footer"></footer></main>
<script>
const I18N = {"en": {"title": "Wave Interference Lab", "slogan": "Two ripples meet: see when they add up and when they cancel.", "noteText": "Ideal sinusoidal waves in phase-stable conditions; real tanks add reflections, damping and dispersion.", "inputs": "Inputs", "calculate": "Calculate", "demo": "Load demo", "results": "Results", "note": "Honest limits", "footer": "Local and private · 127.0.0.1 only · no telemetry", "hero": "Live model", "f0": "Amplitude 1 (cm)", "f1": "Amplitude 2 (cm)", "f2": "Phase difference (°)", "f3": "Wavelength (m)", "o0": "Resultant amplitude (cm)", "o1": "Constructive maximum (cm)", "o2": "Destructive minimum (cm)", "o3": "Frequency at 343 m/s (Hz)", "o4": "Intensity vs maximum (×)"}, "pt": {"title": "Laboratório de Interferência de Ondas", "slogan": "Duas ondulações se encontram: veja quando somam e quando se cancelam.", "noteText": "Ondas senoidais ideais e estáveis; tanques reais têm reflexões, amortecimento e dispersão.", "inputs": "Entradas", "calculate": "Calcular", "demo": "Carregar demo", "results": "Resultados", "note": "Limites honestos", "footer": "Local e privado · só 127.0.0.1 · sem telemetria", "hero": "Modelo ao vivo", "f0": "Amplitude 1 (cm)", "f1": "Amplitude 2 (cm)", "f2": "Diferença de fase (°)", "f3": "Comprimento de onda (m)", "o0": "Amplitude resultante (cm)", "o1": "Máximo construtivo (cm)", "o2": "Mínimo destrutivo (cm)", "o3": "Frequência a 343 m/s (Hz)", "o4": "Intensidade vs máximo (×)"}, "es": {"title": "Laboratorio de Interferencia de Ondas", "slogan": "Dos ondulaciones se encuentran: mira cuándo suman y cuándo se cancelan.", "noteText": "Ondas senoidales ideales y estables; los tanques reales tienen reflexiones, amortiguación y dispersión.", "inputs": "Entradas", "calculate": "Calcular", "demo": "Cargar demo", "results": "Resultados", "note": "Límites honestos", "footer": "Local y privado · solo 127.0.0.1 · sin telemetría", "hero": "Modelo en vivo", "f0": "Amplitud 1 (cm)", "f1": "Amplitud 2 (cm)", "f2": "Diferencia de fase (°)", "f3": "Longitud de onda (m)", "o0": "Amplitud resultante (cm)", "o1": "Máximo constructivo (cm)", "o2": "Mínimo destructivo (cm)", "o3": "Frecuencia a 343 m/s (Hz)", "o4": "Intensidad vs máximo (×)"}};
const KEYS=["amplitude1", "amplitude2", "phaseDeg", "wavelengthM"]; let lang=localStorage.getItem("ara1611-lang")||"en"; if(!I18N[lang])lang="en";
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1611-lang",lang);apply();});
async function calc(){const body={};KEYS.forEach((k,i)=>body[k]=Number(document.getElementById("in"+i).value));
const r=await fetch("/api/calculate",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});const d=await r.json();
(d.values||[]).forEach((v,i)=>document.getElementById("out"+i).textContent=Number(v).toFixed(4));}
document.getElementById("calc").onclick=calc;
document.getElementById("demo").onclick=async()=>{const d=await (await fetch("/api/demo")).json();KEYS.forEach((k,i)=>document.getElementById("in"+i).value=d.input[k]);calc();};
apply();calc();
</script></body></html>"##;
