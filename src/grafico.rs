//! Carta celeste em SVG, gerada pelo próprio código (`grafico`).
//! Determinística byte a byte: as estrelas são posicionadas em espiral
//! áurea (filotaxia) na ordem do PageRank — a mais brilhante no centro —
//! e ligadas pelas triplas. A mesma disposição alimenta a página web
//! (via `/api/grafo`), então print, gráfico e UI mostram o mesmo céu.

use std::collections::BTreeMap;

use crate::grafo::Grafo;

/// Posição de uma estrela na carta (coordenadas 0–1000 × 0–600).
#[derive(Debug, Clone)]
pub struct Estrela {
    pub nome: String,
    pub x: f64,
    pub y: f64,
    pub pagerank: f64,
    pub grau: usize,
}

/// Disposição determinística: espiral de ângulo áureo (137,508°) na
/// ordem decrescente de PageRank, achatada para caber na carta.
pub fn disposicao(g: &Grafo) -> Vec<Estrela> {
    let graus = g.graus();
    let ranking = g.ranking_pagerank();
    ranking
        .iter()
        .enumerate()
        .map(|(i, (nome, pr))| {
            let angulo = (i as f64) * 137.507_764_050_037_85_f64.to_radians();
            let raio = 46.0 * ((i as f64) + 0.6).sqrt();
            let (entrada, saida) = graus[nome];
            Estrela {
                nome: nome.clone(),
                x: 500.0 + raio * 1.85 * angulo.cos(),
                y: 300.0 + raio * angulo.sin(),
                pagerank: *pr,
                grau: entrada + saida,
            }
        })
        .collect()
}

fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Raio da estrela conforme o PageRank (4 a 13 px na carta de 1000×600).
pub fn raio_estrela(pagerank: f64, maior: f64) -> f64 {
    if maior <= 0.0 {
        return 4.0;
    }
    4.0 + 9.0 * (pagerank / maior).sqrt()
}

/// SVG completo da carta celeste do grafo dado.
pub fn grafico_svg(g: &Grafo) -> String {
    let estrelas = disposicao(g);
    let pos: BTreeMap<&str, &Estrela> =
        estrelas.iter().map(|e| (e.nome.as_str(), e)).collect();
    let maior_pr = estrelas.first().map(|e| e.pagerank).unwrap_or(0.0);
    let ranking = g.ranking_pagerank();
    let caminho = g.caminho("Apollo 11", "Tita").unwrap_or_default();

    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1000\" height=\"600\" viewBox=\"0 0 1000 600\">\n");
    s.push_str("<title>ARA 903 · Grafos de Conhecimento — carta celeste do grafo de exemplo</title>\n");
    s.push_str("<rect width=\"1000\" height=\"600\" fill=\"#0b1e3a\"/>\n");
    // Moldura dupla de carta antiga + círculos de declinação.
    s.push_str("<rect x=\"14\" y=\"14\" width=\"972\" height=\"572\" fill=\"none\" stroke=\"#c9a45c\" stroke-width=\"2\"/>\n");
    s.push_str("<rect x=\"24\" y=\"24\" width=\"952\" height=\"552\" fill=\"none\" stroke=\"#c9a45c\" stroke-width=\"0.7\"/>\n");
    for r in [80.0, 150.0, 220.0] {
        s.push_str(&format!(
            "<ellipse cx=\"500\" cy=\"300\" rx=\"{:.0}\" ry=\"{:.0}\" fill=\"none\" stroke=\"#2c4a7c\" stroke-width=\"0.8\" stroke-dasharray=\"3 5\"/>\n",
            r * 1.85,
            r
        ));
    }
    // Linhas das constelações (triplas).
    for t in g.triplas() {
        let a = pos[t.sujeito.as_str()];
        let b = pos[t.objeto.as_str()];
        s.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#7d97c4\" stroke-width=\"0.9\" opacity=\"0.55\"/>\n",
            a.x, a.y, b.x, b.y
        ));
    }
    // Caminho da demonstração em dourado por cima.
    for passo in &caminho {
        let a = pos[passo.de.as_str()];
        let b = pos[passo.para.as_str()];
        s.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#e8c476\" stroke-width=\"2.6\"/>\n",
            a.x, a.y, b.x, b.y
        ));
    }
    // Estrelas com nome.
    for e in &estrelas {
        let r = raio_estrela(e.pagerank, maior_pr);
        s.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"#f5e9c9\" stroke=\"#c9a45c\" stroke-width=\"1\"/>\n",
            e.x, e.y, r
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#dbe6f7\" font-family=\"Georgia, serif\" font-size=\"13\" text-anchor=\"middle\">{}</text>\n",
            e.x,
            e.y - r - 5.0,
            escapar_xml(&e.nome)
        ));
    }
    // Título e legenda com valores reais.
    s.push_str("<text x=\"500\" y=\"58\" fill=\"#e8c476\" font-family=\"Georgia, serif\" font-size=\"26\" text-anchor=\"middle\">ARA 903 · Grafos de Conhecimento</text>\n");
    s.push_str(&format!(
        "<text x=\"500\" y=\"84\" fill=\"#a9bedd\" font-family=\"Georgia, serif\" font-size=\"14\" text-anchor=\"middle\">{} entidades · {} triplas · estrela maior = maior PageRank ({:.4}) · dourado: caminho Apollo 11 → Tita ({} saltos)</text>\n",
        g.nos().len(),
        g.triplas().len(),
        ranking.first().map(|r| r.1).unwrap_or(0.0),
        caminho.len()
    ));
    if let Some((nome, valor)) = ranking.first() {
        s.push_str(&format!(
            "<text x=\"500\" y=\"562\" fill=\"#a9bedd\" font-family=\"Georgia, serif\" font-size=\"14\" text-anchor=\"middle\">estrela mais brilhante: {} (PageRank {:.4})</text>\n",
            escapar_xml(nome),
            valor
        ));
    }
    s.push_str("</svg>\n");
    s
}
