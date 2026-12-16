//! UI-objeto do ARA 843: mesa de luz de animador — tampo luminoso em
//! moldura de madeira, folhas de acetato translúcidas empilhadas e
//! presas nos pinos de registro, fantasmas de onion skin por baixo e
//! régua de timeline com playhead. Tudo inline, sem CDN.

use crate::nucleo;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener};

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 843 · Motion Graphics — mesa de luz</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#2b2118;color:#3a2c1c;
font-family:Georgia,'Times New Roman',serif;padding:22px}
.mesa{max-width:1020px;margin:0 auto;background:linear-gradient(180deg,#7a5636,#66452a 60%,#553a22);
border:5px solid #3c2812;border-radius:14px;padding:20px 24px 24px;
box-shadow:0 22px 46px #000d,inset 0 2px 0 #ffffff2e}
.cabeca{display:flex;justify-content:space-between;align-items:baseline;color:#f2e3c2}
.cabeca h1{margin:0;font-size:25px;letter-spacing:1px}
.cabeca span{color:#d9bc8a;font-size:13px;font-style:italic}
/* tampo luminoso */
.luz{position:relative;margin-top:16px;border-radius:8px;padding:34px 30px 18px;
background:radial-gradient(ellipse at 50% 42%,#fffbe9 0%,#fdf3cf 55%,#f3dfae 100%);
box-shadow:inset 0 0 60px #e8cf92,inset 0 0 8px #c9a86a,0 0 34px #ffe9a866}
/* pinos de registro */
.pinos{position:absolute;top:12px;left:0;right:0;display:flex;justify-content:center;gap:120px}
.pino{width:16px;height:16px;border-radius:50%;
background:radial-gradient(circle at 35% 30%,#f4f4f6,#9a9da3 70%,#6d7076);
box-shadow:0 2px 4px #0007,inset 0 -2px 3px #0006}
/* folhas de acetato empilhadas */
.pilha{position:relative;height:400px}
.acetato{position:absolute;inset:0;border-radius:4px;
background:linear-gradient(115deg,#ffffff38,#ffffff12 45%,#ffffff2b);
border:1px solid #ffffff90;box-shadow:0 3px 10px #8a6d2f33}
.acetato .furos{position:absolute;top:-24px;left:0;right:0;display:flex;justify-content:center;gap:120px}
.acetato .furo{width:18px;height:18px;border-radius:50%;background:#00000014;
box-shadow:inset 0 2px 4px #0005,0 1px 0 #fff}
.acetato svg{width:100%;height:100%;display:block}
.fantasma{opacity:.28;filter:saturate(.4)}
.fantasma2{opacity:.15;filter:saturate(.2)}
#folha-1{transform:rotate(-1.1deg) translate(-7px,5px)}
#folha-2{transform:rotate(.8deg) translate(8px,9px)}
#folha-topo{transform:rotate(-.25deg)}
.rotulo-folha{position:absolute;right:10px;bottom:6px;font-size:11px;color:#8a6d2f;
font-style:italic;letter-spacing:1px}
/* régua de timeline */
.regua{position:relative;margin-top:20px;background:#fff8e2;border:1px solid #cbbf9f;
border-radius:4px;height:74px;overflow:hidden}
.regua .faixas{position:absolute;left:118px;right:14px;top:20px;bottom:6px}
.faixa{position:relative;height:11px;margin-bottom:2px;background:#e4572e14;border-radius:2px}
.faixa b{position:absolute;left:-112px;width:104px;text-align:right;font-size:10px;
font-weight:normal;color:#6b5636;line-height:11px}
.losango{position:absolute;top:1px;width:9px;height:9px;background:#fffdf4;
border:2px solid #e4572e;transform:translateX(-5px) rotate(45deg)}
.segundos{position:absolute;left:118px;right:14px;top:2px;height:14px}
.segundos span{position:absolute;font-size:10px;color:#8a6d2f;transform:translateX(-50%)}
#playhead{position:absolute;top:0;bottom:0;width:3px;background:#bc4b51;left:118px;
box-shadow:0 0 6px #bc4b5188}
#playhead:before{content:"";position:absolute;top:0;left:-5px;border:6px solid transparent;
border-top:8px solid #bc4b51}
.ficha{background:#fdf6dd;border:1px solid #d9c48f;border-radius:4px;padding:11px 15px;
margin-top:16px;transform:rotate(-.4deg);box-shadow:0 5px 12px #0008;font-size:14.5px}
.controles{display:flex;gap:14px;flex-wrap:wrap;align-items:end;margin-top:18px;color:#f2e3c2}
.controles label{font-size:13px;color:#d9bc8a;display:flex;flex-direction:column;gap:4px}
select,input{background:#3c2812;color:#f2e3c2;border:1px solid #d9bc8a;border-radius:5px;
padding:7px;font:inherit}
button{background:linear-gradient(180deg,#f2b705,#d99a06);color:#3c2812;border:2px solid #3c2812;
border-radius:8px;padding:10px 18px;font:inherit;font-weight:bold;cursor:pointer;
box-shadow:0 4px 0 #3c2812}
button:active{transform:translateY(3px);box-shadow:0 1px 0 #3c2812}
button.secundario{background:#f2e3c2}
details{margin-top:14px;color:#d9bc8a;font-size:13px}
pre{background:#241708;color:#f2e3c2;border-radius:6px;padding:12px;overflow:auto;
max-height:260px;font-size:12px}
.rodape{margin-top:12px;color:#d9bc8a;font-size:13px;font-style:italic}
</style></head><body>
<div class="mesa">
 <div class="cabeca"><h1>Mesa de Luz · ARA 843</h1><span>motion graphics · 127.0.0.1:8430</span></div>
 <div class="luz">
  <div class="pinos"><div class="pino"></div><div class="pino"></div><div class="pino"></div></div>
  <div class="pilha">
   <div class="acetato fantasma2" id="folha-1"><div class="furos"><div class="furo"></div><div class="furo"></div><div class="furo"></div></div><div id="ghost-1"></div><span class="rotulo-folha">quadro −2</span></div>
   <div class="acetato fantasma" id="folha-2"><div class="furos"><div class="furo"></div><div class="furo"></div><div class="furo"></div></div><div id="ghost-2"></div><span class="rotulo-folha">quadro −1</span></div>
   <div class="acetato" id="folha-topo"><div class="furos"><div class="furo"></div><div class="furo"></div><div class="furo"></div></div><div id="palco"></div><span class="rotulo-folha">acetato atual</span></div>
  </div>
  <div class="regua" id="regua">
   <div class="segundos" id="segundos"></div>
   <div class="faixas" id="faixas"></div>
   <div id="playhead"></div>
  </div>
 </div>
 <div class="ficha" id="ficha">acendendo a mesa…</div>
 <div class="controles">
  <label>easing das trilhas
   <select id="easing">
    <option>back-out</option><option>ease-in-out</option><option>ease-out</option>
    <option>ease-in</option><option>bounce-out</option><option>linear</option>
   </select></label>
  <label>duração (s) <input id="duracao" type="number" value="4" min="0.5" max="30" step="0.5" style="width:90px"></label>
  <button id="gerar">GERAR NO ACETATO</button>
  <button id="baixar" class="secundario">BAIXAR SVG ANIMADO</button>
 </div>
 <details><summary>especificação da cena (JSON de handoff)</summary><pre id="spec"></pre></details>
 <div class="rodape">os fantasmas são o onion skin dos quadros anteriores; a folha de cima é o SVG animado (SMIL) gerado pelo núcleo Rust. Pela CLI: <code>ara843 gerar exemplo/cena.json --svg vinheta.svg --spec vinheta.json</code></div>
</div>
<script>
const $=id=>document.getElementById(id);
let cena=null,anim=null;
function desenharRegua(){
  const faixas=$("faixas"); faixas.innerHTML="";
  const seg=$("segundos"); seg.innerHTML="";
  for(let s=0;s<=Math.floor(cena.duracao);s++){
    const el=document.createElement("span");
    el.style.left=(s/cena.duracao*100)+"%"; el.textContent=s+"s"; seg.appendChild(el);
  }
  for(const el of cena.especificacao.elementos)
    for(const tr of el.trilhas){
      const f=document.createElement("div"); f.className="faixa";
      f.innerHTML=`<b>${el.id} · ${tr.propriedade}</b>`;
      for(const kf of tr.keyframes){
        const d=document.createElement("div"); d.className="losango";
        d.style.left=(kf.t/cena.duracao*100)+"%";
        d.title=`${kf.t}s → ${kf.valor} (${tr.easing})`;
        f.appendChild(d);
      }
      faixas.appendChild(f);
    }
}
function moverPlayhead(){
  cancelAnimationFrame(anim);
  const regua=$("regua"), ph=$("playhead");
  const ini=performance.now();
  const passo=agora=>{
    const u=((agora-ini)/1000 % cena.duracao)/cena.duracao;
    const x0=118, x1=regua.clientWidth-14;
    ph.style.left=(x0+u*(x1-x0))+"px";
    anim=requestAnimationFrame(passo);
  };
  anim=requestAnimationFrame(passo);
}
function mostrar(){
  $("palco").innerHTML=cena.svg;
  $("ghost-2").innerHTML=cena.svg;
  $("ghost-1").innerHTML=cena.svg;
  $("spec").textContent=JSON.stringify(cena.especificacao,null,2);
  $("ficha").textContent=`“${cena.nome}” · ${cena.duracao}s em loop · ${cena.elementos} elementos · ${cena.trilhas} trilhas · ${cena.keyframes} keyframes · SVG SMIL de ${cena.svg.length} bytes`;
  desenharRegua(); moverPlayhead();
}
async function gerar(){
  const r=await fetch("/api/gerar",{method:"POST",
    headers:{"Content-Type":"application/json"},
    body:JSON.stringify({easing:$("easing").value,duracao:+$("duracao").value})});
  cena=await r.json();
  if(cena.erro){ $("ficha").textContent="erro: "+cena.erro; return; }
  mostrar();
}
$("gerar").onclick=gerar;
$("baixar").onclick=()=>{
  const url=URL.createObjectURL(new Blob([cena.svg],{type:"image/svg+xml"}));
  const a=document.createElement("a"); a.href=url; a.download="vinheta-ara843.svg"; a.click();
  URL.revokeObjectURL(url);
};
(async()=>{ cena=await (await fetch("/api/demo")).json(); mostrar(); })();
</script></body></html>
"##;

fn extrair_texto(corpo: &str, chave: &str) -> Option<String> {
    let padrao = format!("\"{chave}\"");
    let ini = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[ini..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    Some(resto[..resto.find('"')?].to_string())
}

fn extrair_numero(corpo: &str, chave: &str) -> Option<f64> {
    let padrao = format!("\"{chave}\"");
    let ini = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[ini..].trim_start().strip_prefix(':')?.trim_start();
    let digitos: String = resto
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    digitos.parse().ok()
}

/// Roteador puro (testável sem socket): (status, tipo, corpo).
pub fn tratar(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    const JSON: &str = "application/json; charset=utf-8";
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (
            200,
            JSON,
            "{\"ok\":true,\"agente\":\"ara843\",\"porta\":8430}".into(),
        ),
        ("GET", "/api/demo") => (200, JSON, nucleo::demo_json()),
        ("POST", "/api/gerar") => {
            // Cena completa (com "elementos") ou variante da demo
            // ({"easing": "...", "duracao": N}) vinda da mesa de luz.
            let resultado = if corpo.contains("\"elementos\"") {
                nucleo::cena_de_json(corpo)
            } else {
                let easing = extrair_texto(corpo, "easing").unwrap_or_else(|| "back-out".into());
                let duracao = extrair_numero(corpo, "duracao").unwrap_or(4.0);
                nucleo::demo_variante(&easing, duracao)
            };
            match resultado {
                Ok(cena) => (200, JSON, nucleo::cena_json(&cena)),
                Err(e) => (
                    400,
                    JSON,
                    format!("{{\"erro\":\"{}\"}}", nucleo::escapar_json(&e)),
                ),
            }
        }
        _ => (404, JSON, "{\"erro\":\"rota não encontrada\"}".into()),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind((Ipv4Addr::LOCALHOST, porta))?;
    println!("ARA 843 Motion Graphics em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        let mut fluxo = match fluxo {
            Ok(f) => f,
            Err(_) => continue,
        };
        std::thread::spawn(move || {
            let mut dados: Vec<u8> = Vec::new();
            let mut buf = [0u8; 8192];
            loop {
                match fluxo.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        dados.extend_from_slice(&buf[..n]);
                        let texto = String::from_utf8_lossy(&dados);
                        if let Some(fim) = texto.find("\r\n\r\n") {
                            let cabecalho = &texto[..fim];
                            let esperado = cabecalho
                                .lines()
                                .find_map(|l| {
                                    l.to_lowercase()
                                        .strip_prefix("content-length:")
                                        .and_then(|v| v.trim().parse::<usize>().ok())
                                })
                                .unwrap_or(0);
                            if dados.len() >= fim + 4 + esperado {
                                break;
                            }
                        }
                        if dados.len() > 1_048_576 {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
            let pedido = String::from_utf8_lossy(&dados).to_string();
            let primeira = pedido.lines().next().unwrap_or("");
            let mut partes = primeira.split_whitespace();
            let metodo = partes.next().unwrap_or("GET");
            let caminho = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
            let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("");
            let (status, tipo, resposta) = tratar(metodo, caminho, corpo);
            let cabecalho = format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                resposta.len()
            );
            let _ = fluxo.write_all(cabecalho.as_bytes());
            let _ = fluxo.write_all(resposta.as_bytes());
        });
    }
    Ok(())
}
