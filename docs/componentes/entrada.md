# Família Entrada

Código: `bancada_casca::componentes::entrada` (`crates/bancada-casca/src/componentes/entrada/`). Galeria: `examples/galeria/entrada.rs`. Testes: `tests/componentes_entrada.rs`.

## Regras comuns a toda a família

- **Estado do app.** O app é dono do valor (`&mut T`); o componente desenha e devolve `egui::Response` (ou um pedido, no caso do caminho). `changed()` marca mudança de valor; nos campos tipados, compare também o valor.
- **Rótulo, ajuda e erro (`Campo`).** Rótulo sempre visível acima do campo (`field-label`); ajuda (`field-help`) ou erro (`field-border-error`) inline abaixo; o erro vence a ajuda. O erro é sempre texto, nunca só cor. O `Campo` traz `placeholder`, `somente_leitura`, `limpavel`, `largura`, `linhas`, `id` e `textos`.
- **Identidade.** O id vem de `Campo::id(..)` ou da posição automática (`ui.auto_id_with`). Dois campos com o mesmo rótulo na mesma posição precisam de `.id(..)`.
- **Rascunho (número, data, hora, hex).** O texto digitado fica na memória do egui até virar valor válido; o valor do app só muda com texto válido. Texto inválido, ao sair do campo, fica com borda de erro e a mensagem `formato_invalido`; `Escape` descarta o rascunho. Texto incompleto (`Pendente`) não acusa erro enquanto o campo tem o foco.
- **Tokens.** Só `EstiloDs`: `field-*`, `check-*`, `switch-*`, `slider-*`, mais `button-quiet-*` (botões internos) e `button-secondary-*` (Procurar…). Nenhuma cor literal.
- **Medidas.** `altura_controle` (campo, botão, polegar), `respiro_controle` (padding horizontal), `vao`, `borda`, `icone_p` (caixa/radio), `raio_m`.
- **Foco.** Anel de foco da família (`anel_de_foco`) e `field-border-focus` na borda do campo; foco por teclado em todo controle.
- **Estados.** `Padrão`, `hover`, `foco visível`, `desabilitado` (via `ui.add_enabled_ui(false, ..)`; mostre o motivo no rótulo ou em dica do chamador), `somente leitura` (`field-bg-readonly`, seleciona e copia), `vazio` (placeholder), `erro`. `Carregando`, `sucesso` e `aviso` **não se aplicam** aos campos de entrada (o app mostra sucesso e aviso no texto de ajuda).
- **i18n.** Nenhum texto fixo no código além dos padrões pt-BR de `TextosDoCampo` e `TextosDeCalendario`, substituíveis com `.textos(..)`. Números no locale pt-BR (vírgula decimal); datas `dd/mm/aaaa`; horas `hh:mm`. RTL: o layout herda o do `Ui`.
- **IME e clipboard.** Os campos de texto são o `TextEdit` do egui (composição IME, copiar, recortar, colar, selecionar tudo); o componente só o veste e não intercepta essas teclas. O campo numérico e os tipados deixam o `Ctrl+A`/`Ctrl+V` ao `TextEdit`.
- **Overflow.** Texto maior que o campo rola horizontalmente; a largura do campo nunca depende do conteúdo.
- **Preferência opcional.** O app pode guardar por usuário: visibilidade da senha (não recomendado), último caminho, formato de cor. O componente não persiste nada.

---

## Campo de texto (simples, multilinha, senha)

- **Propósito.** Digitar texto livre com rótulo, ajuda e erro junto do campo.
- **Quando usar.** Texto curto ou longo sem formato. Não use para valores com formato (máscara, número, data).
- **Anatomia.** Rótulo; moldura (`field-bg`, borda, raio 2) com texto, botão "×" (limpar) e/ou "Mostrar/Ocultar" à direita; ajuda ou erro.
- **Tokens.** `field-bg`, `field-bg-readonly`, `field-border`, `field-border-focus`, `field-border-error`, `field-fg`, `field-placeholder`, `field-label`, `field-help`, `button-quiet-hover`, `button-quiet-pressed`.
- **Variantes.** Simples, multilinha (`linhas`), senha (`&mut bool` visível, do app), limpável, com símbolos.
- **Botão Ω (`.com_simbolos()`, padrão desligado).** Botão compacto, sempre visível, na borda direita do campo (no topo, no multilinha), com o ícone `simbolo-unicode`; reserva a largura (o texto não passa por baixo). Só em `simples` e `multilinha` editáveis (some em somente leitura e não existe na senha). O clique abre o seletor de símbolos ancorado no campo, com `InsercaoUnicode::origem == Campo::id_do_texto(id)`; o botão não é focável (o atalho Ctrl/Cmd+Shift+Espaço cobre o teclado) e não rouba o foco: o campo mantém foco e cursor, e o seletor os restaura ao fechar. O app consome a escolha: `if let Some(e) = seletor_unicode(ctx) && e.origem == Campo::id_do_texto("expr") { inserir_no_campo_por_id(ctx, e.origem, &mut expr, &e.texto) }`. Nome e dica pelo Fluent da casca: "Inserir símbolo (Ctrl+Shift+Espaço)" (`Cmd` no macOS), "Insert symbol (Ctrl+Shift+Space)" em en-US.
- **Botão Ω avulso (`botao_de_simbolos`).** Para um `TextEdit` do app que não é um `Campo`. `componentes::botao_de_simbolos(ui, origem)` aloca o botão no layout (ao lado do campo, numa linha `ui.horizontal`) e abre o seletor `ConfigSeletor::math()` ancorado no próprio botão; `botao_de_simbolos_em(ui, rect_do_campo, origem)` pinta o botão sobre a borda direita de um campo já desenhado (ancora o seletor no campo todo; num campo baixo o botão encolhe para caber). `largura_do_botao_de_simbolos(ui)` é a largura a reservar. `origem` é o id do `TextEdit`. Mesmo desenho do botão do `Campo` (ícone `simbolo-unicode`, "Inserir símbolo (Ctrl+Shift+Espaço)" como dica e nome acessível), sem foco por Tab, sem tirar o foco nem o cursor do campo. Cada função devolve a `Response` do botão. **Configuração do app:** `botao_de_simbolos_com(ui, origem, config)` e `botao_de_simbolos_em_com(ui, campo, origem, config)` abrem o seletor com o `ConfigSeletor` do app (itens próprios, abas, histórico, `locale`) em vez de `math()`; as formas sem `_com` delegam com `math()`. No `Campo`, `.config_de_simbolos(config)`. **Foco:** o botão guarda quem tinha o foco antes do aperto (um editor do app com id próprio, diferente de `origem`), o devolve no aperto e o seletor o devolve ao fechar (escolha ou `Esc`), em vez de só ao `origem`. **Com `_em`, o botão não pode cobrir o texto** (o aperto iria também ao `TextEdit` e o cursor pularia): o campo é uma moldura do app (`Frame`) e o `TextEdit` dentro, com `.frame(Frame::NONE)` e `desired_width` menor pela largura reservada. Exemplo (galeria, página Entrada):

```rust
let id = egui::Id::new("expr");
// Ao lado:
ui.horizontal(|ui| {
    ui.add(egui::TextEdit::singleline(&mut expr).id(id));
    botao_de_simbolos(ui, id);
});
// Ou sobre a borda da moldura do app:
let reserva = largura_do_botao_de_simbolos(ui);
let moldura = egui::Frame::new().stroke(ui.visuals().widgets.inactive.bg_stroke).inner_margin(4.0)
    .show(ui, |ui| {
        ui.set_width(300.0);
        ui.add(egui::TextEdit::singleline(&mut expr).id(id).frame(egui::Frame::NONE)
            .desired_width(300.0 - reserva));
    });
botao_de_simbolos_em(ui, moldura.response.rect, id);
// A escolha entra no cursor:
if let Some(e) = seletor_unicode(ui.ctx()) && e.origem == id {
    inserir_no_campo_por_id(ui.ctx(), e.origem, &mut expr, &e.texto);
}
```
- **Estados.** Padrão, hover, foco visível, desabilitado, somente leitura, vazio, erro: aplicáveis. Selecionado, carregando, sucesso, aviso: não se aplicam.
- **Tamanhos.** Altura = `altura_controle` (multilinha: `linhas` × linha de texto); largura = disponível até 10 alturas, ou `.largura(..)`.
- **Teclado e ponteiro.** Tab/Shift+Tab; seleção, Ctrl+C/X/V/A e navegação do `TextEdit`; Enter quebra a linha no multilinha. Botões internos: Tab, Espaço, Enter. Clique posiciona o cursor.
- **Foco inicial e retorno.** O app decide o foco inicial (`request_focus` no id do campo); "×" devolve o foco ao texto.
- **Eventos.** `Response::changed()` quando o texto muda ou é limpo.
- **Acessibilidade.** Rótulo ligado por `labelled_by`; botões internos com nome acessível; erro em texto.
- **Erro/recuperação.** `.erro(Some(msg))` mostra borda e mensagem; `None` os remove.
- **Overflow.** Rolagem horizontal (simples) ou vertical (multilinha).
- **API.** `Campo::novo("E-mail").ajuda("…").erro(erro).simples(ui, &mut email)`; `.multilinha(ui, &mut s)`; `.senha(ui, &mut s, &mut visivel)`; `Campo::novo("Expressão").id("expr").com_simbolos().simples(ui, &mut s)`.

## Busca

- **Propósito.** Filtrar ou localizar digitando.
- **Quando usar.** Filtros e buscas incrementais. Não substitui select/combobox.
- **Anatomia.** Lupa desenhada com o traço da família, texto, botão "×".
- **Tokens.** `field-bg`, `field-border`, `field-border-focus`, `field-placeholder`, `field-fg`.
- **Variantes.** Com `Campo::busca` (ajuda, largura, leitura) ou `busca(ui, &mut s, placeholder)`.
- **Estados.** Padrão, foco, vazio, desabilitado, somente leitura, erro: aplicáveis.
- **Teclado.** `Escape` com texto zera e mantém o foco (marca `changed()`); com o campo vazio, `Escape` segue o comportamento normal do foco.
- **Eventos.** `changed()` na digitação e ao limpar.
- **Acessibilidade.** O placeholder descreve a busca; o botão limpar tem nome acessível.
- **API.** `if busca(ui, &mut termo, "Buscar").changed() { filtrar(&termo); }`

## Campo mascarado

- **Propósito.** Digitar CPF, telefone, CEP e semelhantes sem digitar a pontuação.
- **Quando usar.** Formatos de comprimento fixo. Não para números (use o campo numérico).
- **Máscara.** `#` dígito, `A` letra, `*` letra ou dígito; o resto é literal. O literal só aparece quando há texto depois, para o Backspace apagar o que se vê. `aplicar_mascara`, `desmascarar` e `mascara_completa` são funções puras.
- **Tokens.** Os do campo; `field-border-error` quando incompleto fora do foco.
- **Estados.** Padrão, foco, erro (incompleto ou `erro`), somente leitura, vazio.
- **Teclado.** Como o campo de texto; ao reformatar, o cursor vai ao fim.
- **Eventos.** `changed()`; o valor do app é o texto já formatado.
- **API.** `Campo::novo("CPF").mascarado(ui, &mut cpf, "###.###.###-##")`; `campo_mascarado(ui, &mut s, mascara)`.

## Número com stepper

- **Propósito.** Editar número pt-BR com faixa, passo e botões −/+.
- **Quando usar.** Quantidades e medidas com limites. Para ajuste aproximado, o slider.
- **Anatomia.** Campo com texto alinhado à direita e botões `−` `+` dentro da moldura.
- **Locale.** Exibe `1234,50` (vírgula decimal, sem milhar). Aceita `1.234,5`; `12.5` (ponto sozinho sem grupo de três dígitos) vale decimal. `formatar_numero` e `ler_numero` são públicos.
- **Limites.** `Limites::novo(min, max, passo, casas)`; `passo_grande` = 10 passos (`com_passo_grande`). O valor é arredondado às casas e limitado à faixa; texto fora da faixa é ajustado ao sair.
- **Tokens.** Os do campo; `button-quiet-hover/pressed`, `button-disabled-fg` (botão no limite).
- **Estados.** Padrão, foco, desabilitado, somente leitura (sem botões), erro (texto inválido).
- **Teclado.** `↑`/`↓` ±passo; `Shift+↑/↓` e `PageUp/PageDown` ±passo grande; `−`/`+` com Espaço/Enter (com `Shift` pressionado no clique, passo grande); `Escape` descarta o rascunho; Enter confirma.
- **Eventos.** Compare o valor; `changed()` também marca digitação.
- **Acessibilidade.** Exposto como valor numérico; −/+ com nome acessível (`diminuir`, `aumentar`).
- **API.** `Campo::novo("Preço").numero(ui, &mut preco, Limites::novo(0.0, 1000.0, 0.5, 2))`; `campo_numero(ui, &mut v, lim)`.

## Data e hora

- **Propósito.** Digitar data `dd/mm/aaaa` e hora `hh:mm` válidas, com calendário.
- **Quando usar.** Datas de calendário e horas do dia. Intervalos: dois campos do app.
- **Tipos.** `Data { ano, mes, dia }` (`Data::nova` rejeita 31/04, 29/02 em ano comum, ano 0; `ler`, `somar_dias`, `somar_meses`, `dia_da_semana`, `hoje`), `Hora { hora, minuto }`. Sem crates novas; `Data::hoje()` usa o relógio do sistema e é `None` no web (use `.hoje(..)`).
- **Valor.** `Option<Data>` / `Option<Hora>`: vazio é `None` (zerar).
- **Anatomia.** Campo mascarado (`##/##/####`, `##:##`) e, na data, botão "▾" que abre o calendário (popover `color-popup`, borda, sombra da família).
- **Tokens.** `field-*`, `check-on-bg`/`check-on-fg` (dia escolhido), `button-quiet-hover` (dia sob o ponteiro), `color-border-functional` (hoje), `color-popup`.
- **Estados.** Padrão, foco, erro (data inexistente), vazio, somente leitura, selecionado (dia no calendário).
- **Teclado.** Digitação com máscara; hora: `↑/↓` ±1 min, `Shift` ±15 (dá a volta em 24 h). Calendário: setas ±1 dia/±7 dias; `PageUp/PageDown` ±1 mês; `Shift+PageUp/PageDown` ±1 ano; `Home/End` primeiro/último dia; Enter ou Espaço escolhe; `Escape` fecha.
- **Foco inicial e retorno.** O calendário abre com o foco na grade, no dia escolhido (ou hoje); ao fechar, o app mantém o foco no botão/campo.
- **Eventos.** O valor muda ao digitar data completa e válida, ao escolher no calendário ou ao esvaziar.
- **i18n.** `TextosDeCalendario` (meses, dias da semana, botões); formato fixo dd/mm/aaaa nesta versão.
- **API.** `Campo::novo("Entrega").data(ui, &mut data)`; `.hora(ui, &mut hora)`; `campo_data`, `campo_hora`.

## Arquivo e pasta

- **Propósito.** Mostrar e escolher caminho: texto e botão "Procurar…".
- **Quando usar.** Entrada de arquivo ou pasta. O componente NÃO abre diálogo.
- **Eventos.** `Option<PedidoDeCaminho { tipo, campo, atual }>` quando o botão é acionado; o app abre o diálogo pela `crate::plataforma` e grava o resultado no mesmo `String`.
- **Tokens.** `field-*`, `button-secondary-bg`, `button-secondary-border`, `button-fg`.
- **Estados.** Padrão, foco, vazio, somente leitura, desabilitado.
- **Teclado.** Tab entre texto e botão; Enter/Espaço no botão.
- **Acessibilidade.** Botão com o texto `procurar` (substituível).
- **API.** `if let Some(p) = campo_caminho(ui, &mut caminho, TipoCaminho::Pasta) { app.abrir_dialogo(p) }`.

## Checkbox triestado

- **Propósito.** Marcar, desmarcar ou indicar seleção parcial.
- **Quando usar.** Opções independentes e "selecionar tudo". Efeito imediato: use o switch.
- **Anatomia.** Caixa `icone_p`, marca desenhada (✓ ou traço), rótulo à direita.
- **Tokens.** `check-bg`, `check-border`, `check-on-bg`, `check-on-fg`.
- **Estados.** Padrão, hover, foco, selecionado (marcada/indeterminada), desabilitado.
- **Teclado.** Espaço e Enter; indeterminada vira marcada. `Triestado::de_filhos(&[bool])` resume os filhos.
- **Eventos.** `changed()`.
- **Acessibilidade.** Checkbox com rótulo; a marca é forma, não só cor.
- **API.** `caixa_triestado(ui, &mut estado, "Selecionar tudo")`.

## Radio

- **Propósito.** Escolher uma opção entre poucas, todas visíveis.
- **Quando usar.** Até cerca de cinco opções. Mais: select.
- **Anatomia.** Bolinha (`icone_p`) com ponto interno `check-on-bg`; rótulo à direita; direção do layout do chamador.
- **Tokens.** `check-bg`, `check-border`, `check-on-bg`.
- **Estados.** Padrão, hover, foco, selecionado, desabilitado.
- **Teclado.** Tab entra só no item escolhido; setas movem foco e escolha, dando a volta; Espaço/Enter escolhem o item focado.
- **Eventos.** `changed()` na resposta do grupo.
- **API.** `grupo_radio(ui, &mut escolhido, &["Compacta", "Padrão", "Ampla"])`.

## Switch

- **Propósito.** Ligar ou desligar com efeito imediato.
- **Tokens.** `switch-track`, `switch-track-on`, `switch-thumb` (e `check-border` no contorno desligado).
- **Estados.** Padrão, hover, foco, selecionado (ligado), desabilitado.
- **Teclado.** Espaço e Enter.
- **Acessibilidade.** Exposto como alternância com rótulo; a posição do polegar espelha o estado.
- **API.** `interruptor(ui, &mut ligado, "Receber avisos")`.

## Slider e range

- **Propósito.** Escolher um valor ou uma faixa por arrasto.
- **Quando usar.** Ajustes contínuos; combine com o campo numérico quando a precisão importa.
- **Anatomia.** Trilho `slider-track`, preenchimento `slider-fill`, polegares `slider-thumb` com borda `slider-thumb-border`.
- **Comportamento.** O ponteiro age na área toda: clicar leva o polegar mais próximo; arrastar o move. Cada polegar é um alvo de foco. No range, os polegares não se cruzam e valores fora de ordem ou da faixa são arrumados.
- **Teclado.** Setas ±passo; `Shift`, `PageUp`, `PageDown` ±10 passos; `Home`/`End` nos limites do polegar.
- **Estados.** Padrão, hover, foco, desabilitado.
- **Acessibilidade.** Cada polegar é um slider com valor e nome (`Valor`, `Mínimo`, `Máximo`).
- **API.** `deslizante(ui, &mut v, 0.0..=100.0)`, `deslizante_com_passo(..)`, `intervalo(ui, &mut (a, b), faixa)`, `intervalo_com_passo(..)`.

## Seletor de cor

- **Propósito.** Escolher cor RGBA por seletor visual ou valor hex.
- **Anatomia.** Botão com amostra (xadrez sob cores translúcidas) e o valor hex; popover com o seletor do egui (matiz, saturação, brilho, opacidade) e o campo hex.
- **Hex.** `#RGB`, `#RRGGBB`, `#RRGGBBAA` (`ler_hex`, `formatar_hex`).
- **Tokens.** `field-bg`, `field-border`, `field-border-focus`, `color-popup`, `color-surface-1/3`, `color-border-functional`.
- **Estados.** Padrão, hover, foco, somente leitura (não abre), erro (hex inválido).
- **Teclado.** Enter/Espaço abrem; o campo hex aceita colar; `Escape` fecha.
- **Eventos.** `changed()` quando a cor muda.
- **API.** `seletor_de_cor(ui, &mut [u8; 4])`; `Campo::novo("Destaque").cor(ui, &mut cor)`.

## Campo com validação

- **Propósito.** Mostrar o erro junto do campo, em texto, com borda de erro.
- **Regra.** A validação de negócio é do app (`.erro(Some(..))`); o componente valida só o formato do tipo (número, data, hora, hex, máscara completa).
- **Tokens.** `field-border-error`, `field-help`, `field-label`.
- **Estados.** Padrão, erro; sucesso e aviso ficam no texto de ajuda do app.
- **Acessibilidade.** Rótulo sempre visível; o erro não depende de cor.
