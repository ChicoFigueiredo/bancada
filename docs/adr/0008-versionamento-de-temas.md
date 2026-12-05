# ADR-0008 — Versionamento de temas

**Estado:** aceita · **Data:** 2026-12-04

## Decisão
Cada família instalada tem um `Manifesto` com id, versão semântica, compatibilidade, autor, licença, esquemas, contraste, fallback, aprovação e inspiração. O catálogo guarda (id, versão principal), então "Bancada V1" e "Bancada V2" podem coexistir. A escolha do usuário (`EscolhaDeTema { familia, versao_principal }`) é preservada mesmo quando a versão sumiu: `Catalogo::atender` devolve `Atendimento::Fallback` com o tema de reserva e mantém a escolha gravada para quando a versão voltar.

## Consequências
Um tema de terceiro entra por `Catalogo::instalar` com manifesto válido e deve passar no relatório de contraste (`bancada_design::contraste::falhas` vazio; `instalar` não verifica sozinho). Uma versão principal nova de uma família não apaga a anterior.
