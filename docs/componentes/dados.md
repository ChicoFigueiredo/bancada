# Família Dados e conteúdo

API: `bancada_casca::componentes::dados`. O app é dono de todo o estado (`&mut T`); o componente
desenha e devolve um evento. Pinta só com `EstiloDs` (tokens `table-*`, `tile-*`, `metric-*`,
`timeline-line`, `preview-bg`, `skeleton-bg`, `chart-*` e os semânticos). Sem `egui_extras`
(não é dependência do workspace): egui puro, `ScrollArea::show_rows` com altura de linha fixa.

## Comum a lista, grade, tabela e painel de arquivo

- **Virtualização.** Só as linhas visíveis chamam o closure do app; 100 mil itens custam o mesmo
  que dez. Altura de linha: `medidas.altura_linha` (28/34/40 por Densidade); a grade usa a
  altura do cartão.
- **Foco.** O corpo é UM ponto de Tab (widget focusável não interativo); as linhas não entram na
  ordem de Tab. O cursor (`Selecao::ativa`) mostra o anel de foco da família por dentro da linha.
  Tab de fora entra com o cursor na linha 0 (ou na última). Ao sair, o cursor permanece.
- **Seleção.** `ModoDeSelecao::{Nenhuma, Unica, Multipla}`. Única: a seleção acompanha o cursor.
  Múltipla: as setas só movem o cursor; Espaço alterna; Shift+↑/↓ e Shift+clique estendem a
  faixa a partir da âncora; Ctrl/Cmd+clique alterna; Ctrl/Cmd+A seleciona tudo; Esc limpa.
  `Selecao` guarda índices na ordem exibida: o app limpa ao mudar ordenação ou filtro.
- **Teclado do corpo.** ↑/↓, PgUp/PgDn, Home/End, Enter (ativa), duplo clique (ativa).
- **Somente leitura.** `ModoDeSelecao::Nenhuma`: navega e ativa, sem marcar nem caixas.
- **Vazio / carregando.** Vazio mostra `TextosDeDados::vazio` ("Nenhum resultado") no corpo;
  carregando mostra barras `skeleton-bg`. Nenhum dos dois chama o closure de itens.
- **i18n.** Todo texto vem do app (`TextosDeDados`, rótulos de linha, rótulos de coluna).
- **Zoom.** Todas as medidas escalam com `pixels_per_point` (zoom do contexto).
- **Acessibilidade.** O corpo tem `widget_info` com nome, total e quantos selecionados; cada item
  tem `widget_info` com rótulo e estado selecionado. Seleção também aparece como barra lateral.
- **Erro/recuperação.** O erro de carga é do app (mostre uma faixa de feedback e passe n = 0).
- **Preferência opcional.** Larguras de coluna, ordenação e filtros são estado do app e podem ir
  para as Preferências.

## Lista virtualizada — `lista_virtual`

- **Propósito:** milhares de itens numa coluna. **Quando usar:** coleções longas de uma coluna;
  não use para vários atributos (tabela) nem para cartões (grade).
- **Anatomia:** corpo com borda `table-grid`; linha com hover `table-row-hover`, selecionada
  `table-row-selected` + barra `color-action-primary-bg`, separador `table-grid`.
- **Variantes:** única, múltipla, somente leitura. **Estados:** padrão, hover, foco, selecionado,
  somente leitura, carregando, vazio (desabilitado: o app usa `add_enabled_ui`).
- **Tamanhos:** altura da linha pela Densidade; altura do corpo em `linhas_visiveis`.
- **Overflow:** o conteúdo do item é recortado à linha; use `Label::truncate`.
- **API:** `lista_virtual(ui, id, &ConfigLista, &mut Selecao, |ui, i, rect| …) -> RespostaDaLista`
  (`mudou`, `ativada`, `resposta`).

## Grade de itens — `grade_de_itens`

- Cartões `tile-bg` (selecionado `tile-selected` + borda `color-action-primary-bg`), em colunas
  que seguem a largura (`colunas_da_grade`), virtualizada por linha de cartões.
- Teclado: ←/→ ±1; ↑/↓ ±colunas; demais como a lista. Foco inicial e retorno como a lista.
- **API:** `grade_de_itens(ui, id, &ConfigGrade, &mut Selecao, |ui, i, rect| …)`.

## Tabela — `tabela`

- **Propósito:** dados em colunas com ordenação, filtro, redimensionamento e lote.
- **Anatomia:** cabeçalho `table-header-bg` (caixa "selecionar tudo" tri-estado, rótulos, triângulo
  de ordem, alça), linha de filtros opcional, corpo virtualizado.
- **Cabeçalho acessível:** cada ordenável é botão focável com `widget_info` "Nome, ordem
  crescente" (estado da ordenação no rótulo e em `selected`); Enter/Espaço/clique alternam
  crescente e decrescente; indicador triangular, nunca só cor.
- **Redimensionar:** arrastar a borda do cabeçalho (cursor de coluna) ou Shift+←/→ com o foco no
  cabeçalho; largura mínima 2,5 linhas; larguras em `&mut Vec<f32>` do app.
- **Filtro:** `EstadoDaTabela::filtros` mostra um campo por coluna `filtravel`; a tabela só
  informa `filtro_mudou`, o app filtra; zero linhas mostra "Nenhum resultado".
- **Lote:** `ModoDeSelecao::Multipla` acrescenta a coluna de caixas; clique na caixa alterna.
- **Eventos (`RespostaDaTabela`):** `ordenou`, `selecao_mudou`, `filtro_mudou`, `ativada`,
  `alternou`, `redimensionou`.
- **Foco inicial/retorno:** Tab percorre caixa, cabeçalhos ordenáveis, campos de filtro e o corpo.
- **Overflow:** células recortadas; barra horizontal quando a soma das larguras passa do espaço.
- **API:** `tabela(ui, id, &ConfigTabela, EstadoDaTabela { larguras, ordem, selecao, filtros },
  |ui, linha, coluna| …) -> RespostaDaTabela`.

## Treegrid e linha expansível — `tabela` + `NoDaLinha`

O app achata a árvore nas linhas visíveis e informa por linha `NoDaLinha { nivel, tem_filhos,
aberto, detalhe }`. A primeira coluna ganha recuo por nível e disclosure (triângulo; aberto e
fechado têm formas distintas). →: abre ou desce ao primeiro filho; ←: fecha ou sobe ao pai; o
clique no triângulo alterna. O pedido sai em `alternou: Option<(linha, aberto)>` e o app muda o
seu estado. Uma linha com `detalhe: true` é uma linha a mais, de largura total (sem caixa nem
seleção) que chama a célula uma vez com a coluna 0: assim a altura continua uniforme.

## Cartão de métrica — `cartao_de_metrica`

Valor grande (1,6 × título), rótulo, variação com seta (↑ ↓ −) e texto, cor `metric-up` ou
`metric-down` pela `favoravel` (custo que sobe é desfavorável: a cor segue o efeito, a seta segue
o número), apoio ("vs. mês anterior"), esqueleto no carregamento, clicável opcional (foco e
`Button`). Fundo `metric-bg`, borda `color-border-visual`, sombra só nas famílias com elevação.
Rótulo acessível: "Rótulo: valor, descrição da variação" (descrição vem do app).

## Legenda — `legenda`

Amostra e rótulo, em linha com quebra ou em coluna. A amostra repete a forma da série
(quadrado, círculo, linha, tracejada); cor pelo token `chart-N`. Interativa: cada item é um
`Checkbox` focável e devolve o índice alternado; item desligado fica esmaecido, vazado e riscado.

## Linha do tempo — `linha_do_tempo`

Coluna de marcadores ligados por `timeline-line`, data, título e descrição quebrada. O estado
escolhe forma e cor (concluído = círculo cheio com visto, atual = anel com ponto, pendente = anel
vazio, erro = círculo com ×, aviso = losango). Interativa opcional: cada evento é um botão.

## Painel de arquivo e prévia — `painel_de_arquivos`, `area_de_previa`

Lista virtualizada de arquivos (nome à esquerda, "tamanho · data" à direita, rótulo acessível com
tipo) ao lado de `area_de_previa` (`preview-bg`, borda, conteúdo recortado; sem item mostra o
texto de vazio do app). O app carrega e desenha a prévia do arquivo do cursor.

## Legenda contínua (`legenda_continua`)

**Propósito:** escala de cor de mínimo a máximo para gráficos coloridos por uma variável contínua (4ª dimensão em 3D, mapa de calor).
**API:** `legenda_continua(ui, rotulo, minimo, maximo, &["chart-1", "chart-3", "chart-5"], largura) -> Response`. As cores são tokens interpolados na ordem dada; com um só token, a barra parte de `color-surface-2`. `minimo`/`maximo` chegam formatados pelo app.
**Configurável:** `legenda_continua_com(ui, &ConfigLegendaContinua) -> Response`. `ConfigLegendaContinua::nova(rotulo, minimo, maximo, cor)` com `.vertical()`, `.comprimento(f32)`, `.espessura(f32)`, `.marcas(&[(f32, String)])` (posição 0..1 e texto formatado pelo app) e `.log(min, max)`. A cor (`FonteDeCor`) é `Tokens(&[&str])` (tema), `Cores(&[Color32])` (paradas do conteúdo) ou `Funcao(&dyn Fn(f32) -> Color32)` (mapa de cor do app, amostrado em 64 passos). Na vertical o mínimo fica embaixo e o máximo em cima, com os textos à direita. Na escala `Log` (valores > 0) a marca é dada como fração linear do valor e desenhada na posição logarítmica; a cor da barra segue a posição, ou seja, o mapa de cor já foi aplicado ao valor normalizado em log. Cor do conteúdo vem do app; o resto (borda, textos) é token.
**Estados:** padrão (não interativa). **Acessibilidade:** rótulo "variável: mínimo a máximo". **Tokens:** os da escala, `color-border-visual`, `color-text-secondary`.
