# Galeria do Bancada

O catálogo vivo do Design System, hospedado na própria casca (`Casca::nova(App, ConfigCasca::padrao(..))`).
Cada família de componentes aparece ao lado das fichas (spec §6), e há páginas transversais que
comparam temas, inspecionam tokens, ícones, contraste e foco.

## Como rodar

```sh
cargo run -p bancada-casca --example galeria
cargo test -p bancada-casca --example galeria      # fumaça: todas as rotas nos 10 temas
```

Capturas (Linux, precisa de Xvfb): `crates/bancada-casca/scripts/capturar.sh <binario> "<cena>" saida.png`,
com a cena no formato `rota` ou `rota|tema` (por exemplo `familia:acoes|bruma-escuro`, `t:contraste`).

**Web**: a galeria não tem `index.html` nem `trunk` configurados; só o desktop foi exercitado. O
README do crate descreve o caminho (`Casca::executar_web("canvas")` numa tarefa async): bastaria
um crate `cdylib` que chame `Casca::nova(Galeria, ..)`. O `main` do exemplo é vazio no
`wasm32` por isso. Não verificado num navegador.

## Navegação

- **Menu lateral**: Início, Busca, uma rota por família (Ações, Entrada, Seleção, Navegação,
  Dados, Feedback, Mídia, Casca e janela, Padrões completos) e as páginas transversais.
- **Busca** (campo no alto do menu): localiza fichas de todas as famílias por nome, API, tokens,
  variantes, estados ou propósito (todas as palavras precisam aparecer; sem distinguir
  maiúsculas). O resultado mostra a ficha completa e o link para a família.
- **Página de família**: demonstração à esquerda, fichas à direita (recolhíveis). Cada ficha tem
  o botão **Copiar exemplo** (`ctx.copy_text`) e amostras dos tokens no tema em vigor.

## Eixos (aba "Galeria" do Ribbon)

| Eixo | O que faz |
|---|---|
| Família e esquema | `Pedido::Tema("<familia>-<claro\|escuro>")`: bancada, bruma, oficina, estudio, alto-contraste. |
| Contraste AA/AAA | AAA seleciona a família alto-contraste (texto 7:1); AA volta à última família que não era ela. |
| Densidade | `Pedido::Densidade(Compacta\|Padrao\|Confortavel)`. |
| Escala | `Pedido::Escala(0.85 … 2.0)`; o zoom do egui acompanha. |
| Efeito sólido | Remove sombras de janela e popup do egui e faz os cartões da galeria usarem contorno. Veja abaixo. |
| Idioma | pt-BR, ou RTL simulado (espelha a ordem dos painéis). |
| Foco sempre visível | Desenha o anel de foco (`EstiloDs::anel_de_foco`) em volta do widget focado, em qualquer página. |
| Estado forçado | Padrão ou Desabilitado (desabilita a página inteira). Hover, pressionado, vazio, erro etc. aparecem nas demonstrações. |
| Perfil | Os quatro apps piloto: pacotes de Tema, Densidade e Escala sugeridos pela galeria (não são a configuração real dos apps). |

O Tema, a Densidade e a Escala são lidos de volta do `Context` a cada quadro: a casca é a fonte
da verdade. O painel "Eixos em vigor" do dock os resume.

### Efeito sólido: como cada família decide

`EstiloDs::elevacao()` vem de `Metricas::elevacao_cromo`, que por sua vez lê o campo
`elevacao_cromo` de cada família em `crates/bancada-design/dados/design-system.json` (o artefato
aprovado do Design System). Hoje só a **Bruma** eleva o cromo (sombra em popups, menus e cartões);
**Bancada**, **Oficina**, **Estúdio** e **Alto contraste** usam contorno de 1 px, sem sombra. Se
o dado mudar, esta página muda junto com ele.

O eixo "Efeito sólido" força o comportamento de contorno: zera `window_shadow` e `popup_shadow`
do egui e os cartões da galeria passam a ter só borda. Ao desligar, a galeria pede o Tema de
novo para a casca reaplicar o estilo original.

## Páginas transversais

1. **Cenas lado a lado**: a mesma cena (cartão, botões, campo com foco, lista com selos) em
   dois temas. O tema ativo vive no `Context`; a segunda cena é pintada com as cores do `TemaDs`
   do outro tema (`TemaResolvido.ds`, `cor_egui`), e as duas passam pela mesma função, que recebe
   as cores numa struct. Sombra ou contorno seguem a métrica de cada família.
2. **Inspetor de tokens**: primitivos, semânticos e componentes de qualquer tema, com amostra
   (sobre um xadrez para os translúcidos), hex e origem (componente → semântico → primitivo de
   mesmo valor). Filtro por texto; clicar no nome copia.
3. **Catálogo de ícones**: os desenhos de `ids_do_catalogo()` na família de fonte
   `bancada-icones-base`, com filtro por nome ou domínio e tamanhos 16/20/24/32. O traço segue
   a família do tema (a casca troca a fonte ao trocar de tema). O sufixo "(espelha)" marca os que espelham no RTL.
4. **Relatório de contraste**: `bancada_design::contraste::relatorio` do tema escolhido, mais um
   resumo dos dez temas. Falhas aparecem com a palavra "FALHA" além da cor; o filtro mostra só elas.
5. **Contrato de foco**: uma sonda com widgets de vários tipos; a página registra a ordem em que
   o foco passou (Tab e Shift+Tab) e numera os widgets.

## Limites conhecidos

- **RTL**: o egui não tem shaping bidirecional nem layout RTL de verdade; pior, `egui::Grid`
  entra em pânico dentro de um layout de direção invertida. Por isso o "RTL simulado" só
  espelha a ordem dos painéis da galeria; o texto das demonstrações continua da esquerda para a
  direita. Ícones que espelham estão marcados no catálogo.
- **Estado forçado** impõe só Desabilitado: o egui decide hover e pressionado pelo ponteiro.
- **Ordem de Tab**: o egui não expõe a lista de widgets focáveis, só o foco atual; a página
  mostra a ordem observada. A ordem real é a de criação dos widgets no quadro.
- **Efeito sólido** não achata tokens translúcidos dos componentes (eles continuam
  `EstiloDs::cor`, com alfa quando o tema define); só tira sombras.
- **Perfis** são sugestões da galeria.
- A barra de título, o menu de sistema e o Snap dependem do host (`CapacidadesDaJanela`); a
  página "Casca e janela" lista as exceções do host em que roda.
- As capturas por Xvfb precisam de `libxkbcommon-x11`; sem ela o exemplo não abre janela.
