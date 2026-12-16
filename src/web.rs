//! Servidor local (só 127.0.0.1:7750) e a página-objeto: o raio-X de
//! bagagem de mão — mala na esteira, tela escura azul-esverdeada, itens
//! suspeitos circulados em vermelho/laranja. HTML/CSS/JS inline, offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{relatorio_demo, JSON_DEMO};
use crate::json::relatorio_json;
use crate::nucleo::{escanear, ler_imagem};

pub const PORTA_PADRAO: u16 = 7750;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 775 · Scanner de Containers — raio-X em http://127.0.0.1:{porta}/ (Ctrl+C para fechar)");
    for fluxo in listener.incoming() {
        if let Ok(mut s) = fluxo {
            let _ = atender(&mut s);
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 || dados.len() > 1_048_576 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&dados);
    let primeira = texto.lines().next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("GET");
    let caminho = partes.next().unwrap_or("/");
    let corpo = match texto.find("\r\n\r\n") {
        Some(pos) => &texto[pos + 4..],
        None => "",
    };
    let (status, tipo, resposta) = rotear(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let cabecalho = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        resposta.len()
    );
    s.write_all(cabecalho.as_bytes())?;
    s.write_all(resposta.as_bytes())?;
    s.flush()
}

/// Roteador puro (testável sem socket).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => (200, HTML, pagina()),
        ("GET", "/api/health") => (
            200,
            JSON,
            format!("{{\"ok\":true,\"agente\":\"ara775\",\"nome\":\"Scanner de Containers\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => (200, JSON, relatorio_json(&relatorio_demo())),
        ("POST", "/api/scan") => match ler_imagem(corpo) {
            Ok((imagem, pacotes)) => (200, JSON, relatorio_json(&escanear(&imagem, &pacotes))),
            Err(e) => (400, JSON, format!("{{\"erro\":{}}}", crate::json::texto_json(&e))),
        },
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/scan") => {
            (405, JSON, "{\"erro\":\"método não permitido nesta rota\"}".to_string())
        }
        _ => (404, JSON, "{\"erro\":\"rota não encontrada\"}".to_string()),
    }
}

pub fn pagina() -> String {
    PAGINA.replace("__JSON_DEMO__", &JSON_DEMO.replace('&', "&amp;").replace('<', "&lt;"))
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 775 · Scanner de Containers — raio-X da bagagem</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; font-family:"Courier New",monospace; color:#ccfbf1; background:#04141c; }
  header { padding:22px 28px 6px; }
  h1 { margin:0; font-size:28px; letter-spacing:.04em; color:#99f6e4; }
  h1 small { display:block; font-size:13px; letter-spacing:.3em; color:#2dd4bf; }
  .slogan { color:#5eead4; font-style:italic; margin:6px 0 0; }
  /* a cabine do raio-X */
  .cabine { margin:18px 28px; border:4px solid #134e4a; border-radius:14px;
            background:radial-gradient(ellipse at 50% 40%, #0a3442, #06202b 75%);
            padding:26px 20px 0; position:relative; overflow:hidden; }
  .tela { position:relative; height:330px; }
  .mala { position:absolute; left:50%; top:44px; transform:translateX(-50%);
          width:460px; height:230px; border:5px solid #2dd4bf; border-radius:26px;
          background:rgba(45,212,191,.06); box-shadow:0 0 34px rgba(45,212,191,.35) inset; }
  .alca { position:absolute; left:50%; top:8px; transform:translateX(-50%);
          width:150px; height:44px; border:5px solid #2dd4bf; border-bottom:none;
          border-radius:70px 70px 0 0; }
  .item { position:absolute; border:3px solid #5eead4; border-radius:8px; opacity:.9; }
  .suspeito { border-color:#e5484d; box-shadow:0 0 0 6px rgba(229,72,77,.25); border-radius:50%; }
  .atencao { border-color:#f76b15; box-shadow:0 0 0 6px rgba(247,107,21,.22); border-radius:50%; }
  .etiqueta { position:absolute; font-size:12px; color:#fecaca; background:rgba(4,20,28,.85);
              padding:1px 6px; border:1px solid #e5484d; border-radius:3px; }
  .feixe { position:absolute; top:0; bottom:56px; width:5px; background:#99f6e4;
           box-shadow:0 0 22px 6px rgba(153,246,228,.7); animation:varre 5s ease-in-out infinite alternate; }
  @keyframes varre { from { left:16%; } to { left:83%; } }
  .esteira { height:56px; margin:0 -20px; background:repeating-linear-gradient(90deg,#1f2937 0 46px,#111827 46px 52px);
             border-top:5px solid #374151; position:relative; }
  .rolete { position:absolute; top:14px; width:26px; height:26px; border-radius:50%;
            background:#4b5563; border:3px solid #9ca3af; }
  .placa { position:absolute; top:16px; left:18px; background:#06202b; border:2px solid #2dd4bf;
           padding:8px 14px; border-radius:6px; }
  .placa b { font-size:34px; color:#99f6e4; }
  .veredito { position:absolute; top:16px; right:18px; max-width:300px; text-align:right;
              color:#fda4af; font-size:15px; }
  main { display:grid; grid-template-columns:1fr 1fr; gap:22px; padding:6px 28px 40px; }
  @media (max-width:900px){ main{grid-template-columns:1fr;} .mala{width:88%;} }
  section { border:2px solid #134e4a; border-radius:10px; padding:16px 18px; background:#06202b; }
  h2 { margin:0 0 10px; font-size:17px; color:#99f6e4; letter-spacing:.08em; }
  textarea { width:100%; height:250px; background:#04141c; color:#ccfbf1; border:1px solid #2dd4bf;
             border-radius:6px; padding:10px; font-family:inherit; font-size:13px; }
  button { margin-top:10px; background:#0f766e; color:#ecfdf5; border:2px solid #2dd4bf;
           padding:9px 20px; font-family:inherit; font-size:15px; border-radius:6px; cursor:pointer; }
  button:hover { background:#115e59; }
  ul { list-style:none; margin:0; padding:0; }
  li { padding:8px 10px; border-left:6px solid #46a758; margin-bottom:8px; background:#04141c; font-size:14px; }
  li.critica { border-color:#e5484d; } li.alta { border-color:#f76b15; }
  li.media { border-color:#ffb224; } li.baixa { border-color:#46a758; }
  .selo { font-weight:bold; text-transform:uppercase; font-size:12px; letter-spacing:.1em; }
  footer { padding:0 28px 30px; color:#5eead4; font-size:13px; }
</style>
</head>
<body>
<header>
  <h1><small>ARA 775 · ENGENHARIA &amp; QUALIDADE</small>Scanner de Containers</h1>
  <p class="slogan">A mala passa pelo raio-X antes de embarcar: pacote vulnerável aparece circulado na tela.</p>
</header>
<div class="cabine">
  <div class="tela">
    <div class="placa">score <b id="score">–</b>/100</div>
    <div class="veredito" id="veredito">aguardando a mala…</div>
    <div class="alca"></div>
    <div class="mala">
      <div class="item suspeito" style="left:36px;top:34px;width:86px;height:86px"></div>
      <span class="etiqueta" style="left:30px;top:8px">openssl 3.0.8</span>
      <div class="item atencao" style="left:190px;top:110px;width:70px;height:70px"></div>
      <span class="etiqueta" style="left:180px;top:188px;border-color:#f76b15;color:#fed7aa">curl 8.5.0</span>
      <div class="item" style="left:310px;top:36px;width:104px;height:52px"></div>
      <div class="item" style="left:150px;top:30px;width:120px;height:40px"></div>
      <div class="item atencao" style="left:340px;top:130px;width:64px;height:64px"></div>
      <span class="etiqueta" style="left:330px;top:202px;border-color:#f76b15;color:#fed7aa">nghttp2</span>
    </div>
    <div class="feixe"></div>
  </div>
  <div class="esteira" id="esteira"></div>
</div>
<main>
  <section>
    <h2>CONTEÚDO DA MALA (JSON DA IMAGEM)</h2>
    <textarea id="entrada">__JSON_DEMO__</textarea>
    <button id="escanear">Passar pelo raio-X</button>
    <p id="erro" style="color:#fda4af"></p>
  </section>
  <section>
    <h2>ITENS DESTACADOS NA TELA</h2>
    <ul id="achados"></ul>
  </section>
</main>
<footer>Base ARA-CVE-* fictícia e local, só para demonstração — não substitui um scanner com feed real.
Nada sai da sua máquina: servidor só em 127.0.0.1:7750, sem rede, sem telemetria.</footer>
<script>
const esteira = document.getElementById('esteira');
for (let i = 0; i < 22; i++) {
  const r = document.createElement('span');
  r.className = 'rolete'; r.style.left = (18 + i * 62) + 'px';
  esteira.appendChild(r);
}
function mostrar(rel) {
  document.getElementById('score').textContent = rel.score;
  document.getElementById('veredito').textContent = rel.veredito;
  const ul = document.getElementById('achados');
  ul.innerHTML = '';
  if (!rel.achados.length) {
    ul.innerHTML = '<li>Nenhum item suspeito. Mala limpa, boa viagem!</li>';
    return;
  }
  for (const a of rel.achados) {
    const li = document.createElement('li');
    li.className = a.severidade;
    li.innerHTML = '<span class="selo">' + a.severidade + '</span> <b>' + a.pacote + ' ' +
      a.versao + ' → ' + a.corrigida + '</b> · ' + a.cve + ' (CVSS ' + a.cvss + ')<br>' + a.titulo;
    ul.appendChild(li);
  }
}
fetch('/api/demo').then(r => r.json()).then(mostrar);
document.getElementById('escanear').addEventListener('click', async () => {
  const erro = document.getElementById('erro');
  erro.textContent = '';
  const resp = await fetch('/api/scan', { method: 'POST', body: document.getElementById('entrada').value });
  const dados = await resp.json();
  if (!resp.ok) { erro.textContent = dados.erro || 'JSON inválido'; return; }
  mostrar(dados);
});
</script>
</body>
</html>
"##;
