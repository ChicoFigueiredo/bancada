# Changelog

## 2.0.0 — Design System

Versão principal: o Bancada passa a ser dono da aparência dos apps. Guia de migração em [`docs/migracao-2.0.md`](docs/migracao-2.0.md), decisões em [`docs/adr/`](docs/adr/).

### Novo
- **`bancada-design`**: o Design System com 5 famílias (bancada, bruma, oficina, estudio, alto-contraste) × claro/escuro e tokens em três níveis (primitivo → semântico → componente, misturas em Oklab). Exporta CSS e DTCG 2025.10, traz um relatório de contraste AA/AAA e versionamento de temas com fallback.
- **Catálogo de temas do Design System** na casca (`ConfigCasca::padrao`, tema padrão `bancada-claro`), com modo de compatibilidade para `tokens.json`/`temas.json` 1.x.
- **Fontes por família** embutidas (feature `fontes-embutidas`, padrão) e **163 ícones** em quatro traços que seguem a família.
- **Inventário §6 de componentes** em `componentes::{acoes, entrada, selecao, navegacao, dados, feedback, midia}`, pintado só com tokens por `EstiloDs`. Fichas em `docs/componentes/`.
- **Galeria executável**: `cargo run -p bancada-casca --example galeria`.
- **`bancada-unicode`** e o seletor flutuante de caracteres e emoji (`inserir.simbolo`, Ctrl/Cmd+Shift+Espaço, já registrado na Ação). A casca reexporta `bancada_unicode` e os tipos do seletor; `inserir_no_texto`/`inserir_na_selecao`/`inserir_em_intervalo` inserem em texto fora do quadro; `definir_busca_do_seletor` e `abrir_seletor_unicode_com_busca` preenchem a busca; rótulos longos de itens do app encolhem ou são cortados na célula, e o detalhe mostra o trecho e o nome em vez dos códigos.
- **`bancada-preferencias`**: preferências por GUID v5 com SQLite e IndexedDB.
- **Barra de título própria** (`Moldura::Propria`), menu do sistema e protocolo de fechamento (`pode_fechar`…).
- **Abas fixas da Ribbon** (Arquivo, Início, Inserir, Exibir), vista Arquivo, comandos de edição comuns e gestor de overlays (§7.3).

### Mudou (quebra)
- `Densidade` passa a ter três níveis: `Compacta`, `Padrao` (novo padrão) e `Confortavel`. O `confortavel` 1.x vira `padrao` ao ler `Preferencias` sem `formato`.
- `Preferencias` ganha `formato`, e a migração roda no `Deserialize`.
- `tema_inicial` vazio passa a significar `bancada-claro`, e não o primeiro tema do catálogo.
- Num tema do Design System, a fonte da interface, o traço dos ícones, o lado dos controles da janela e os tempos de dica vêm da família. `fonte_interface` só vale em temas de compatibilidade.
- As abas fixas podem colidir com abas do app chamadas `inicio` ou `exibir` nos KeyTips.
- `Medidas` ganha campos (`respiro_controle`, `vao`, `vao_grupo`, `inset`, `altura_linha`, `largura_foco`, `afastamento_foco`, `borda`, `altura_titulo`, `altura_toolbar`).
- A versão do workspace passa de 0.1.0 para 2.0.0.
