# Bancada

Peças compartilhadas entre o Chess Studio e o Seu Bolso Feliz desktop (ADR-018 do SBF):
shell egui sem Bevy, segredos, rede e armazenamento SQLite. Licença MIT OR Apache-2.0,
identificadores em português.

| Crate | O que é |
|---|---|
| `bancada-armazem` | SQLite: PRAGMAs, escada de migrações por `user_version`, transação curta, tabela só de acréscimo, cópia pela API de backup |
| `bancada-segredos` | Keyring do sistema operacional, com fallback em arquivo cifrado por senha-mestra |
| `bancada-casca` | Shell eframe: Ribbon, Ações, Paleta, KeyTips, navegação relacional (histórico, trilha, link de item, painéis flutuantes), dock, barra de status, temas por tokens, i18n Fluent e ícones plugáveis (ver `crates/bancada-casca/README.md`) |
| `bancada-design` | Design System 2.0: 5 famílias × claro/escuro, tokens em 3 níveis, exportação CSS/DTCG, contraste e versionamento de temas |
| `bancada-preferencias` | Preferências por GUID v5 (escopo, validação, CAS), em SQLite no desktop e IndexedDB no web |
| `bancada-unicode` | Índice Unicode/emoji embutido e busca do seletor flutuante de caracteres |
| `bancada-rede` | Portão de rede síncrono (ureq em threads): catálogo HTTPS, autorização vinda de um `Segredo` e nunca em `Debug`/log, limites e backoff, cache SQLite com `ETag` e pedido condicional, estado da rede, OAuth2 com PKCE por loopback e servidor falso para testes (feature `testes`) |

**Bancada 2.0** traz o Design System completo: veja o [guia de implementação e migração](docs/migracao-2.0.md), as [ADRs](docs/adr/), as [fichas de componentes](docs/componentes/), a [galeria](docs/galeria.md) (`cargo run -p bancada-casca --example galeria`) e o [CHANGELOG](CHANGELOG.md).
