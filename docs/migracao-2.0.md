# Bancada 2.0 — guia de implementação e migração

Para quem começa um app novo e para quem já usa o Bancada 1.x (Seu-Bolso-Feliz, math-derive, Piano-Tutor) ou tem uma cópia da casca (Chess-Studio). As decisões por trás deste guia estão em [`docs/adr/`](adr/).

## 1. O que muda em uma frase

No 1.x o app trazia a aparência e o Bancada a desenhava. No 2.0 **o Bancada é dono da aparência**: paleta, tipografia, métricas, ícones, cromo da janela e componentes vêm do Design System. O app escolhe a família e cuida do domínio.

## 2. Divisão de responsabilidades

### Passa a ser exclusivo do Bancada

| Área | Antes (1.x) | 2.0 |
|---|---|---|
| Paleta de base | `tokens.json`/`temas.json` copiados em cada app | `bancada-design`: 5 famílias × claro/escuro, 3 níveis de token (ADR-0001) |
| Catálogo de temas | lista do app | 10 temas do DS e, em compatibilidade, os do app (ADR-0002) |
| Tipografia da interface | `fonte_interface` (Manrope etc.) | fonte da família, embutida (ADR-0004) |
| Ícones de interface | Material Symbols, Phosphor, fonte própria | catálogo de 163 ícones, traço por família |
| Métricas (alturas, respiros, raios, foco, bordas) | `tokens.json` | métricas da família × Densidade |
| Densidade | 2 níveis | 3 níveis, com migração automática (ADR-0003) |
| Moldura da janela | nativa ou faixa do app | barra própria do Bancada (ADR-0006) |
| Abas fixas da Ribbon | do app | Arquivo, Início, Inserir e Exibir são da casca; os comandos `editar.*` e `arquivo.*` são da casca |
| Tempos de dica e de movimento | constantes no app | Design System (550/300/180 ms) |
| Seletor de símbolos e emoji | paleta própria (math-derive) | `inserir.simbolo`, Ctrl/Cmd+Shift+Espaço (ADR-0009) |
| Componentes de formulário, dados, feedback e mídia | widgets do egui pintados à mão | inventário §6 em `componentes::*` (ADR-0005) |
| Contraste | conferido à mão | relatório automático; CI falha abaixo de AA (AAA no alto-contraste) |

- **Fontes de reserva de símbolos e emojis (2.0.x):** com a feature `fontes-de-simbolos` (padrão) a casca instala Noto Emoji (monocromática), Noto Sans Math, Symbols e Symbols 2 como últimas reservas da `Proportional`, da `Monospace` e da forte. O app pode tirar as fontes de emoji e de símbolos que só existiam para o seletor de caracteres (o seletor deixa de mostrar chip com código hexadecimal na maioria dos casos). Fontes de domínio (Bravura, matemáticas de composição, peças de xadrez) continuam como famílias nomeadas. Quem não quer os ~1,04 MiB desliga a feature (`default-features = false`).

### Continua sendo do app

- Domínio, rotas, Ações, abas e grupos da Ribbon próprios, painéis, navegação lateral e textos (Fluent).
- Estado de cada componente (`&mut T`): o componente desenha e devolve eventos.
- Fontes de **domínio** como famílias nomeadas próprias: Bravura (Piano), fontes matemáticas (math-derive), peças de xadrez (Chess). Não vale substituir a `Proportional`.
- Cores de **conteúdo** que não são interface, como o tabuleiro, a partitura, as séries de gráfico e o canvas 3D. Use primeiro os tokens `chart-*` e `color-canvas`, e só então cores próprias documentadas.
- Onde gravar dados. Preferências de interface têm caminho recomendado (ADR-0007).

### Pode estender

- **Componentes:** compondo os do Bancada ou desenhando com `EstiloDs` (cores e medidas por nome de token).
- **Ícones:** `FamiliaDeIcones::com_base()` aceita glifos próprios para nomes de domínio. O glifo do app vence o do catálogo quando os nomes coincidem.
- **Temas:** um tema de terceiro entra por `Catalogo::instalar` com `Manifesto` e versão (ADR-0008) e deve passar no relatório de contraste (`bancada_design::contraste::falhas` vazio; `instalar` não verifica sozinho).
- **Abas e grupos:** a Ribbon recebe abas do app ao lado das fixas, e abas contextuais (`Guia`).
- **Preferências:** `bancada-preferencias` com `Declaracao<T>` e GUID v5 do app.

### Não pode

- Criar nome de token novo no app. Ele entra pelo `design-system.json`.
- Pintar interface com `Color32` literal. Os linters de revisão e os testes de magenta pegam.
- Chamar `ctx.set_fonts` depois do primeiro quadro. Use `definicoes_de_fontes` na `ConfigCasca` ou `ctx.add_font`.
- Sobrescrever `Visuals` ou `Style` globais depois que a casca aplica o tema.
- Redefinir a barra de título, o lado dos controles da janela ou os tempos de dica num tema do DS.
- Usar `egui::Grid` em layout RTL (o egui entra em pânico).

## 3. App novo

```rust
use bancada_casca::{Casca, ConfigCasca};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = ConfigCasca::padrao("Meu App");
    config.id_app = Some("meu-app".into());          // pasta das preferências
    // config.tema_inicial = "bruma-escuro".into();   // padrão: bancada-claro
    Casca::nova(MeuApp, config)?.executar()?;
    Ok(())
}
```

Checklist:
1. `[dependencies] bancada-casca = { git = "…/bancada", tag = "v2.0.0" }`. As features padrão já trazem as fontes.
2. Componentes de `bancada_casca::componentes::{acoes, entrada, selecao, navegacao, dados, feedback, midia}`. Fichas em [`docs/componentes/`](componentes/).
3. Cores de interface por `EstiloDs::do_contexto(ctx).cor("…")`. Nomes em `bancada_design::{SEMANTICOS_OBRIGATORIOS, COMPONENTES}` e no inspetor de tokens da galeria.
4. Rode a galeria (`cargo run -p bancada-casca --example galeria`) para escolher componentes e conferir as 5 famílias.
5. Nos testes do app: `bancada_casca::teste::acoes_sem_icone` e um teste de fumaça percorrendo os 10 temas.

## 4. App existente: caminho em três degraus

**Degrau 1 — subir sem mexer em código (compatibilidade).** Troque o pin para `v2.0.0`. `ConfigCasca::nova(titulo, tokens, temas)` continua aceito: o app ganha os 10 temas do DS na lista e os temas dele continuam lá, com os mesmos ids. Ajustes obrigatórios:
- `match` em `Densidade` ganha o braço `Padrao`. `Densidade::Confortavel` no código 1.x vira `Densidade::Padrao` (mesmos 32 px).
- As abas fixas têm ids `casca.aba.arquivo`, `casca.aba.inicio`, `casca.aba.inserir` e `casca.aba.exibir` (`ids::ABA_*`). Uma aba do app com um desses ids se funde à fixa; com outro id, a do app aparece ao lado. Para pôr grupos do app numa aba fixa, use o id dela.
- Os KeyTips **A**, **I**, **N** e **X** são reservados pelas abas fixas (`ribbon::KEYTIP_*`): `validar_abas` recusa uma aba do app com uma dessas letras. Troque a letra (o math-derive trocou o Notebook de N para O).
- A casca abre na aba fixa **Início**, e não mais na primeira aba do app. Se o app precisa abrir numa aba própria, peça-a no primeiro quadro com `pedidos::pedir(ctx, Pedido::AbrirAba(id))`.
- Se o app desenhava a própria faixa de título, remova-a ou use `moldura = Moldura::Nativa`.
- Preferências 1.x migram sozinhas ao ler (`formato` ausente → `confortavel` vira `padrao`).

**Degrau 2 — adotar uma família.** Escolha a família do app e grave `tema_inicial = "<familia>-claro"`. Tire os temas próprios do catálogo, ou deixe-os como opção "clássica" por uma versão. Troque o uso de `Paleta`/`cor("…")` por `EstiloDs`. Remova a `fonte_interface`.

**Degrau 3 — trocar widgets próprios por componentes.** Substitua formulários, tabelas, banners, selos e controles de transporte próprios pelos do inventário. Apague o JSON de tokens (`ConfigCasca::padrao`).

## 5. Por app

### Seu-Bolso-Feliz (pin git `ae735f9`, 5 crates)
- **Hoje:** 20 temas próprios (padrão `salvia`, `SBF_TEMA`), uma `Paleta` própria de ~36 campos com `gold*`, `hero-*` e `scrim`, Material Symbols mapeados para 12 nomes da casca, Manrope + Instrument Serif instaladas antes da casca, preferências em `preferencias-da-janela.json` embutindo as `Preferencias` da casca, e web em React com `tokens.css`.
- **Degrau 1:** compila com os ajustes da seção 4. `hero-*` e `toast-*` continuam disponíveis nos temas do DS, herdados do JSON do app. O arquivo de preferências migra sozinho.
- **Família sugerida:** `bancada` (clara/escura), que é a direção aprovada no artefato. `salvia` pode ficar como tema de compatibilidade por uma versão.
- **Sai do app:** a `Paleta` própria (use `EstiloDs`; `gold` → `color-warning`, `hero-*` → `color-surface-*` mais `color-action-primary-*`), o mapeamento de Material Symbols (o catálogo cobre os 12 nomes) e a Manrope como fonte de interface. Instrument Serif pode ficar como fonte nomeada para números de destaque (`hero-number`).
- **Web:** troque `tokens.css` por `crates/bancada-design/exportado/bancada.css` (as mesmas variáveis `--color-*` e as classes por família e esquema).
- **Componentes a adotar:** `dados::tabela` (lançamentos com seleção em lote), `acoes::barra_contextual`, `dados::cartao_de_metrica`, `feedback::Banner` e `entrada::Campo::numero` (locale pt-BR). A cena "Seu Bolso Feliz" da galeria mostra o arranjo.

### math-derive (dependência por path, checkout irmão)
- **Hoje:** 20 temas copiados (inicial `salvia`), cerca de 28 chamadas a `cor_do_tom`, cerca de 52 `Color32` literais (`canvas_3d`, `grafico`), fontes matemáticas próprias, `symbol_palette.rs`, `FamiliaDeIcones::base()` e, no web, `arquivo_de_preferencias("math-derive/casca.json")`.
- **Degrau 1:** sem mudança de API além da Densidade. `cor_do_tom` continua.
- **Família sugerida:** `estudio` (documento longo, leitura) ou `bancada`.
- **Sai do app:** `symbol_palette.rs`, trocado por `abrir_seletor_unicode(ctx, ancora, origem, ConfigSeletor::math())` e `inserir_no_campo` (texto editado fora do quadro, como células de notebook: `inserir_no_texto`, `inserir_na_selecao`, `inserir_em_intervalo`, em caracteres). Tudo vem de `bancada_casca` (`bancada_casca::bancada_unicode` reexporta o crate; não há dependência direta). O atalho Ctrl/Cmd+Shift+Espaço já vem na Ação `inserir.simbolo` e chega em `AppCasca::ao_inserir_simbolo`; `definir_busca_do_seletor` e `abrir_seletor_unicode_com_busca` preenchem a busca (por exemplo `U+2135`). Itens do app longos (`sqrt(x)`) cabem na célula e o detalhe mostra o trecho e o nome, não os códigos. Os literais de interface também saem. Os literais de gráfico passam para `chart-*`; os do canvas 3D ficam no app como cor de conteúdo, documentados.
- **Botão Ω no campo de entrada:** `CelulaNotebook::new(..).com_simbolos(true)` e `ConfigMoldura::new(..).com_simbolos(true)` põem um botão fixo na borda direita da entrada que abre o seletor (origem `id_entrada_celula(id)`) sem tirar o foco do editor; a escolha entra com `inserir_na_celula(ctx, id, &mut codigo, &e.texto)` (ou `inserir_no_campo_por_id`). Na moldura a casca desenha o botão e reserva a largura: o `corpo_entrada` recebe um `ui` mais estreito. Qualquer campo do DS: `Campo::novo(..).id(..).com_simbolos()`, origem `Campo::id_do_texto(id)`. **Quebras:** `EventoCelula` ganhou `InserirSimbolo` (o enum não é `#[non_exhaustive]`: `match` exaustivo precisa de braço novo ou `_`) e `ConfigMoldura` ganhou o campo `com_simbolos` (quem monta por literal acrescenta `com_simbolos: false`; `ConfigMoldura::new` não muda). O padrão é desligado.
- **Botão Ω fora da moldura completa (2.0.x):** para o `TextEdit` do próprio app, `botao_de_simbolos(ui, id)` (ao lado do campo), `botao_de_simbolos_em(ui, rect, id)` (sobre a borda direita de uma moldura do app) e `largura_do_botao_de_simbolos(ui)` (a largura a reservar); veja `docs/componentes/entrada.md`. Na moldura da célula: a margem se ajusta à maior palavra de estado ("Desatualizada" cabe), `corpo_entrada`/`corpo_saida` recebem o `item_spacing` do `ui` do app (antes zero), a célula ganhou recuo interno (`Medidas::inset`; `.recuo(0.0)` devolve o visual antigo), `.largura_minima(pt)` e `.saida_em_largura_total(true)`. `ConfigMoldura` ganhou os campos `saida_em_largura_total`, `recuo` e `largura_minima` (por literal, acrescente `saida_em_largura_total: false, recuo: None, largura_minima: None`; `ConfigMoldura::new` não muda). Idioma em tempo de execução: `Pedido::DefinirIdioma(Idioma)` / `definir_idioma(ctx, idioma)` / `Casca::definir_idioma`; `Pedido` não é `#[non_exhaustive]` (um `match` exaustivo precisa do braço novo).
- **Fica:** as fontes matemáticas, como família nomeada, nunca na `Proportional`.
- **math-derive (2.0.x):** (1) cabeçalho do app fora da caixa da entrada: `CelulaNotebook::moldura_com_cabecalho(ui, id, &cfg, cabecalho, entrada, saida)`; ou, para desenhar a própria caixa, `ConfigMoldura::sem_caixa_de_entrada(true)`. (2) A célula deixa de ficar 1 pt mais larga que o espaço disponível (a borda entra na conta desde o início; a caixa da saída reserva a borda em todos os estados, então uma saída neutra ganha 1 pt de respiro interno). (3) `ConfigMoldura::sem_modos_de_teclado()` / `CelulaNotebook::sem_modos_de_teclado()` liberam `Enter`, `Shift+Enter`, `Ctrl+Enter` e `Esc` para os atalhos do app (F4/F5/F6). (4) O seletor não mostra mais emojis sem glifo como chip com código hexadecimal (testa também famílias nomeadas, como uma de emoji do app). (5) `botao_de_simbolos_com` / `botao_de_simbolos_em_com` e `config_de_simbolos` em `Campo`, `CelulaNotebook` e `ConfigMoldura` passam o `ConfigSeletor` do app. (6) O foco volta ao editor do app (id diferente de `origem`) ao fechar o seletor. **Quebra de fonte:** `ConfigMoldura` ganhou os campos `config_simbolos`, `sem_modos_de_teclado` e `sem_caixa_de_entrada` (por literal, acrescente `config_simbolos: None, sem_modos_de_teclado: false, sem_caixa_de_entrada: false`; `ConfigMoldura::new` não muda). (7) Margem: `ConfigMoldura::margem(pts)` fixa a largura (o padrão mede a maior palavra de estado, ~99 px em PT_BR) e `margem_compacta(true)` mostra só a marca e um selo do estado. (8) `sem_caixa_de_saida(true)` tira fundo, borda e margem interna da saída (~16 px a menos de altura); `Erro`/`Desatualizada` ficam sinalizadas só pela margem. (9) Com `sem_modos_de_teclado` a margem não entra mais na ordem do Tab. **Quebra de fonte (7–8):** `ConfigMoldura` ganhou os campos `margem`, `margem_compacta` e `sem_caixa_de_saida` (por literal, acrescente `margem: None, margem_compacta: false, sem_caixa_de_saida: false`; `ConfigMoldura::new` não muda).
- **Célula de notebook com editor próprio:** `CelulaNotebook::moldura` (e `moldura_sem_saida`) entrega as áreas de entrada e saída ao app, com `ConfigMoldura`; o editor usa `TextEdit::id(id_entrada_celula(id))`. Para compor à mão: `reservar_fundo_celula`, `pintar_fundo_celula`, `pintar_margem_celula`, `cor_da_saida`. A API de `CelulaNotebook::new(..).show(ui)` não mudou.
- **Quebras da célula (um ajuste cada):** `EstadoCelula` ganhou `Desatualizada` (resultado antigo depois que uma dependência mudou) e agora é `#[non_exhaustive]`: todo `match` do app sobre ele precisa de braço para `Desatualizada` ou `_`. `RotulosCelula` ganhou o campo `desatualizada`: quem monta o struct por literal acrescenta `desatualizada: "..."` (ou parte de `RotulosCelula::PT_BR` com `..`).
- **Componentes a adotar:** `midia::CelulaNotebook`, `midia::alternador_de_representacao` (fórmula/gráfico/tabela com buffers preservados), `midia::regua_de_zoom` e `dados::legenda`.

### Piano-Tutor (pin git `456cb25`)
- **Hoje:** 8 temas (padrão `grafite`) duplicados em `estado.rs` (`TEMAS`), fonte de ícones própria na faixa PUA, Bravura via `definicoes_de_fontes`, `id_app "piano-tutor"`, `EstiloMenu::Submenus`, cerca de 153 `Color32` literais e perfis SQLite que guardam o JSON das `Preferencias` na seção `CASCA`.
- **Degrau 1:** os perfis SQLite migram ao ler, porque a migração está no `Deserialize`. Mantenha `definicoes_de_fontes` para a Bravura.
- **Atenção à PUA:** a fonte própria de ícones e o catálogo do Bancada usam U+E000…. Desenhe os glifos do app sempre por `FamiliaDeIcones::glifo_e_familia`, nunca `get` + família da casca.
- **Família sugerida:** `estudio` escuro para a sessão de estudo, ou `oficina`.
- **Sai do app:** a lista `TEMAS` duplicada em `estado.rs` (o catálogo vem da casca) e os literais de interface. Os da partitura e do teclado ficam como cor de conteúdo.
- **Componentes a adotar:** `midia::controles_de_transporte`, `midia::scrubber` (região de loop, marcadores), `feedback::Progresso` e `selecao::EscolhaDeDispositivo` (entrada MIDI, com rótulo persistido se o dispositivo sumir).
- **Preferências próprias:** são boas candidatas a `bancada-preferencias` com `ArmazenamentoSqlite` no mesmo banco dos perfis.
- **2.0.2:** o Piano-Tutor usa o menu de contexto por item (`AppCasca::item_tem_menu_de_contexto` / `menu_de_contexto_do_item`, para ações sobre um curso ou lição na árvore) e a largura persistida do menu lateral (`Preferencias::largura_menu`). Enquanto a tag `v2.0.2` não existe, fixe pelo `rev` do branch `claude/bancada-2.0.2`; troque para `tag = "v2.0.2"` depois do merge. Quem monta `Preferencias` por literal acrescenta `largura_menu: None`.

### Chess-Studio (sem dependência do Bancada)
- **Hoje:** cópias próprias de `ui_theme`, `ribbon`, `palette` e `i18n`, 22 temas, Phosphor e preferências em `chess-store` (SQLite), com a densidade gravada pelo nome `Debug`.
- **Não existe degrau 1:** a migração é a adoção da casca. Estimativa: 1 a 2 semanas.
  1. Hospedar o app em `Casca::nova` com `ConfigCasca::nova(titulo, tokens, temas)` usando o `tokens.json` atual do Chess, que já é o formato que a casca lê.
  2. Apagar as cópias de Ribbon, paleta e i18n e mapear os comandos para `Acao` e `Aba`.
  3. Traduzir a densidade gravada: `Compact` → `compacta`, `Comfortable` → `padrao`.
  4. Mapear Phosphor → catálogo do Bancada. Os nomes que faltarem viram glifos do app via `com_base`.
  5. Escolher a família (sugestão: `oficina`) e apagar os 22 temas de interface. As cores do tabuleiro continuam do app como cor de conteúdo.
- **Componentes a adotar:** `selecao::Stepper` e `entrada::Campo::caminho` no assistente de PGN, `navegacao::split_panes`, `navegacao::secao_do_inspetor` e `dados::linha_do_tempo` (lances). A cena "Chess-Studio" da galeria mostra o arranjo.

## 6. Verificação depois de migrar

- `cargo test` do app com um teste que percorre os temas do catálogo sem pânico.
- Galeria aberta ao lado, para comparar o mesmo componente nas 5 famílias.
- `grep -rn "Color32::from_rgb\|Color32::from_hex" src/` deve listar só cores de conteúdo documentadas.
- Abrir com preferências antigas e conferir tema, densidade e dock restaurados.

## 7. Limites conhecidos do 2.0.0

- A casca ainda grava as preferências em JSON. `bancada-preferencias` está pronto e é recomendado para o app, mas a casca só vai adotá-lo numa 2.x (ADR-0007).
- RTL: o egui não suporta `Grid` invertido, então a galeria só espelha os painéis.
- Acessibilidade: o egui 0.36 não expõe `expanded`, `level`, `haspopup` nem estado misto do checkbox. As fichas registram cada caso.
- Movimento reduzido: o egui não lê a preferência do sistema. `animation_time == 0` ou `feedback::definir_movimento_reduzido` desligam as animações.
- **Barras de rolagem (2.0.x):** o tema da casca define `spacing.scroll`: barra sólida visível (10 px na Densidade padrão), que reserva espaço ao lado do conteúdo. O app que forçava `ScrollStyle::solid()` pode remover o código; `ConfigCasca::rolagem(EstiloDeRolagem::Flutuante)` ou `definir_rolagem(ctx, ..)` escolhem a barra fina sobre o conteúdo (ainda visível parada). Quem fixa `style.spacing.scroll` no próprio `Context` depois da casca continua mandando.
- **Rolagem e moldura (2.0.x):** `Preferencias::rolagem` (`Option`, `#[serde(default)]`) grava o estilo de rolagem escolhido por `definir_rolagem`/`Pedido::DefinirRolagem`; arquivo antigo sem o campo deixa valer o `ConfigCasca::rolagem`. `ConfigMoldura` ganhou `esmaecer_desatualizada` (padrão `true`) e `vao_da_margem` (padrão `0.0`): quem a monta por literal os acrescenta. `config_de_simbolos(..)` passou a ligar o botão Ω; quem o chamava sem `com_simbolos(true)` agora vê o botão (use `com_simbolos(false)` depois para manter desligado). **Ω no campo (2.0.x):** `ConfigMoldura::simbolos_no_campo(true)` (com `com_simbolos`; padrão `false`) põe o Ω **dentro do campo do app**, na borda direita, em vez do canto do bloco: a moldura não reserva largura nem desenha o botão do canto; depois do `corpo_entrada` ela chama `botao_de_simbolos_em_com` sobre o `Response::rect` do editor devolvido (estendido até a borda direita da coluna), com `origem = id_entrada_celula(id)` e a `config_de_simbolos`. O app reserva a largura no próprio editor (`desired_width(ui.available_width() - largura_do_botao_de_simbolos(ui))`, senão o texto passa por baixo). Há um único Ω por célula. O clique emite `InserirSimbolo`; numa célula inativa (entrada sem foco) emite `EntrouNaEdicao` (ativação) no lugar, e o seletor abre igual. `ConfigMoldura` ganhou o campo `simbolos_no_campo` (por literal, acrescente `simbolos_no_campo: false`; `ConfigMoldura::new` não muda).
