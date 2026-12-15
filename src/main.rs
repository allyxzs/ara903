//! CLI do ARA 903 · Grafos de Conhecimento: demo, triplas, caminho,
//! relacao, ranking, vizinhos, grafico, serve, --version/--help.

use std::process::ExitCode;

use ara903::exemplo::grafo_exemplo;
use ara903::grafico::grafico_svg;
use ara903::grafo::{fmt4, relatorio_demo, Grafo};
use ara903::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara903 1.0.0";

const AJUDA: &str = "\
ARA 903 · Grafos de Conhecimento — cada entidade é uma estrela
Grafo de triplas local: caminho mais curto (BFS), grau, PageRank e
consultas por relação. Algoritmo clássico sobre os seus dados, sem IA.

Uso:
  ara903 demo                          carta de demonstração (grafo de exemplo)
  ara903 triplas [arquivo]             lista as triplas (padrão: exemplo embutido)
  ara903 caminho <origem> <destino>    caminho mais curto entre duas entidades
  ara903 relacao <nome>                todas as triplas de uma relação
  ara903 ranking [--top N]             entidades por PageRank e por grau
  ara903 vizinhos <entidade>           ligações diretas de uma entidade
  ara903 grafico [saida.svg]           gera a carta celeste em SVG
                                       (padrão: assets/grafico.svg)
  ara903 serve [porta]                 carta interativa em http://127.0.0.1:9030/
  ara903 --version                     versão
  ara903 --help                        esta ajuda

Opções:
  --arquivo caminho   usa este arquivo de triplas em vez do exemplo
                      (vale para triplas, caminho, relacao, ranking,
                      vizinhos e grafico)
  --top N             quantas entidades mostrar no ranking (padrão: 10)

Formato do arquivo de triplas (uma por linha, # é comentário):
  Terra | orbita | Sol
  Lua | satelite-de | Terra

Exemplos:
  ara903 caminho \"Apollo 11\" Tita
  ara903 relacao orbita
  ara903 ranking --top 5
  ara903 caminho Terra Marte --arquivo exemplo/triplas.txt

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {}", msg);
    ExitCode::from(2)
}

/// Separa posicionais de `--arquivo X` e `--top N`.
fn analisar_args(args: &[String]) -> Result<(Vec<String>, Option<String>, Option<usize>), String> {
    let mut pos: Vec<String> = Vec::new();
    let mut arquivo: Option<String> = None;
    let mut top: Option<usize> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--arquivo" => {
                i += 1;
                arquivo = Some(
                    args.get(i)
                        .ok_or("--arquivo precisa de um caminho")?
                        .clone(),
                );
            }
            "--top" => {
                i += 1;
                let v = args.get(i).ok_or("--top precisa de um número")?;
                top = Some(
                    v.parse::<usize>()
                        .map_err(|_| format!("--top inválido: '{}'", v))?,
                );
            }
            outro => pos.push(outro.to_string()),
        }
        i += 1;
    }
    Ok((pos, arquivo, top))
}

/// Carrega o grafo do arquivo dado ou o exemplo embutido.
fn carregar(arquivo: &Option<String>) -> Result<Grafo, String> {
    match arquivo {
        None => Ok(grafo_exemplo()),
        Some(caminho) => {
            let texto = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não consegui ler '{}': {}", caminho, e))?;
            Grafo::analisar_texto(&texto)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = if args.is_empty() { &[][..] } else { &args[1..] };

    match comando {
        "--help" | "-h" | "help" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("{}", VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", relatorio_demo(&grafo_exemplo()));
            ExitCode::SUCCESS
        }
        "serve" => {
            let porta = match resto.first() {
                None => PORTA_PADRAO,
                Some(v) => match v.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => return erro(&format!("porta inválida: '{}'", v)),
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&format!("não consegui subir o servidor: {}", e)),
            }
        }
        "triplas" | "caminho" | "relacao" | "ranking" | "vizinhos" | "grafico" => {
            let (pos, arquivo, top) = match analisar_args(resto) {
                Ok(v) => v,
                Err(e) => return erro(&e),
            };
            // Em `triplas`, um posicional solto é o arquivo.
            let arquivo = if comando == "triplas" && arquivo.is_none() && !pos.is_empty() {
                Some(pos[0].clone())
            } else {
                arquivo
            };
            let g = match carregar(&arquivo) {
                Ok(g) => g,
                Err(e) => return erro(&e),
            };
            match comando {
                "triplas" => {
                    println!(
                        "{} triplas · {} entidades · {} relações distintas",
                        g.triplas().len(),
                        g.nos().len(),
                        g.relacoes().len()
                    );
                    for t in g.triplas() {
                        println!("  {}", t.linha());
                    }
                    ExitCode::SUCCESS
                }
                "caminho" => {
                    if pos.len() != 2 {
                        return erro("uso: ara903 caminho <origem> <destino>");
                    }
                    for nome in &pos {
                        if g.canonico(nome).is_none() {
                            return erro(&format!("entidade não existe no grafo: '{}'", nome));
                        }
                    }
                    match g.caminho(&pos[0], &pos[1]) {
                        Some(passos) => {
                            println!(
                                "Caminho mais curto de {} até {}: {} salto(s)",
                                g.canonico(&pos[0]).unwrap(),
                                g.canonico(&pos[1]).unwrap(),
                                passos.len()
                            );
                            for p in &passos {
                                println!("  {}", p.texto());
                            }
                            ExitCode::SUCCESS
                        }
                        None => erro("não há caminho entre as duas entidades"),
                    }
                }
                "relacao" => {
                    if pos.len() != 1 {
                        return erro("uso: ara903 relacao <nome>");
                    }
                    let ts = g.por_relacao(&pos[0]);
                    if ts.is_empty() {
                        let nomes: Vec<String> =
                            g.relacoes().iter().map(|r| r.0.clone()).collect();
                        return erro(&format!(
                            "relação '{}' não existe; relações do grafo: {}",
                            pos[0],
                            nomes.join(", ")
                        ));
                    }
                    println!("Relação '{}' — {} tripla(s):", pos[0], ts.len());
                    for t in &ts {
                        println!("  {}", t.linha());
                    }
                    ExitCode::SUCCESS
                }
                "ranking" => {
                    let n = top.unwrap_or(10).min(g.nos().len());
                    println!("Ranking por PageRank (amortecimento 0,85) — top {}:", n);
                    for (i, (nome, valor)) in g.ranking_pagerank().iter().take(n).enumerate() {
                        let (entrada, saida) = g.graus()[nome];
                        println!(
                            "  {:>2}. {:<22} PageRank {} · grau {} ({} entram, {} saem)",
                            i + 1,
                            nome,
                            fmt4(*valor),
                            entrada + saida,
                            entrada,
                            saida
                        );
                    }
                    println!("\nRanking por grau total — top {}:", n);
                    for (i, (nome, entrada, saida)) in
                        g.ranking_grau().iter().take(n).enumerate()
                    {
                        println!(
                            "  {:>2}. {:<22} grau {} ({} entram, {} saem)",
                            i + 1,
                            nome,
                            entrada + saida,
                            entrada,
                            saida
                        );
                    }
                    ExitCode::SUCCESS
                }
                "vizinhos" => {
                    if pos.len() != 1 {
                        return erro("uso: ara903 vizinhos <entidade>");
                    }
                    let nome = match g.canonico(&pos[0]) {
                        Some(n) => n,
                        None => {
                            return erro(&format!(
                                "entidade não existe no grafo: '{}'",
                                pos[0]
                            ))
                        }
                    };
                    let viz = g.vizinhos(&nome);
                    println!("Ligações de {} ({}):", nome, viz.len());
                    for (vizinho, relacao, direta) in &viz {
                        if *direta {
                            println!("  {} —{}→ {}", nome, relacao, vizinho);
                        } else {
                            println!("  {} —{}→ {} (relação inversa)", nome, relacao, vizinho);
                        }
                    }
                    ExitCode::SUCCESS
                }
                "grafico" => {
                    let saida = pos
                        .first()
                        .cloned()
                        .unwrap_or_else(|| "assets/grafico.svg".to_string());
                    match std::fs::write(&saida, grafico_svg(&g)) {
                        Ok(()) => {
                            println!("carta celeste gravada em {}", saida);
                            ExitCode::SUCCESS
                        }
                        Err(e) => erro(&format!("não consegui gravar '{}': {}", saida, e)),
                    }
                }
                _ => unreachable!(),
            }
        }
        outro => erro(&format!(
            "comando desconhecido: '{}' (tente ara903 --help)",
            outro
        )),
    }
}
