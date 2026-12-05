# ADR-0003 — Densidade em três níveis, com migração das preferências

**Estado:** aceita · **Data:** 2026-12-04

## Contexto
O 1.x tinha `Confortavel` (controles de 32 px) e `Compacta` (24 px). A spec pede Compacta, Padrão e Confortável, com linhas de tabela de 28, 34 e 40 px.

## Decisão
- `Densidade::{Compacta, Padrao, Confortavel}`. O padrão passa a ser `Padrao`, que tem a altura de controle da família (32 px na Bancada).
- O `confortavel` do 1.x equivale ao `Padrao` do 2.0. As `Preferencias` ganham `formato: u32` (constante `FORMATO_DAS_PREFERENCIAS = 2`). Um JSON sem `formato` vem do 1.x e tem `confortavel` traduzido para `padrao` ao ler (`Preferencias::migrar`, idempotente). Isso vale para a persistência da casca e para quem guarda as preferências por conta própria (perfis SQLite do Piano, arquivo do SBF), porque a migração está no `Deserialize`.
- A Ação `DENSIDADE_COMPACTA` continua alternando entre Compacta e Padrão; as Opções mostram os três níveis.

## Consequências
- Código que fazia `match` exaustivo em `Densidade` precisa do braço `Padrao`.
- O Chess-Studio grava a densidade pelo nome `Debug`; ao migrar, traduza `Comfortable` para `Padrao`.
