//! ARA 903 · Grafos de Conhecimento — entidades, relações e perguntas
//! complexas, 100% local em português.
//!
//! Grafo de triplas (sujeito, relação, objeto) com caminho mais curto
//! por BFS, graus, PageRank e consultas por relação. Só stdlib: nenhuma
//! crate externa, nenhuma rede (o servidor escuta apenas em 127.0.0.1).
//! Nada de fingir IA: é algoritmo clássico de grafos sobre os seus dados.

pub mod exemplo;
pub mod grafico;
pub mod grafo;
pub mod json;
pub mod web;
