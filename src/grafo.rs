//! Núcleo do ARA 903: grafo de conhecimento feito de triplas
//! (sujeito, relação, objeto), com BFS para o caminho mais curto,
//! graus, PageRank e consultas por relação. Só stdlib, tudo local.
//!
//! Convenções:
//! - As triplas são dirigidas (sujeito -> objeto) para grau e PageRank.
//! - O caminho mais curto (BFS) trata o grafo como não dirigido, porque
//!   numa pergunta de conhecimento a ligação vale nos dois sentidos;
//!   cada passo registra se foi percorrido no sentido da tripla ou ao
//!   contrário, para a resposta nunca esconder a direção real.
//! - Tudo é determinístico: nós e vizinhos são sempre ordenados por nome,
//!   então empates de BFS e de ranking resolvem sempre do mesmo jeito.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

/// Uma tripla do grafo: `sujeito | relação | objeto`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tripla {
    pub sujeito: String,
    pub relacao: String,
    pub objeto: String,
}

impl Tripla {
    pub fn nova(sujeito: &str, relacao: &str, objeto: &str) -> Tripla {
        Tripla {
            sujeito: sujeito.trim().to_string(),
            relacao: relacao.trim().to_string(),
            objeto: objeto.trim().to_string(),
        }
    }

    /// Linha no formato do arquivo: `sujeito | relação | objeto`.
    pub fn linha(&self) -> String {
        format!("{} | {} | {}", self.sujeito, self.relacao, self.objeto)
    }
}

/// Um passo de um caminho: de `de` para `para` pela `relacao`.
/// `direta` é true quando o passo segue o sentido da tripla original.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passo {
    pub de: String,
    pub relacao: String,
    pub para: String,
    pub direta: bool,
}

impl Passo {
    /// `Terra —orbita→ Sol` ou, ao contrário da tripla, `Sol ←orbita— Terra`
    /// lido a partir de quem caminha: `Sol —orbita⁻¹→ Terra` não; usamos
    /// seta simples e marcamos a inversão com `(inversa)`.
    pub fn texto(&self) -> String {
        if self.direta {
            format!("{} —{}→ {}", self.de, self.relacao, self.para)
        } else {
            format!("{} —{}→ {} (relação inversa)", self.de, self.relacao, self.para)
        }
    }
}

/// Grafo de conhecimento: triplas deduplicadas e nós ordenados por nome.
#[derive(Debug, Clone)]
pub struct Grafo {
    triplas: Vec<Tripla>,
    nos: Vec<String>,
}

impl Grafo {
    /// Monta o grafo a partir de triplas, removendo duplicatas exatas
    /// (a primeira ocorrência define a ordem de listagem).
    pub fn de_triplas(triplas: Vec<Tripla>) -> Grafo {
        let mut vistas: BTreeSet<Tripla> = BTreeSet::new();
        let mut unicas: Vec<Tripla> = Vec::new();
        let mut nos: BTreeSet<String> = BTreeSet::new();
        for t in triplas {
            if t.sujeito.is_empty() || t.relacao.is_empty() || t.objeto.is_empty() {
                continue;
            }
            nos.insert(t.sujeito.clone());
            nos.insert(t.objeto.clone());
            if vistas.insert(t.clone()) {
                unicas.push(t);
            }
        }
        Grafo {
            triplas: unicas,
            nos: nos.into_iter().collect(),
        }
    }

    /// Lê o formato texto: uma tripla por linha, `sujeito | relação | objeto`.
    /// Linhas vazias e comentários com `#` são ignorados. Erro traz o
    /// número da linha, para a pessoa corrigir o arquivo sem adivinhar.
    pub fn analisar_texto(texto: &str) -> Result<Grafo, String> {
        let mut triplas = Vec::new();
        for (i, linha) in texto.lines().enumerate() {
            let l = linha.trim();
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let partes: Vec<&str> = l.split('|').collect();
            if partes.len() != 3 {
                return Err(format!(
                    "linha {}: esperava 'sujeito | relação | objeto', achei '{}'",
                    i + 1,
                    l
                ));
            }
            let t = Tripla::nova(partes[0], partes[1], partes[2]);
            if t.sujeito.is_empty() || t.relacao.is_empty() || t.objeto.is_empty() {
                return Err(format!(
                    "linha {}: sujeito, relação e objeto precisam estar preenchidos",
                    i + 1
                ));
            }
            triplas.push(t);
        }
        if triplas.is_empty() {
            return Err("nenhuma tripla encontrada no texto".to_string());
        }
        Ok(Grafo::de_triplas(triplas))
    }

    pub fn triplas(&self) -> &[Tripla] {
        &self.triplas
    }

    pub fn nos(&self) -> &[String] {
        &self.nos
    }

    pub fn contem(&self, nome: &str) -> bool {
        self.nos.iter().any(|n| n == nome)
    }

    /// Nome canônico de um nó, aceitando diferença só de maiúsculas.
    pub fn canonico(&self, nome: &str) -> Option<String> {
        let alvo = nome.trim().to_lowercase();
        self.nos
            .iter()
            .find(|n| n.to_lowercase() == alvo)
            .cloned()
    }

    /// Relações distintas com contagem, da mais usada à menos (desempate
    /// alfabético).
    pub fn relacoes(&self) -> Vec<(String, usize)> {
        let mut conta: BTreeMap<String, usize> = BTreeMap::new();
        for t in &self.triplas {
            *conta.entry(t.relacao.clone()).or_insert(0) += 1;
        }
        let mut v: Vec<(String, usize)> = conta.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        v
    }

    /// Todas as triplas de uma relação (nome sem diferenciar maiúsculas).
    pub fn por_relacao(&self, relacao: &str) -> Vec<Tripla> {
        let alvo = relacao.trim().to_lowercase();
        self.triplas
            .iter()
            .filter(|t| t.relacao.to_lowercase() == alvo)
            .cloned()
            .collect()
    }

    /// Triplas em que o nó aparece, como sujeito ou como objeto.
    pub fn triplas_de(&self, nome: &str) -> Vec<Tripla> {
        self.triplas
            .iter()
            .filter(|t| t.sujeito == nome || t.objeto == nome)
            .cloned()
            .collect()
    }

    /// Vizinhos de um nó (não dirigido), ordenados por nome do vizinho e
    /// relação: (vizinho, relação, direta?).
    pub fn vizinhos(&self, nome: &str) -> Vec<(String, String, bool)> {
        let mut v: Vec<(String, String, bool)> = Vec::new();
        for t in &self.triplas {
            if t.sujeito == nome {
                v.push((t.objeto.clone(), t.relacao.clone(), true));
            }
            if t.objeto == nome {
                v.push((t.sujeito.clone(), t.relacao.clone(), false));
            }
        }
        v.sort();
        v.dedup();
        v
    }

    /// (grau de entrada, grau de saída) de cada nó.
    pub fn graus(&self) -> BTreeMap<String, (usize, usize)> {
        let mut g: BTreeMap<String, (usize, usize)> =
            self.nos.iter().map(|n| (n.clone(), (0, 0))).collect();
        for t in &self.triplas {
            if let Some(e) = g.get_mut(&t.objeto) {
                e.0 += 1;
            }
            if let Some(e) = g.get_mut(&t.sujeito) {
                e.1 += 1;
            }
        }
        g
    }

    /// Caminho mais curto (BFS não dirigido) entre dois nós.
    /// `None` se algum nó não existe ou não há caminho; caminho de um nó
    /// para ele mesmo é a lista vazia (0 saltos).
    pub fn caminho(&self, origem: &str, destino: &str) -> Option<Vec<Passo>> {
        let origem = self.canonico(origem)?;
        let destino = self.canonico(destino)?;
        if origem == destino {
            return Some(Vec::new());
        }
        // pai[nó] = passo que chegou nele
        let mut pai: HashMap<String, Passo> = HashMap::new();
        let mut visitados: BTreeSet<String> = BTreeSet::new();
        let mut fila: VecDeque<String> = VecDeque::new();
        visitados.insert(origem.clone());
        fila.push_back(origem);
        while let Some(atual) = fila.pop_front() {
            for (vizinho, relacao, direta) in self.vizinhos(&atual) {
                if visitados.contains(&vizinho) {
                    continue;
                }
                visitados.insert(vizinho.clone());
                pai.insert(
                    vizinho.clone(),
                    Passo {
                        de: atual.clone(),
                        relacao,
                        para: vizinho.clone(),
                        direta,
                    },
                );
                if vizinho == destino {
                    // Reconstrói de trás para frente.
                    let mut passos = Vec::new();
                    let mut cursor = destino.clone();
                    while let Some(p) = pai.get(&cursor) {
                        passos.push(p.clone());
                        cursor = p.de.clone();
                    }
                    passos.reverse();
                    return Some(passos);
                }
                fila.push_back(vizinho);
            }
        }
        None
    }

    /// Componentes conexos (não dirigido), cada um ordenado por nome,
    /// do maior para o menor (desempate pelo primeiro nome).
    pub fn componentes(&self) -> Vec<Vec<String>> {
        let mut restantes: BTreeSet<String> = self.nos.iter().cloned().collect();
        let mut comps: Vec<Vec<String>> = Vec::new();
        while let Some(inicio) = restantes.iter().next().cloned() {
            let mut comp: Vec<String> = Vec::new();
            let mut fila: VecDeque<String> = VecDeque::new();
            restantes.remove(&inicio);
            fila.push_back(inicio);
            while let Some(atual) = fila.pop_front() {
                comp.push(atual.clone());
                for (vizinho, _, _) in self.vizinhos(&atual) {
                    if restantes.remove(&vizinho) {
                        fila.push_back(vizinho);
                    }
                }
            }
            comp.sort();
            comps.push(comp);
        }
        comps.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a[0].cmp(&b[0])));
        comps
    }

    /// PageRank clássico sobre as triplas dirigidas, com amortecimento
    /// `d` (0,85 é o valor usual). Nós sem saída (sumidouros) repartem
    /// sua massa igualmente entre todos. Itera até a maior variação
    /// ficar abaixo de 1e-12 (teto de 500 iterações); a soma é 1.
    pub fn pagerank(&self, d: f64) -> BTreeMap<String, f64> {
        let n = self.nos.len() as f64;
        if self.nos.is_empty() {
            return BTreeMap::new();
        }
        let graus = self.graus();
        let mut pr: BTreeMap<String, f64> =
            self.nos.iter().map(|nome| (nome.clone(), 1.0 / n)).collect();
        for _ in 0..500 {
            let massa_sumidouro: f64 = self
                .nos
                .iter()
                .filter(|nome| graus[*nome].1 == 0)
                .map(|nome| pr[nome])
                .sum();
            let base = (1.0 - d) / n + d * massa_sumidouro / n;
            let mut novo: BTreeMap<String, f64> =
                self.nos.iter().map(|nome| (nome.clone(), base)).collect();
            for t in &self.triplas {
                let saida = graus[&t.sujeito].1 as f64;
                *novo.get_mut(&t.objeto).unwrap() += d * pr[&t.sujeito] / saida;
            }
            let maior_var = self
                .nos
                .iter()
                .map(|nome| (novo[nome] - pr[nome]).abs())
                .fold(0.0f64, f64::max);
            pr = novo;
            if maior_var < 1e-12 {
                break;
            }
        }
        pr
    }

    /// Ranking por PageRank (desc), desempate alfabético.
    pub fn ranking_pagerank(&self) -> Vec<(String, f64)> {
        let pr = self.pagerank(0.85);
        let mut v: Vec<(String, f64)> = pr.into_iter().collect();
        v.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        v
    }

    /// Ranking por grau total (entrada + saída), desempate alfabético.
    pub fn ranking_grau(&self) -> Vec<(String, usize, usize)> {
        let mut v: Vec<(String, usize, usize)> = self
            .graus()
            .into_iter()
            .map(|(nome, (entrada, saida))| (nome, entrada, saida))
            .collect();
        v.sort_by(|a, b| {
            (b.1 + b.2)
                .cmp(&(a.1 + a.2))
                .then_with(|| a.0.cmp(&b.0))
        });
        v
    }

    /// Densidade dirigida: triplas ÷ (nós × (nós − 1)).
    pub fn densidade(&self) -> f64 {
        let n = self.nos.len() as f64;
        if n < 2.0 {
            return 0.0;
        }
        self.triplas.len() as f64 / (n * (n - 1.0))
    }

    /// Grau médio total: 2 × triplas ÷ nós.
    pub fn grau_medio(&self) -> f64 {
        if self.nos.is_empty() {
            return 0.0;
        }
        2.0 * self.triplas.len() as f64 / self.nos.len() as f64
    }
}

/// Número com vírgula decimal (pt-BR), 4 casas: 0,1234.
pub fn fmt4(v: f64) -> String {
    format!("{:.4}", v).replace('.', ",")
}

/// Número com vírgula decimal (pt-BR), 2 casas: 2,78.
pub fn fmt2(v: f64) -> String {
    format!("{:.2}", v).replace('.', ",")
}

/// Relatório texto da demonstração (mesmo conteúdo na CLI e nos testes).
pub fn relatorio_demo(g: &Grafo) -> String {
    let relacoes = g.relacoes();
    let ranking = g.ranking_pagerank();
    let graus = g.ranking_grau();
    let comps = g.componentes();
    let caminho = g.caminho("Apollo 11", "Tita").unwrap_or_default();
    let orbitas = g.por_relacao("orbita");

    let mut s = String::new();
    s.push_str("ARA 903 · Grafos de Conhecimento — carta de demonstração\n");
    s.push_str(&format!(
        "Grafo de exemplo (astronomia): {} entidades, {} triplas, {} relações distintas\n",
        g.nos().len(),
        g.triplas().len(),
        relacoes.len()
    ));
    s.push_str(&format!(
        "Densidade dirigida: {} · grau médio: {} · componentes conexos: {} (maior com {} entidades)\n",
        fmt4(g.densidade()),
        fmt2(g.grau_medio()),
        comps.len(),
        comps.first().map(|c| c.len()).unwrap_or(0)
    ));
    s.push_str(&format!(
        "Relação mais usada: {} ({} triplas)\n",
        relacoes[0].0, relacoes[0].1
    ));
    s.push_str("\nEstrelas mais brilhantes (PageRank, amortecimento 0,85):\n");
    for (i, (nome, valor)) in ranking.iter().take(5).enumerate() {
        let (entrada, saida) = g.graus()[nome];
        s.push_str(&format!(
            "  {}. {:<18} PageRank {} · grau {} ({} entram, {} saem)\n",
            i + 1,
            nome,
            fmt4(*valor),
            entrada + saida,
            entrada,
            saida
        ));
    }
    s.push_str(&format!(
        "Maior grau total: {} ({})\n",
        graus[0].0,
        graus[0].1 + graus[0].2
    ));
    s.push_str(&format!(
        "\nCaminho mais curto de Apollo 11 até Tita ({} saltos):\n",
        caminho.len()
    ));
    for passo in &caminho {
        s.push_str(&format!("  {}\n", passo.texto()));
    }
    s.push_str(&format!(
        "\nConsulta por relação 'orbita' ({} triplas):\n",
        orbitas.len()
    ));
    for t in &orbitas {
        s.push_str(&format!("  {}\n", t.linha()));
    }
    s
}
