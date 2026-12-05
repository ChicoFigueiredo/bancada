# ADR-0001 — O Design System é a fonte única dos tokens

**Estado:** aceita (Bancada 2.0) · **Data:** 2026-12-04

## Contexto
No 1.x cada app trazia o próprio `tokens.json`/`temas.json`. Por isso o SBF, o math-derive e o Piano-Tutor tinham entre 8 e 20 temas copiados, e o Chess-Studio mantinha uma cópia inteira da casca. O mesmo papel ("superfície de campo", "texto secundário") tinha valores e nomes diferentes em cada app. A spec do Design System (§4) pede tokens em três níveis, cinco famílias × claro/escuro e exportação DTCG e CSS de uma fonte só.

## Decisão
- O crate novo `bancada-design` é a fonte única. O arquivo `dados/design-system.json` define as primitivas por família, os estados, as métricas, os tempos e as camadas.
- O código resolve os três níveis: primitivo, semântico (`color-*`, com misturas em Oklab iguais às do CSS do artefato aprovado) e componente (`button-primary-bg` → `color-action-primary-bg`, cerca de 120 tokens).
- `exportado/bancada.css` e `exportado/bancada.tokens.json` (DTCG 2025.10) são gerados por `cargo run -p bancada-design --example exportar`. Um teste falha se os arquivos estiverem defasados.
- A verificação de contraste roda nos testes: texto ≥ 4,5:1 e elementos funcionais ≥ 3:1 em AA; 7:1 e 4,5:1 em AAA (alto-contraste).

## Consequências
- Um app não define mais a paleta de base: ele escolhe a família.
- O lado web (SBF em React) consome o mesmo CSS gerado, sem tokens.css próprio.
- Mudar uma cor exige mudar o JSON, rodar o exportador e passar no relatório de contraste.
