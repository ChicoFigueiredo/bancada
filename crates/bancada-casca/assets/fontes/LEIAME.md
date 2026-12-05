# Fontes embutidas

Fontes tipográficas das cinco famílias do Design System e a monoespaçada comum, todas sob
SIL Open Font License 1.1 (redistribuição permitida; o `OFL.txt` de cada uma fica ao lado).
Os arquivos foram reduzidos (subset) e **não** são os originais.

| Pasta | Fonte | Pesos (`regular` / `forte`) | Versão | Origem (branch/ref) |
|---|---|---|---|---|
| `bancada/` | IBM Plex Sans | 400 / 600 | 3.006 | https://github.com/IBM/plex (master), `packages/plex-sans/fonts/complete/ttf/` |
| `bruma/` | Figtree | 400 / 600 | 2.001 | https://github.com/erikdkennedy/figtree (master), `fonts/ttf/` |
| `oficina/` | Noto Sans | 400 / 600 | 2.015 | https://github.com/notofonts/notofonts.github.io (main), `fonts/NotoSans/full/ttf/`; OFL de https://github.com/google/fonts `ofl/notosans/` |
| `estudio/` | Source Sans 3 | 400 / 700 | 3.052 | https://github.com/adobe-fonts/source-sans (branch `release`), `TTF/`; OFL de google/fonts `ofl/sourcesans3/` |
| `alto-contraste/` | Atkinson Hyperlegible | 400 / 700 | 1.006 | https://github.com/google/fonts (main), `ofl/atkinsonhyperlegible/` |
| `mono/` | JetBrains Mono, sem ligaduras (`calt` removido com `pyftsubset`, para `<=` não virar `≤` em campos de código e de álgebra) | 400 | 2.305 | https://github.com/JetBrains/JetBrainsMono (master), `fonts/ttf/` |

Os TTFs estáticos de Figtree, Noto Sans, Source Sans 3 e JetBrains Mono não existem em
google/fonts (lá só há as variáveis), por isso vêm dos repositórios oficiais dos projetos.
Baixados em 2026-12-04 via raw.githubusercontent.com; os SHAs dos commits não foram
registrados (a API do GitHub não estava acessível), a versão é a da tabela `name` da fonte.

## Comando de subset

Intervalos: Latin básico/estendido (U+0000-024F), diacríticos combinantes, grego, Latin
estendido adicional, pontuação geral, símbolos de moeda, símbolos tipo letra, setas,
operadores matemáticos, alfanuméricos circulados e formas geométricas.

```sh
pyftsubset ORIGINAL.ttf \
  --unicodes='U+0000-024F,U+0300-036F,U+0370-03FF,U+1E00-1EFF,U+2000-206F,U+20A0-20CF,U+2100-214F,U+2190-21FF,U+2200-22FF,U+2460-24FF,U+25A0-25FF' \
  --layout-features='*' --no-hinting --output-file=regular.ttf
```

## Reservas de símbolos e emojis (`reserva/`, feature `fontes-de-simbolos`)

Cinco fontes Noto, também sob OFL 1.1 (`reserva/OFL.txt`), instaladas como **últimas reservas**
das famílias proporcional, monoespaçada e forte (depois de Hack e das fontes do app, então o
texto latino e o que o egui já desenha não mudam). O egui só desenha glifos monocromáticos
`glyf`, um por código (sem COLR/CBDT, sem ligaduras/ZWJ), por isso a Noto Emoji é a monocromática.

| Arquivo | Fonte | Versão | Códigos | Tamanho |
|---|---|---|---|---|
| `emoji.ttf` | Noto Emoji (monocromática, variável `wght`, instância 400) | 3.002 | 530 | 316.576 B |
| `matematica.ttf` | Noto Sans Math | 3.000 | 2.245 | 243.944 B |
| `simbolos.ttf` | Noto Sans Symbols | 2.003 | 623 | 101.792 B |
| `simbolos2.ttf` | Noto Sans Symbols 2 | 2.008 | 1.879 | 426.520 B |
| `noto-sans.ttf` | Noto Sans Regular (a mesma da família `oficina`, sem subset prévio) | 2.015 | 170 | 18.712 B |

Total: 1.107.544 B (~1,06 MiB). Os originais (1,98 MB, 0,99 MB, 0,23 MB e 0,67 MB) foram
baixados em 2026-12-05 para `/tmp/fontes-dl/` (repositórios `notofonts`/`google/fonts`; o SHA do
commit não foi registrado, a versão é a da tabela `name`). SHA-256 dos originais
(primeiros 12 dígitos): `NotoEmoji-wght` de6c18832938, `NotoSansMath-Regular` d51afd5739c7,
`NotoSansSymbols-Regular` d0e98e9a2c04, `NotoSansSymbols2-Regular` c4a0a80f0041, `NotoSans-Regular` f5f552c8c5ed (https://github.com/notofonts/notofonts.github.io, `fonts/NotoSans/full/ttf/`, baixado em 2026-12-05).

O subset **remove tudo que o egui já traz** (Ubuntu-Light, Hack, NotoEmoji-Regular antiga e
emoji-icon-font: 3.252 códigos) e o que uma reserva anterior da lista já cobre (ordem de
prioridade: `emoji`, `matematica`, `simbolos`, `simbolos2`, `noto-sans`), mantém só códigos >= U+0080, tira
hinting e todas as tabelas de layout (`GSUB`, `GPOS`, `GDEF`, `MATH`; o egui não faz shaping) e
conserva os códigos originais (nenhum cai na faixa PUA que o catálogo de ícones usa).

```sh
# 1. Instância estática da Noto Emoji (pesos 400)
python3 -I -m fontTools.varLib.instancer NotoEmoji-wght.ttf wght=400 -o emoji400.ttf
# 2. Noto Sans: só os códigos que nenhuma outra fonte (egui, famílias, reservas anteriores) tem, entre
#    os do seletor, em U+2030-2BFF e U+2E00-2E5D, sem controles de formatação: letterlike
#    (℘ ℃ ℉ Å ℗ ℠...), índices U+2090-209C, ⁿ ⁱ, pontuação rara, moedas novas (u_noto_sel.txt, 170 códigos)
# 3. Para cada fonte, com a lista de códigos (U+XXXX,...) já sem os cobertos pelo egui e pelas anteriores
pyftsubset FONTE.ttf --unicodes-file=u_NOME.txt --layout-features= --no-hinting \
  --drop-tables+=MATH,GDEF,GPOS,GSUB,vhea,vmtx,VVAR,HVAR,STAT,gasp,cvt\ ,fpgm,prep \
  --name-IDs=0,1,2,3,4,5,6,13,14 --notdef-outline --no-layout-closure --output-file=NOME.ttf
```

`--layout-features=` (vazio) não quebra: o teste `cobertura_do_seletor_antes_e_depois_das_fontes_de_reserva`
(`tests/glifos_das_fontes.rs`) lê a tabela `cmap` dos arquivos finais e os testes do seletor os
desenham no egui. Fica sem glifo: emojis do Unicode 16 (a Noto Emoji 3.002 vai até o 15.1),
Latin estendido/IPA e Devanagari (a Noto Sans os tem, mas não são símbolos),
hieróglifos, cuneiforme, Yi, Tangut e outras escritas históricas, notação musical e
SignWriting, Legacy Computing Supplement e CJK.
