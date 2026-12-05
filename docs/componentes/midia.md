# Família Mídia ("Edição e mídia")

Código: `bancada_casca::componentes::midia` (`crates/bancada-casca/src/componentes/midia/`). Galeria: `examples/galeria/midia.rs`. Testes: `tests/componentes_midia.rs`. Pensada para os apps piloto: Math Derive (notebook matemático), Piano-Tutor (partitura e transporte de áudio/MIDI), Chess-Studio (tabuleiro e análise) e Seu-Bolso-Feliz (finanças).

## Regras comuns a toda a família

- **Estado do app, evento atômico.** O app é dono do estado (`&mut T` ou o valor passado por referência); o componente desenha e devolve [`RespostaMidia<E>`] — a `egui::Response` do conjunto mais `evento: Option<E>`. O evento descreve **uma** mudança que o app aplica e empilha no desfazer (a galeria mostra a pilha e `Ctrl+Z`). Quando o componente altera o `&mut` recebido (zoom, posição, andamento), o evento traz também o valor de antes.
- **Gesto contínuo = um passo de desfazer.** Arrastar a régua, a roda do mouse, arrastar no canvas ou no scrubber devolvem vários eventos de andamento (`Alterando`, `FaseDoGesto::Andamento`) e **um só** `Concluido` (`FaseDoGesto::Concluido`), com o valor de antes do gesto. Passos discretos (clique, tecla) devolvem direto o `Concluido`.
- **Tokens.** Só `EstiloDs`: semânticos (`color-canvas`, `color-surface-*`, `color-control-*`, `color-selection-active`, `color-focus`, `color-text-*`, `color-border-*`, `color-danger`, `color-success`, `color-pending`) e os de componente que existem (`cell-bg`, `cell-active-mark`, `cell-output-bg`, `ruler-bg`, `ruler-tick`, `transport-bg`, `progress-track`, `progress-fill`, `scrubber-buffer`, `table-*`, `segmented-*`, `field-*`, `button-*`). Nenhuma cor literal. Fonte mono: `EstiloDs::fonte_mono()`.
- **Medidas.** `altura_controle` (botões, linhas de camada, campos), `altura_linha` (grade), `respiro_controle`, `vao`, `vao_grupo`, `borda`, `largura_foco`, `icone_p`, raios. Nada em pixels fixos.
- **Foco e teclado.** Cada componente é uma parada de Tab (a grade, o alternador, a régua, o canvas e o scrubber trocam a navegação interna por setas); o foco usa o anel da família (`desenhar_foco`) e fica no elemento ativo (o segmento, a célula). Os componentes pedem ao egui para **reter** as teclas que usam (`set_focus_lock_filter`): sem isso, Tab, setas e Esc mudariam o foco antes de o componente vê-las.
- **Símbolos de mídia.** Tocar, pausar, parar, gravar, início, repetir, olho, cadeado, setas e grade são desenhados com formas (`Glifo`), sem fonte nem catálogo. Estado nunca é só cor: `selecionado` põe contorno, o estado da célula é uma palavra, a região de loop tem alças.
- **Desabilitado com motivo.** Um botão desabilitado continua focável (para o motivo ser lido por teclado), não dispara e leva o motivo na dica e no nome acessível ("Gravar (Sem microfone)").
- **i18n.** Todo texto vem do chamador em `Rotulos*` (cada um com `PT_BR`). Tempos em `mm:ss.cc`; números pt-BR na demonstração (vírgula decimal). RTL: o layout herda o do `Ui`; os símbolos de mídia não são espelhados.
- **Preferência opcional.** O app pode guardar por usuário: representação preferida, grade e encaixe ligados, zoom do canvas, andamento padrão, loop ligado. Os componentes não persistem nada.
- **Overflow.** Textos são cortados pelo retângulo do elemento (sem reticências; o texto inteiro está no nome acessível ou na dica); a grade e o scrubber desenham só o que é visível; saídas de célula quebram linha.

---

## Gabarito de célula de notebook (`CelulaNotebook`)

- **Propósito.** Uma célula executável: margem com número e estado, entrada mono editável, saída abaixo e ações da célula.
- **Quando usar.** Notebooks matemáticos e roteiros (Math Derive). Para texto livre, o campo multilinha; para só exibir uma fórmula, texto comum.
- **Anatomia.** Cartão (`cell-bg`, borda `color-border-visual`) com faixa de célula ativa na borda esquerda (`cell-active-mark`); margem (gutter) com `[n]` em mono e a palavra do estado; entrada (`field-bg`, mono, borda `field-border` ou `field-border-focus`); saída (`cell-output-bg`, mono; em erro, texto e borda `color-danger`); barra de ações flutuando na borda superior (executar/interromper, subir, descer, duplicar, excluir).
- **Tokens.** `cell-bg`, `cell-active-mark`, `cell-output-bg`, `field-bg`, `field-bg-readonly`, `field-fg`, `field-border`, `field-border-focus`, `field-placeholder`, `color-text-primary/secondary`, `color-success`, `color-danger`, `color-pending`, `button-*` (ações).
- **Variantes.** Estado `Ociosa | Executando | Ok | Erro | Desatualizada` (`#[non_exhaustive]`; `Desatualizada` = resultado antigo porque uma dependência mudou: borda do cartão, palavra e saída em `color-warning`, saída esmaecida a 60%, texto "desatualizada" em `RotulosCelula::desatualizada`); com ou sem saída; `somente_leitura`; `com_acoes(false)`; `selecionada(true)` para seleção em lote do app.
- **Estados.** Padrão, hover (mostra as ações), foco visível (margem ou entrada), selecionado, somente leitura, carregando (= `Executando`, indicador giratório; sem animação quando `animation_time` é 0), vazio (dica da entrada), sucesso (`Ok`), erro. *Aviso* e *desabilitado* não se aplicam (a execução é do app).
- **Tamanhos.** Largura disponível; margem = 2 × `altura_controle`; entrada de 1 linha cresce com o texto.
- **Teclado e ponteiro.** *Modo comando* (foco na margem): `Enter` edita, `Shift+Enter` executa e avança, `Ctrl+Enter` executa sem avançar, setas movem o foco entre células, clique na margem seleciona. *Modo edição* (foco na entrada): `Esc` volta ao comando, `Shift/Ctrl+Enter` executam (sem inserir linha), `Tab` sai, `Enter` quebra linha, `Ctrl+Z` é o do campo.
- **Foco inicial e retorno.** O app chama `focar_celula(ctx, id)` (modo comando) ou `editar_celula(ctx, id)` (edição), por exemplo na próxima célula depois de `Executar { avancar: true }`. `Esc` devolve o foco à margem da mesma célula.
- **Eventos (`EventoCelula`).** `Executar { avancar }`, `Interromper`, `Duplicar`, `Excluir`, `MoverAcima`, `MoverAbaixo`, `SairDaEdicao`, `EntrouNaEdicao`, `Editada`, `Selecionada`. Um por quadro (prioridade: ação > teclado > edição > seleção). O texto é alterado direto no `&mut String` do app.
- **Acessibilidade.** A margem tem nome "Célula N: estado"; a entrada, nome próprio; erro em texto, borda e palavra; as ações têm nome e dica.
- **Erro/recuperação.** A saída de erro fica visível até a próxima execução; `Interromper` devolve a célula a `Ociosa` (app).
- **Overflow.** Entrada e saída quebram linha; a barra de ações tem largura fixa.
- **API.** `CelulaNotebook::new(("celula", id), &mut c.codigo, RotulosCelula::PT_BR).numero(n).estado(e).saida(s).show(ui)`; `focar_celula`, `editar_celula`.
- **Botão Ω (`com_simbolos(true)`, padrão desligado).** `CelulaNotebook::com_simbolos(bool)` e `ConfigMoldura::com_simbolos(bool)` ligam um botão compacto, sempre visível (não só no hover), no topo da borda direita da entrada, com o ícone `simbolo-unicode`. A entrada perde a largura dele. O clique abre o seletor de símbolos ancorado no quadro da entrada com `origem = id_entrada_celula(id)`, mantém o foco e o cursor do editor (o botão não é focável e devolve o foco que o egui tira no aperto; o seletor restaura a seleção ao fechar) e emite `EventoCelula::InserirSimbolo`. O app consome a escolha: `if let Some(e) = seletor_unicode(ctx) && e.origem == id_entrada_celula(id) { inserir_na_celula(ctx, id, &mut c.codigo, &e.texto) }`. Some com `somente_leitura`. Nome e dica pelo Fluent da casca ("Inserir símbolo (Ctrl+Shift+Espaço)", `Cmd` no macOS; en-US traduzido). **Na moldura** o editor é do app: a **casca desenha o botão** sobre a borda direita do quadro da entrada e **reserva a largura**, de modo que o `corpo_entrada` recebe um `ui` já sem essa largura (use `ui.available_width()`, não um valor fixo) e o editor principal precisa do id de `id_entrada_celula`. `EventoCelula` não é `#[non_exhaustive]`: a variante `InserirSimbolo` só aparece com o botão ligado, mas um `match` exaustivo do app precisa de braço novo (ou `_`).
- **Modo moldura.** Quando o app tem o próprio editor (autocomplete, editor visual) e a saída rica (passos, gráfico): `CelulaNotebook::moldura(ui, id, &ConfigMoldura::new(RotulosCelula::PT_BR).numero(n).estado(e), |ui| Some(editor), Some(|ui: &mut Ui| saida))` (`moldura_sem_saida` quando não há saída). Pinta o mesmo fundo, faixa de célula ativa, margem `[n]`/`[*]`/`[ ]`, estados, ações, foco e teclado dos dois modos (o mesmo código da célula fechada). O editor principal usa `TextEdit::id(id_entrada_celula(id))` para o modo edição valer; a `Response` devolvida alimenta `Editada`, `EntrouNaEdicao` e o anel de foco. A saída vem em quadro `cell-output-bg` (borda de perigo em `Erro`, aviso e esmaecida em `Desatualizada`); `cor_da_saida(&e, estado)` dá a cor do texto. Para montar a célula por conta própria: `largura_da_margem_celula`, `reservar_fundo_celula`, `pintar_fundo_celula` e `pintar_margem_celula` são públicas.
- **Cabeçalho fora da caixa, sem caixa e sem atalhos (2.0.x).** (1) `CelulaNotebook::moldura_com_cabecalho(ui, id, &cfg, |ui| cabecalho, |ui| Some(editor), saida)` desenha o `cabecalho` do app (Modo de Entrada, Formato, Executar…) **acima** da caixa da entrada, na coluna dela, sem fundo nem borda da casca e com o espaçamento do `ui` do app; é o desenho mais simples e dispensa o app de refazer a moldura. Para o app desenhar também a própria caixa, `ConfigMoldura::sem_caixa_de_entrada(true)`: a casca não pinta `field-bg`, borda, margem interna nem anel de foco e o `corpo_entrada` ocupa a coluna inteira (o botão Ω, se ligado, continua no canto superior direito e reserva a largura). As duas se combinam. (2) **Largura exata:** a borda da entrada e a da saída entram na conta desde o início; a largura total da célula (com borda) é a disponível, ou `largura_minima` (`resp.rect.width() <= ui.available_width()`). (3) `ConfigMoldura::sem_modos_de_teclado()` e `CelulaNotebook::sem_modos_de_teclado()` desligam os atalhos da célula (`Enter`, `Shift+Enter`, `Ctrl+Enter`, `Esc`): a tecla não é consumida e `Executar`/`SairDaEdicao`/`EntrouNaEdicao` por teclado não saem; sobra o foco e `Editada`/`Selecionada`. Útil quando o app tem os próprios atalhos (F4/F5/F6). Em `CelulaNotebook::show` a entrada deixa de travar `Esc` e as setas. (4) `config_de_simbolos(..)` escolhe o `ConfigSeletor` do botão Ω (`ConfigMoldura` guarda `&ConfigSeletor`, então continua `Copy`).
- **Margem e saída enxutas (2.0.x).** (1) `ConfigMoldura::margem(pts)` (e `CelulaNotebook::margem`) fixa a largura da margem e vence a medição; `margem_compacta(true)` mostra só a marca (`[n]`, `[*]`, `[ ]`) e, abaixo, um selo na cor do estado (cheio; vazado em `Ociosa`; giratório em `Executando`), sem a palavra: o nome do estado vai na dica ao pairar e no nome acessível, e a largura é a da marca, igual em todos os estados. `largura_da_margem_com(ui, e, &cfg)` devolve a largura conforme a configuração (para quem monta a própria célula; `pintar_margem_celula_com(.., compacta)` pinta). `largura_da_margem_celula` continua medindo a margem padrão. (2) `sem_caixa_de_saida(true)` tira fundo, borda e margem interna da saída (a largura continua exata, a altura cai ~2 × (vão + borda)). Sem a borda colorida, `Erro` e `Desatualizada` são sinalizadas só pela margem (cor do estado); `Desatualizada` mantém o conteúdo esmaecido. (3) A margem é focável (`Sense::click()`) porque `Enter` e `Shift/Ctrl+Enter` agem nela; com `sem_modos_de_teclado` usa `Sense::CLICK` (clique apenas) e sai da ordem do Tab. `ConfigMoldura` ganhou os campos `margem`, `margem_compacta` e `sem_caixa_de_saida` (por literal, acrescente `margem: None, margem_compacta: false, sem_caixa_de_saida: false`).
- **Layout da moldura (2.0.x).** (1) **Margem medida:** a largura da margem é a maior palavra de estado de `RotulosCelula` (medida com a fonte auxiliar, mais o indicador de "executando"), nunca menos que `2 × altura_controle`, e é igual em todos os estados: "Desatualizada" cabe e as células não pulam. `largura_da_margem_celula(ui, &e, &rotulos)` dá o valor a quem monta a célula à mão. (2) **Espaçamento:** `corpo_entrada` e `corpo_saida` veem o `item_spacing` do `ui` do app; o zero é só do layout interno da moldura. (3) **Recuo:** a célula tem recuo interno de `Medidas::inset` (padrão; `ConfigMoldura::recuo(pontos)` ou `CelulaNotebook::recuo`; `0.0` cola o conteúdo na borda como antes). (4) **Largura mínima:** `.largura_minima(pontos)` vale para a célula inteira (margem e recuo incluídos); com menos espaço o `ui` do app deve rolar. (5) **Saída em largura total:** `.saida_em_largura_total(true)` deixa a margem só ao lado da entrada e a saída passa por baixo dela, usando a largura toda; o padrão mantém a saída alinhada à entrada. Os mesmos ajustes existem em `CelulaNotebook::new(..)` (`recuo`, `largura_minima`, `saida_em_largura_total`). `ConfigMoldura` ganhou os campos `saida_em_largura_total`, `recuo` e `largura_minima`.

- **Esmaecimento, vão da margem e `config_de_simbolos` (2.0.x).** (1) `esmaecer_desatualizada(bool)` (em `ConfigMoldura` e `CelulaNotebook`; padrão `true`, opacidade 0,6): com `false` a saída de uma célula `Desatualizada` mantém a opacidade plena, com ou sem caixa de saída, e o aviso do app não perde contraste; borda, margem e palavra do estado seguem. (2) `vao_da_margem(pontos)` (idem; padrão `0.0`, o valor de antes; negativo vale `0.0`) abre espaço entre a margem e a entrada. (3) `config_de_simbolos(..)` agora **também liga o botão Ω** (implica `com_simbolos(true)`; em `Campo`, `com_simbolos()`); `com_simbolos(false)` depois dele desliga (em `Campo`, `com_simbolos_se(false)`). `ConfigMoldura` ganhou os campos `esmaecer_desatualizada` e `vao_da_margem`.

## Alternador de representação (`alternador_de_representacao`, `BuffersPorVista`)

- **Propósito.** Mostrar a mesma informação como Fórmula, Gráfico ou Tabela.
- **Quando usar.** Vistas equivalentes do mesmo dado. Para documentos distintos, use abas.
- **Anatomia.** Grupo segmentado compacto: trilho `segmented-bg`, segmento ativo `segmented-selected-bg` com contorno `button-selected-border`, borda `field-border`.
- **Tokens.** `segmented-bg`, `segmented-selected-bg`, `field-border`, `button-selected-border`, `button-fg`, `button-disabled-fg`, `button-quiet-hover`.
- **Variantes.** Duas ou mais vistas; vista desabilitada com `desabilitada("motivo")`; dica por vista.
- **Estados.** Padrão, hover, foco visível (no segmento ativo), selecionado, desabilitado (por vista). Carregando, vazio, somente leitura, sucesso, aviso e erro não se aplicam.
- **Tamanhos.** Altura `altura_controle`; cada segmento = texto + 2 × `respiro_controle`.
- **Teclado e ponteiro.** Uma parada de Tab; `←/→` (e `↑/↓`) movem **e selecionam**, pulando as desabilitadas; `Home/End` vão às pontas; clique escolhe.
- **Foco inicial e retorno.** O foco fica no grupo; não há camada aberta.
- **Eventos.** `EventoAlternador::Mudou { de, para }`; `atual` já vem atualizado.
- **Acessibilidade.** Grupo de rádio ("Representação: Fórmula"); a vista desabilitada diz o motivo na dica.
- **Buffers preservados.** `BuffersPorVista<T>` guarda um buffer por vista (`buffer_mut`, `de(i)`, `selecionar`): trocar de vista não perde o que foi digitado nas outras.
- **API.** `alternador_de_representacao(ui, "vista", &mut i, &opcoes, "Representação")`; `BuffersPorVista::novo(vec![..])`.

## Grade editável (`GradeEditavel`, `EstadoGrade`, `ColunaGrade`)

- **Propósito.** Uma planilha simples com edição por teclado e validação feita pelo app.
- **Quando usar.** Lançamentos, tabelas de valores, pequenos conjuntos. Para milhares de linhas ordenáveis e filtráveis, a tabela virtualizada da família Dados.
- **Anatomia.** Cabeçalho de colunas e de linhas fixos ao rolar (`table-header-bg`); células (`field-bg`, ou `field-bg-readonly` nas calculadas) com linhas `table-grid`; célula ativa (`table-row-selected` + contorno `color-focus`); triângulo `color-danger` no canto de célula com erro; editor sobre a célula.
- **Tokens.** `field-bg`, `field-bg-readonly`, `field-fg`, `field-border-focus`, `table-header-bg`, `table-grid`, `table-row-selected`, `color-danger`, `color-popup`, `color-text-primary/secondary`.
- **Variantes.** Coluna de texto, numérica (à direita, mono), calculada (`somente_leitura`); grade vazia; erro persistente (`erro` do app) e erro de validação (`EstadoGrade::rejeitar`).
- **Estados.** Padrão, foco visível, selecionado (célula ativa), somente leitura (coluna), vazio, erro. Carregando, sucesso e aviso não se aplicam.
- **Tamanhos.** Linha = `altura_linha`; colunas em múltiplos da altura de linha; `altura_maxima` liga a rolagem interna e só as linhas visíveis são desenhadas.
- **Teclado e ponteiro.** Uma parada de Tab. Setas, `Tab`/`Shift+Tab` (percorrem as células e só entregam o foco nas pontas), `Home/End`, `Ctrl+Home/End`, `PgUp/PgDn` movem; `Enter` ou `F2` edita; digitar começa a edição substituindo o conteúdo; na edição, `Enter` confirma e desce, `Tab`/`Shift+Tab` confirmam e andam de lado, `Esc` cancela, perder o foco confirma; `Delete`/`Backspace` pedem a limpeza. Clique seleciona, duplo clique edita.
- **Foco inicial e retorno.** Depois de confirmar ou cancelar, o foco volta à grade.
- **Eventos (`EventoGrade`).** `Selecionou`, `IniciouEdicao`, `Confirmou { linha, coluna, texto }`, `Cancelou`, `Limpou`. A grade não escreve nos dados: o app valida e aplica; para recusar, `estado.rejeitar(l, c, texto, mensagem)` reabre a edição com o texto digitado e a mensagem junto da célula.
- **Acessibilidade.** A célula ativa é anunciada com grade, linha, coluna e valor (e "somente leitura"); o erro é texto e marca, não só cor.
- **Erro/recuperação.** Valor inválido volta para a edição sem perder o que foi digitado; `Esc` descarta.
- **Overflow.** Texto cortado pela célula; o conteúdo completo está no anúncio da célula ativa.
- **API.** `GradeEditavel::new("g", &colunas, n, RotulosGrade::PT_BR).altura_maxima(240.0).show(ui, &mut estado, &|l, c| valor(l, c), &|l, c| erro(l, c))`.

## Régua de zoom/pan (`regua_de_zoom`, `Vista`, `Vista2D`)

- **Propósito.** Controlar o recorte e o aumento de um conteúdo linear.
- **Quando usar.** Linha do tempo, partitura, eixo. O zoom é do **conteúdo**; a escala da interface (`pixels_per_point`) é outra coisa e nunca é tocada.
- **Anatomia.** Régua (`ruler-bg`, marcas `ruler-tick` em passos 1-2-5 × 10ⁿ com rótulos mono) + controle `[−] [125 %] [+]`.
- **Tokens.** `ruler-bg`, `ruler-tick`, `color-border-visual`, `button-fg`, `button-quiet-hover/pressed`, `button-disabled-fg`.
- **Variantes.** Com ou sem `limites` do conteúdo; `zoom_min`/`zoom_max`; `unidade` ("s", "px").
- **Estados.** Padrão, hover (cursor de mão), pressionado/arrastando, foco visível, desabilitado (`−`/`+` nos limites, com motivo). Os demais não se aplicam.
- **Teclado e ponteiro.** `Ctrl`+roda dá zoom ancorado no ponteiro; arrastar faz pan; com foco, `←/→` panoramam (`Shift` ×5), `+`/`-` ampliam/reduzem (passo ×1,25), `0` volta a 100 %, `Home` vai ao início; o botão do valor volta a 100 %.
- **Eventos.** `EventoRegua::Alterando { vista }` durante o gesto e `Concluido { antes, depois }` uma vez; passos discretos devolvem direto `Concluido`.
- **Estado `Vista`.** `{ deslocamento, zoom }`: o que está na borda esquerda (na unidade do conteúdo) e o fator (1,0 = 100 %). Funções puras: `para_tela`, `para_unidade`, `com_zoom_em` (mantém fixo o que está sob o ponteiro), `percentual`. `Vista2D` acrescenta o deslocamento vertical para o canvas.
- **Acessibilidade.** Controle deslizante com o zoom em %; botões com nome e dica.
- **API.** `regua_de_zoom(ui, "r", &mut vista, &ConfigRegua { base: 40.0, unidade: "s", ..Default::default() }, &RotulosRegua::PT_BR)`.

## Canvas e toolbar de camada (`canvas`, `toolbar_do_canvas`, `lista_de_camadas`)

- **Propósito.** Uma área de desenho com grade e encaixe, e a organização do conteúdo em camadas.
- **Quando usar.** Tabuleiros, diagramas, anotações sobre partitura.
- **Anatomia.** *Canvas*: fundo `color-canvas`, grade adaptativa (linhas fracas e, a cada cinco, fortes, `color-border-visual`), conteúdo do app (callback com `Painter` recortado e `Transformacao` modelo↔tela), faixa do arraste (`color-selection-active`, `color-focus`), marca do ponto que o ponteiro pegaria, cursor de teclado. *Toolbar*: alternadores Grade e Encaixe. *Lista de camadas*: por linha, olho, cadeado, nome, subir e descer.
- **Tokens.** `color-canvas`, `color-border-visual`, `color-focus`, `color-selection-active`, `color-text-primary/secondary/disabled`, `table-row-selected`, `table-row-hover`, `table-grid`, `cell-active-mark`, `field-bg`, `field-border-focus`, `button-*`.
- **Variantes.** Grade ligada/desligada; encaixe ligado/desligado (`ConfigCanvas::encaixar`); camada oculta (nome desabilitado, olho riscado); camada bloqueada (cadeado selecionado).
- **Estados.** Padrão, hover, foco visível, selecionado (camada ativa), desabilitado (subir/descer nas pontas, com motivo), vazio (lista sem camadas). Os demais não se aplicam.
- **Teclado e ponteiro.** *Canvas*: setas movem o cursor um passo da grade (`Shift` ×10); `Espaço` aponta; `Enter` ancora o arraste e `Enter` de novo o conclui; `Esc` cancela; `Ctrl`+setas movem a vista; `+ − 0` dão zoom; mouse: clique aponta, arrastar desenha, botão do meio (ou `Shift`+`Espaço`) faz pan, `Ctrl`+roda dá zoom no ponteiro, roda panorama. *Camadas*: `↑/↓` escolhem, `Alt+↑/↓` reordenam, `Espaço` alterna a visibilidade, `F2` ou duplo clique renomeia (`Enter` confirma, `Esc` cancela).
- **Foco inicial e retorno.** Depois de renomear, o foco volta à linha.
- **Eventos.** `EventoCanvas::{Apontou, Arrasto { de, para, fase }, Cancelou, Vista { antes, depois, fase }}` com pontos **no modelo e já encaixados**; `EventoToolbarCanvas::{Grade(bool), Encaixe(bool)}`; `EventoCamada::{Ativou, Visibilidade, Bloqueio, Renomeou { antes, nome }, Reordenou { de, para }}`. A lista é só leitura: o app aplica o evento (assim cada mudança é um passo de desfazer).
- **Acessibilidade.** O canvas anuncia a posição do cursor; as linhas de camada dizem "oculta" e "bloqueada"; todo botão tem nome e dica.
- **Erro/recuperação.** O app decide o que fazer ao desenhar numa camada bloqueada ou oculta (a galeria avisa e não cria).
- **Overflow.** Nome de camada cortado pela linha; a grade engrossa o passo quando as linhas ficariam coladas.
- **API.** `canvas(ui, "cv", &mut estado, &mut vista2d, &cfg, 280.0, "Quadro", |p, t| desenhar(p, t))`; `toolbar_do_canvas(ui, "tb", &mut cfg, &RotulosToolbarCanvas::PT_BR)`; `lista_de_camadas(ui, "cam", &camadas, ativa, &RotulosCamadas::PT_BR)`.

## Controles de transporte e scrubber (`controles_de_transporte`, `scrubber`)

- **Propósito.** Tocar, pausar, parar, gravar, repetir e ajustar o andamento; e ver e mover a posição, com marcadores e região de loop.
- **Quando usar.** Áudio, MIDI e partitura animada (Piano-Tutor). O app dirige o relógio.
- **Anatomia.** *Transporte* (`transport-bg`): início, tocar/pausar, parar, gravar, repetir; tempo `mm:ss.cc` em mono de largura fixa; "BPM" `[−] valor [+]`. *Scrubber*: trilho (`progress-track`), carregado (`scrubber-buffer`), preenchido (`progress-fill`), região de loop (`color-selection-active` com alças), marcadores (triângulo e rótulo), cabeça de reprodução.
- **Tokens.** `transport-bg`, `progress-track`, `progress-fill`, `scrubber-buffer`, `color-selection-active`, `color-focus`, `color-action-primary-bg`, `field-bg`, `field-border`, `button-*`, `color-danger` (gravar).
- **Variantes.** Gravação disponível, indisponível com motivo, ou ausente (`com_gravacao: false`); com e sem região de loop; com marcadores; janela com zoom (`ConfigScrubber::vista`).
- **Estados.** Padrão, hover, pressionado, foco visível, selecionado (tocando, gravando, loop ligado), desabilitado (gravar indisponível; `−`/`+` do andamento nos limites), carregando (faixa de carregado). Vazio, erro, sucesso e aviso não se aplicam.
- **Semântica dos botões.** *Início* zera a posição e mantém a reprodução. *Parar* para a reprodução e a gravação e volta ao início. *Tocar/pausar* alterna `reproduzindo`.
- **Teclado e ponteiro.** Botões: Tab, `Enter`/`Espaço`. BPM (o valor tem foco): `↑/↓` ±1, `Shift` ou `PgUp/PgDn` ±10, `Home/End` extremos. Scrubber: clique e arraste movem; `←/→` ±1 s, `Shift` ±10 s, `Home/End`, `PgUp/PgDn` entre marcadores, `[` e `]` fixam início e fim do loop, `Delete` o remove; `Shift`+arrastar cria a região e as alças a ajustam.
- **Foco inicial e retorno.** O app põe o foco no botão de tocar ao abrir a peça, se quiser.
- **Eventos.** `EventoTransporte::{Reproducao { tocando }, Parou, Gravacao { gravando }, VoltouAoInicio, Loop { ativo }, Andamento { antes, depois }}`; `EventoScrubber::{Posicao { antes, depois, fase }, Regiao { antes, depois, fase }}`. `formatar_tempo(f64)` produz o texto do tempo.
- **Acessibilidade.** O tempo é um rótulo com nome ("Posição: 01:23.45"); o scrubber é um controle deslizante com o tempo; tocar/pausar troca de nome; o estado ligado é contorno e fundo, não só cor.
- **Erro/recuperação.** Gravar indisponível não dispara e diz o motivo; posições e andamento são limitados aos extremos.
- **Overflow.** Rótulos de marcador são cortados antes do marcador seguinte.
- **API.** `controles_de_transporte(ui, "tr", &mut estado, &ConfigTransporte::default(), &RotulosTransporte::PT_BR)`; `scrubber(ui, "sc", &mut estado.posicao, &mut regiao, &ConfigScrubber { duracao: 90.0, marcadores: &m, ..Default::default() }, &RotulosTransporte::PT_BR)`.

---

## O que ficou de fora

- Digitar o andamento direto (o stepper cobre ±1, ±10 e os extremos; um campo numérico completo está na família Entrada).
- Redimensionar colunas da grade, seleção de intervalos e copiar/colar de blocos (ficam para a tabela virtualizada e para um passo seguinte da grade).
- Pan vertical por teclado dedicado no canvas além de `Ctrl`+setas, e seleção/movimento de objetos (é do app: o canvas devolve gestos, não conhece objetos).
- Coalescer tecla repetida (↑ no BPM, setas do scrubber) em um único passo de desfazer: hoje cada toque é um passo.

## Régua com rótulos do app (`regua_de_zoom_com_rotulos`)

Igual à `regua_de_zoom`, mas o texto de cada marca maior vem de `rotulo(valor, casas)`: porcentagem (`|u, _| format!("{:.0} %", u * 100.0)`), tempo em mm:ss, notas musicais. A `regua_de_zoom` é esta função com o formato linear `valor unidade`.
