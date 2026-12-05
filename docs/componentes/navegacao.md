# Navegação e workspace + Overlays (família `navegacao`)

Código: `crates/bancada-casca/src/componentes/navegacao/`. Página da galeria: `examples/galeria/navegacao.rs`.
Testes: `tests/componentes_navegacao.rs`. Todo componente é imediato (o app é dono do estado), pinta só com
`EstiloDs` (nenhuma cor literal) e usa as medidas da Densidade em vigor.

**Já existem na casca e não foram reescritos:** paleta de comandos (`crate::paleta`), dock (`egui_tiles`, na
casca), abas de documento (`componentes::abas`), árvore com arraste (`componentes::ordem::linha_de_arvore`),
popover (`componentes::popover`), seletor Unicode (`componentes::seletor_unicode`), diálogo de confirmação e
janela de ferramentas (`componentes::janelas`), gestor de overlays e dica (`crate::overlays`, §7.3).

Convenção de teclado dos compostos: **uma parada de Tab** (o item ativo) e setas dentro do grupo ("roving"). O
componente trava as setas no widget com foco (`set_focus_lock_filter`) para o egui não mover o foco. O foco
visível é sempre o anel de `EstiloDs::desenhar_foco`.

Legenda de estados: `S` aplicável, `N` não se aplica (e por quê, quando não é óbvio).

---

## Abas de conteúdo

- **Propósito:** alternar entre painéis irmãos do mesmo contexto.
- **Quando usar:** poucas visões do mesmo objeto. Documentos abertos usam `componentes::abas`; mais de ~7 destinos pedem lista de navegação.
- **Anatomia:** barra com borda inferior; abas de texto; indicador de 2 de altura sob a ativa; botão "Mais" (texto + seta) quando falta largura.
- **Tokens:** `tab-fg`, `tab-active-fg`, `tab-indicator`, `button-quiet-hover`, `button-disabled-fg`, `color-border-visual`, `menu-bg`/`menu-item-hover` (menu do overflow).
- **Variantes:** padrão; com abas desabilitadas (`OpcoesDeAbas::desabilitadas`); com overflow.
- **Estados:** default S; hover S; pressed S; focus visible S; selected S (aba ativa); disabled S (por aba, motivo no menu "Mais"); readonly N; loading N (o conteúdo do painel mostra o carregamento); empty S (lista vazia não desenha abas); success/warning/error N.
- **Tamanhos:** altura = `altura_controle`; largura do texto + 2 × `respiro_controle`.
- **Ponteiro/teclado:** clique seleciona; ←/→ trocam (seleção segue o foco; trocados em RTL), Home/End; Enter/Espaço selecionam a aba com foco; no "Mais", clique ou ↓ abrem o menu.
- **Foco inicial/retorno:** Tab entra na aba ativa; o foco fica na aba escolhida (também a vinda do menu).
- **Eventos:** `Response::changed()` quando `ativa` mudou.
- **Acessibilidade:** `SelectableLabel` com `selected`; rótulos do chamador.
- **i18n:** rótulos, "Mais" e o motivo de desabilitada vêm do chamador (`OpcoesDeAbas`).
- **Erro/recuperação:** índice fora do intervalo é limitado; `aba_restaurada(salva, total)` valida a preferência salva.
- **Overflow:** abas que não cabem vão ao menu "Mais"; a ativa nunca sai da barra.
- **Preferência:** a última aba é um `usize` do app (`aba_restaurada`).
- **API:** `abas_de_conteudo(ui, &mut self.aba, &["Resumo","Atividade"])`; `abas_de_conteudo_com(ui, salt, &mut aba, rotulos, OpcoesDeAbas{..})`.

## Árvore simples

- **Propósito:** navegar uma hierarquia por teclado, sem arraste.
- **Quando usar:** pastas, seções. Para reordenar use `linha_de_arvore`.
- **Anatomia:** linhas de `altura_linha`, recuo por nível, seta (▸/▾), rótulo.
- **Tokens:** `option-hover`, `option-selected`, `color-text-primary`, `color-text-secondary`, `color-focus`.
- **Variantes:** padrão; vazia; nó com rótulo longo (a linha corta pelo clip).
- **Estados:** default, hover, pressed, focus, selected S; disabled N (nós desabilitados não existem na API; filtre os dados); readonly N; loading N; empty S; demais N.
- **Teclado:** ↓/↑ movem; → abre ou entra no primeiro filho; ← fecha ou volta ao pai; Home/End; Enter/Espaço = `Ativou`.
- **Ponteiro:** clique seleciona; clique na seta ou duplo clique abre/fecha.
- **Eventos:** `EventoDaArvore::{Selecionou, Expandiu, Recolheu, Ativou}`; o estado (`EstadoDaArvore`: abertos e selecionado) é do app.
- **Acessibilidade:** `SelectableLabel` com selected. (O egui não expõe `level`/`expanded`; limitação registrada.)
- **i18n:** rótulos dos dados. **Erro:** selecionado inexistente cai no primeiro nó. **Overflow:** sem rolagem própria: ponha num `ScrollArea`.
- **API:** `arvore_simples(ui, "pastas", &nos, &mut self.arvore)`.

## Accordion

- **Propósito:** seções recolhíveis em painéis longos.
- **Anatomia:** cabeçalho de `altura_controle` (seta + título) e corpo indentado; linha divisória por seção.
- **Tokens:** `button-quiet-hover`, `color-border-visual`, `color-text-primary`, `color-text-secondary`, `color-focus`.
- **Variantes:** `ModoDoAccordion::Uma` (abrir fecha as outras) e `Varias`.
- **Estados:** default, hover, pressed, focus, selected (= aberta) S; disabled N; readonly N; loading N (o corpo decide); empty S (sem seções, nada desenha).
- **Teclado:** Tab entre cabeçalhos; ↑/↓, Home/End também; Enter/Espaço alternam. **Ponteiro:** clique alterna.
- **Eventos:** devolve o índice que alternou; as flags `Vec<bool>` são do app (redimensionadas).
- **Acessibilidade:** `CollapsingHeader` com `selected` = aberto. **i18n:** títulos do chamador.
- **API:** `accordion(ui, "filtros", ModoDoAccordion::Uma, &mut abertas, &["Data","Tipo"], |ui, i| ..)`.

## Lista de navegação

- **Propósito:** menu vertical de seções com ícone, contagem e item ativo.
- **Anatomia:** linha de `altura_controle`: marca de 3 de largura no ativo, ícone (glifo do chamador), rótulo truncado, contagem à direita.
- **Tokens:** `nav-current-bg`, `nav-current-mark`, `option-hover`, `button-disabled-fg`, `color-text-secondary`.
- **Variantes:** com ícone; com contagem; desabilitado com motivo (dica e rótulo acessível); rótulo longo (truncado com reticências).
- **Estados:** todos de composto S, exceto loading N e readonly N.
- **Teclado:** uma parada de Tab; ↑/↓ (pulam desabilitados), Home/End; Enter/Espaço/clique ativam.
- **Eventos:** `changed()` e `ativo: &mut usize`. **Erro:** índice fora é limitado; lista vazia não desenha.
- **Acessibilidade:** `SelectableLabel` com selected e contagem no rótulo. **i18n:** do chamador.
- **API:** `lista_de_navegacao(ui, "secoes", &mut self.secao, &itens)`; `ItemDeNavegacao::novo("Entrada").icone("✉").contagem(12)`.

## Menu contextual e menu aninhado

- **Propósito:** ações do objeto sob o ponteiro/foco (contextual) e grupos de ações com submenus (aninhado).
- **Quando usar:** atalho para ações que também existem em menus e barras; nunca a única via. Até dois níveis de submenu.
- **Anatomia:** camada por nível (`Order::Foreground`) com sombra de família (`sombra_popup`), linhas de `altura_linha`, coluna de marca, rótulo, atalho, seta de submenu; separadores e títulos.
- **Tokens:** `menu-bg`, `menu-item-hover`, `menu-shortcut`, `color-danger`, `button-disabled-fg`, `color-border-visual`, `color-focus`; botão do aninhado: `button-secondary-bg`, `button-secondary-border`, `button-quiet-*`, `button-fg`.
- **Variantes:** ação, marcada, destrutiva, desabilitada (com motivo), submenu, título, separador.
- **Estados:** default, hover, focus (item destacado com anel), disabled S (navegável por teclado; não aciona; motivo na dica e no rótulo acessível), pressed S (botão do aninhado); selected = marcado S; readonly/loading/empty/success/warning N (menu sem itens desenha só a moldura).
- **Posição:** nível 0 vira para a esquerda/para cima junto à borda e se ajusta à tela; submenu abre à direita da linha-mãe e, sem espaço, à esquerda; sempre dentro de `content_rect`.
- **Teclado** (a camada superior captura): ↑/↓, Home/End; → abre e entra no submenu; ← fecha o submenu; Enter/Espaço aciona; Esc fecha o submenu e, no nível 0, o menu; Tab fecha. Abrir: botão secundário ou Shift+F10 (contextual); Enter/Espaço/↓ no botão (aninhado).
- **Ponteiro:** hover destaca e abre submenus; clique aciona; clique fora fecha sem tomar o foco; clicar no botão com o menu aberto fecha sem reabrir.
- **Foco inicial/retorno:** por teclado o primeiro item vem destacado; ao fechar por Esc/ação o foco volta ao acionador (`overlays::fechar`).
- **Overlays:** `Camada::Menu` no gestor (a dica não abre por baixo; Esc só vai ao menu quando é a camada superior).
- **Eventos:** `Option<String>` com o `id` da ação.
- **Acessibilidade:** itens como `Button` com rótulo (e motivo). Limitação: o egui não expõe `haspopup`/`expanded`.
- **i18n/Preferência:** tudo do chamador; sem preferência. **Erro:** itens vazios não quebram.
- **API:** `menu_contextual(ui, &resp, &mut estado, &itens)`, `menu_aninhado(ui, "Arquivo", &mut estado, &itens)`, `mostrar_menu(ctx, id, &mut estado, &itens)`; `ItemDeMenu::acao(id, rotulo).atalho("Ctrl+C").desabilitado("motivo")`, `ItemDeMenu::submenu(..)`.

## Split panes

- **Propósito:** dois painéis com divisor ajustável.
- **Anatomia:** divisor de `vao_grupo` de espessura com linha de `borda`; ativa (hover/arrasto/foco) vira linha de 2 em `splitter-active`.
- **Tokens:** `splitter-bg`, `splitter-active`, `color-focus`.
- **Variantes:** `EixoDoSplit::Horizontal` e `Vertical`; `minimo` (mínimo semântico por painel); `padrao` (fração do duplo clique).
- **Estados:** default, hover, pressed (arrasto), focus S; selected/disabled/readonly/loading/empty N.
- **Teclado:** Tab foca o divisor; setas do eixo movem 2% (Shift: 10%); Home/End vão aos mínimos. **Ponteiro:** arrastar; duplo clique restaura `padrao`; cursor de redimensionar.
- **Eventos:** fração `&mut f32` (0 a 1) e a `Response` do divisor. O app persiste a fração.
- **Acessibilidade:** `Slider` com o valor em % e o nome do chamador. **i18n:** `rotulo`.
- **Erro:** fração NaN volta ao padrão; espaço menor que 2 × mínimo centraliza em 50%.
- **Overflow:** conteúdo dos painéis é recortado (clip) na área do painel; altura ilimitada usa `altura_reserva`.
- **API:** `split_panes(ui, "mestre", &mut self.fracao, OpcoesDoSplit::default(), |ui| lista(ui), |ui| detalhe(ui))`.

## Inspetor

- **Propósito:** propriedades em pares rótulo/valor, por seção recolhível.
- **Anatomia:** cabeçalho de seção (o mesmo do accordion) + `egui::Grid` de duas colunas.
- **Tokens:** `field-label`, `color-text-primary`, `color-text-secondary`, `button-quiet-hover`, `color-focus`.
- **Variantes:** valor curto; longo (truncado com dica do valor inteiro); vazio (texto suave do chamador); valor customizado via `linha_do_inspetor`.
- **Estados:** default, hover, focus (cabeçalho), selected (aberta), readonly S (é a natureza do texto); empty S; disabled/loading/success/warning/error N (o valor customizado pode pintá-los).
- **Teclado:** Tab, Enter/Espaço no cabeçalho. **Eventos:** `Response` do cabeçalho; a flag `aberta` é do app.
- **Acessibilidade:** `CollapsingHeader`. **i18n:** do chamador.
- **API:** `secao_do_inspetor(ui, "geral", "Geral", &mut aberta, |ui| par_do_inspetor(ui, "Nome", "Ana", "—"))`.

## Painel flutuante

- **Propósito:** painel não modal que o usuário posiciona.
- **Quando usar:** ferramentas auxiliares; para o padrão de janela de ferramentas use `janela_de_ferramentas`.
- **Anatomia:** moldura `float-bg` com sombra de família, barra (`dock-header-bg`) com título e botão ×, corpo com `inset`.
- **Tokens:** `float-bg`, `dock-header-bg`, `button-quiet-hover`, `color-text-primary`, `color-text-secondary`, `color-border-functional`, `color-focus`.
- **Estados:** default, hover, pressed (arrasto), focus S; demais N.
- **Teclado:** barra com foco: Alt+setas movem 8 (Shift: 32); Esc com o foco dentro fecha. **Ponteiro:** arrasto pela barra; × fecha. A posição é limitada à tela.
- **Foco retorno:** `EstadoDoPainel::abrir(ctx)` guarda o foco; ao fechar ele volta.
- **Eventos:** `(Option<R>, Option<EventoDoPainel::Fechou>)`; `EstadoDoPainel{aberto,pos}` é do app (persista a posição).
- **Acessibilidade:** barra e × como `Button`. **i18n:** título e rótulo do ×.
- **API:** `painel_flutuante(ctx, id, "Cores", "Fechar", 240.0, &mut self.painel, |ui| ..)`.

## Dica rica

- **Propósito:** título, uma ou duas frases e atalho junto de um controle.
- **Anatomia/Tokens:** a dica de `crate::overlays` (`tooltip-rich-bg`, `tooltip-rich-fg`).
- **Comportamento:** §7.3 (550 ms hover, 300 ms foco, 150 ms troca, 120 ms para fechar, Esc sem mover o foco, 32 em, flip na borda). Desabilitado com motivo: use `overlays::dica` com `ConteudoDica::motivo(Tom, ..)`.
- **Estados:** default/hover/focus S; disabled S (motivo); demais N. **Acessibilidade:** sem foco e sem armadilha; nome e descrição ficam no controle.
- **API:** `dica_rica(ui.button("Salvar"), "Salvar", "Grava o arquivo.", Some("Ctrl+S"))`.

## Diálogo de progresso

- **Propósito:** acompanhar uma operação demorada que bloqueia o contexto.
- **Anatomia:** modal (véu `color-scrim`) com título, mensagem, barra (`progress-track`/`progress-fill`), percentual e Cancelar.
- **Variantes:** determinado (fração); indeterminado (segmento em movimento, parado com `reduzir_movimento`); não cancelável.
- **Estados:** default, loading (a natureza), focus S; disabled N; success/error: o app fecha e usa toast/banner.
- **Teclado:** foco inicial no Cancelar; Esc cancela (só se cancelável). **Foco retorno:** ao fechar (cancelar ou `aberto=false`) volta ao acionador.
- **Eventos:** `Some(EventoDeProgresso::Cancelado)` (já fechou). **Overlay:** `Camada::Modal`; cancelável é gerenciado (Esc pelo gestor), não cancelável só é refletido (Esc ignorado).
- **Acessibilidade:** `ProgressIndicator` com título e percentual; a mensagem muda sem roubar o foco. **i18n:** todos os textos do chamador.
- **API:** `dialogo_de_progresso(ctx, id, &mut self.aberto, &DialogoDeProgresso{..})`.

## Folha lateral

- **Propósito:** painel que desliza da borda sobre o conteúdo, para tarefas secundárias.
- **Anatomia:** véu `color-scrim` (esmaece com a animação), moldura `sheet-bg` de altura total, título + botão Fechar, conteúdo.
- **Variantes:** `LadoDaFolha::{Direita, Esquerda}`; largura do chamador; com diálogo empilhado.
- **Estados:** default, focus S; demais N. **Animação:** `animation_time` do egui (0 = instantânea; movimento reduzido).
- **Teclado:** ao abrir, foco no Fechar e o Tab fica na folha (camada modal do egui); Esc, clique no véu e Fechar fecham. **Foco retorno:** ao `acionador` (padrão: o foco da abertura).
- **Overlay:** `Camada::Modal` gerenciada: Esc vai à camada superior (um diálogo empilhado fecha primeiro).
- **Eventos:** `aberta: &mut bool`; devolve o retorno do conteúdo.
- **Acessibilidade:** modal com título como primeiro rótulo. **Limitação:** não há animação de saída (ao fechar some).
- **API:** `folha_lateral(ctx, &FolhaLateral{id, titulo, rotulo_fechar, lado, largura, acionador}, &mut aberta, |ui| ..)`.

---

## Existentes (citados)

| Componente | Onde | Observação |
|---|---|---|
| Paleta de comandos | `crate::paleta` | Refletida no gestor como `Modal`. |
| Dock | casca (`PainelDock`, `egui_tiles`) | Alternativa por teclado: menus de exibição. |
| Abas de documento | `componentes::abas` | |
| Árvore com arraste | `componentes::ordem::linha_de_arvore` | Demonstrada na galeria. |
| Popover | `componentes::popover` | Demonstrado. |
| Seletor Unicode | `componentes::seletor_unicode` | §7.1. Atalho Ctrl/Cmd+Shift+Espaço na Ação `inserir.simbolo`; `inserir_no_texto`/`inserir_na_selecao` para texto fora do quadro; `definir_busca_do_seletor`; tipos reexportados (`bancada_casca::bancada_unicode`). `ConfigSeletor::so_com_glifo` (ligado em `math()`) esconde caracteres sem glifo nas fontes do `Context` (a mesma regra do desenho: proporcional, monoespaçada e qualquer família nomeada, como uma de emoji do app, que cubra o texto inteiro; a célula é desenhada nessa família e some se nenhuma cobre, nunca vira chip com código; também esconde emojis de sequência que o egui não monta, como bandeiras, ZWJ, tons de pele e keycaps, deixando só o emoji base; `emoji_primeiro()` também a liga). Com a feature `fontes-de-simbolos` (padrão) as fontes Noto de reserva cobrem quase todos os emojis (até o Unicode 15.1), a Matemática, as Setas e os símbolos tipo letra (℘ ℃ Å ™, índices ₐ e ⁿ, pela Noto Sans, a quinta reserva); a busca só tolera erro de digitação em palavra que ainda não existe no índice ("raiz" não vira "rain"); ao fechar (escolha ou `Esc`) o foco volta a quem o tinha ao abrir (um editor do app com id próprio), senão à `origem`; o balão fica acima da barra de status (a casca informa o limite a cada quadro) e abre para cima da âncora quando não cabe embaixo. |
| Diálogo de confirmação | `componentes::DialogoDeConfirmacao` | Demonstrado empilhado sobre a folha. |
| Janela de ferramentas | `componentes::janela_de_ferramentas` | Demonstrada. |
| Tooltip simples | `crate::overlays::dica` | |
