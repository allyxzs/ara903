#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) do ARA 903.

A cena é a carta celeste da interface web, desenhada com PIL a partir
dos dados reais de exemplo/triplas.txt: as triplas são lidas do arquivo,
o PageRank é calculado aqui do mesmo jeito que no Rust (amortecimento
0,85, sumidouros repartindo a massa) e as estrelas ocupam a mesma
espiral áurea da carta. O GIF anima o caminho dourado de Apollo 11
até Tita sendo traçado estrela a estrela.
"""

import math
import os
from collections import deque

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LARG, ALT = 820, 460

FUNDO = (7, 20, 42)
CEU = (11, 30, 58)
LATAO = (201, 164, 92)
OURO = (232, 196, 118)
ESTRELA = (245, 233, 201)
LINHA = (125, 151, 196)
GRADE = (44, 74, 124)
TEXTO = (219, 230, 247)
SUAVE = (169, 190, 221)
PAINEL = (13, 36, 71)


def fonte(nome, tamanho):
    caminhos = [
        f"/usr/share/fonts/truetype/dejavu/{nome}",
        f"/usr/share/fonts/truetype/liberation/{nome}",
    ]
    for caminho in caminhos:
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def ler_triplas():
    triplas = []
    with open(os.path.join(RAIZ, "exemplo", "triplas.txt"), encoding="utf-8") as f:
        for linha in f:
            linha = linha.strip()
            if not linha or linha.startswith("#"):
                continue
            s, r, o = (parte.strip() for parte in linha.split("|"))
            triplas.append((s, r, o))
    return triplas


def pagerank(nos, triplas, d=0.85):
    n = len(nos)
    saida = {nome: 0 for nome in nos}
    for s, _, _ in triplas:
        saida[s] += 1
    pr = {nome: 1.0 / n for nome in nos}
    for _ in range(500):
        sumidouro = sum(pr[nome] for nome in nos if saida[nome] == 0)
        base = (1 - d) / n + d * sumidouro / n
        novo = {nome: base for nome in nos}
        for s, _, o in triplas:
            novo[o] += d * pr[s] / saida[s]
        variacao = max(abs(novo[nome] - pr[nome]) for nome in nos)
        pr = novo
        if variacao < 1e-12:
            break
    return pr


def caminho(triplas, origem, destino):
    vizinhos = {}
    for s, r, o in triplas:
        vizinhos.setdefault(s, []).append((o, r, True))
        vizinhos.setdefault(o, []).append((s, r, False))
    for lista in vizinhos.values():
        lista.sort()
    pai = {}
    fila = deque([origem])
    vistos = {origem}
    while fila:
        atual = fila.popleft()
        for vizinho, relacao, direta in vizinhos[atual]:
            if vizinho in vistos:
                continue
            vistos.add(vizinho)
            pai[vizinho] = (atual, relacao, direta)
            if vizinho == destino:
                passos = []
                cursor = destino
                while cursor in pai:
                    de, rel, dir_ = pai[cursor]
                    passos.append((de, rel, cursor, dir_))
                    cursor = de
                return list(reversed(passos))
            fila.append(vizinho)
    return []


# ---- dados reais -----------------------------------------------------------
TRIPLAS = ler_triplas()
NOS = sorted({s for s, _, _ in TRIPLAS} | {o for _, _, o in TRIPLAS})
PR = pagerank(NOS, TRIPLAS)
RANKING = sorted(NOS, key=lambda nome: (-PR[nome], nome))
GRAU = {nome: 0 for nome in NOS}
for s, _, o in TRIPLAS:
    GRAU[s] += 1
    GRAU[o] += 1
PASSOS = caminho(TRIPLAS, "Apollo 11", "Tita")

# Mesma disposição da carta (espiral áurea, 1000x600) projetada no print.
CARTA = (28, 84, 548, 404)  # x0, y0, x1, y1 da área do céu


def projetar(x, y):
    x0, y0, x1, y1 = CARTA
    return (x0 + x / 1000.0 * (x1 - x0), y0 + y / 600.0 * (y1 - y0))


POS = {}
for i, nome in enumerate(RANKING):
    angulo = math.radians(i * 137.50776405003785)
    raio = 46.0 * math.sqrt(i + 0.6)
    POS[nome] = projetar(500 + raio * 1.85 * math.cos(angulo),
                         300 + raio * math.sin(angulo))


def fmt4(v):
    return f"{v:.4f}".replace(".", ",")


def desenhar(progresso):
    """progresso: 0..1 do traçado do caminho dourado."""
    img = Image.new("RGB", (LARG, ALT), FUNDO)
    d = ImageDraw.Draw(img, "RGBA")
    # Céu com brilho central.
    for i in range(60, 0, -1):
        t = i / 60.0
        cor = tuple(int(FUNDO[c] + (CEU[c] - FUNDO[c]) * (1 - t)) for c in range(3))
        d.ellipse([288 - 430 * t, 244 - 300 * t, 288 + 430 * t, 244 + 300 * t], fill=cor)
    # Moldura dupla de latão.
    d.rectangle([10, 10, LARG - 11, ALT - 11], outline=LATAO, width=2)
    d.rectangle([17, 17, LARG - 18, ALT - 18], outline=LATAO, width=1)

    titulo = fonte("DejaVuSerif-Bold.ttf", 25)
    slogan = fonte("DejaVuSerif-Italic.ttf", 13)
    rotulo = fonte("DejaVuSerif.ttf", 10)
    painel_t = fonte("DejaVuSerif-Bold.ttf", 14)
    painel = fonte("DejaVuSerif.ttf", 12.5)
    pequeno = fonte("DejaVuSerif.ttf", 11)

    d.text((LARG / 2, 30), "ARA 903 · Grafos de Conhecimento",
           font=titulo, fill=OURO, anchor="ma")
    d.text((LARG / 2, 60),
           "Cada entidade é uma estrela; cada relação, uma linha da constelação.",
           font=slogan, fill=SUAVE, anchor="ma")

    # Círculos de declinação.
    cx, cy = projetar(500, 300)
    for r in (80, 150, 220):
        rx = r * 1.85 / 1000.0 * (CARTA[2] - CARTA[0])
        ry = r / 600.0 * (CARTA[3] - CARTA[1])
        for k in range(90):
            if k % 2:
                continue
            a1, a2 = k * 4 * math.pi / 180, (k + 1) * 4 * math.pi / 180
            d.line([cx + rx * math.cos(a1), cy + ry * math.sin(a1),
                    cx + rx * math.cos(a2), cy + ry * math.sin(a2)], fill=GRADE)
    # Linhas das constelações.
    for s, _, o in TRIPLAS:
        d.line([POS[s], POS[o]], fill=LINHA + (140,), width=1)
    # Caminho dourado, traçado conforme o progresso.
    total = len(PASSOS)
    feito = progresso * total
    for i, (de, _, para, _) in enumerate(PASSOS):
        if feito <= i:
            break
        fracao = min(1.0, feito - i)
        x = POS[de][0] + (POS[para][0] - POS[de][0]) * fracao
        y = POS[de][1] + (POS[para][1] - POS[de][1]) * fracao
        d.line([POS[de], (x, y)], fill=OURO, width=3)
        if fracao < 1.0:  # estrela viajante na ponta do traço
            d.ellipse([x - 6, y - 6, x + 6, y + 6], fill=OURO)
            d.ellipse([x - 12, y - 12, x + 12, y + 12], outline=OURO + (160,), width=2)
    # Estrelas com nome (tamanho pelo PageRank).
    maior = PR[RANKING[0]]
    for nome in RANKING:
        x, y = POS[nome]
        r = 2.2 + 5.0 * math.sqrt(PR[nome] / maior)
        d.ellipse([x - r, y - r, x + r, y + r], fill=ESTRELA, outline=LATAO)
        d.text((x, y - r - 3), nome, font=rotulo, fill=TEXTO, anchor="mb")
    # Rosa dos ventos.
    rx, ry = 522, 116
    for i in range(8):
        a = i * math.pi / 4
        comp = 9 if i % 2 else 17
        d.line([rx, ry, rx + comp * math.cos(a), ry + comp * math.sin(a)],
               fill=LATAO, width=1)
    d.text((rx, ry - 30), "N", font=pequeno, fill=OURO, anchor="ma")

    # Painel do observatório.
    px0, py0, px1, py1 = 566, 84, 792, 404
    d.rectangle([px0, py0, px1, py1], fill=PAINEL, outline=GRADE)
    x = px0 + 14
    y = py0 + 12
    d.text((x, y), "Estrelas mais brilhantes", font=painel_t, fill=OURO)
    y += 22
    for i, nome in enumerate(RANKING[:5], 1):
        d.text((x, y), f"{i}. {nome}", font=painel, fill=TEXTO)
        d.text((px1 - 14, y), fmt4(PR[nome]), font=painel, fill=SUAVE, anchor="ra")
        y += 18
    y += 4
    d.line([x, y, px1 - 14, y], fill=GRADE)
    y += 8
    d.text((x, y), f"Caminho Apollo 11 → Tita", font=painel_t, fill=OURO)
    y += 20
    d.text((x, y), f"{len(PASSOS)} saltos (BFS)", font=pequeno, fill=SUAVE)
    y += 18
    for de, rel, para, direta in PASSOS:
        marca = "" if direta else " ⁻¹"
        d.text((x, y), f"{de} —{rel}{marca}→", font=painel, fill=TEXTO)
        y += 15
        d.text((x + 16, y), para, font=painel, fill=OURO)
        y += 18

    relacoes = len({r for _, r, _ in TRIPLAS})
    d.text((LARG / 2, ALT - 34),
           f"{len(NOS)} entidades · {len(TRIPLAS)} triplas · {relacoes} relações · "
           f"Sol no topo (PageRank {fmt4(PR['Sol'])}) · 127.0.0.1:9030",
           font=pequeno, fill=SUAVE, anchor="ma")
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    quadros = [desenhar(i / 11.0) for i in range(12)]
    quadros[-1].save(os.path.join(RAIZ, "assets", "print.png"))
    quadros[0].save(
        os.path.join(RAIZ, "assets", "demo.gif"),
        save_all=True,
        append_images=quadros[1:],
        duration=220,
        loop=0,
    )
    print(f"print.png e demo.gif (12 quadros) gerados: {len(NOS)} entidades, "
          f"{len(TRIPLAS)} triplas, caminho de {len(PASSOS)} saltos, "
          f"topo {RANKING[0]} {fmt4(PR[RANKING[0]])}")


if __name__ == "__main__":
    main()
