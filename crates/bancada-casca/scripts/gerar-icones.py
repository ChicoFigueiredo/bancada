#!/usr/bin/env python3
"""Gera a fonte do conjunto-base de ícones da bancada a partir dos SVGs em assets/icones/svg.

Como rodar (a partir de crates/bancada-casca):  python3 scripts/gerar-icones.py

Cada SVG (grade 24x24, traço 1,5, pontas e junções redondas, sem preenchimento, salvo formas sólidas marcadas com fill, como o parar; desenhos
próprios, sem terceiros) vira um glifo monocromático na área de uso privado (U+E000 em diante,
na ordem alfabética dos nomes). Os traços viram preenchimento com picosvg (skia-pathops) e o
contorno entra na fonte com fontTools. Saídas: assets/icones/bancada-icones-base.ttf e
assets/icones/mapa.txt (nome<TAB>código em hexadecimal). Os apelidos de ALIASES apontam para o
mesmo glifo (mais de um nome, um código só).

As fontes de ícones dos apps usam a mesma faixa U+E000, então os códigos colidem de propósito:
a casca desenha cada glifo na família de fonte dele ("bancada-icones" do app,
"bancada-icones-base" deste conjunto).

Dependências só para gerar (não para compilar): fonttools, picosvg, skia-pathops
(pip install fonttools picosvg).
"""
import pathlib
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.transformPen import TransformPen
from fontTools.svgLib.path import parse_path
from picosvg.svg import SVG

RAIZ = pathlib.Path(__file__).resolve().parent.parent
PASTA = RAIZ / "assets" / "icones"
EM, ASC, DESC = 1000, 880, -120
ESCALA = EM / 24.0
INICIO = 0xE000

# Apelido -> nome do SVG que ele reaproveita.
ALIASES = {
    "sobre": "info",
    "pesquisar": "buscar",
    "configurar": "config",
    "configuracoes": "config",
    "tempo": "relogio",
    "alertas": "notificacao",
}


def glifo(svg_path: pathlib.Path):
    pico = SVG.parse(str(svg_path)).topicosvg()
    pen = TTGlyphPen(None)
    cu = Cu2QuPen(pen, max_err=1.0, reverse_direction=True)
    tp = TransformPen(cu, (ESCALA, 0, 0, -ESCALA, 0, ASC))
    for forma in pico.shapes():
        parse_path(forma.d, tp)
    return pen.glyph()


def main():
    svgs = sorted((PASTA / "svg").glob("*.svg"))
    nomes = [".notdef"]
    glifos = {".notdef": TTGlyphPen(None).glyph()}
    cmap, mapa, codigos = {}, [], {}
    for i, s in enumerate(svgs):
        nome = "ic_" + s.stem.replace("-", "_")
        nomes.append(nome)
        glifos[nome] = glifo(s)
        cmap[INICIO + i] = nome
        codigos[s.stem] = INICIO + i
        mapa.append((s.stem, INICIO + i))
    for apelido, alvo in sorted(ALIASES.items()):
        assert alvo in codigos, f"apelido {apelido}: falta o SVG {alvo}"
        assert apelido not in codigos, f"apelido {apelido} já é um SVG"
        mapa.append((apelido, codigos[alvo]))
    fb = FontBuilder(EM, isTTF=True)
    fb.setupGlyphOrder(nomes)
    fb.setupCharacterMap(cmap)
    fb.setupGlyf(glifos)
    fb.setupHorizontalMetrics({n: (EM, 0) for n in nomes})
    fb.setupHorizontalHeader(ascent=ASC, descent=DESC)
    fb.setupNameTable({"familyName": "Bancada Icones Base", "styleName": "Regular"})
    fb.setupOS2(sTypoAscender=ASC, sTypoDescender=DESC, usWinAscent=ASC, usWinDescent=-DESC)
    fb.setupPost()
    fb.save(str(PASTA / "bancada-icones-base.ttf"))
    (PASTA / "mapa.txt").write_text(
        "".join(f"{n}\t{c:04X}\n" for n, c in sorted(mapa)), encoding="utf-8"
    )
    print(f"{len(svgs)} ícones e {len(ALIASES)} apelidos gerados")


if __name__ == "__main__":
    main()
