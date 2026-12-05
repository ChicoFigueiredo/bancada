# Família Seleção e sequência

Inventário §6: select, combobox editável, multi-select, autocomplete, listbox, chip de filtro,
toggle de grupo, escolha de dispositivo, stepper e paginação. Código em
`crates/bancada-casca/src/componentes/selecao/`, uso em `bancada_casca::componentes::selecao`;
galeria em `examples/galeria/selecao.rs`; testes em `tests/componentes_selecao.rs`.

## Contratos comuns

**Opções com identidade estável.** `Opcao<Id> { id, rotulo, desabilitada_com_motivo, icone }`,
`Id: Clone + PartialEq + Hash` (GUID, chave). O app guarda o `id`, nunca a posição nem o rótulo.
`icone` é texto (glifo ou emoji) do chamador.

**Opção removida (spec §6: "combo com GUID, opções removidas, rótulo persistente").** Se o valor
guardado não existe mais nas opções, o componente: (1) mostra o **rótulo persistido** (o que o app
passou em `rotulo_persistido`/`rotulos_persistidos`; sem ele, "(sem rótulo)") marcado com o texto
"removida" em `color-warning` (texto + cor, e borda de aviso nos chips e botões); (2) devolve
`EventoSelecao::Removida(id)` **uma vez por valor** (voltar a existir e sumir de novo avisa outra
vez); (3) **não altera o valor** — só uma escolha explícita do usuário o troca; (4) permite
desmarcar/remover a entrada removida em seleções múltiplas.

**Rótulo persistente.** O rótulo do campo fica sempre visível acima dele (`.rotulo(..)`); nunca é só
placeholder. `.rotulo_oculto()` o esconde da tela mas o mantém como nome acessível.

**Eventos.** `RespostaSelecao { resposta, eventos }`; `resposta.changed()` quando a escolha mudou.
Eventos: `Escolhida`, `Limpa`, `Marcada`, `Desmarcada`, `Removida`, `ValorLivre`, `Consultar`,
`Ativada` (cada ficha diz quais emite).

**Busca por digitação e debounce.** Select, multi-select e listbox buscam pelo início do rótulo
(sem acento nem caixa). A busca só se aplica `bancada_design::fonte_embutida().interacao.busca_debounce_ms`
(120 ms) depois da última tecla, e recomeça do zero após 1 s sem digitar; letra repetida circula. O
autocomplete usa o mesmo debounce para emitir `Consultar`.

**Textos.** `TextosSelecao` (padrão pt-BR, `.textos(&t)` para traduzir): "removida", "Nenhum
resultado", "Carregando…", "atual", "indisponível", "Anterior", "Próxima"…

**Comuns dos campos.** `.rotulo`, `.rotulo_oculto`, `.placeholder`, `.ajuda`, `.erro(msg)`
(borda `field-border-error` + "⚠ mensagem": não só cor), `.desabilitado(motivo)` (dica ao pairar),
`.somente_leitura`, `.largura`, `.linhas_visiveis`, `.textos`.

**Popup.** `egui::Area` em `Order::Foreground`, abaixo do campo (ou acima, se não couber), com a
largura do campo, rolagem acima de `linhas_visiveis` e sombra só nas famílias com elevação. O foco
fica **no campo** (a linha ativa é indicada por contorno `option-active-outline`). Fecha com Esc, com
clique fora e quando o foco sai por outro meio; clicar numa linha devolve o foco ao campo.

**Foco inicial e retorno.** Nenhum componente rouba foco ao aparecer. Abrir um popup mantém o foco
no campo; fechar (Esc, escolha) o deixa no campo. A linha ativa ao abrir é a do valor atual (ou a
primeira habilitada).

**Overflow.** Rótulos longos truncam com "…" (dica com o texto completo nos chips e etapas);
listas longas rolam; chips em excesso viram "+N" depois de 3 linhas; nomes de etapa truncam.

**Preferência opcional.** Estes componentes não persistem nada. Para combos que são preferência
(spec §8), o app guarda `id` + rótulo persistido e passa de volta; ao receber `Removida`, resolve o
padrão e avisa se afetar o fluxo, sem sobrescrever o valor até alteração explícita.

---

## Select

- **Propósito:** escolher uma opção de uma lista fechada em popup.
- **Quando usar:** 4 a ~15 opções conhecidas e pouco espaço. Menos de 4: segmentado ou rádio. Muitas
  ou buscáveis: combobox.
- **Anatomia:** rótulo · campo (ícone + texto + [limpar] + chevron) · popup de linhas · ajuda/erro.
- **Tokens:** `field-bg`, `field-bg-readonly`, `field-border`, `field-border-focus`,
  `field-border-error`, `field-fg`, `field-placeholder`, `field-label`, `field-help`, `menu-bg`,
  `option-hover`, `option-selected`, `option-active-outline`, `color-warning`, `button-disabled-fg`.
- **Variantes:** padrão; limpável; opções com ícone; opção desabilitada com motivo; valor removido.
- **Estados:** padrão ✔, hover ✔, foco visível ✔ (anel `desenhar_foco`), aberto ✔, selecionado ✔
  (linha com ✓), desabilitado ✔ (com motivo), somente leitura ✔, vazio ✔ (placeholder), aviso ✔
  (opção removida), erro ✔, carregando ✘ (não se aplica; use o autocomplete), sucesso ✘.
- **Tamanhos:** altura `altura_controle` da Densidade; largura `altura_controle × 8` ou `.largura`.
- **Teclado/ponteiro:** Tab/Shift+Tab; Enter, Espaço, ↑, ↓ abrem; ↑/↓/Home/End/PgUp/PgDn movem a ativa
  pulando desabilitadas; Enter/Espaço aceitam; Esc fecha; digitar busca; Backspace limpa (se
  limpável). Clique abre/fecha; clique no X limpa; clique fora fecha.
- **Eventos:** `Escolhida(id)`, `Limpa`, `Removida(id)`.
- **Acessibilidade:** `widget_info` ComboBox, rótulo + valor ("Verde"; "Antiga (removida)");
  desabilitadas com motivo.
- **i18n:** tudo do chamador; `TextosSelecao::{selecionar, removida, sem_resultados}`.
- **Erro/recuperação:** sem opções → popup "Nenhum resultado"; valor removido → ver contratos.
- **Exemplo:**
  ```rust
  let r = Select::new("cor", &opcoes, &mut app.cor_id)
      .rotulo("Cor").rotulo_persistido(&app.cor_rotulo).mostrar(ui);
  if let Some(id) = r.escolhida() { app.cor_rotulo = rotulo_de(id); }
  ```

## Combobox editável

- **Propósito:** campo em que se digita para filtrar; Enter aceita; valor livre opcional.
- **Quando usar:** listas longas ou conhecidas pelo nome. Texto sem lista: campo simples. Sugestões
  remotas: autocomplete.
- **Anatomia:** rótulo · campo de texto + [marca "removida"] + chevron · popup filtrado.
- **Tokens:** os do select (campo, `menu-bg`, `option-*`).
- **Variantes:** só opções; `.valor_livre(true)`; `.limpavel(true)`; valor removido.
- **Estados:** como o select; carregando ✘; somente leitura ✔ (campo não editável).
- **Teclado:** digitar abre e filtra (começam-por vêm antes, depois contém); ↑/↓ movem a ativa; Enter
  aceita a ativa (sem ativa: texto exato → opção; senão, com valor livre, `ValorLivre`); Esc fecha,
  Esc de novo desfaz a edição; sair do campo confirma o exato / o livre / restaura o rótulo. Sem
  valor livre, a primeira habilitada já vem ativa (Enter aceita); com valor livre, só a de texto
  exato (Enter sem escolher usa o texto). Home/End/Espaço/Backspace são da edição de texto.
- **Eventos:** `Escolhida(id)`, `ValorLivre(texto)` (o `valor` fica `None`), `Limpa`, `Removida(id)`.
- **Acessibilidade:** `widget_info` ComboBox com o texto atual.
- **Erro/recuperação:** nenhum resultado → linha "Nenhum resultado" (ou "Usar «texto»" com valor livre).
- **Exemplo:** `Combobox::new("pais", &paises, &mut app.texto, &mut app.pais_id).valor_livre(true).mostrar(ui);`

## Multi-select

- **Propósito:** escolher várias opções; valores como chips removíveis, lista com caixas.
- **Quando usar:** etiquetas, destinatários. Poucas fixas: caixas de seleção.
- **Anatomia:** rótulo · campo (chips com × + chevron, até 3 linhas e "+N") · popup com caixas.
- **Tokens:** campo, `chip-bg`, `chip-border`, `check-bg`, `check-border`, `check-on-bg`,
  `check-on-fg`, `menu-bg`, `option-hover`, `option-active-outline`, `color-warning`.
- **Variantes:** chips; excesso "+N"; chip de opção removida (borda e texto "removida" em aviso).
- **Estados:** como o select; selecionado = chip + caixa marcada.
- **Teclado:** Enter/Espaço/↑/↓ abrem; ↑/↓/Home/End/PgUp/PgDn movem a ativa; Espaço/Enter alternam a
  ativa **sem fechar**; Backspace remove o último chip; Esc fecha. Mouse: clique na linha alterna;
  clique no × remove.
- **Eventos:** `Marcada(id)`, `Desmarcada(id)` (inclui remover chip), `Removida(id)`.
- **Acessibilidade:** `widget_info` ComboBox com os valores separados por vírgula; linhas Checkbox.
- **Overflow:** rótulo do chip trunca; mais de 3 linhas → "+N".
- **Exemplo:** `MultiSelect::new("tags", &tags, &mut app.ids).rotulos_persistidos(&app.rotulos).mostrar(ui);`

## Autocomplete

- **Propósito:** campo de texto com as sugestões que o app entrega e o estado `carregando`.
- **Quando usar:** sugestões de busca (rede, índice). O componente não filtra nem busca.
- **Anatomia:** rótulo · campo de texto [+ indicador giratório] · popup de sugestões ou linha de
  aviso ("Carregando…", "Nenhum resultado").
- **Tokens:** campo, `menu-bg`, `option-hover`, `option-active-outline`, `color-text-secondary`.
- **Variantes:** com sugestões; carregando; sem resultados; `.minimo_de_caracteres(n)`.
- **Estados:** padrão, foco, carregando ✔, vazio (sem resultados) ✔, desabilitado ✔, somente leitura ✔,
  erro ✔; selecionado ✘.
- **Teclado:** digitar reinicia o debounce (`busca_debounce_ms`) e, parado, emite `Consultar(texto)`
  uma vez por texto; ↓ abre; ↑/↓ movem a ativa; Enter aceita a ativa; Esc fecha. Nenhuma sugestão
  vem ativa (Enter sem seta não escolhe nada).
- **Eventos:** `Consultar(texto)`, `Escolhida(id)` (o texto vira o rótulo).
- **Acessibilidade:** `widget_info` ComboBox + texto; "Carregando…" é texto, além do indicador.
- **Erro/recuperação:** se a busca falha, o app mostra `.erro(msg)` e zera as sugestões.
- **Exemplo:**
  ```rust
  let r = Autocomplete::new("cidade", &app.sugestoes, &mut app.texto).carregando(app.buscando).mostrar(ui);
  for e in r.eventos { if let EventoSelecao::Consultar(q) = e { app.buscar(q); } }
  ```

## Listbox

- **Propósito:** lista inline de seleção simples ou múltipla.
- **Quando usar:** a lista deve ficar à vista (painéis laterais). Ações sobre itens: tabela ou menu.
- **Anatomia:** rótulo · moldura com rolagem · linhas (caixa na múltipla) · ajuda/erro.
- **Tokens:** `field-bg`, `field-border`, `field-border-focus`, `option-hover`, `option-selected`,
  `option-active-outline`, `check-bg`, `check-on-bg`, `color-warning`.
- **Variantes:** `ModoDaLista::{Simples, Multipla}`; vazia; desabilitada; selecionado removido (linha
  no topo, marcada "removida").
- **Estados:** padrão, hover, foco ✔, selecionado ✔, desabilitado ✔, somente leitura ✔, vazio ✔
  ("Nenhum resultado" ou `.vazio(..)`), erro ✔.
- **Teclado:** um foco para a lista. ↑/↓/Home/End/PgUp/PgDn movem e selecionam; múltipla:
  **Shift**+movimento estende desde a âncora, **Ctrl**+↑/↓ movem sem selecionar, **Espaço** alterna,
  **Ctrl+A** seleciona todas as habilitadas; **Enter** ativa; digitar busca pelo início (debounce do
  DS). Mouse: clique seleciona; Ctrl+clique alterna; Shift+clique estende; duplo clique ativa.
- **Eventos:** `Escolhida` (simples), `Marcada`/`Desmarcada` (múltipla, um por opção alterada),
  `Ativada`, `Removida`.
- **Acessibilidade:** `widget_info` RadioGroup com rótulo e selecionados; linhas selecionáveis.
- **Exemplo:** `Listbox::new("itens", &ops, &mut app.sel).modo(ModoDaLista::Multipla).mostrar(ui);`

## Chip de filtro

- **Propósito:** filtro alternável, opcionalmente removível, em faixas de filtros.
- **Quando usar:** filtros rápidos e visíveis. Muitos valores: multi-select.
- **Anatomia:** [✓] [ícone] rótulo [×].
- **Tokens:** `chip-bg`, `chip-selected-bg`, `chip-border`, `button-selected-border`, `field-fg`,
  `color-control-hover`, `color-control-pressed`.
- **Variantes:** alternável; removível; com ícone; desabilitado com motivo.
- **Estados:** padrão, hover, foco ✔, selecionado ✔ (fundo + borda 1,5× + ✓), desabilitado ✔,
  carregando/vazio/erro ✘.
- **Teclado:** Enter/Espaço alternam; Delete/Backspace removem (se removível); clique no × remove.
- **Eventos:** `EventoDoChip::{Alternou(bool), Removeu}`; o app limpa o chip ao remover.
- **Acessibilidade:** `widget_info` Checkbox com o rótulo e o estado.
- **Exemplo:** `ChipDeFiltro::new("abertos", "Abertos", &mut f.abertos).removivel(true).mostrar(ui);`

## Toggle de grupo

- **Propósito:** botões de alternância múltipla lado a lado.
- **Quando usar:** poucas opções independentes que ligam/desligam. Uma só: segmentado.
- **Anatomia:** segmentos unidos (só as pontas arredondam).
- **Tokens:** `button-secondary-bg`, `button-secondary-border`, `button-selected-bg`,
  `button-selected-border`, `button-quiet-hover`, `button-fg`, `button-disabled-fg`, `color-warning`.
- **Variantes:** livre; `.minimo_um(true)`; com ícone; desabilitado (grupo ou opção) com motivo;
  valor removido (segmento "removida" que só desliga).
- **Estados:** padrão, hover, foco ✔, selecionado ✔ (fundo + borda 2×), desabilitado ✔,
  carregando/vazio/erro ✘.
- **Teclado:** Tab percorre; ←/→ movem o foco entre os habilitados; Enter/Espaço alternam.
- **Eventos:** `Marcada(id)`, `Desmarcada(id)`, `Removida(id)`.
- **Acessibilidade:** cada botão `Button` com selecionado; grupo `RadioGroup` com nome.
- **Exemplo:** `ToggleDeGrupo::new("estilo", &ops, &mut app.ligados).minimo_um(true).mostrar(ui);`

## Escolha de dispositivo

- **Propósito:** escolher um dispositivo mostrando qual é o **atual** (em uso) e quais estão
  **indisponíveis**.
- **Quando usar:** listas curtas de dispositivos com estado. Sem estado: select.
- **Anatomia:** cartões de rádio: ◯/◉ · ícone · nome · marca ("atual" com ✓, "indisponível").
- **Tokens:** `tile-bg`, `option-hover`, `option-selected`, `check-border`, `check-on-bg`,
  `button-selected-border`, `color-border-visual`, `color-success`, `color-text-secondary`,
  `color-warning`.
- **Variantes:** disponível; atual (continua escolhível); indisponível (com motivo na dica);
  removido (guardado e fora da lista: "removida"); lista vazia (o app mostra o texto).
- **Estados:** padrão, hover, foco ✔, selecionado ✔, desabilitado ✔ (indisponível), vazio (do app).
- **Teclado:** Tab entra; ↑/↓ movem e escolhem entre os disponíveis; Enter/Espaço escolhem.
  Indisponível não recebe foco.
- **Eventos:** `Escolhida(id)`, `Removida(id)`.
- **Acessibilidade:** `widget_info` RadioButton "nome, atual|indisponível|removida"; marcas em texto.
- **Exemplo:** `EscolhaDeDispositivo::new("saida", &ds, &mut app.saida).rotulo("Saída").mostrar(ui);`

## Stepper

- **Propósito:** mostrar o progresso de um assistente em etapas.
- **Quando usar:** fluxos lineares de 3 a 7 etapas. Navegação livre: abas.
- **Anatomia:** círculo (número, ✓ ou !) · rótulo [· descrição] · conector. Horizontal ou vertical.
- **Tokens:** `steps-done`, `steps-current`, `steps-todo`, `field-border-error`,
  `button-primary-fg`, `color-text-inverse`, `color-text-primary`, `color-text-secondary`,
  `color-danger`, `color-control-hover`.
- **Variantes:** horizontal; `.vertical()`; com descrição; com erro (`Etapa::com_erro`).
- **Estados (`EstadoDaEtapa`):** concluída, atual, futura, erro. Hover/foco só nas clicáveis.
- **Teclado/ponteiro:** **só etapas anteriores à atual são clicáveis** (para voltar); Tab as percorre,
  ←/→ (↑/↓ na vertical) movem, Enter/Espaço voltam. Futura mostra "só é possível voltar". Avançar é
  do botão do app, que valida.
- **Eventos:** `(Response, Option<usize>)`: a etapa a que se pede para voltar.
- **Acessibilidade:** `Button` "Etapa i de n: nome, concluída|etapa atual|pendente|com erro".
- **Overflow:** rótulo e descrição truncam com "…" e mostram o nome completo na dica.
- **Exemplo:** `if let (_, Some(i)) = Stepper::new("wiz", &etapas, app.etapa).mostrar(ui) { app.etapa = i; }`

## Paginação

- **Propósito:** navegar por páginas e escolher o tamanho da página.
- **Quando usar:** listas grandes sem rolagem infinita.
- **Anatomia:** [resumo] [tamanho ▾] [‹ Anterior] 1 … 4 **5** 6 … 20 [Próxima ›].
- **Tokens:** `button-secondary-bg`, `button-secondary-border`, `button-selected-bg`,
  `button-selected-border`, `button-quiet-hover`, `button-quiet-pressed`, `button-fg`,
  `button-disabled-fg`, mais os do select (tamanho).
- **Variantes:** com/sem seletor de tamanho (`.tamanhos(&[])`); vizinhas (`.vizinhas(n)`); resumo;
  desabilitada com motivo.
- **Estados:** padrão, hover, pressionado, foco ✔, selecionado ✔ (página atual: fundo + borda 2×),
  desabilitado ✔ (Anterior na 1ª, Próxima na última, tudo com motivo).
- **Regras:** `janela_de_paginas(atual, total, vizinhas)` mostra a primeira, a última e as
  vizinhas; "…" só quando omite duas ou mais páginas (uma só aparece como número). Trocar o tamanho
  mantém o primeiro item à vista. Página fora do intervalo (dados encolheram) é corrigida e avisada.
- **Teclado:** Tab percorre; ←/→ movem o foco entre os habilitados; Enter/Espaço ativam.
- **Eventos:** `EventoDePaginacao::{Pagina(n), Tamanho(n)}` (páginas de 1).
- **Acessibilidade:** botões "Página n" com a atual selecionada; Anterior/Próxima rotulados.
- **Exemplo:** `let (_, ev) = Paginacao::new("lista", total, &mut app.pagina, &mut app.tamanho).mostrar(ui);`
