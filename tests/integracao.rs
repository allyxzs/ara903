//! Testes de integração do ARA 903: núcleo do grafo, demo, API e carta.

use ara903::exemplo::grafo_exemplo;
use ara903::grafico::grafico_svg;
use ara903::grafo::{fmt4, relatorio_demo, Grafo};
use ara903::json::{campo_string, demo_json, grafo_json};
use ara903::web::{pagina, rotear};

fn perto(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() < tol
}

#[test]
fn exemplo_ancoras() {
    let g = grafo_exemplo();
    assert_eq!(g.nos().len(), 23);
    assert_eq!(g.triplas().len(), 32);
    assert_eq!(g.relacoes().len(), 15);
    assert_eq!(g.relacoes()[0], ("orbita".to_string(), 6));
    assert!(perto(g.densidade(), 0.0632, 0.0001));
    assert!(perto(g.grau_medio(), 2.7826, 0.001));
    assert_eq!(g.componentes().len(), 1);
    assert_eq!(g.componentes()[0].len(), 23);
}

#[test]
fn analise_texto_comentarios_e_erros() {
    let g = Grafo::analisar_texto("# comentário\n\nA | liga | B\nB | liga | C\n").unwrap();
    assert_eq!(g.nos().len(), 3);
    assert_eq!(g.triplas().len(), 2);
    // Linha malformada aponta o número da linha.
    let erro = Grafo::analisar_texto("A | liga | B\nlinha solta\n").unwrap_err();
    assert!(erro.contains("linha 2"), "{}", erro);
    // Campo vazio também é erro; texto sem triplas também.
    assert!(Grafo::analisar_texto("A |  | B\n").is_err());
    assert!(Grafo::analisar_texto("# só comentário\n").is_err());
}

#[test]
fn triplas_duplicadas_sao_removidas() {
    let g = Grafo::analisar_texto("A | liga | B\nA | liga | B\nB | liga | A\n").unwrap();
    assert_eq!(g.triplas().len(), 2);
}

#[test]
fn caminho_mais_curto_da_demo() {
    let g = grafo_exemplo();
    let passos = g.caminho("Apollo 11", "Tita").unwrap();
    assert_eq!(passos.len(), 4);
    let nomes: Vec<&str> = passos.iter().map(|p| p.de.as_str()).collect();
    assert_eq!(nomes, vec!["Apollo 11", "Terra", "Sol", "Saturno"]);
    assert_eq!(passos[3].para, "Tita");
    assert!(passos[0].direta && passos[1].direta);
    assert!(!passos[2].direta && !passos[3].direta);
    assert_eq!(passos[2].relacao, "orbita");
    assert_eq!(passos[3].relacao, "satelite-de");
}

#[test]
fn caminho_casos_limite() {
    let g = grafo_exemplo();
    // Mesmo nó: zero saltos. Caixa diferente resolve para o nome canônico.
    assert_eq!(g.caminho("Sol", "sol").unwrap().len(), 0);
    assert_eq!(g.caminho("terra", "MARTE").unwrap().len(), 2);
    // Nó inexistente: None.
    assert!(g.caminho("Sol", "Plutao").is_none());
    // Grafos desconexos: None, e dois componentes.
    let solto = Grafo::analisar_texto("A | liga | B\nC | liga | D\n").unwrap();
    assert!(solto.caminho("A", "D").is_none());
    assert_eq!(solto.componentes().len(), 2);
}

#[test]
fn consulta_por_relacao() {
    let g = grafo_exemplo();
    let orbitas = g.por_relacao("ORBITA");
    assert_eq!(orbitas.len(), 6);
    assert!(orbitas.iter().all(|t| t.objeto == "Sol"));
    assert_eq!(g.por_relacao("descobriu").len(), 3);
    assert!(g.por_relacao("inexistente").is_empty());
}

#[test]
fn graus_e_vizinhos() {
    let g = grafo_exemplo();
    let graus = g.graus();
    assert_eq!(graus["Sol"], (7, 0));
    assert_eq!(graus["Galileu Galilei"], (0, 6));
    assert_eq!(g.ranking_grau()[0].0, "Sol");
    let viz = g.vizinhos("Terra");
    assert_eq!(viz.len(), 5);
    assert!(viz.contains(&("Sol".to_string(), "orbita".to_string(), true)));
    assert!(viz.contains(&("Lua".to_string(), "satelite-de".to_string(), false)));
}

#[test]
fn pagerank_soma_um_e_sol_no_topo() {
    let g = grafo_exemplo();
    let pr = g.pagerank(0.85);
    let soma: f64 = pr.values().sum();
    assert!(perto(soma, 1.0, 1e-9), "soma {}", soma);
    let ranking = g.ranking_pagerank();
    assert_eq!(ranking[0].0, "Sol");
    assert!(perto(ranking[0].1, 0.3074, 0.0005), "{}", ranking[0].1);
    assert_eq!(ranking[1].0, "Terra");
    assert!(perto(ranking[1].1, 0.0899, 0.0005));
    assert_eq!(fmt4(ranking[0].1), "0,3074");
}

#[test]
fn pagerank_grafo_minimo_com_sumidouro() {
    // A -> B: B é sumidouro e deve concentrar mais massa que A.
    let g = Grafo::analisar_texto("A | liga | B\n").unwrap();
    let pr = g.pagerank(0.85);
    assert!(pr["B"] > pr["A"]);
    assert!(perto(pr["A"] + pr["B"], 1.0, 1e-9));
}

#[test]
fn relatorio_demo_contem_valores() {
    let texto = relatorio_demo(&grafo_exemplo());
    for trecho in [
        "23 entidades, 32 triplas, 15 relações distintas",
        "Densidade dirigida: 0,0632",
        "grau médio: 2,78",
        "Relação mais usada: orbita (6 triplas)",
        "1. Sol",
        "PageRank 0,3074",
        "Caminho mais curto de Apollo 11 até Tita (4 saltos)",
        "Apollo 11 —partiu-da→ Terra",
        "Consulta por relação 'orbita' (6 triplas)",
    ] {
        assert!(texto.contains(trecho), "faltou '{}' em:\n{}", trecho, texto);
    }
}

#[test]
fn json_da_demo_e_do_grafo() {
    let g = grafo_exemplo();
    let demo = demo_json(&g);
    assert!(demo.contains("\"entidades\":23"));
    assert!(demo.contains("\"triplas\":32"));
    assert!(demo.contains("\"nome\":\"Sol\""));
    assert!(demo.contains("\"saltos\":4"));
    let grafo = grafo_json(&g);
    assert!(grafo.contains("\"relacoes_distintas\":15"));
    assert!(grafo.contains("\"nome\":\"orbita\",\"triplas\":6"));
}

#[test]
fn campo_string_le_escapes() {
    let corpo = "{\"origem\":\"Apollo 11\",\"destino\":\"Tita\"}";
    assert_eq!(campo_string(corpo, "origem").unwrap(), "Apollo 11");
    assert_eq!(campo_string(corpo, "destino").unwrap(), "Tita");
    assert!(campo_string(corpo, "outro").is_none());
    let acento = "{\"origem\":\"S\\u00e3o Paulo\"}";
    assert_eq!(campo_string(acento, "origem").unwrap(), "São Paulo");
}

#[test]
fn api_health_demo_e_grafo() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"agente\":\"ara903\""));
    assert!(corpo.contains("\"porta\":9030"));

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"entidades\":23"));

    let (status, _, corpo) = rotear("GET", "/api/grafo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"triplas\":32"));
}

#[test]
fn api_caminho_e_relacao() {
    let (status, _, corpo) = rotear(
        "POST",
        "/api/caminho",
        "{\"origem\":\"Apollo 11\",\"destino\":\"Tita\"}",
    );
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"saltos\":4"), "{}", corpo);
    assert!(corpo.contains("\"relacao\":\"partiu-da\""));

    let (status, _, corpo) = rotear("GET", "/api/relacao?nome=orbita", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"sujeito\":\"Terra\""));

    // Nome com escape de URL também resolve.
    let (status, _, _) = rotear("GET", "/api/relacao?nome=satelite%2Dde", "");
    assert_eq!(status, "200 OK");
}

#[test]
fn api_erros_400_404_405() {
    assert_eq!(rotear("POST", "/api/caminho", "{}").0, "400 Bad Request");
    assert_eq!(
        rotear("POST", "/api/caminho", "{\"origem\":\"Sol\",\"destino\":\"Plutao\"}").0,
        "404 Not Found"
    );
    assert_eq!(rotear("GET", "/api/relacao", "").0, "400 Bad Request");
    assert_eq!(
        rotear("GET", "/api/relacao?nome=inexistente", "").0,
        "404 Not Found"
    );
    assert_eq!(rotear("GET", "/api/nada", "").0, "404 Not Found");
    assert_eq!(rotear("DELETE", "/api/health", "").0, "405 Method Not Allowed");
}

#[test]
fn grafico_deterministico_e_com_ancoras() {
    let g = grafo_exemplo();
    let a = grafico_svg(&g);
    let b = grafico_svg(&g);
    assert_eq!(a, b);
    assert!(a.starts_with("<svg"));
    assert!(a.contains("23 entidades · 32 triplas"));
    assert!(a.contains("estrela mais brilhante: Sol (PageRank 0.3074)"));
    assert!(a.contains(">Apollo 11</text>"));
}

#[test]
fn pagina_e_carta_offline() {
    let html = pagina();
    assert!(html.contains("Grafos de Conhecimento"));
    assert!(html.contains("/api/grafo"));
    assert!(html.contains("/api/caminho"));
    assert!(html.contains("/api/relacao"));
    // Nada de rede externa: sem CDN, sem fonte de fora. (O namespace
    // do SVG, www.w3.org, é só um identificador — nada é baixado.)
    assert!(!html.contains("https://"), "página não pode ter URL externa");
    assert!(!html.contains("src=\"http"), "página não pode carregar recurso externo");
    assert!(!html.contains("href=\"http"), "página não pode carregar recurso externo");
    let (status, tipo, _) = rotear("GET", "/", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.starts_with("text/html"));
}
