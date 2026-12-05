# ADR-0007 — Preferências por GUID (SQLite e IndexedDB)

**Estado:** aceita, com adoção incremental · **Data:** 2026-12-04

## Decisão
- O crate `bancada-preferencias` declara cada preferência com um GUID v5 estável (`Declaracao<T>`), escopo (máquina, usuário, documento) e validação. O `RegistroDePreferencias` reúne as declarações. `Preferencias` faz CAS por versão. Os armazenamentos são `ArmazenamentoSqlite` (tabela `ui_preferencia`) no desktop e `ArmazenamentoIndexedDb` no wasm. A sincronização usa `Persistente<A>`, com snapshot exportável e importável.
- `MapaDeLegado::casca()` lê o JSON de `Preferencias` 1.x e grava nos GUIDs `casca::*`.
- No 2.0.0 a casca **continua gravando** o JSON de `Preferencias` (formato 2, ADR-0003). O crate novo é a camada recomendada para preferências do app e substituirá a persistência da casca numa versão 2.x, sem quebra, porque o mapa de legado já existe.

## Consequências
Apps com preferências próprias em SQLite (Piano, Chess) podem migrar já para declarações com GUID. A casca vai adotar o crate sem exigir nada do app.
