# ADR-0005 — Componentes pintam só com tokens (`EstiloDs`)

**Estado:** aceita · **Data:** 2026-12-04

## Decisão
- `componentes::EstiloDs::do_contexto(ctx)` é o único acesso de um componente a cores e medidas: `cor("button-primary-bg")`, `medidas`, `raio(n)`, `borda()`, `desenhar_foco(..)`, `fonte_*()`, `sombra_popup()`.
- A resolução segue esta ordem: o token do tema do Design System; o nome direto no tema; o componente desce ao semântico e o semântico ao nome legado (ADR-0002); por último, uma aproximação documentada. Fora da casca, valem os `Visuals` do egui. Um nome desconhecido pinta magenta, e os testes procuram magenta.
- Os sete grupos do inventário §6 (`acoes`, `entrada`, `selecao`, `navegacao`, `dados`, `feedback`, `midia`) não têm `Color32` literal fora dos testes. Cada componente tem uma ficha em `docs/componentes/` e uma demonstração na galeria.

## Consequências
- Um app pode estender um componente compondo os componentes do Bancada ou desenhando com `EstiloDs`. Não pode criar nomes de token: um token novo entra pelo Design System (ADR-0001).
- Os testes de cada grupo rodam em `bancada-claro` e `alto-contraste-escuro` para pegar falta de token.
