# Changelog

## Não lançado (2.0.x)

### Novo
- **Barras de rolagem do tema**: o tema agora define `spacing.scroll`; antes valia o padrão flutuante do egui (fino, some quando parado) e o app tinha de forçar barras sólidas. `EstiloDeRolagem { Solida (padrão), Flutuante }`, `ConfigCasca::rolagem(estilo)`, `Pedido::DefinirRolagem(estilo)`, `definir_rolagem(ctx, estilo)` e `Casca::definir_rolagem`; `TemaAtivo::rolagem` / `com_rolagem`, `Medidas::largura_rolagem` (10 px na Densidade padrão, 8 na compacta, 12 na confortável; a Escala é o zoom) e `EstiloDeRolagem::estilo_egui(&Medidas)`. A cor vem da tinta do tema por opacidade de estado (não há token de rolagem no Design System); a alça parada tem contraste >= 3:1 com o trilho nos 10 temas. `Medidas` ganhou o campo `largura_rolagem` (só quem monta `Medidas` por literal precisa acrescentá-lo). O estilo não entra nas `Preferencias`.
- **`legenda_continua_com` / `ConfigLegendaContinua`**: legenda contínua com orientação horizontal ou vertical, cores por tokens, paradas (`Color32`) ou função de cor do conteúdo (Viridis, Plasma…), marcas intermediárias e escala logarítmica. `legenda_continua` segue igual e delega.
- **`Pedido::AbrirGrupoRecolhido { aba, grupo }`** (e `abrir_grupo_recolhido(ctx, aba, grupo)`): abre por código o painel de um grupo recolhido do Ribbon, para capturas; o pedido espera alguns quadros até o grupo aparecer recolhido.
- **Idioma da casca**: `Idioma { PtBr, EnUs }`, `ConfigCasca::idioma` (padrão `PtBr`) e `Textos::en_us()`; as Ações comuns (`editar.*`, `inserir.simbolo`, `arquivo.*`) têm rótulo, dica e motivo em en-US, e o que não tem tradução cai no pt-BR.
- **`CelulaNotebook`: modo moldura e estado `Desatualizada`.**
- **Botão Ω nos campos de texto**: `CelulaNotebook::com_simbolos`, `ConfigMoldura::com_simbolos` e `Campo::com_simbolos` (padrão desligado) põem um botão fixo `simbolo-unicode` na borda direita que abre o seletor de símbolos sem tirar o foco do campo; novos `EventoCelula::InserirSimbolo` (o enum não é `#[non_exhaustive]`), `ConfigMoldura::com_simbolos` (campo novo), `Campo::id_do_texto`, `inserir_na_celula` e `inserir_no_campo_por_id`.
- **`ConfigSeletor::so_com_glifo`** (ligado em `math()`): o seletor Unicode esconde os caracteres que nenhuma fonte carregada no `Context` desenha (U+0606–0608, U+2052, parte do bloco Letterlike), em vez de mostrar quadrado ou hexadecimal.

- **Botão Ω avulso** para um `TextEdit` qualquer do app: `componentes::{botao_de_simbolos(ui, origem), botao_de_simbolos_em(ui, campo, origem), largura_do_botao_de_simbolos(ui)}`. Mesmo desenho do botão dos campos (ícone `simbolo-unicode`, nome e dica Fluent, sem foco por Tab, não tira o foco do campo); o clique abre o seletor `ConfigSeletor::math()` ancorado no campo (em `_em`) ou no botão.
- **Moldura da célula**: `ConfigMoldura::{saida_em_largura_total, recuo, largura_minima}` (e os mesmos em `CelulaNotebook`), `largura_da_margem_celula(ui, e, rotulos)` e os campos novos `saida_em_largura_total`, `recuo` e `largura_minima` em `ConfigMoldura` (quem monta por literal os acrescenta; `ConfigMoldura::new` não muda).
- **Idioma em tempo de execução**: `Pedido::DefinirIdioma(Idioma)`, `definir_idioma(ctx, idioma)` e `Casca::definir_idioma`; refaz os `Textos` preservando os recursos do app, e as Ações comuns e os textos fixos mudam no quadro seguinte. `Pedido` não é `#[non_exhaustive]`: um `match` exaustivo do app precisa de braço novo (ou `_`).

- **math-derive (pontos 1–6)**: `CelulaNotebook::moldura_com_cabecalho(ui, id, cfg, cabecalho, entrada, saida)` (cabeçalho do app acima da caixa da entrada, fora dela) e `ConfigMoldura::sem_caixa_de_entrada(bool)` (a casca não desenha a caixa; o app desenha a própria); `ConfigMoldura::sem_modos_de_teclado()` e `CelulaNotebook::sem_modos_de_teclado()` (a célula não consome `Enter`/`Shift+Enter`/`Ctrl+Enter`/`Esc` nem emite os eventos deles; sobra o foco); `botao_de_simbolos_com(ui, origem, config)` e `botao_de_simbolos_em_com(ui, campo, origem, config)` (as atuais delegam com `ConfigSeletor::math()`), e `config_de_simbolos` em `Campo`, `CelulaNotebook` (`ConfigSeletor`) e `ConfigMoldura` (`&ConfigSeletor`, que mantém `Copy`). `ConfigMoldura` ganhou os campos `config_simbolos`, `sem_modos_de_teclado` e `sem_caixa_de_entrada` (por literal, acrescente `config_simbolos: None, sem_modos_de_teclado: false, sem_caixa_de_entrada: false`; `ConfigMoldura::new` não muda).
- **math-derive (moldura completa, pontos 7–9)**: `ConfigMoldura::margem(f32)` (largura fixa da margem, ignora a medição; também em `CelulaNotebook`); `ConfigMoldura::margem_compacta(bool)` (só a marca `[n]`/`[*]`/`[ ]` e um selo colorido do estado, sem a palavra; nome na dica e no nome acessível; largura da marca, igual em todos os estados); `ConfigMoldura::sem_caixa_de_saida(bool)` (sem fundo, borda nem margem interna na saída, largura exata; `Erro`/`Desatualizada` ficam sinalizadas só pela margem); `largura_da_margem_com(ui, e, &cfg)` e `pintar_margem_celula_com(.., compacta)` (as atuais não mudam). **Corrigido:** com `sem_modos_de_teclado` a margem deixa de entrar na ordem do Tab (`Sense::CLICK`); sem a opção continua focável (`Enter` e `Shift/Ctrl+Enter` agem nela). `ConfigMoldura` ganhou os campos `margem`, `margem_compacta` e `sem_caixa_de_saida` (por literal, acrescente `margem: None, margem_compacta: false, sem_caixa_de_saida: false`; `ConfigMoldura::new` não muda).

### Alterado
- **Moldura e `CelulaNotebook::show`: margem medida, recuo e espaçamento do app.** (1) A margem (gutter) tinha largura fixa de `2 × altura_controle` e cortava "Desatualizada"; agora é a maior palavra de estado de `RotulosCelula` medida com a fonte (mínimo antigo), igual em todos os estados. (2) A célula ganhou recuo interno de `Medidas::inset` entre a borda do cartão e o conteúdo (antes zero); `.recuo(0.0)` devolve o visual antigo. (3) `corpo_entrada` e `corpo_saida` passam a ver o `item_spacing` do `ui` do app (a moldura o zerava por dentro e isso vazava).

### Corrigido
- **Célula 1 pt mais larga que o espaço disponível**: a borda da entrada e a da saída (em `Erro`/`Desatualizada`) eram somadas depois de o conteúdo ser dimensionado; agora entram na conta desde o início e a célula (com borda) tem exatamente a largura disponível (ou `largura_minima`). A caixa da saída reserva a borda também fora desses estados (a cor é transparente).
- **Emojis sem glifo no seletor**: `so_com_glifo` só olhava as famílias proporcional e monoespaçada, mas a grade desenhava só na proporcional, e o filtro ignorava os seletores de variação que o desenho exigia; sobravam chips com o código hexadecimal. Agora filtro e desenho usam a mesma regra: a primeira família (proporcional, monoespaçada, depois qualquer família nomeada instalada, como uma de emoji do app) que cobre o texto inteiro; o item é desenhado nessa família e some se nenhuma cobre.
- **Foco ao usar o botão Ω com editor próprio**: o aperto no Ω tirava o foco de editores que não são o `TextEdit` de `origem` (editor visual com id próprio), e `Esc` não o devolvia. O botão guarda quem tinha o foco antes do aperto, devolve-o no aperto e o seletor o devolve ao fechar (escolha ou `Esc`); `inserir_no_campo_por_id` também respeita esse retorno. `abrir_seletor_unicode` passa a lembrar o widget focado ao abrir.
- **Botão Ω focável por Tab**: o botão usava `Sense::click()`, que no egui é focável (o contrário do documentado); agora usa `Sense::CLICK`, e Tab passa direto.
- **Desabilitado esmaece de novo com Design System**: `disabled_alpha` ficava em 1,0 e rótulo e slider nativos desabilitados eram idênticos aos habilitados; agora é 0,5 e os componentes do DS restauram a opacidade do `Ui` (`sem_esmaecer_de_novo`) para não aplicar o alfa duas vezes.
- **Busca do seletor Unicode**: "raiz" não traz mais ~50 caracteres KIRAT RAI; a aproximação por erro de digitação só considera palavras de 4 letras ou mais.
- **Balão do seletor Unicode** não cobre mais a barra de status: fica na área acima dela e abre para cima da âncora quando não cabe embaixo.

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
