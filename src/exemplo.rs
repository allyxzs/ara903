//! Grafo de exemplo embutido (o mesmo arquivo de `exemplo/triplas.txt`),
//! para a demo, a página e os testes usarem exatamente os mesmos dados.

use crate::grafo::Grafo;

/// Texto das triplas de exemplo, embutido na compilação.
pub const TRIPLAS_EXEMPLO: &str = include_str!("../exemplo/triplas.txt");

/// Origem e destino do caminho mostrado na demonstração.
pub const CAMINHO_DEMO: (&str, &str) = ("Apollo 11", "Tita");

/// Grafo de exemplo já analisado (o arquivo embutido é válido).
pub fn grafo_exemplo() -> Grafo {
    Grafo::analisar_texto(TRIPLAS_EXEMPLO).expect("exemplo/triplas.txt deve ser válido")
}
