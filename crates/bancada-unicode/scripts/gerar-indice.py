#!/usr/bin/env python3
"""Gera `dados/indice.tsv.z`, o índice offline do bancada-unicode.

Uso (sempre com -I, os arquivos baixados são dados não confiáveis):

    python3 -I crates/bancada-unicode/scripts/gerar-indice.py <dir-com-os-arquivos> [saida]

O diretório precisa conter (nomes exatos):

    UnicodeData.txt  NameAliases.txt  Blocks.txt  Scripts.txt      (UCD 16.0.0)
    emoji-test.txt                                                  (Emoji 16.0)
    annotations-pt.json  annotations-en.json                        (CLDR, cldr-annotations-full)
    annotationsDerived-pt.json  annotationsDerived-en.json          (CLDR, cldr-annotations-derived-full)
    cldr-package.json                                               (opcional, para a versão do CLDR)

Fontes oficiais:
    https://www.unicode.org/Public/16.0.0/ucd/{UnicodeData,NameAliases,Blocks,Scripts}.txt
    https://www.unicode.org/Public/emoji/16.0/emoji-test.txt
    https://raw.githubusercontent.com/unicode-org/cldr-json/main/cldr-json/
        cldr-annotations-full/annotations/{pt,en}/annotations.json
        cldr-annotations-derived-full/annotationsDerived/{pt,en}/annotations.json
Os mesmos arquivos do UCD e do emoji-test existem no espelho
https://raw.githubusercontent.com/unicode-org/unicodetools/main/unicodetools/data/{ucd/16.0.0,emoji/16.0}/
(usado quando www.unicode.org não é alcançável; o conteúdo é o mesmo).

Além deles, lê `dados/aliases-curados.tsv` (sinônimos pt-BR/en, categorias e abas extras).

Saída: TSV em UTF-8, comprimido em deflate cru (RFC 1951), que o Rust expande com miniz_oxide.
Linhas:
    #bancada-unicode-indice<TAB>1<TAB>unicode=...<TAB>emoji=...<TAB>cldr=...
    I<TAB>cps<TAB>nome<TAB>categoria<TAB>tambem<TAB>bloco<TAB>escrita<TAB>flags<TAB>aliases
      <TAB>termos_pt<TAB>termos_en<TAB>nome_pt<TAB>nome_en<TAB>grupo
    R<TAB>ini<TAB>fim<TAB>prefixo<TAB>bloco<TAB>escrita          (faixas de nome algorítmico)
`cps` são hexadecimais separados por espaço; listas usam "|" (aliases, termos) ou "," (tambem).
Flags: e emoji, j apresentação emoji, t apresentação texto (existe versão emoji), i invisível,
c combinante.
"""
import bisect
import json
import os
import re
import sys
import zlib

CATEGORIAS = {
    "recentes", "favoritos", "emojis", "matematica", "conjuntos", "algebra",
    "letras_gregas", "escritas", "pontuacao", "moedas", "setas", "simbolos", "outras",
}

BLOCOS_SETAS = {
    "Arrows", "Supplemental Arrows-A", "Supplemental Arrows-B", "Supplemental Arrows-C",
    "Miscellaneous Symbols and Arrows",
}
BLOCOS_MATEMATICA = {
    "Mathematical Operators", "Supplemental Mathematical Operators",
    "Miscellaneous Mathematical Symbols-A", "Miscellaneous Mathematical Symbols-B",
    "Mathematical Alphanumeric Symbols", "Letterlike Symbols",
    "Arabic Mathematical Alphabetic Symbols",
}
BLOCOS_ALGEBRA = {"Superscripts and Subscripts"}
INVISIVEIS_EXTRAS = {0x115F, 0x1160, 0x3164, 0xFFA0, 0x2800, 0x180E, 0x034F}


def ler_linhas(caminho):
    with open(caminho, encoding="utf-8") as f:
        for linha in f:
            yield linha.rstrip("\n")


def hexa(cps):
    return " ".join("%04X" % c for c in cps)


def limpa(s):
    return s.replace("\t", " ").replace("\n", " ").strip()


def ler_unicodedata(dirp):
    """cp -> (nome, gc, nome_antigo); faixas First/Last aparte."""
    chars, faixas = {}, []
    primeiro = None
    for linha in ler_linhas(os.path.join(dirp, "UnicodeData.txt")):
        if not linha:
            continue
        c = linha.split(";")
        cp = int(c[0], 16)
        nome, gc = c[1], c[2]
        if nome.endswith(", First>"):
            primeiro = (cp, nome[1:-len(", First>")], gc)
            continue
        if nome.endswith(", Last>"):
            ini, rotulo, gc0 = primeiro
            faixas.append((ini, cp, rotulo, gc0))
            primeiro = None
            continue
        chars[cp] = (nome, gc, c[10])
    return chars, faixas


def ler_faixas_nomeadas(caminho, so_valor=True):
    ini, fim, val = [], [], []
    for linha in ler_linhas(caminho):
        linha = linha.split("#")[0].strip()
        if not linha:
            continue
        a, b = [x.strip() for x in linha.split(";")[:2]]
        if ".." in a:
            x, y = a.split("..")
        else:
            x = y = a
        ini.append(int(x, 16))
        fim.append(int(y, 16))
        val.append(b)
    ordem = sorted(range(len(ini)), key=lambda i: ini[i])
    return [ini[i] for i in ordem], [fim[i] for i in ordem], [val[i] for i in ordem]


def consulta(tabela, cp, padrao=""):
    ini, fim, val = tabela
    i = bisect.bisect_right(ini, cp) - 1
    if i >= 0 and cp <= fim[i]:
        return val[i]
    return padrao


def ler_aliases_ucd(dirp):
    aliases = {}
    for linha in ler_linhas(os.path.join(dirp, "NameAliases.txt")):
        linha = linha.split("#")[0].strip()
        if not linha:
            continue
        cp, nome, tipo = linha.split(";")
        if tipo in ("control",):
            # nomes de controles C0/C1 não pertencem a gráficos; ficam fora
            pass
        aliases.setdefault(int(cp, 16), []).append(nome)
    return aliases


def sem_fe0f(s):
    return s.replace("️", "").replace("︎", "")


def ler_cldr(dirp, lingua):
    """Texto (sem seletores) -> (tts, [palavras])."""
    res = {}
    for arq, chave in (
        ("annotations-%s.json" % lingua, "annotations"),
        ("annotationsDerived-%s.json" % lingua, "annotationsDerived"),
    ):
        caminho = os.path.join(dirp, arq)
        if not os.path.exists(caminho):
            continue
        with open(caminho, encoding="utf-8") as f:
            dados = json.load(f)
        anots = dados[chave]["annotations"]
        for texto, v in anots.items():
            k = sem_fe0f(texto)
            tts = (v.get("tts") or [""])[0]
            palavras = list(v.get("default") or [])
            atual = res.get(k)
            if atual is None:
                res[k] = [tts, palavras]
            else:
                if not atual[0]:
                    atual[0] = tts
                for p in palavras:
                    if p not in atual[1]:
                        atual[1].append(p)
    return res


def ler_emoji(dirp):
    """Lista ordenada de (cps, nome, grupo/subgrupo) das sequências fully-qualified."""
    saida = []
    grupo = sub = ""
    for linha in ler_linhas(os.path.join(dirp, "emoji-test.txt")):
        if linha.startswith("# group:"):
            grupo = linha.split(":", 1)[1].strip()
            continue
        if linha.startswith("# subgroup:"):
            sub = linha.split(":", 1)[1].strip()
            continue
        if not linha or linha.startswith("#"):
            continue
        campos, _, comentario = linha.partition("#")
        cps_s, _, status = campos.partition(";")
        if status.strip() != "fully-qualified":
            continue
        cps = tuple(int(x, 16) for x in cps_s.split())
        # "# 😀 E1.0 grinning face": emoji, versão, nome
        partes = comentario.strip().split(" ", 2)
        nome = partes[2] if len(partes) > 2 else ""
        saida.append((cps, nome, "%s/%s" % (grupo, sub)))
    return saida


def ler_curados(caminho):
    """Lista de (alvos[list[tuple]], categoria, tambem, nome_pt, nome_en, aliases)."""
    saida = []
    for n, linha in enumerate(ler_linhas(caminho), 1):
        if not linha.strip() or linha.startswith("#"):
            continue
        c = linha.split("\t")
        if len(c) != 6:
            raise SystemExit("aliases-curados.tsv:%d: esperava 6 colunas, vieram %d" % (n, len(c)))
        alvos = []
        for tok in c[0].split(" "):
            if tok.upper().startswith("U+"):
                alvos.append(tuple(int(x[2:], 16) for x in [tok]))
            else:
                alvos.append(tuple(ord(ch) for ch in tok))
        cat = c[1].strip()
        if cat != "-" and cat not in CATEGORIAS:
            raise SystemExit("aliases-curados.tsv:%d: categoria desconhecida %r" % (n, cat))
        tambem = [] if c[2].strip() == "-" else [x.strip() for x in c[2].split(",")]
        for t in tambem:
            if t not in CATEGORIAS:
                raise SystemExit("aliases-curados.tsv:%d: aba desconhecida %r" % (n, t))
        nome_pt = "" if c[3].strip() == "-" else c[3].strip()
        nome_en = "" if c[4].strip() == "-" else c[4].strip()
        aliases = [a.strip() for a in c[5].split("|") if a.strip()]
        saida.append((alvos, cat, tambem, nome_pt, nome_en, aliases, n))
    return saida


def classificar(cp, gc, escrita, bloco, nome):
    if gc == "Sc":
        return "moedas"
    if escrita == "Greek" and gc.startswith("L"):
        return "letras_gregas"
    if bloco in BLOCOS_SETAS or (gc in ("Sm", "So") and "ARROW" in nome):
        return "setas"
    if bloco in BLOCOS_ALGEBRA:
        return "algebra"
    if bloco in BLOCOS_MATEMATICA or gc == "Sm":
        return "matematica"
    if gc in ("Zs",) or gc.startswith("P"):
        return "pontuacao"
    if gc in ("Zl", "Zp", "Cf"):
        return "outras"
    if gc.startswith("M"):
        return "escritas" if escrita not in ("Common", "Inherited", "Unknown", "") else "outras"
    if escrita not in ("Common", "Inherited", "Unknown", "") and gc[0] in "LNM":
        return "escritas"
    return "simbolos"


def principal(argv):
    if len(argv) < 2:
        raise SystemExit(__doc__)
    dirp = argv[1]
    aqui = os.path.dirname(os.path.abspath(__file__))
    raiz = os.path.dirname(aqui)
    saida_arq = argv[2] if len(argv) > 2 else os.path.join(raiz, "dados", "indice.tsv.z")

    chars, faixas = ler_unicodedata(dirp)
    blocos = ler_faixas_nomeadas(os.path.join(dirp, "Blocks.txt"))
    escritas = ler_faixas_nomeadas(os.path.join(dirp, "Scripts.txt"))
    aliases_ucd = ler_aliases_ucd(dirp)
    cldr_pt = ler_cldr(dirp, "pt")
    cldr_en = ler_cldr(dirp, "en")
    emojis = ler_emoji(dirp)
    curados = ler_curados(os.path.join(raiz, "dados", "aliases-curados.tsv"))

    versao_cldr = "?"
    pacote = os.path.join(dirp, "cldr-package.json")
    if os.path.exists(pacote):
        with open(pacote, encoding="utf-8") as f:
            versao_cldr = json.load(f).get("version", "?")
    versao_ucd = "16.0.0"
    for linha in ler_linhas(os.path.join(dirp, "Scripts.txt")):
        m = re.match(r"# Scripts-(\S+)\.txt", linha)
        if m:
            versao_ucd = m.group(1)
            break
    versao_emoji = "?"
    for linha in ler_linhas(os.path.join(dirp, "emoji-test.txt")):
        m = re.match(r"# Version: (\S+)", linha)
        if m:
            versao_emoji = m.group(1)
            break

    # Itens por chave de cps. Emoji de um só ponto com apresentação emoji padrão substituem o
    # caractere do UCD; sequências "X FE0F" convivem com o caractere textual X.
    emoji_um = {e[0][0] for e in emojis if len(e[0]) == 1}
    emoji_com_fe0f = {e[0][0] for e in emojis if len(e[0]) == 2 and e[0][1] == 0xFE0F}

    itens = []  # dicts
    por_cps = {}
    ranges = []

    def aplica_cldr(cps, item):
        texto = sem_fe0f("".join(chr(c) for c in cps))
        pt = cldr_pt.get(texto)
        en = cldr_en.get(texto)
        if pt:
            item["nome_pt"] = pt[0]
            item["termos_pt"] = list(pt[1])
        if en:
            item["nome_en"] = en[0]
            item["termos_en"] = list(en[1])

    # Faixas algorítmicas (CJK, Tangut, Hangul) e nomes derivados.
    nomes_derivados = re.compile(r"^(CJK COMPATIBILITY IDEOGRAPH|CJK UNIFIED IDEOGRAPH|TANGUT IDEOGRAPH|NUSHU CHARACTER|KHITAN SMALL SCRIPT CHARACTER)-([0-9A-F]{4,6})$")
    for ini, fim, rotulo, gc in faixas:
        if gc.startswith("C") or gc == "Co":
            continue
        if rotulo.startswith("CJK Ideograph"):
            prefixo = "CJK UNIFIED IDEOGRAPH"
        elif rotulo.startswith("Tangut Ideograph"):
            prefixo = "TANGUT IDEOGRAPH"
        elif rotulo.startswith("Hangul Syllable"):
            prefixo = "HANGUL SYLLABLE"
        else:
            continue
        ranges.append((ini, fim, prefixo, consulta(blocos, ini), consulta(escritas, ini)))
    derivados = []
    for cp, (nome, gc, _) in sorted(chars.items()):
        if nomes_derivados.match(nome):
            derivados.append(cp)
    # compacta derivados contíguos com o mesmo prefixo
    corrente = None
    for cp in derivados:
        nome = chars[cp][0]
        prefixo = nomes_derivados.match(nome).group(1)
        if corrente and corrente[2] == prefixo and corrente[1] + 1 == cp:
            corrente[1] = cp
        else:
            if corrente:
                ranges.append(tuple(corrente))
            corrente = [cp, cp, prefixo, consulta(blocos, cp), consulta(escritas, cp)]
    if corrente:
        ranges.append(tuple(corrente))
    cps_derivados = set(derivados)

    for cp, (nome, gc, antigo) in sorted(chars.items()):
        if gc in ("Cc", "Cs", "Co", "Cn"):
            continue
        if cp in cps_derivados:
            continue
        if cp in emoji_um:
            continue  # será o item emoji
        escrita = consulta(escritas, cp, "Unknown")
        bloco = consulta(blocos, cp, "No_Block")
        cat = classificar(cp, gc, escrita, bloco, nome)
        flags = ""
        if gc in ("Cf", "Zs", "Zl", "Zp") or cp in INVISIVEIS_EXTRAS:
            flags += "i"
        if gc.startswith("M"):
            flags += "c"
        if cp in emoji_com_fe0f:
            flags += "t"
        aliases = list(aliases_ucd.get(cp, []))
        if antigo and antigo != nome and antigo not in aliases:
            aliases.append(antigo)
        item = {
            "cps": (cp,), "nome": nome, "cat": cat, "tambem": [], "bloco": bloco,
            "escrita": escrita, "flags": flags, "aliases": aliases,
            "termos_pt": [], "termos_en": [], "nome_pt": "", "nome_en": "", "grupo": "",
        }
        aplica_cldr(item["cps"], item)
        itens.append(item)
        por_cps[item["cps"]] = item

    for cps, nome, grupo in emojis:
        flags = "ej"
        if cps[-1] == 0x20E3 or len(cps) > 1:
            pass
        aliases = []
        if len(cps) == 1 and cps[0] in chars:
            oficial = chars[cps[0]][0]
            if oficial.lower() != nome.lower():
                aliases.append(oficial)
            aliases.extend(aliases_ucd.get(cps[0], []))
        item = {
            "cps": cps, "nome": nome, "cat": "emojis", "tambem": [],
            "bloco": consulta(blocos, cps[0], "No_Block") if len(cps) == 1 else "",
            "escrita": "", "flags": flags, "aliases": aliases,
            "termos_pt": [], "termos_en": [], "nome_pt": "", "nome_en": "", "grupo": grupo,
        }
        aplica_cldr(cps, item)
        itens.append(item)
        por_cps[cps] = item

    # Curados.
    faltando = []
    for alvos, cat, tambem, nome_pt, nome_en, aliases, n in curados:
        for alvo in alvos:
            item = por_cps.get(alvo)
            if item is None:
                faltando.append("linha %d: %s" % (n, hexa(alvo)))
                continue
            if cat != "-":
                item["cat"] = cat
            for t in tambem:
                if t not in item["tambem"] and t != item["cat"]:
                    item["tambem"].append(t)
            if nome_pt:
                item["nome_pt"] = nome_pt
            if nome_en:
                item["nome_en"] = nome_en
            for a in aliases:
                if a not in item["aliases"]:
                    item["aliases"].append(a)
    if faltando:
        raise SystemExit("aliases curados sem item no índice: " + "; ".join(faltando))

    linhas = [
        "#bancada-unicode-indice\t1\tunicode=%s\temoji=%s\tcldr=%s" % (versao_ucd, versao_emoji, versao_cldr)
    ]
    for r in ranges:
        linhas.append("R\t%X\t%X\t%s\t%s\t%s" % r)
    for it in itens:
        campos = [
            "I", hexa(it["cps"]), limpa(it["nome"]), it["cat"], ",".join(it["tambem"]),
            limpa(it["bloco"]), limpa(it["escrita"]), it["flags"],
            "|".join(limpa(a) for a in it["aliases"]),
            "|".join(limpa(a) for a in it["termos_pt"]),
            "|".join(limpa(a) for a in it["termos_en"]),
            limpa(it["nome_pt"]), limpa(it["nome_en"]), limpa(it["grupo"]),
        ]
        linhas.append("\t".join(campos))
    bruto = ("\n".join(linhas) + "\n").encode("utf-8")
    co = zlib.compressobj(9, zlib.DEFLATED, -15, 9)
    comprimido = co.compress(bruto) + co.flush()
    os.makedirs(os.path.dirname(saida_arq), exist_ok=True)
    with open(saida_arq, "wb") as f:
        f.write(comprimido)
    n_emoji = sum(1 for i in itens if "e" in i["flags"])
    print(
        "itens=%d (emoji=%d) faixas=%d bruto=%d bytes comprimido=%d bytes -> %s"
        % (len(itens), n_emoji, len(ranges), len(bruto), len(comprimido), saida_arq)
    )


if __name__ == "__main__":
    principal(sys.argv)
