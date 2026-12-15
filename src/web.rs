//! Servidor web local (só 127.0.0.1) e a carta celeste interativa.
//! Sem CDN, sem fontes externas: 100% offline, CSS/SVG desenhados à mão.
//! A página busca o grafo em `/api/grafo`, desenha as estrelas ligadas
//! e pergunta caminhos e relações à API local — algoritmo clássico de
//! grafos (BFS, PageRank), nada de fingir IA.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::grafo_exemplo;
use crate::json::{campo_string, caminho_json, demo_json, escapar, grafo_json, triplas_json};

pub const PORTA_PADRAO: u16 = 9030;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 903 · Grafos de Conhecimento — carta celeste em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    // Lê cabeçalhos + corpo inteiro (Content-Length), com teto de 256 KiB.
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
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
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido
        .split("\r\n\r\n")
        .nth(1)
        .unwrap_or("")
        .to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (
        status,
        JSON,
        format!("{{\"erro\":\"{}\"}}", escapar(msg)),
    )
}

/// Decodifica %XX e '+' de uma query string (UTF-8).
fn decodificar_url(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(b) => {
                        out.push(b);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let (rota, query) = match caminho.split_once('?') {
        Some((r, q)) => (r, q),
        None => (caminho, ""),
    };
    let g = grafo_exemplo();
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            "{\"ok\":true,\"agente\":\"ara903\",\"nome\":\"Grafos de Conhecimento\",\"porta\":9030}"
                .to_string(),
        ),
        ("GET", "/api/demo") => ("200 OK", JSON, demo_json(&g)),
        ("GET", "/api/grafo") => ("200 OK", JSON, grafo_json(&g)),
        ("GET", "/api/relacao") => {
            let nome = query
                .split('&')
                .find_map(|par| par.strip_prefix("nome="))
                .map(decodificar_url);
            match nome {
                None => erro("400 Bad Request", "informe ?nome=relacao"),
                Some(nome) => {
                    let ts = g.por_relacao(&nome);
                    if ts.is_empty() {
                        erro("404 Not Found", "relação não existe nesta carta")
                    } else {
                        (
                            "200 OK",
                            JSON,
                            format!(
                                "{{\"relacao\":\"{}\",\"triplas\":{}}}",
                                escapar(&nome),
                                triplas_json(&ts)
                            ),
                        )
                    }
                }
            }
        }
        ("POST", "/api/caminho") => {
            let origem = campo_string(corpo, "origem");
            let destino = campo_string(corpo, "destino");
            match (origem, destino) {
                (Some(o), Some(d)) => {
                    if g.canonico(&o).is_none() || g.canonico(&d).is_none() {
                        erro("404 Not Found", "entidade não existe nesta carta")
                    } else {
                        match g.caminho(&o, &d) {
                            Some(passos) => (
                                "200 OK",
                                JSON,
                                format!(
                                    "{{\"origem\":\"{}\",\"destino\":\"{}\",\"saltos\":{},\"passos\":{}}}",
                                    escapar(&g.canonico(&o).unwrap()),
                                    escapar(&g.canonico(&d).unwrap()),
                                    passos.len(),
                                    caminho_json(&passos)
                                ),
                            ),
                            None => erro("404 Not Found", "não há caminho entre as entidades"),
                        }
                    }
                }
                _ => erro(
                    "400 Bad Request",
                    "envie JSON com \"origem\" e \"destino\"",
                ),
            }
        }
        _ => {
            let conhecidas = ["/", "/api/health", "/api/demo", "/api/grafo", "/api/relacao", "/api/caminho"];
            if conhecidas.contains(&rota) {
                erro("405 Method Not Allowed", "método não aceito nesta rota")
            } else {
                erro("404 Not Found", "rota não existe nesta carta")
            }
        }
    }
}

/// A carta celeste: céu azul-noite emoldurado em latão, círculos de
/// declinação, rosa dos ventos, estrelas ligadas pelas triplas e um
/// painel de observatório para traçar caminhos e consultar relações.
pub fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 903 · Grafos de Conhecimento — carta celeste</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; background:#060f22; color:#dbe6f7;
         font-family: Georgia, "Times New Roman", serif; }
  .moldura { max-width:1180px; margin:18px auto; padding:14px;
    border:2px solid #c9a45c; outline:1px solid #c9a45c; outline-offset:5px;
    background:radial-gradient(ellipse at 50% 38%, #12305e 0%, #0b1e3a 55%, #07142a 100%); }
  header { text-align:center; padding:6px 0 2px; }
  h1 { margin:0; font-size:30px; letter-spacing:2px; color:#e8c476; font-variant:small-caps; }
  .slogan { font-style:italic; color:#a9bedd; margin:4px 0 0; }
  .placa { display:inline-block; margin-top:8px; padding:3px 14px;
    border:1px solid #c9a45c; border-radius:20px; color:#e8c476; font-size:13px; }
  main { display:flex; gap:16px; margin-top:14px; flex-wrap:wrap; }
  .ceu { flex:2 1 620px; position:relative; }
  svg#carta { width:100%; height:auto; display:block; }
  .painel { flex:1 1 280px; background:#0d2447; border:1px solid #2c4a7c;
    padding:14px 16px; }
  .painel h2 { margin:0 0 8px; font-size:16px; color:#e8c476;
    font-variant:small-caps; letter-spacing:1px; border-bottom:1px solid #2c4a7c;
    padding-bottom:5px; }
  label { display:block; font-size:13px; color:#a9bedd; margin:10px 0 3px; }
  select { width:100%; padding:6px; background:#07142a; color:#f5e9c9;
    border:1px solid #c9a45c; font-family:inherit; font-size:15px; }
  button { margin-top:12px; width:100%; padding:9px; cursor:pointer;
    background:#c9a45c; color:#231806; border:none; font-family:inherit;
    font-size:15px; font-variant:small-caps; letter-spacing:1px; }
  button:hover { background:#e8c476; }
  #resposta { margin-top:12px; font-size:14px; line-height:1.55;
    background:#07142a; border:1px dashed #2c4a7c; padding:10px 12px;
    min-height:64px; white-space:pre-wrap; }
  ol#ranking { margin:6px 0 0; padding-left:22px; font-size:14px; line-height:1.7; }
  ol#ranking li { cursor:pointer; }
  ol#ranking li:hover { color:#e8c476; }
  .pr { color:#a9bedd; font-size:12px; }
  footer { text-align:center; color:#7d97c4; font-size:12.5px; margin-top:14px;
    font-style:italic; }
  .estrela { cursor:pointer; }
  .estrela:hover circle { stroke:#fff; stroke-width:2; }
  text.nome { fill:#dbe6f7; font-size:13px; text-anchor:middle;
    font-family:Georgia, serif; pointer-events:none; }
</style>
</head>
<body>
<div class="moldura">
  <header>
    <h1>✦ ARA 903 · Grafos de Conhecimento ✦</h1>
    <p class="slogan">Cada entidade é uma estrela; cada relação, uma linha da constelação.</p>
    <span class="placa" id="placa">carregando a carta…</span>
  </header>
  <main>
    <section class="ceu">
      <svg id="carta" viewBox="0 0 1000 600" role="img"
           aria-label="Carta celeste com as entidades como estrelas ligadas pelas relações"></svg>
    </section>
    <aside class="painel">
      <h2>Traçar caminho</h2>
      <label for="origem">De</label>
      <select id="origem"></select>
      <label for="destino">Até</label>
      <select id="destino"></select>
      <button id="tracar" type="button">Traçar na carta</button>
      <label for="relacao">Consultar relação</label>
      <select id="relacao"></select>
      <button id="consultar" type="button">Listar triplas</button>
      <div id="resposta">Clique numa estrela para ver suas ligações,
ou trace um caminho entre duas entidades.</div>
      <h2 style="margin-top:18px">Estrelas mais brilhantes</h2>
      <ol id="ranking"></ol>
    </aside>
  </main>
  <footer>Carta desenhada localmente a partir de exemplo/triplas.txt · BFS e PageRank
  clássicos sobre os seus dados · nada sai desta máquina (127.0.0.1:9030)</footer>
</div>
<script>
"use strict";
var NS = "http://www.w3.org/2000/svg";
var grafo = null, pos = {};
function el(nome, attrs) {
  var e = document.createElementNS(NS, nome);
  for (var k in attrs) e.setAttribute(k, attrs[k]);
  return e;
}
function fmt4(v) { return v.toFixed(4).replace(".", ","); }
function desenhar() {
  var svg = document.getElementById("carta");
  svg.innerHTML = "";
  // Círculos de declinação e cruz central.
  [80, 150, 220].forEach(function (r) {
    svg.appendChild(el("ellipse", {cx:500, cy:300, rx:r*1.85, ry:r, fill:"none",
      stroke:"#2c4a7c", "stroke-width":0.8, "stroke-dasharray":"3 5"}));
  });
  svg.appendChild(el("line", {x1:40, y1:300, x2:960, y2:300, stroke:"#2c4a7c", "stroke-width":0.6}));
  svg.appendChild(el("line", {x1:500, y1:30, x2:500, y2:570, stroke:"#2c4a7c", "stroke-width":0.6}));
  // Rosa dos ventos no canto.
  var rosa = el("g", {transform:"translate(922,72)", stroke:"#c9a45c", fill:"#e8c476"});
  for (var i = 0; i < 8; i++) {
    var a = i * Math.PI / 4, comp = i % 2 ? 16 : 30;
    rosa.appendChild(el("line", {x1:0, y1:0, x2:comp*Math.cos(a), y2:comp*Math.sin(a), "stroke-width":1.2}));
  }
  var n = el("text", {x:0, y:-38, "text-anchor":"middle", fill:"#e8c476", "font-size":15});
  n.textContent = "N"; rosa.appendChild(n);
  svg.appendChild(rosa);
  // Linhas das constelações.
  grafo.arestas.forEach(function (t) {
    var a = pos[t.sujeito], b = pos[t.objeto];
    svg.appendChild(el("line", {x1:a.x, y1:a.y, x2:b.x, y2:b.y,
      stroke:"#7d97c4", "stroke-width":0.9, opacity:0.55,
      "data-de":t.sujeito, "data-para":t.objeto, "class":"aresta"}));
  });
  // Estrelas.
  var maior = grafo.nos[0].pagerank;
  grafo.nos.forEach(function (no) {
    var r = 4 + 9 * Math.sqrt(no.pagerank / maior);
    var g = el("g", {"class":"estrela", "data-nome":no.nome});
    g.appendChild(el("circle", {cx:no.x, cy:no.y, r:r, fill:"#f5e9c9",
      stroke:"#c9a45c", "stroke-width":1}));
    var rotulo = el("text", {x:no.x, y:no.y - r - 5, "class":"nome"});
    rotulo.textContent = no.nome;
    g.appendChild(rotulo);
    g.addEventListener("click", function () { mostrarEstrela(no); });
    svg.appendChild(g);
  });
}
function destacar(passos) {
  var linhas = document.querySelectorAll(".aresta");
  linhas.forEach(function (l) {
    l.setAttribute("stroke", "#7d97c4"); l.setAttribute("stroke-width", 0.9);
    l.setAttribute("opacity", 0.55);
  });
  (passos || []).forEach(function (p) {
    linhas.forEach(function (l) {
      var de = l.getAttribute("data-de"), para = l.getAttribute("data-para");
      if ((de === p.de && para === p.para) || (de === p.para && para === p.de)) {
        l.setAttribute("stroke", "#e8c476"); l.setAttribute("stroke-width", 2.8);
        l.setAttribute("opacity", 1);
      }
    });
  });
}
function mostrarEstrela(no) {
  var lig = grafo.arestas.filter(function (t) {
    return t.sujeito === no.nome || t.objeto === no.nome;
  }).map(function (t) { return "• " + t.sujeito + " —" + t.relacao + "→ " + t.objeto; });
  document.getElementById("resposta").textContent =
    "✦ " + no.nome + " · PageRank " + fmt4(no.pagerank) +
    " · grau " + no.grau + " (" + no.entrada + " entram, " + no.saida + " saem)\n" +
    lig.join("\n");
}
function preencher(id, itens, valor) {
  var sel = document.getElementById(id);
  sel.innerHTML = "";
  itens.forEach(function (item) {
    var op = document.createElement("option");
    op.value = item; op.textContent = item;
    if (item === valor) op.selected = true;
    sel.appendChild(op);
  });
}
fetch("/api/grafo").then(function (r) { return r.json(); }).then(function (g) {
  grafo = g;
  g.nos.forEach(function (no) { pos[no.nome] = no; });
  document.getElementById("placa").textContent =
    g.entidades + " entidades · " + g.triplas + " triplas · " +
    g.relacoes_distintas + " relações · densidade " + fmt4(g.densidade);
  var nomes = g.nos.map(function (n) { return n.nome; }).sort();
  preencher("origem", nomes, "Apollo 11");
  preencher("destino", nomes, "Tita");
  preencher("relacao", g.relacoes.map(function (r) {
    return r.nome;
  }), "orbita");
  var ol = document.getElementById("ranking");
  g.nos.slice(0, 5).forEach(function (no) {
    var li = document.createElement("li");
    li.textContent = no.nome + " ";
    var span = document.createElement("span");
    span.className = "pr";
    span.textContent = "PageRank " + fmt4(no.pagerank) + " · grau " + no.grau;
    li.appendChild(span);
    li.addEventListener("click", function () { mostrarEstrela(no); });
    ol.appendChild(li);
  });
  desenhar();
});
document.getElementById("tracar").addEventListener("click", function () {
  var origem = document.getElementById("origem").value;
  var destino = document.getElementById("destino").value;
  fetch("/api/caminho", {method:"POST", headers:{"Content-Type":"application/json"},
    body: JSON.stringify({origem: origem, destino: destino})})
  .then(function (r) { return r.json(); }).then(function (resp) {
    var caixa = document.getElementById("resposta");
    if (resp.erro) { caixa.textContent = resp.erro; destacar([]); return; }
    destacar(resp.passos);
    caixa.textContent = "Caminho mais curto: " + resp.saltos + " salto(s)\n" +
      resp.passos.map(function (p) {
        return p.de + " —" + p.relacao + "→ " + p.para + (p.direta ? "" : " (relação inversa)");
      }).join("\n");
  });
});
document.getElementById("consultar").addEventListener("click", function () {
  var nome = document.getElementById("relacao").value;
  fetch("/api/relacao?nome=" + encodeURIComponent(nome))
  .then(function (r) { return r.json(); }).then(function (resp) {
    var caixa = document.getElementById("resposta");
    if (resp.erro) { caixa.textContent = resp.erro; return; }
    destacar(resp.triplas.map(function (t) { return {de:t.sujeito, para:t.objeto}; }));
    caixa.textContent = "Relação '" + resp.relacao + "' — " + resp.triplas.length + " tripla(s):\n" +
      resp.triplas.map(function (t) {
        return "• " + t.sujeito + " —" + t.relacao + "→ " + t.objeto;
      }).join("\n");
  });
});
</script>
</body>
</html>
"##;
