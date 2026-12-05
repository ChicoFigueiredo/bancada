# ADR-0009 — Seletor Unicode e de emoji no núcleo

**Estado:** aceita · **Data:** 2026-12-04

## Decisão
O seletor flutuante (§7.1) faz parte do Bancada: o crate `bancada-unicode` traz o índice embutido (UCD 16, cerca de 40 mil itens, aproximadamente 436 KB comprimido), a busca e a memória de recentes, e `componentes::seletor_unicode` traz a interface. O comando `inserir.simbolo` tem o atalho Ctrl/Cmd+Shift+Espaço. `ConfigSeletor::{math, emoji_primeiro, texto_multilingue}` dá ao math-derive o perfil matemático sem precisar do `symbol_palette.rs` próprio.

## Consequências
O math-derive pode aposentar a própria paleta de símbolos. O índice é regenerado a partir dos espelhos do GitHub (unicodetools, cldr-json), porque unicode.org não é acessível pelo proxy de CI.
