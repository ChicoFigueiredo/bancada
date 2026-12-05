# Ações

Família `componentes::acoes` (spec §6, linha "Ações"). Código em `crates/bancada-casca/src/componentes/acoes/`; página da galeria em `examples/galeria/acoes.rs`; testes em `tests/componentes_acoes.rs`.

Regras comuns a todos os componentes da família:

- **Imediato:** o app é dono do estado (`&mut bool`, `&mut usize`); o componente desenha e devolve `egui::Response` ou um evento.
- **Pintura:** só com `EstiloDs` (tokens `button-*`, `segmented-*`, `contextbar-bg`, mais os semânticos `color-popup`, `color-border-*`, `color-text-*`). Nenhuma cor literal. Medidas da Densidade em vigor (`altura_controle`, `respiro_controle`, `vao`, `icone_p`, raios, foco).
- **Foco:** anel de `EstiloDs::desenhar_foco` (largura e afastamento da família). Tab e Shift+Tab percorrem; Enter e Espaço acionam.
- **i18n:** rótulos, motivos e dicas vêm do chamador. Nada é traduzido aqui.
- **RTL/overflow:** o rótulo não quebra; botões crescem com o texto. Só o grupo segmentado corta com "…" quando falta largura.
- **Preferência opcional:** nenhuma. Nenhum componente da família guarda preferência do usuário.

## Estados: aplicabilidade

| Estado | Botões | Ícone | Alternância | Dividido | Menu | Segmentado | Barra |
|---|---|---|---|---|---|---|---|
| Padrão | sim | sim | sim | sim | sim | sim | sim |
| Hover | sim | sim | sim | sim | sim | sim (segmento) | n/a (barra) |
| Pressionado | sim | sim | sim | sim | sim | sim (segmento) | n/a |
| Foco visível | sim | sim | sim | sim (2 alvos) | sim | sim (segmento) | sim (ações) |
| Selecionado | n/a | n/a | sim (ligado) | n/a | n/a | sim | n/a |
| Desabilitado (com motivo) | sim | sim | sim | sim | sim | sim (`add_enabled_ui`) | n/a |
| Carregando (ocupado) | sim | n/a | n/a | sim (ação) | n/a | n/a | n/a |
| Somente leitura | n/a | n/a | n/a | n/a | n/a | n/a | n/a |
| Vazio | n/a | n/a | n/a | n/a | n/a | n/a | sim (sem seleção a barra some) |
| Erro/Sucesso/Aviso | n/a (o erro é da tela, não do botão) | n/a | n/a | n/a | n/a | n/a | n/a |

## Botão (primário, secundário, quieto, destrutivo)

- **Propósito:** disparar uma ação. **API:** `ui.add(Botao::novo(rotulo).variante(Variante::..).icone(glifo).ocupado(bool).desabilitado_com_motivo(&str).padrao(bool))`.
- **Quando usar:** primário = o desfecho esperado, um por contexto; secundário = ação comum; quieto = barras de ferramentas e linhas; destrutivo = apagar/remover, de preferência atrás de confirmação. Não use dois primários lado a lado.
- **Anatomia:** fundo, borda (só secundário, alternância e ação padrão não primária), ícone opcional (`icone_p`), rótulo, vão (`vao`) entre os dois, respiro horizontal `respiro_controle`, altura `altura_controle`, raio `raio_m`.
- **Tokens:** primário `button-primary-bg/-hover/-pressed/-fg`; secundário `button-secondary-bg`, `button-secondary-border`, hover/pressionado por `button-quiet-hover/-pressed`; quieto `button-quiet-hover/-pressed`; destrutivo `button-destructive-bg/-fg` (hover e pressionado clareiam o fundo em direção ao `fg`, pois não há tokens próprios); texto `button-fg`; desabilitado `button-disabled-fg` (primário e destrutivo desabilitados caem para `button-secondary-bg` com `color-border-visual`); selecionado `button-selected-bg/-border`.
- **Tamanhos:** altura `altura_controle` da Densidade; largura = texto + ícone + respiros, mínimo quadrado.
- **Teclado/ponteiro:** Tab foca; Enter/Espaço acionam; clique aciona ao soltar dentro. **Ação padrão** (`padrao(true)`): o Enter aciona o botão quando nenhum outro controle tem o foco (um campo de uma linha que cedeu o foco no Enter conta). Um por formulário/diálogo, desenhado depois dos campos. Desabilitado ou ocupado ignora o Enter.
- **Foco inicial e retorno:** o botão não pede foco; depois do clique o foco permanece onde estava.
- **Eventos:** `Response::clicked()`.
- **Ocupado:** spinner no lugar do ícone (ou do rótulo, se não há ícone), mesma largura, não clicável, não focável por clique; `widget_info` sai como não habilitado.
- **Desabilitado com motivo:** `desabilitado_com_motivo("…")` pinta desabilitado, ignora clique/Enter e mostra o motivo na dica ao pairar; o botão continua focável por Tab para o leitor de tela ler.
- **Acessibilidade:** `WidgetInfo` do tipo Button com o rótulo.
- **Erro/recuperação:** o botão não tem erro próprio; ao falhar, o app tira `ocupado` e mostra o erro na tela.
- **Overflow:** não quebra; use rótulos curtos. Em espaço curto, `somente_icone(true)`.

## Botão de ícone

`botao_icone(ui, glifo, rotulo_acessivel) -> Response`. Quieto, quadrado (`altura_controle`). O rótulo acessível é o nome para leitores de tela e a dica. Para outras variantes: `Botao::novo(rotulo).icone(g).somente_icone(true).variante(..)`. Tokens, estados e teclado como o botão. Sem ícone, mostra o rótulo.

## Alternância

`alternancia(ui, &mut bool, rotulo) -> Response`; `changed()` quando inverteu. Secundária; ligada, pinta `button-selected-bg` com `button-selected-border`. Enter/Espaço invertem. `WidgetInfo::selected(Button, …)` expõe o estado.

## Botão dividido

`botao_dividido(ui, rotulo, |ui| menu) -> EventoDividido { principal, resposta, resposta_seta }`; `botao_dividido_com(ui, Botao, nome_da_seta, menu)` para outra variante/ícone/ocupado.

- **Quando usar:** há uma ação dominante e variantes dela (Salvar / Salvar como). Sem ação dominante, use o botão de menu.
- **Anatomia:** a ação (cantos esquerdos arredondados) + a seta (quadrada, cantos direitos), com divisória fina na variante primária/destrutiva. Menu em popup com `color-popup`, borda funcional, raio `raio_l` e a sombra da família.
- **Teclado:** Tab percorre os dois alvos; Enter/Espaço na seta abrem com o foco no primeiro item; setas movem entre itens; Esc fecha e o foco volta à seta; clique fora fecha.
- **Eventos:** `principal` quando a ação foi acionada. Os itens do menu são botões comuns (`item_de_menu`); o app trata seus cliques.
- **Desabilitado/ocupado:** o motivo e o desabilitado valem para os dois lados; ocupado só na ação.

## Botão de menu

`botao_de_menu(ui, rotulo, |ui| menu) -> Response`: botão secundário com seta que abre o menu (mesmo popup e teclado do dividido). Dentro, use `item_de_menu(ui, rotulo)` e `item_de_menu_destrutivo(ui, rotulo)` (largura total, rótulo à esquerda; clicar fecha o menu). É o "menu de ações em lote" quando usado dentro da barra contextual.

## Grupo segmentado

`grupo_segmentado(ui, &mut usize, &[&str]) -> Response` (`grupo_segmentado_com_id` quando há dois grupos iguais no mesmo contêiner). `changed()` quando mudou.

- **Quando usar:** 2 a 5 opções curtas e mutuamente exclusivas, sempre visíveis.
- **Tokens:** `segmented-bg` (trilho), `segmented-selected-bg` (opção escolhida, com borda funcional), hover/pressionado por `button-quiet-*`, texto `color-text-primary`/`secondary`.
- **Teclado:** clique escolhe; com foco num segmento, setas esquerda/direita movem foco e escolha (sem circular); o grupo declara ao egui que as setas são dele. Tab e Shift+Tab saem do grupo (cada segmento é um alvo de Tab).
- **Overflow:** sem largura, cada rótulo é cortado com "…" (até a parte igual da largura disponível).
- **Acessibilidade:** cada segmento é `RadioButton` com rótulo e estado.

## Barra contextual

`barra_contextual(ctx, ancora, n_selecionados, TextosDaBarra { contagem, limpar }, |ui| acoes) -> Option<RespostaDaBarra<R>>`.

- **Quando usar:** ações em lote sobre uma seleção de lista/tabela. Para ações sem seleção use a barra de ferramentas.
- **Anatomia:** `Area` em primeiro plano, centrada na base de `ancora` (a menos de `inset`), fundo `contextbar-bg`, borda funcional, raio `raio_l`, sombra da família; contagem, ações do chamador e botão de ícone para limpar.
- **Estados:** com `n_selecionados == 0` a barra não existe (devolve `None`); o app não precisa de lógica de esconder.
- **Teclado:** Tab percorre as ações; Esc, sem popup aberto, ou o botão de limpar, devolvem `limpar = true` (o app esvazia a seleção).
- **Foco:** a barra não rouba o foco ao aparecer; quando some, o foco é do app.
- **i18n:** `contagem` ("3 selecionados") e `limpar` ("Limpar seleção") vêm do chamador.
- **Overflow:** a largura máxima é a da âncora menos os insets; ações demais devem ir para um `botao_de_menu` ("Mais ações").
