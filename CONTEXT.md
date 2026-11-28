# Bancada

Casca desktop compartilhada pelos apps (o DAG é o primeiro): Ribbon, Ações, navegação, temas e notificações.

## Linguagem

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
