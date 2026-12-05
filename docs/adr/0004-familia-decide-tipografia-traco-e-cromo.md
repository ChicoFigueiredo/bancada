# ADR-0004 — A família decide tipografia, traço dos ícones e cromo da janela

**Estado:** aceita · **Data:** 2026-12-04

## Decisão
Num tema do Design System, os itens abaixo são **exclusivos do Bancada** e acompanham a família:
- **Fonte da interface:** a regular e a forte da família, mais JetBrains Mono, todas embutidas sob a feature `fontes-embutidas`, que é padrão. A troca usa `set_fonts` lendo as definições em vigor, então as fontes do app continuam como fallback.
- **Traço dos ícones:** 1,5 redondo (bancada e estudio), 1,75 redondo (bruma), 1,5 reto (oficina), 2 reto (alto-contraste). São quatro fontes com os mesmos códigos.
- **Métricas:** altura de controle, respiros, raios, borda, anel de foco, barra de título e toolbar.
- **Lado dos controles da janela:** a Bruma os põe no início. Antes, `definir_aparencia_da_barra` era chamado pelo app; agora o tema sobrescreve.
- **Tempos de dica e de movimento:** 550 ms de hover, 300 ms para troca entre vizinhos, 180 ms de entrada.

A `fonte_interface` do app só vale em temas de compatibilidade.

## Consequências
- Um app perde o controle da tipografia de base. Fontes de domínio (Bravura no Piano, fontes matemáticas no math-derive) continuam permitidas como famílias nomeadas próprias.
- `instalar_traco` e `definir_aparencia_da_barra` viram detalhes internos para quem usa a casca inteira.
