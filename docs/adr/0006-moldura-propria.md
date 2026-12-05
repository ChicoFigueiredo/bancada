# ADR-0006 — Moldura própria da janela por padrão

**Estado:** aceita · **Data:** 2026-12-04

## Decisão
`ConfigCasca.moldura = Moldura::Propria` é o padrão: barra de título do Bancada com menu do app, acesso rápido, abas e controles da janela, menu do sistema (Alt+Espaço) e arraste/maximização por duplo clique. `Moldura::Nativa` continua disponível, para plataformas sem decoração customizada ou por escolha do app. `CapacidadesDaJanela::detectar()` decide o fallback.

O app participa do fechamento pelos métodos `pode_fechar`, `ao_decidir_fechamento`, `documento_aberto` e `tem_alteracoes` de `AppCasca`. Todos têm implementação padrão.

## Consequências
Apps que desenhavam a própria faixa de título devem removê-la. Ao subir, as abas da Ribbon fixas (Arquivo, Início, Inserir, Exibir) podem colidir com abas homônimas do app nos KeyTips: renomeie ou funda.
