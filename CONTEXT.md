# Bancada

Casca desktop compartilhada pelos apps (o DAG é o primeiro): Ribbon, Ações, navegação, temas e notificações.

## Linguagem

### Ações

**Chave**:
Ação liga/desliga com o estado vindo do app, desenhada como um interruptor: Ligada (verde), Desligada (cinza), Mudando (anel girando, clique em voo), Atenção (âmbar, ativa mas parada sozinha) ou Erro (vermelho). O clique executa a Ação; o app decide o novo estado. Atenção e Erro trazem o motivo, mostrado na dica.
_Evitar_: toggle, switch

**Botão dividido**:
Ação cujo clique principal executa a própria Ação e cuja seta abre um menu de outras Ações. Diferente da Ação com menu, em que o botão inteiro abre o menu. O KeyTip executa a principal.

### Notificações

**Notificação**:
Mensagem curta que um app mostra fora do conteúdo da página, com o ícone e o nome do app que a emitiu e um Tom.
_Evitar_: Aviso (nome antigo da faixa no topo da página), toast, alerta

**Tom**:
Gravidade de uma Notificação: Neutro, Info, Sucesso, Aviso ou Perigo. Define a cor e se ela some sozinha.
_Evitar_: nível, severidade

**Assunto**:
Rótulo que o app dá a uma Notificação para dizer de que ela trata (Agente, Varredura, Biblioteca...). Notificações do mesmo Assunto se empilham.
_Evitar_: tipo, categoria, prefixo

**Pilha**:
As Notificações de um mesmo Assunto, uma sobre a outra como folhas de um bloco de notas: a mais nova na frente e até 7 anteriores com a pontinha visível; as demais ficam atrás da última.

**Âncora**:
Onde as Pilhas aparecem: no canto inferior direito da Janela ou no canto inferior direito do Monitor.

**Expiração**:
Saída automática de uma Notificação depois de um tempo configurável. Só Notificações de Tom Info e Sucesso expiram; as de Aviso e Perigo ficam até serem dispensadas.

**Dispensar**:
Tirar uma Notificação da Pilha por ação do usuário.

**Leque**:
A Pilha aberta por um clique, com todas as folhas legíveis uma abaixo da outra.

**Repetição**:
Notificação com mesmo Assunto, Tom e texto de uma que já está na Pilha; não vira folha nova, soma um contador (×N) na existente.

**Botão da Notificação**:
Escolha clicável dentro de uma Notificação (Sim, Não, Olhar...), com um id dado pelo app. Pode também levar a um link externo, a uma página do app ou disparar uma Ação.

**Resposta**:
O que a casca devolve ao app sobre uma Notificação: qual Botão foi clicado, ou que ela foi Dispensada ou Expirou.

### Navegação lateral

**Menu lateral**:
A lista de páginas do app à esquerda da Janela, em Grupos de itens. Mostra qual página está aberta e leva a outra com um clique.
_Evitar_: painel de navegação, sidebar

**Estilo do menu**:
O jeito como o Menu lateral se apresenta: Plano, Acordeão ou Submenus. O app define o padrão; o usuário troca por uma Ação da casca e a escolha fica lembrada.

**Plano**:
Estilo do Menu lateral com tudo à mostra, um Grupo abaixo do outro, e os filhos de cada item sempre visíveis, recuados. É o estilo de antes e o padrão.

**Acordeão**:
Estilo do Menu lateral em que os Grupos e os Itens com filhos abrem e fecham no lugar, empurrando o que vem abaixo.
_Evitar_: árvore

**Submenus**:
Estilo do Menu lateral em que tocar num Item com filhos troca o menu pela lista dos filhos, com um cabeçalho "‹ nome do pai" para voltar um nível.
_Evitar_: drill-down, gaveta

**Grupo**:
Conjunto de itens do Menu lateral sob um nome ("Dinheiro", "Inventário"), às vezes com um selo.

**Grupo recolhível**:
Grupo que o usuário pode fechar pelo cabeçalho. Fechado, o cabeçalho mostra a soma dos contadores dos itens dentro (filhos inclusive) e fica destacado se a página aberta está dentro dele.

**Item com filhos**:
Item do Menu lateral que contém outros itens, até três níveis contando ele mesmo. Pode ter página própria ou ser só uma pasta que abre e fecha. Fechado, mostra o próprio contador ou, na falta dele, a soma dos filhos.
_Evitar_: submenu (é o nome de um Estilo), subitem (é o item recuado do jeito antigo)

**Página ativa do menu**:
O item do Menu lateral que corresponde à página aberta: o de mesma rota, ou o da rota que é prefixo dela. Os itens que o contêm ficam destacados quando fechados.

### Design System (2.0)

**Família**:
Direção de arte completa (bancada, bruma, oficina, estudio, alto-contraste): paleta, fonte, métricas, traço dos ícones, lado dos controles da janela. Cada família tem um esquema claro e um escuro.
_Evitar_: tema (para a família inteira), skin

**Esquema**:
Claro ou escuro de uma Família. Família + Esquema = Tema (`bancada-claro`).

**Token primitivo / semântico / de componente**:
Os três níveis do Design System. Primitivo é um papel-base da família (`canvas`, `acao`); semântico é o papel na interface (`color-text-primary`); de componente é o uso num componente (`button-primary-bg`), que sempre aponta para um semântico.

**Modo de compatibilidade**:
Catálogo que soma os temas `tokens.json`/`temas.json` 1.x do app aos do Design System. Ponte para a migração, não destino.

**Densidade**:
Compacta, Padrão ou Confortável: altura de controle, respiros e linhas de tabela (28/34/40). O "confortável" do 1.x é o Padrão do 2.0.

**Cor de conteúdo**:
Cor que pertence ao domínio do app (tabuleiro, partitura, série de gráfico, canvas 3D), e não à interface. É o único lugar em que o app pode usar cor própria.
_Evitar_: cor do tema
