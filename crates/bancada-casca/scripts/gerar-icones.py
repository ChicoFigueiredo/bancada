#!/usr/bin/env python3
"""Gera as quatro fontes do catálogo de ícones do Design System a partir de assets/icones/svg.

Como rodar (a partir de crates/bancada-casca):  python3 scripts/gerar-icones.py

Cada SVG (grade 24x24, só traço em currentColor; preenchimento só nas formas sólidas marcadas
com fill, como gravar, parar e alto-contraste) vira um glifo monocromático na área de uso privado
(U+E000 em diante, na ordem alfabética dos ids). Há uma fonte por traço do Design System, com
stroke-width/linecap/linejoin reescritos antes do picosvg:

  bancada-icones-r15.ttf   1,5  redondo  (famílias bancada e estudio)
  bancada-icones-r175.ttf  1,75 redondo  (bruma)
  bancada-icones-q15.ttf   1,5  square/miter (oficina)
  bancada-icones-q2.ttf    2    square/miter (alto-contraste)

Os códigos são os mesmos nas quatro. Os apelidos (mapa global e por ícone do catalogo.json, mais
os do script antigo) apontam para o mesmo código; um id com desenho próprio nunca vira apelido.
Saída extra: assets/icones/mapa.txt (nome<TAB>hex), único.

Dependências só para gerar (não para compilar): fonttools, picosvg, skia-pathops.
"""
import json
import pathlib
import re
import tempfile

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.svgLib.path import parse_path
from picosvg.svg import SVG

RAIZ = pathlib.Path(__file__).resolve().parent.parent
PASTA = RAIZ / "assets" / "icones"
EM, ASC, DESC = 1000, 880, -120
ESCALA = EM / 24.0
INICIO = 0xE000

# (sufixo do arquivo, nome da família, largura do traço, linecap, linejoin)
TRACOS = [
    ("r15", "Bancada Icones R15", "1.5", "round", "round"),
    ("r175", "Bancada Icones R175", "1.75", "round", "round"),
    ("q15", "Bancada Icones Q15", "1.5", "square", "miter"),
    ("q2", "Bancada Icones Q2", "2", "square", "miter"),
]

# Apelidos do script antigo (apelido -> id). Os do catalogo.json entram por cima.
ALIASES = {
    "sobre": "info",
    "pesquisar": "buscar",
    "configurar": "config",
    "configuracoes": "config",
    "tempo": "relogio",
    "alertas": "notificacao",
}


def reescrever(texto: str, largura: str, cap: str, join: str) -> str:
    """Troca o traço do SVG e fixa a cor (picosvg não lê currentColor)."""
    texto = texto.replace("currentColor", "#000")
    texto = re.sub(r'stroke-width="[^"]*"', f'stroke-width="{largura}"', texto)
    texto = re.sub(r'stroke-linecap="[^"]*"', f'stroke-linecap="{cap}"', texto)
    texto = re.sub(r'stroke-linejoin="[^"]*"', f'stroke-linejoin="{join}"', texto)
    return texto


def glifo(texto: str, tmp: pathlib.Path):
    tmp.write_text(texto, encoding="utf-8")
    pico = SVG.parse(str(tmp)).topicosvg()
    pen = TTGlyphPen(None)
    cu = Cu2QuPen(pen, max_err=1.0, reverse_direction=True)
    tp = TransformPen(cu, (ESCALA, 0, 0, -ESCALA, 0, ASC))
    for forma in pico.shapes():
        parse_path(forma.d, tp)
    return pen.glyph()


def aliases_do_catalogo(ids):
    cat = json.loads((PASTA / "catalogo.json").read_text(encoding="utf-8"))
    ap = dict(ALIASES)
    ap.update(cat.get("aliases", {}))
    for ic in cat["icones"]:
        for a in ic.get("aliases", []):
            ap[a] = ic["id"]
    # id com desenho próprio nunca vira apelido
    ap = {a: t for a, t in ap.items() if a not in ids}
    for a, t in ap.items():
        assert t in ids, f"apelido {a}: falta o SVG {t}"
    return ap, cat


def main():
    svgs = sorted((PASTA / "svg").glob("*.svg"), key=lambda p: p.stem)
    ids = {s.stem for s in svgs}
    aliases, cat = aliases_do_catalogo(ids)
    cat_ids = {i["id"] for i in cat["icones"]}
    assert cat_ids == ids, f"catálogo x SVGs: {cat_ids ^ ids}"
    codigos = {s.stem: INICIO + i for i, s in enumerate(svgs)}
    mapa = [(n, c) for n, c in codigos.items()] + [(a, codigos[t]) for a, t in aliases.items()]
    with tempfile.TemporaryDirectory() as d:
        tmp = pathlib.Path(d) / "i.svg"
        for suf, familia, largura, cap, join in TRACOS:
            nomes = [".notdef"]
            glifos = {".notdef": TTGlyphPen(None).glyph()}
            cmap = {}
            for s in svgs:
                nome = "ic_" + s.stem.replace("-", "_")
                nomes.append(nome)
                glifos[nome] = glifo(
                    reescrever(s.read_text(encoding="utf-8"), largura, cap, join), tmp
                )
                cmap[codigos[s.stem]] = nome
            fb = FontBuilder(EM, isTTF=True)
            fb.setupGlyphOrder(nomes)
            fb.setupCharacterMap(cmap)
            fb.setupGlyf(glifos)
            fb.setupHorizontalMetrics({n: (EM, 0) for n in nomes})
            fb.setupHorizontalHeader(ascent=ASC, descent=DESC)
            fb.setupNameTable({"familyName": familia, "styleName": "Regular"})
            fb.setupOS2(sTypoAscender=ASC, sTypoDescender=DESC, usWinAscent=ASC, usWinDescent=-DESC)
            fb.setupPost()
            fb.save(str(PASTA / f"bancada-icones-{suf}.ttf"))
    (PASTA / "mapa.txt").write_text(
        "".join(f"{n}\t{c:04X}\n" for n, c in sorted(mapa)), encoding="utf-8"
    )
    print(f"{len(svgs)} ícones, {len(aliases)} apelidos, {len(TRACOS)} fontes")


if __name__ == "__main__":
    main()
