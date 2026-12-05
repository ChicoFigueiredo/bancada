# ADR-0002 — Catálogo do Design System e modo de compatibilidade 1.x

**Estado:** aceita · **Data:** 2026-12-04

## Decisão
- `ConfigCasca::padrao(titulo)` (ou `ConfigCasca::nova` com textos vazios) oferece só os 10 temas do Design System (`familia-claro|escuro`). O tema padrão é `bancada-claro`.
- `ConfigCasca::nova(titulo, tokens, temas)` com o JSON 1.x do app entra em **modo de compatibilidade**. O catálogo fica com os 10 temas do Design System seguidos dos temas do app, que mantêm os ids de antes, então preferências gravadas continuam válidas.
- Os temas do Design System trazem os nomes legados (`surface-0..4`, `ink*`, `accent*`, `info|success|warning|danger[-subtle|-border]`, `gold*`, `scrim`), derivados dos semânticos. Translúcidos são compostos sobre `color-surface-1`. Tokens que só o app conhece (`hero-bg`, `toast-*`…) entram com o valor do app na mesma base.
- `tema_inicial` vazio passa a significar `bancada-claro`, e não mais "o primeiro do catálogo".

## Consequências
- Nenhum app 1.x quebra ao subir para o 2.0: `Paleta`, `TemaAtivo::cor("…")` e `cor_do_tom` continuam respondendo.
- O modo de compatibilidade é uma ponte, não um destino. Os temas do app não recebem as métricas, a fonte nem o traço de uma família (ADR-0004), e os componentes novos caem nos nomes legados (ADR-0005).
- A remoção do modo de compatibilidade fica para o 3.0.
