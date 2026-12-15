<p align="center">
  <img src="assets/logo.svg" width="96" alt="Logo do ARA 903 · Grafos de Conhecimento: constelação dourada sobre carta celeste azul-noite">
</p>

# ARA 903 · Grafos de Conhecimento

> **Cada entidade é uma estrela; cada relação, uma linha da constelação.**

![Demonstração do ARA 903 · Grafos de Conhecimento: o caminho dourado de Apollo 11 até Tita sendo traçado estrela a estrela na carta celeste](assets/demo.gif)

`Rust (só stdlib)` · `100% local e privado` · `127.0.0.1:9030` · `sem crates externas` · `MIT`

Um grafo de conhecimento que roda inteiro na sua máquina: você escreve
**triplas** (`sujeito | relação | objeto`) num arquivo de texto e o ARA 903
responde perguntas sobre elas — **caminho mais curto** entre duas entidades
(BFS), **grau** de cada nó, **PageRank** para saber quem é a estrela mais
brilhante da carta e **consultas por relação**. A interface é uma **carta
celeste** de observatório antigo: céu azul-noite emoldurado em latão,
círculos de declinação, rosa dos ventos e as entidades como estrelas
ligadas pelas relações. Nenhum dado sai do computador: não há conta, nuvem,
telemetria nem fonte externa — e nada de fingir IA: é algoritmo clássico
de grafos, determinístico, sobre os seus dados.

![Print da carta celeste do ARA 903 com o grafo de astronomia, o ranking de PageRank e o caminho Apollo 11 → Tita em dourado](assets/print.png)

![Carta celeste em SVG gerada pelo próprio código: 23 entidades, 32 triplas, Sol como estrela maior e o caminho da demonstração em dourado](assets/grafico.svg)

## O que ele calcula

| Pergunta | Como responde |
|---|---|
| Quantas entidades/relações? | contagem de nós, triplas e relações distintas, com densidade dirigida `triplas ÷ (nós × (nós − 1))` e grau médio `2 × triplas ÷ nós` |
| Como X se liga a Y? | caminho mais curto por **BFS** (busca em largura); a ligação vale nos dois sentidos, mas cada passo marca `(relação inversa)` quando é percorrido contra o sentido da tripla — a direção real nunca é escondida |
| Quem é mais importante? | **PageRank** clássico (amortecimento 0,85) sobre as triplas dirigidas; nós sem saída (sumidouros) repartem a massa igualmente; a soma é sempre 1 |
| Quem tem mais ligações? | grau total (entrada + saída), com os dois lados separados |
| O que uma relação liga? | todas as triplas daquela relação (sem diferenciar maiúsculas) |
| O grafo é um céu só? | componentes conexos, do maior para o menor |

Tudo é determinístico: nós e vizinhos são ordenados por nome, então
empates de BFS e de ranking resolvem sempre do mesmo jeito — a demo, a
carta e o `grafico.svg` saem idênticos em qualquer máquina.

## Demonstração (valores reais)

`./bin/ara903 demo` usa o grafo de astronomia de
[`exemplo/triplas.txt`](exemplo/triplas.txt), embutido no binário. Não
depende de relógio, rede nem git:

```text
ARA 903 · Grafos de Conhecimento — carta de demonstração
Grafo de exemplo (astronomia): 23 entidades, 32 triplas, 15 relações distintas
Densidade dirigida: 0,0632 · grau médio: 2,78 · componentes conexos: 1 (maior com 23 entidades)
Relação mais usada: orbita (6 triplas)

Estrelas mais brilhantes (PageRank, amortecimento 0,85):
  1. Sol                PageRank 0,3074 · grau 7 (7 entram, 0 saem)
  2. Terra              PageRank 0,0899 · grau 5 (4 entram, 1 saem)
  3. Jupiter            PageRank 0,0734 · grau 5 (4 entram, 1 saem)
  4. Saturno            PageRank 0,0639 · grau 4 (3 entram, 1 saem)
  5. Lua                PageRank 0,0439 · grau 4 (3 entram, 1 saem)
Maior grau total: Sol (7)

Caminho mais curto de Apollo 11 até Tita (4 saltos):
  Apollo 11 —partiu-da→ Terra
  Terra —orbita→ Sol
  Sol —orbita→ Saturno (relação inversa)
  Saturno —satelite-de→ Tita (relação inversa)

Consulta por relação 'orbita' (6 triplas):
  Mercurio | orbita | Sol
  Venus | orbita | Sol
  Terra | orbita | Sol
  Marte | orbita | Sol
  Jupiter | orbita | Sol
  Saturno | orbita | Sol
```

Faz sentido: o Sol recebe 6 órbitas e o centro do heliocentrismo — grau 7,
PageRank 0,3074, quase um terço de toda a massa do grafo. Já Galileu
Galilei tem grau 6, mas **todas** as ligações saem dele (0 entram), então
o PageRank dele fica bem abaixo: importância, aqui, é ser apontado.

## Como rodar (CLI)

Precisa só do Rust (`cargo`). Sem crates externas, nada é baixado:

```sh
cargo build --release
./bin/ara903 demo
./bin/ara903 caminho "Apollo 11" Tita
./bin/ara903 relacao descobriu
./bin/ara903 ranking --top 5
./bin/ara903 vizinhos Terra
./bin/ara903 triplas exemplo/triplas.txt
./bin/ara903 grafico assets/grafico.svg
./bin/ara903 serve            # carta celeste em http://127.0.0.1:9030/
./bin/ara903 --help
./bin/ara903 --version        # ara903 1.0.0
```

Exemplos reais de saída:

```text
$ ./bin/ara903 caminho Terra "Galileu Galilei"
Caminho mais curto de Terra até Galileu Galilei: 2 salto(s)
  Terra —satelite-de→ Lua (relação inversa)
  Lua —observou→ Galileu Galilei (relação inversa)

$ ./bin/ara903 relacao descobriu
Relação 'descobriu' — 3 tripla(s):
  Galileu Galilei | descobriu | Io
  Galileu Galilei | descobriu | Europa
  Christiaan Huygens | descobriu | Tita

$ ./bin/ara903 vizinhos Terra
Ligações de Terra (5):
  Terra —partiu-da→ Apollo 11 (relação inversa)
  Terra —explica-orbita-de→ Gravitacao Universal (relação inversa)
  Terra —descrevem-orbita-de→ Leis de Kepler (relação inversa)
  Terra —satelite-de→ Lua (relação inversa)
  Terra —orbita→ Sol
```

### Seu próprio grafo

Um arquivo de texto, uma tripla por linha (`#` é comentário):

```text
# meu grafo
Ada Lovelace | escreveu | Notas sobre a Maquina Analitica
Ada Lovelace | colaborou-com | Charles Babbage
Charles Babbage | projetou | Maquina Analitica
```

E qualquer comando aceita `--arquivo`:

```sh
./bin/ara903 ranking --arquivo meu-grafo.txt
./bin/ara903 caminho "Ada Lovelace" "Maquina Analitica" --arquivo meu-grafo.txt
./bin/ara903 grafico minha-carta.svg --arquivo meu-grafo.txt
```

Triplas duplicadas são removidas; linha malformada aponta o número da
linha no erro. Nomes de entidade e de relação não diferenciam maiúsculas
na consulta (`caminho terra MARTE` funciona).

## Interface web — a carta celeste

```sh
./bin/ara903 serve
# ARA 903 · Grafos de Conhecimento — carta celeste em http://127.0.0.1:9030/
```

A página desenha o grafo de exemplo como carta de observatório: estrelas
posicionadas em espiral áurea na ordem do PageRank (a mais brilhante no
centro, tamanho pelo PageRank), ligadas pelas 32 triplas. Dá para:

- **clicar numa estrela** (ou num nome do ranking) e ver PageRank, grau e
  todas as ligações dela;
- **traçar caminho** entre duas entidades — a rota acende em dourado na
  carta e os passos aparecem no painel;
- **consultar uma relação** e ver suas triplas destacadas.

Tudo com HTML/CSS/JS inline, sem CDN e sem fonte externa: funciona
offline, só em `127.0.0.1`.

## API JSON local

| Rota | Resposta |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara903","nome":"Grafos de Conhecimento","porta":9030}` |
| `GET /api/demo` | estatísticas, top 5 do PageRank e o caminho Apollo 11 → Tita |
| `GET /api/grafo` | nós com posição na carta, PageRank e graus; arestas; relações com contagem |
| `GET /api/relacao?nome=orbita` | as triplas da relação (404 se não existir, 400 sem `nome`) |
| `POST /api/caminho` | corpo `{"origem":"Apollo 11","destino":"Tita"}` → `saltos` e `passos` (400 sem os campos, 404 entidade/caminho inexistente) |

```sh
curl http://127.0.0.1:9030/api/health
curl "http://127.0.0.1:9030/api/relacao?nome=orbita"
curl -X POST -H 'Content-Type: application/json' \
  -d '{"origem":"Apollo 11","destino":"Tita"}' \
  http://127.0.0.1:9030/api/caminho
# {"origem":"Apollo 11","destino":"Tita","saltos":4,"passos":[...]}
```

## Testes

```sh
cargo test        # ou: make test
make check        # testes + grafico.svg conferido byte a byte
make assets       # regenera print.png e demo.gif (PIL)
```

São 17 testes de integração cobrindo o núcleo (leitura de triplas e
erros com linha, deduplicação, BFS com direção inversa, componentes,
graus, PageRank somando 1 com o Sol em 0,3074 no topo), a demo (valores
âncora), a API (`/api/health`, `/api/demo`, `/api/grafo`, caminho,
relação e erros 400/404/405), o `grafico.svg` determinístico e a página
offline. O CI (`.github/workflows/ci.yml`, ubuntu-24.04) roda os testes,
a demo, comandos reais e confere o `grafico.svg` byte a byte.

## Estrutura

```text
src/grafo.rs     núcleo: triplas, BFS, graus, PageRank, componentes
src/grafico.rs   carta celeste em SVG (espiral áurea por PageRank)
src/json.rs      JSON mínimo escrito à mão (sem crates)
src/web.rs       servidor 127.0.0.1:9030 e a página da carta
src/exemplo.rs   grafo de exemplo embutido
src/main.rs      CLI
exemplo/triplas.txt   grafo de astronomia (23 entidades, 32 triplas)
tools/make_assets.py  gera print.png e demo.gif com PIL, dos dados reais
assets/          logo.svg, print.png, demo.gif, grafico.svg
tests/integracao.rs
bin/ara903       lançador (usa o release ou compila com cargo)
```

## Privacidade

100% local e privado: o servidor escuta só em `127.0.0.1:9030`, a página
não carrega nada de fora, não há contas, telemetria nem rede. Seus
arquivos de triplas nunca saem da sua máquina.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).

---

Família ARA · agente 903 · Inteligência & Pesquisa
