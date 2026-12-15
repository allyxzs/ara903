# Changelog — ARA 903 · Grafos de Conhecimento

## 1.0.0 — 2026-12-15

- Primeira versão: grafo de conhecimento local em Rust (só stdlib, sem
  crates externas), família 9xx Inteligência & Pesquisa.
- Triplas `sujeito | relação | objeto` em arquivo de texto (comentários
  com `#`, deduplicação, erro com número da linha); grafo de exemplo de
  astronomia embutido (23 entidades, 32 triplas, 15 relações).
- Núcleo clássico e determinístico: caminho mais curto por BFS (com
  marcação de relação inversa), grau de entrada/saída, PageRank com
  amortecimento 0,85 e tratamento de sumidouros, componentes conexos,
  densidade e grau médio, consultas por relação.
- CLI: `demo` determinística, `triplas`, `caminho`, `relacao`, `ranking`
  (`--top N`), `vizinhos`, `grafico`, `serve`, `--version`/`--help`;
  `--arquivo` para usar o próprio grafo em qualquer comando.
- Carta celeste interativa em `127.0.0.1:9030`: céu azul-noite com
  moldura de latão, círculos de declinação, rosa dos ventos, estrelas
  em espiral áurea por PageRank ligadas pelas triplas; clique numa
  estrela, traçado de caminho em dourado e consulta por relação.
- API JSON local: `/api/health`, `/api/demo`, `/api/grafo`,
  `/api/relacao?nome=`, `POST /api/caminho` (200/400/404/405).
- `assets/grafico.svg` gerado pelo próprio código e conferido byte a
  byte no CI; `demo.gif`/`print.png` (820×460) gerados com PIL a partir
  dos dados reais (`tools/make_assets.py`), com o caminho Apollo 11 →
  Tita sendo traçado.
- 17 testes de integração (núcleo, demo, API, gráfico, página offline).
