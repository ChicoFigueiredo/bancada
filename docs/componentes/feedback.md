# Família Feedback

Código: `crates/bancada-casca/src/componentes/feedback/` (`bancada_casca::componentes::feedback`).
Galeria: `examples/galeria/feedback.rs`. Testes: `tests/componentes_feedback.rs`.

Toast e centro de notificações já existem em `crate::notificacoes` (não duplicados aqui); selos e
faixas de Tom, em `crate::tema::tons` (`selo_de_estado`, `faixa_de_tom`).

## Regras comuns

- **Tokens.** Só `EstiloDs`. Usa `badge-bg/fg`, `skeleton-bg`, `progress-track/fill`,
  `button-*` (botões internos) e os semânticos `color-info`, `-success`, `-warning`, `-danger`,
  `-pending`, `-neutral` e os `*-subtle`. Não há token `banner-*`: o banner usa `color-<estado>-subtle`
  (fundo), `color-<estado>` (contorno e ícone) e `color-text-primary` (texto, contraste do tema).
- **Nunca só cor.** Todo estado leva texto; o ponto do indicador vira anel em pendente e neutro; o
  ícone (família de ícones pronta) reforça mas não é obrigatório.
- **Movimento reduzido.** O egui 0.36 não lê a preferência do sistema. Há `Style::animation_time`
  (0 desliga as transições do egui; a casca o define a partir do Tema). `movimento_reduzido(ctx)` é
  verdadeiro com `animation_time == 0` ou depois de `definir_movimento_reduzido(ctx, true)` (o app
  liga a partir da própria preferência). Spinner, skeleton e progresso indeterminado ficam
  estáticos e não pedem repintura.
- **Anúncio.** `anunciar(ui, id, texto, Urgencia)` cria um nó AccessKit com `Live::Polite` (papel
  status) ou `Live::Assertive` (papel alerta), sem foco e sem desenho. O egui 0.36 expõe
  `Context::accesskit_node_builder`, então a região ao vivo funciona; limites: só existe quando o
  AccessKit está ativo, e não há "fala imediata": o leitor decide quando falar a mudança.
- **i18n.** Nenhum texto fixo: rótulos, contagem regressiva e valores vêm do chamador.
- **Estado do app.** O app é dono do estado (fase da tarefa, dispensa, contagem); o componente
  desenha e devolve um evento.

Variações e estados aplicáveis por componente estão nas fichas abaixo e na galeria.

---

## Indicador de estado

- **Propósito.** Dizer em que pé algo está, com ponto e texto.
- **Quando usar.** Linha de lista, cabeçalho de item, sincronização. Não use ponto sozinho.
- **Anatomia.** Ponto (diâmetro 0,6 do corpo do texto) + texto. Anel (traço) para pendente e neutro; disco para os demais.
- **Tokens.** `color-info|success|warning|danger|pending|neutral`, `color-text-primary`.
- **Variantes.** Seis estados (`EstadoDeFeedback`).
- **Estados.** default; sucesso, aviso e erro pelos estados. Não se aplicam: hover, pressed, foco, selecionado, desabilitado, somente leitura, carregando, vazio (não interativo).
- **Tamanhos.** Segue o corpo do texto e a Densidade (`vao`).
- **Teclado/ponteiro.** Não interativo; fora da ordem de Tab.
- **Foco inicial e retorno.** Não aplica.
- **Eventos.** Nenhum.
- **Acessibilidade.** Texto do chamador é o nome (`Label`), e já diz o estado.
- **i18n.** Texto do chamador.
- **Erro/recuperação.** Não aplica.
- **Overflow.** O texto não quebra; o contêiner decide (elipse/linha).
- **Preferência.** Nenhuma.
- **API.** `indicador_de_estado(ui, EstadoDeFeedback::Sucesso, "Sincronizado") -> Response`.

## Badge informativo

- **Propósito.** Marcar um item com contagem ou palavra curta.
- **Quando usar.** Não lidas, pendências, "Novo". Para estado de objeto, use o indicador.
- **Anatomia.** Pílula de altura = corpo auxiliar + folga; largura mínima igual à altura (círculo).
- **Tokens.** Destaque: `badge-bg`, `badge-fg`. Estado: `color-<e>-subtle`, contorno `color-<e>`, texto `color-text-primary`.
- **Variantes.** `TomDoBadge::Destaque`, `TomDoBadge::Estado(_)`; `texto_da_contagem(n, max)` gera "99+".
- **Estados.** default; vazio = o app não desenha com zero. Demais não se aplicam.
- **Tamanhos.** Fonte auxiliar.
- **Teclado/ponteiro.** Não interativo.
- **Foco.** Não aplica. **Eventos.** Nenhum.
- **Acessibilidade.** `rotulo` ("3 mensagens não lidas") vira o nome; vazio usa o texto.
- **i18n.** Texto e rótulo do chamador; o sufixo "+" é universal.
- **Erro/recuperação.** Não aplica. **Overflow.** Use `texto_da_contagem`; palavras curtas.
- **Preferência.** Nenhuma.
- **API.** `badge(ui, TomDoBadge::Destaque, &texto_da_contagem(120, 99), "120 não lidas") -> Response`.

## Banner

- **Propósito.** Avisar algo da tela toda, no topo do conteúdo, com ação.
- **Quando usar.** Persistente: condição duradoura. Dispensável: novidade ou aviso. Evento pontual: toast.
- **Anatomia.** Faixa (fundo suave, contorno do estado, raio 2) com ícone, título opcional, mensagem, ação, fechar.
- **Tokens.** `color-<e>-subtle`, `color-<e>`, `color-text-primary`, `button-*`.
- **Variantes.** Seis estados; persistente/dispensável; com título; com ação.
- **Estados.** default, foco visível (ação e fechar), aviso/erro/sucesso pelos estados. Desabilitado e carregando não se aplicam.
- **Tamanhos.** Largura total; a mensagem quebra e reserva espaço para os botões.
- **Teclado/ponteiro.** Tab percorre ação e fechar; Enter/Espaço aciona; Escape com foco no fechar dispensa.
- **Foco inicial e retorno.** Não rouba foco ao aparecer; ao dispensar, o app decide o destino do foco (egui o devolve ao quadro).
- **Eventos.** `EventoDeBanner::{Nenhum, Acao, Fechar}`.
- **Acessibilidade.** Região ao vivo (gentil; assertiva no perigo) salvo `.sem_anuncio()`. Botão fechar com rótulo do chamador.
- **i18n.** Tudo do chamador.
- **Erro/recuperação.** A ação do banner de erro é a recuperação ("Tentar de novo").
- **Overflow.** Mensagem longa quebra; título e ação não truncam.
- **Preferência.** O app pode lembrar a dispensa.
- **API.** `Banner::novo(estado, msg).titulo(..).acao(..).dispensavel("Dispensar").icones(&icones).mostrar(ui) -> EventoDeBanner`.

## Erro inline

- **Propósito.** Dizer, abaixo do campo, o que está errado e como corrigir.
- **Quando usar.** Validação de campo; erro do formulário vai em banner.
- **Anatomia.** Ícone `erro` + texto, fonte auxiliar, `color-danger`.
- **Tokens.** `color-danger`.
- **Variantes.** Com ícone; sem fonte de ícones (só texto).
- **Estados.** Erro. Os demais não se aplicam.
- **Tamanhos.** Fonte auxiliar.
- **Teclado/ponteiro.** Não interativo; o foco fica no campo.
- **Foco.** Não aplica. **Eventos.** Nenhum.
- **Acessibilidade.** Texto completo sozinho; o egui 0.36 não associa erro a campo (sem `aria-describedby`): repita o essencial no rótulo do campo se preciso e use `anunciar` ao validar no envio.
- **i18n.** Texto do chamador. **Erro/recuperação.** Diz a correção.
- **Overflow.** Quebra de linha. **Preferência.** Nenhuma.
- **API.** `erro_inline(ui, &icones, "Informe um e-mail válido") -> Response`.

## Carregando

- **Propósito.** Mostrar espera sem prazo conhecido.
- **Quando usar.** Espera curta sem etapas.
- **Anatomia.** Spinner (trilho `progress-track`, arco `progress-fill`) + rótulo.
- **Tokens.** `progress-track`, `progress-fill`, `color-text-secondary`.
- **Variantes.** Giratório; estático em movimento reduzido.
- **Estados.** Carregando. Os demais não se aplicam.
- **Tamanhos.** 1,3 × o corpo do texto.
- **Teclado/ponteiro.** Não interativo. **Foco.** Não aplica. **Eventos.** Nenhum.
- **Acessibilidade.** `ProgressIndicator` rotulado; região ao vivo gentil com o rótulo.
- **i18n.** Rótulo do chamador. **Erro/recuperação.** O app troca por erro/vazio ao fim.
- **Overflow.** Rótulo curto. **Preferência.** Movimento reduzido.
- **API.** `carregando(ui, "Carregando projetos…") -> Response`.

## Skeleton

- **Propósito.** Reservar o espaço do conteúdo que chega, no formato dele.
- **Quando usar.** Listas, cartões, textos que chegam por inteiro; por poucos segundos.
- **Anatomia.** Blocos arredondados em `skeleton-bg` (= `color-surface-3`), pulsando até `color-surface-4`.
- **Tokens.** `skeleton-bg`, `color-surface-4`.
- **Variantes.** `skeleton_bloco(ui, tamanho, raio)`; `skeleton_linhas(ui, rotulo, n)` (última a 60%).
- **Estados.** Carregando. Os demais não se aplicam.
- **Tamanhos.** Dado pelo chamador; linhas na altura do corpo.
- **Teclado/ponteiro.** Não interativo. **Foco.** Não aplica. **Eventos.** Nenhum.
- **Acessibilidade.** O conjunto leva rótulo; blocos soltos são decorativos.
- **i18n.** Rótulo do chamador. **Erro/recuperação.** O app troca por erro/vazio.
- **Overflow.** Linhas usam a largura disponível.
- **Preferência.** Movimento reduzido: estático e sem repintura.
- **API.** `skeleton_linhas(ui, "Carregando lista", 3) -> Response`.

## Progresso

- **Propósito.** Mostrar quanto falta e permitir cancelar.
- **Quando usar.** Importar, exportar, sincronizar. Indeterminada sem fração real.
- **Anatomia.** Rótulo (esq.), valor (dir., mono), barra (altura 1,25 × `vao`) e botão Cancelar opcional.
- **Tokens.** `progress-track`, `progress-fill`, `color-text-primary|secondary`, `button-*`.
- **Variantes.** Determinada; indeterminada (segmento de 35% em ida e volta; centrado e parado em movimento reduzido); valor customizado; cancelável; concluída (fração 1).
- **Estados.** default, carregando, sucesso (100%), erro e desabilitado ficam por conta do app (mostra erro inline + nova tentativa).
- **Tamanhos.** Largura total.
- **Teclado/ponteiro.** Tab até Cancelar; Enter/Espaço ou Escape (com o foco nele).
- **Foco inicial e retorno.** Não rouba foco; ao cancelar o app devolve ao acionador.
- **Eventos.** `EventoDeProgresso::{Nenhum, Cancelar}`.
- **Acessibilidade.** `ProgressIndicator` com valor 0 a 100 e texto do valor; anuncia a conclusão aos 100%.
- **i18n.** Rótulo, valor e cancelar do chamador; padrão "N%".
- **Erro/recuperação.** Cancelar não desfaz sozinho: o app restaura e mostra o resultado; falha leva a "Tentar de novo".
- **Overflow.** Barra com largura mínima; rótulo longo quebra.
- **Preferência.** Movimento reduzido.
- **API.** `Progresso::novo("Importando", Some(0.42)).valor("12 de 40").cancelavel("Cancelar importação").mostrar(ui) -> EventoDeProgresso`.

## Estado vazio, Offline, Permissão negada, Reconexão (`BlocoDeEstado`)

- **Propósito.** Ocupar o lugar do conteúdo ausente: explicar o motivo e dar o próximo passo.
- **Quando usar.** Vazio: sem itens/resultados. Offline: sem rede e sem cópia local. Permissão: acesso negado por papel. Reconexão: retentativa automática em curso.
- **Anatomia.** Disco de tom (`color-<e>-subtle`) com ícone, título (fonte de título), explicação, contagem opcional (barra fina), spinner opcional, ações (primária e secundária). Largura máxima 28 × corpo.
- **Tokens.** `color-neutral-subtle` (vazio), `color-warning(-subtle)` (offline, permissão), `color-pending(-subtle)` (reconexão), `progress-*`, `color-text-*`, `button-*`.
- **Variantes.** `vazio`, `offline`, `permissao_negada`, `reconexao`; ícones padrão `arquivo`, `sem-conexao`, `cadeado`, `sincronizar` (troque com `.icone(id)`).
- **Estados.** default, vazio, aviso, carregando (`.ocupado`), desabilitado com motivo (`.desabilitar`). Sucesso e somente leitura não se aplicam.
- **Tamanhos.** Centralizado na largura disponível.
- **Teclado/ponteiro.** Tab entre as ações; Enter/Espaço aciona. Ação desabilitada não recebe foco e mostra o motivo na dica.
- **Foco inicial e retorno.** Não rouba foco; o app decide.
- **Eventos.** `EventoDeBloco::{Nenhum, Primaria, Secundaria}`.
- **Acessibilidade.** Título + explicação formam o nome; offline, permissão e reconexão anunciam (gentil) ao aparecer.
- **i18n.** Tudo do chamador, inclusive a contagem ("Nova tentativa em 8 s"), que o app formata e atualiza.
- **Erro/recuperação.** "Tentar de novo" é a primária de offline/reconexão; a contagem regressiva é conduzida pelo app (o componente não tem relógio): ao zerar, o app liga `.ocupado`, e ao falhar reinicia a contagem.
- **Overflow.** Texto quebra; botões não truncam.
- **Preferência.** O app pode guardar "trabalhar offline".
- **API.** `BlocoDeEstado::reconexao("Reconectando…", "Perdemos a conexão.", "Tentar de novo agora").contagem("Nova tentativa em 8 s", Some(0.3)).mostrar(ui) -> EventoDeBloco`.

## Anúncio (região ao vivo)

- **Propósito.** Fazer o leitor de tela falar uma mudança sem mover o foco.
- **Quando usar.** Salvo, erro de envio, conclusão. Assertiva só para o que bloqueia.
- **Anatomia.** Nó AccessKit invisível (`Role::Status`/`Alert`, `Live::Polite`/`Assertive`).
- **Tokens.** Nenhum.
- **Variantes.** `Urgencia::{Gentil, Assertiva}`.
- **Estados.** Não se aplica (sem visual).
- **Teclado/ponteiro.** Nenhum; não focável.
- **Foco.** Não altera (testado). **Eventos.** Nenhum.
- **Acessibilidade.** Ver limites nas regras comuns.
- **i18n.** Texto do chamador. **Erro/recuperação.** Sem AccessKit ativo, não faz nada.
- **Overflow.** Mensagens curtas. **Preferência.** Nenhuma.
- **API.** `anunciar(ui, "salvo", "Projeto salvo", Urgencia::Gentil)`.
