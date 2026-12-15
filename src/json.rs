//! JSON mínimo escrito à mão (sem crates): serialização das respostas
//! da API e leitura de campos string do corpo dos POSTs.

use crate::grafico::disposicao;
use crate::grafo::{Grafo, Passo, Tripla};

/// Escapa uma string para JSON (aspas, barra, controles).
pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn aspas(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

pub fn tripla_json(t: &Tripla) -> String {
    format!(
        "{{\"sujeito\":{},\"relacao\":{},\"objeto\":{}}}",
        aspas(&t.sujeito),
        aspas(&t.relacao),
        aspas(&t.objeto)
    )
}

pub fn triplas_json(ts: &[Tripla]) -> String {
    let itens: Vec<String> = ts.iter().map(tripla_json).collect();
    format!("[{}]", itens.join(","))
}

pub fn caminho_json(passos: &[Passo]) -> String {
    let itens: Vec<String> = passos
        .iter()
        .map(|p| {
            format!(
                "{{\"de\":{},\"relacao\":{},\"para\":{},\"direta\":{}}}",
                aspas(&p.de),
                aspas(&p.relacao),
                aspas(&p.para),
                p.direta
            )
        })
        .collect();
    format!("[{}]", itens.join(","))
}

/// Grafo inteiro com posições da carta, para a página desenhar o céu.
pub fn grafo_json(g: &Grafo) -> String {
    let graus = g.graus();
    let nos: Vec<String> = disposicao(g)
        .iter()
        .map(|e| {
            let (entrada, saida) = graus[&e.nome];
            format!(
                "{{\"nome\":{},\"x\":{:.1},\"y\":{:.1},\"pagerank\":{:.6},\"grau\":{},\"entrada\":{},\"saida\":{}}}",
                aspas(&e.nome),
                e.x,
                e.y,
                e.pagerank,
                e.grau,
                entrada,
                saida
            )
        })
        .collect();
    let relacoes: Vec<String> = g
        .relacoes()
        .iter()
        .map(|(nome, qtd)| format!("{{\"nome\":{},\"triplas\":{}}}", aspas(nome), qtd))
        .collect();
    format!(
        "{{\"entidades\":{},\"triplas\":{},\"relacoes_distintas\":{},\"densidade\":{:.6},\"grau_medio\":{:.4},\"nos\":[{}],\"arestas\":{},\"relacoes\":[{}]}}",
        g.nos().len(),
        g.triplas().len(),
        g.relacoes().len(),
        g.densidade(),
        g.grau_medio(),
        nos.join(","),
        triplas_json(g.triplas()),
        relacoes.join(",")
    )
}

/// Resumo da demonstração: estatísticas, ranking e caminho de exemplo.
pub fn demo_json(g: &Grafo) -> String {
    let ranking: Vec<String> = g
        .ranking_pagerank()
        .iter()
        .take(5)
        .map(|(nome, valor)| {
            format!("{{\"nome\":{},\"pagerank\":{:.6}}}", aspas(nome), valor)
        })
        .collect();
    let caminho = g.caminho("Apollo 11", "Tita").unwrap_or_default();
    let comps = g.componentes();
    format!(
        "{{\"entidades\":{},\"triplas\":{},\"relacoes_distintas\":{},\"densidade\":{:.6},\"grau_medio\":{:.4},\"componentes\":{},\"maior_componente\":{},\"ranking_pagerank\":[{}],\"caminho_demo\":{{\"origem\":\"Apollo 11\",\"destino\":\"Tita\",\"saltos\":{},\"passos\":{}}},\"relacao_orbita\":{}}}",
        g.nos().len(),
        g.triplas().len(),
        g.relacoes().len(),
        g.densidade(),
        g.grau_medio(),
        comps.len(),
        comps.first().map(|c| c.len()).unwrap_or(0),
        ranking.join(","),
        caminho.len(),
        caminho_json(&caminho),
        g.por_relacao("orbita").len()
    )
}

/// Lê um campo string de um objeto JSON simples: `"campo": "valor"`,
/// com escapes básicos e `\uXXXX`. Suficiente para os POSTs da API local.
pub fn campo_string(corpo: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{}\"", campo);
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let mut chars = resto.chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut out = String::new();
    let mut it = chars.peekable();
    while let Some(c) = it.next() {
        match c {
            '"' => return Some(out),
            '\\' => match it.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000C}'),
                'u' => {
                    let hex: String = it.by_ref().take(4).collect();
                    let codigo = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(codigo)?);
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}
