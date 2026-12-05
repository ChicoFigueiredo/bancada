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
