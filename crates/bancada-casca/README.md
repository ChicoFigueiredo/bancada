# bancada-casca

A shell desktop compartilhada pelo Seu Bolso Feliz e pelo Chess Studio (ADR-018 do SBF), em
**egui 0.36 / eframe 0.36 puro** (renderizador glow), sem Bevy e sem domínio. Extraída e
portada do Chess Studio (`ribbon/`, `palette.rs`, `ui_theme/`, `i18n.rs`, `chess-input`
`actions.rs`/`controls.rs`), com identificadores em português.

```
┌ barra de título: Barra de Acesso Rápido · título da página ─────────────────────┐
│ Ribbon: Arquivo | abas do app | abas contextuais                                │
│   corpo clássico / simples / recolhido (Ctrl+F1) · KeyTips (Alt)                 │
├ navegação ─┬ ◀ ▶ trilha › ... ───────────────────────────────┬ dock (egui_tiles)┤
│ grupos     │ centro: o app desenha a página da rota           │ painéis do app   │
│ itens      │ (link_item em todo nome; Ctrl+clique = flutuante)│                  │
├────────────┴──────────────────────────────────────────────────┴──────────────────┤
│ barra de status: segmentos do app                                               │
└──────────────────────────────────────────────────────────────────────────────────┘
 por cima: Paleta (Ctrl+K) · Mapa de atalhos (Ctrl+/) · painéis flutuantes (destacáveis
 em janela do sistema) · bastidores (aba Arquivo)
```

## Como o app se liga

O app é um `impl AppCasca`. A casca **pergunta** a cada quadro (Ações, abas, navegação,
painéis, status, bastidores) e **avisa** (`ao_executar`, `ao_abrir_rota`,
`ao_clicar_status`). De dentro do desenho, o app **pede** à casca só com o `egui::Context`:
`link_item`, `abrir`, `abrir_flutuante`, `executar` e `pedir(ctx, Pedido::…)`.

```rust
use bancada_casca::{
    Aba, Acao, AppCasca, Atalho, Casca, ConfigCasca, Elo, Grupo, GrupoNavegacao,
    ItemNavegacao, Local, Rota, egui, link_item,
};

struct MeuApp;

impl AppCasca for MeuApp {
    fn acoes(&self) -> Vec<Acao> {
        vec![
            Acao::nova("triagem.descartar", "Descartar")
                .icone("delete")
                .keytip("X")
                .atalho(Atalho::tecla(egui::Key::Delete)),
            Acao::nova("lote.enviar", "Enviar ao servidor")
                .desabilitada("Chega na fatia 3, com a caixa de entrada"),
        ]
    }
    fn abas(&self) -> Vec<Aba> {
        vec![Aba::nova("triagem", "Triagem", "T")
            .grupo(Grupo::novo("triagem", "Triagem", &["triagem.descartar"]))
            .grupo(Grupo::novo("lotes", "Lotes", &["lote.enviar"]))]
    }
    fn navegacao(&self) -> Vec<GrupoNavegacao> {
        vec![GrupoNavegacao::novo("Inventário", vec![
            ItemNavegacao::novo("fornecedores", "Fornecedores", "store").contagem(12),
            ItemNavegacao::novo("hoje", "Hoje", "today").indisponivel("fatia 2", "Chega com o livro-caixa"),
        ])]
    }
    fn rota_inicial(&self) -> Rota { Rota::nova("fornecedores") }
    fn trilha(&self, rota: &Rota) -> Vec<Elo> {
        match rota.como_texto() {
            "fornecedor:energia" => vec![Elo::link("Fornecedores", "fornecedores"), Elo::texto("Energia Exemplo")],
            _ => vec![Elo::texto("Fornecedores")],
        }
    }
    fn desenhar_pagina(&mut self, ui: &mut egui::Ui, rota: &Rota, _local: Local) {
        if rota.como_texto() == "fornecedores" {
            link_item(ui, "Energia Exemplo", "fornecedor:energia");
        }
    }
    fn ao_executar(&mut self, _ctx: &egui::Context, id: &str) {
        // grava a decisão etc.
        let _ = id;
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = ConfigCasca::nova(
        "Seu Bolso Feliz",
        include_str!("tokens.json"),
        include_str!("temas.json"),
    );
    config.tema_inicial = "salvia".into();
    Casca::nova(MeuApp, config)?.executar()?;
    Ok(())
}
```

Exemplo completo, com tudo ligado: `cargo run -p bancada-casca --example demonstracao`
(dados fictícios em `tests/comum/app_exemplo.rs`).

## API pública, por parte

| Parte | Tipos e funções | Observações |
|---|---|---|
| App | `AppCasca` | obrigatórios: `acoes`, `abas`, `navegacao`, `rota_inicial`, `trilha`, `desenhar_pagina`, `ao_executar`. O resto tem padrão. |
| Janela | `Casca::nova(app, ConfigCasca)`, `.executar()` (só desktop), `.executar_web(canvas_id)` (só wasm), `.desenhar(ui)` | `desenhar` é o quadro inteiro (testes headless usam `Context::run_ui`). `casca.app` e `casca.estado` são públicos. |
| Ações | `Acao` (builder: `icone`, `atalho`, `dica`, `keytip`, `alternancia(marcada)`, `desabilitada(motivo)`, `habilitada_se`, `fora_da_paleta`), `ListaDeAcoes` | lista única: ids únicos e atalho sem conflito (validados a cada quadro; erro vai para a barra de status, sem derrubar a janela). |
| Ação com menu | `Acao::nova("filtro.estado", "Estado").menu(&["filtro.todos", "filtro.abertos"])` | executar a Ação abre o menu com as Ações dadas (da lista única); o app recebe só a escolhida. |
| Ações da casca | `ids::{VOLTAR, AVANCAR, PALETA, MAPA_DE_ATALHOS, RIBBON_RECOLHER, RIBBON_CLASSICO, RIBBON_SIMPLES, DENSIDADE_COMPACTA, TELA_CHEIA, MODO_FOCO, MENU_PLANO, MENU_ACORDEAO, MENU_SUBMENUS}`, `ids::painel("detalhe")` | o app as põe nas abas como qualquer Ação (ex.: as caixas de painel na aba Exibir). Atalhos reservados: Alt+←/→, Ctrl+K, Ctrl+/, Ctrl+F1, F10 (Foco), F11 (tela cheia). Alt+letra abre os KeyTips direto na aba. |
| Atalhos | `Atalho::{tecla, ctrl, alt}`, `.com_shift()`, `Atalho::ler("Ctrl+Shift+K")` | modificadores comparados com exatidão. Com um campo de texto em foco, só disparam os com Ctrl ou Alt, ou os de Ações com `.dispara_digitando()` (seção abaixo). |
| Ribbon | `Aba::nova(id, rótulo, keytip).contextual(visível).grupo(Grupo::novo(id, rótulo, &[ids]))`, `ModoRibbon` | por padrão a primeira Ação do grupo é Grande e o resto Médio; `Grupo::novo(..,&[]).grande(id).media(id).pequena(id)` declara o tamanho de cada Ação (Grande: ícone 32 e rótulo em 2 linhas; Médio: ícone 16 e rótulo ao lado; Pequeno: só o ícone, rótulo na dica), `.icone(nome)` e `.prioridade(n)` guiam a redução: sem largura, o clássico reduz os grupos de menor prioridade (Grandes viram Médios, tudo vira Pequeno, por fim o grupo recolhe num botão que abre um painel). As abas fixas Arquivo, Início, Inserir e Exibir existem sempre (seção abaixo). |
| Bastidores | `SecaoBastidores`, `desenhar_bastidores`, `vista::opcoes_de_aparencia(ui, &textos)` | a vista Arquivo (seção abaixo). `opcoes_de_aparencia` desenha Tema (por família), Densidade e Escala. |
| Navegação | `Rota` (opaca), `GrupoNavegacao` (`selo`, `id`, `recolhivel()`, `recolhido_por_padrao()`), `ItemNavegacao` (`contagem`, `indisponivel(selo, motivo)`, `filhos(vec![…])`, `ItemNavegacao::pasta(rótulo, ícone)`, `id`, `subitem()`), `Elo`, `Historico`, `Local` | o item ativo acende por igualdade ou prefixo (`fornecedor` acende em `fornecedor:energia`), inclusive nos filhos. Veja "Menu lateral em níveis" abaixo. |
| Link de item | `link_item(ui, rótulo, rota)` | clique abre no mesmo lugar (centro, ou no próprio flutuante); Ctrl+clique ou botão do meio abre num flutuante novo. |
| Página de item | `vista::abas_de_pagina(ui, rota, &[AbaDePagina::nova(id, rótulo).contagem(n).indisponivel(motivo)])` | abas da página (Movimentações, Registros · a conferir, Rastro…); a desabilitada mostra o motivo na dica; a escolha fica guardada por rota. |
| Pedidos | `pedir(ctx, Pedido::…)`, `abrir`, `abrir_flutuante`, `executar`, `pedidos::local_atual(ctx)` | `Pedido::{Abrir, AbrirFlutuante, Voltar, Avancar, Executar, Tema, Densidade, Escala, AbrirPaleta, FecharBastidores, AbrirAba, AbrirGrupoRecolhido, MostrarPainel, Maximizar, Restaurar, DefinirIdioma, DefinirRolagem}`; `definir_idioma(ctx, idioma)`; `definir_rolagem(ctx, EstiloDeRolagem)` (barras de rolagem `Solida` por padrão ou `Flutuante` visível; `ConfigCasca::rolagem`; largura por Densidade em `Medidas::largura_rolagem`; cor = tinta do tema por opacidade, pois o egui pinta a alça só com as cores dos widgets/tinta). |
| Maximizar | `Pedido::{Maximizar, Restaurar}`, `maximizar(ctx, id)`, `restaurar(ctx)`, `maximizado(ctx)`, `casca.maximizado()`, `AppCasca::{desenhar_regiao, titulo_da_regiao}` | seção Maximizar abaixo. |
| Plataforma | `Plataforma`, `ConfigCasca::plataforma(..)`, `plataforma(ctx)`, `FiltroArquivo`, `PlataformaNativa`/`PlataformaEmMemoria`/`PlataformaNula`/`PlataformaWeb` | área de transferência e diálogos de arquivo; seção Plataforma abaixo. |
| Notificações | `notificar(ctx, Notificacao::nova(assunto, Tom, texto).botao(id, rótulo).acao(id_acao).link_externo(rótulo, url).link_rota(rótulo, rota))` → id `u64`; `AppCasca::ao_responder_notificacao(ctx, Resposta)`; `ids::{NOTIFICACOES_JANELA, NOTIFICACOES_MONITOR, NOTIFICACOES_EXPIRACAO}`, `ids::expiracao(s)` | veja a seção Notificações abaixo. |
| Preferências | `casca.preferencias()`, `casca.aplicar_preferencias(&p)`, `AppCasca::ao_mudar_preferencias` | `Preferencias` (serde/JSON): Tema, Densidade, Escala, modo do Ribbon, painéis visíveis, tela cheia, modo Foco, estilo do menu lateral e o que o usuário abriu ou recolheu nele e, opt-in, `ultima_rota` e `janela` Âncora e Expiração das Notificações (campos novos com `#[serde(default)]`: arquivo antigo carrega). O app grava onde quiser, ou liga o arquivo da casca (seção abaixo). `Preferencias::default()` serve para `..Default::default()`. |
| Paleta | `Destino` (via `AppCasca::destinos`) | busca sem caixa nem acento: prefixo > início de palavra > trecho > subsequência. Itens indisponíveis e Ações desabilitadas aparecem com o motivo e não executam. |
| Dock | `PainelDock::novo(id, título, pilha)` (`icone`, `escondido`), `desenhar_painel` | painéis da mesma `pilha` viram abas; pilhas ficam uma embaixo da outra. O X da aba esconde o painel (volta pela caixa dele, `ids::painel(id)`). |
| Status | `SegmentoStatus::novo(id, texto)` (`icone`, `tom(Tom::Aviso)`, `dica`, `clicavel`, `a_direita`) | clique chega em `ao_clicar_status`. |
| Temas | `ConfigCasca{tokens_json, temas_json, tema_inicial, densidade, escala}`, `TemaAtivo::do_contexto(ctx)`, `Paleta`, `TemaAtivo::cor("hero-bg")` | formato do `tokens.json`/`temas.json` do SBF e do Chess. `Paleta` tem os papéis semânticos em português (`superficie_0..4`, `tinta`, `tinta_suave` = `--text-3`, `sucesso`, `aviso`, `perigo`, `ouro`…). | Cor por Tom: `TemaAtivo::cor_do_tom(ctx, Tom)` (seção abaixo). |
| i18n | `Textos::pt_br()`, `Textos::en_us()`, `Idioma`, `ConfigCasca::idioma`, `.acrescentar(ftl)`, `.t(id)`, `.t_com(id, args)` | textos da casca em `i18n/pt-BR/casca.ftl` (ids `casca-*`); `i18n/en-US/casca.ftl` traduz as Ações comuns (edição, Inserir símbolo, Arquivo) e o resto cai no pt-BR. O app acrescenta os dele e passa em `ConfigCasca::textos`; `ConfigCasca::idioma(Idioma::EnUs)` troca o idioma da casca mantendo os recursos acrescentados; em tempo de execução, `Pedido::DefinirIdioma(idioma)` (ou `definir_idioma(ctx, idioma)` / `Casca::definir_idioma`) refaz os `Textos` preservando os recursos do app, e as Ações comuns e os textos fixos mudam no quadro seguinte. |
| Ícones | `FamiliaDeIcones::com_fonte(bytes).glifos([("delete", "\u{e872}")])` | a casca não embute fonte; sem glifo, o botão mostra só o rótulo. Ícones que a casca usa (com reserva nas fontes do egui se o app não mapear): `voltar`, `avancar`, `paleta`, `atalhos`, `recolher`, `expandir`, `ribbon-classico`, `ribbon-simples`, `densidade`, `fechar`, `tela-cheia`, `foco`. A fonte entra por `add_font` (não apaga as do app); `pronta(ctx)` diz se já vale neste quadro. |
| Fonte da interface | `ConfigCasca::fonte_interface` | bytes da Manrope (SBF), à frente da proporcional padrão. |

## Ribbon: abas fixas, Arquivo, edição e dicas

**Abas fixas (§7.6).** `ids::{ABA_ARQUIVO, ABA_INICIO, ABA_INSERIR, ABA_EXIBIR}` (`"casca.aba.*"`),
nessa ordem, KeyTips `A`, `I`, `N`, `X`, nos três modos; nome, ordem e id são da casca. O app
contribui grupos com `Aba::fixa(AbaFixa::Inicio).grupo(..)` (ou uma `Aba::nova(ids::ABA_INICIO, ..)`: o
mesmo id funde) e acrescenta as abas dele depois; um grupo do app com o id de um grupo da casca o
substitui. A casca põe o grupo Edição em Início, Símbolos em Inserir e, em Exibir, Painéis do dock,
Ribbon, Menu lateral e Janela. Aba contextual: aparece quando `.contextual(true)`, **não** vira a
atual; se o contexto some com ela ativa, a Ribbon volta à última aba fixa escolhida, sem tocar no
foco (`EstadoRibbon::{selecionar_aba, abrir_aba, normalizar}`).

**Arquivo (§7.4).** A vista ocupa tudo abaixo da barra de título (a faixa de abas some até
voltar). Navegação à esquerda: as operações que o app declara como Ações (`comandos_comuns::arquivo`:
`arquivo.novo, abrir, recentes, salvar, salvar-como, importar, exportar, imprimir`, com rótulo, ícone,
atalho e motivo da própria Ação; `comandos_comuns::acao_de_arquivo(&textos, id)` dá uma pronta) e,
depois, as `secoes_bastidores()`; o conteúdo de cada uma é `desenhar_bastidores(ui, id)`. Numa operação
sem conteúdo do app, a casca mostra o resumo e um botão que a executa e volta. Abaixo de 720 pt a
navegação vira um trilho de ícones. Setas/Home/End movem a seleção, Enter ou clique ativa; Voltar ou
Esc fecham, e o foco volta à guia (ou ao controle que tinha o foco). Sem operações nem seções há só a
Aparência.

**Comandos comuns (§7.5).** `editar.{recortar,copiar,colar,colar-especial,desfazer,refazer}` e
`inserir.simbolo` (ícone `simbolo-unicode`) já estão na lista; o app diz o que vale com
`AppCasca::estado_edicao() -> EstadoEdicao { pode_recortar, pode_copiar, pode_colar,
formatos_colar_especial: Vec<(id, rótulo)>, pode_desfazer, pode_refazer }` (padrão: tudo falso, tudo
desabilitado com motivo) e recebe as Ações em `ao_executar`; cada formato vira
`editar.colar-especial.<id>`, no menu da seta do botão Colar. Desfazer e Refazer entram na Barra de
Acesso Rápido quando habilitados. `inserir.simbolo` chama `AppCasca::ao_inserir_simbolo(ctx)` (padrão:
encaminha a `ao_executar`), com `pode_inserir_simbolo()`. Atalhos: Ctrl+X/C/V, Ctrl+Z, Ctrl+Y ou
Ctrl+Shift+Z, Ctrl+Alt+V. Com um `TextEdit` em foco eles são do campo (a colagem nativa não muda); só o
Ctrl+Alt+V dispara mesmo digitando. Sem campo, `Event::Cut/Copy/Paste` viram as Ações habilitadas. Uma
Ação do app com o mesmo id vale no lugar da da casca.

**Dicas e overlays (§7.3).** `overlays::dica(resp, ConteudoDica)` (os botões da casca já a usam):
abre com hover de 550 ms ou foco por teclado de 300 ms (150 ms entre vizinhos), fecha 120 ms depois de
o ponteiro sair do alvo e da dica; Esc fecha sem mover o foco e só reabre depois de sair e voltar; não
abre em arraste, IME, janela sem foco ou com outro overlay capturando. 32 em, distância 8, vira na
borda. Tempos: `overlays::{definir_tempos, tempos}` (o tema os lerá). O gestor (`overlays::{abrir,
refletir, fechar, superior, tratar_escape, consumir_fechamento}`) guarda a pilha
`Popover < Menu < Tooltip < Modal < Sistema`, dá o Esc à camada superior (a dica primeiro) e devolve o
foco ao acionador.

## Paleta por Tom

`TemaAtivo::cor_do_tom(ctx, Tom) -> CoresDoTom { texto, fundo, borda }` é o ponto único para
pedir cor de Neutro, Info, Sucesso, Aviso e Perigo (barra de status, faixas, selos,
Notificações). Em vez de repetir verde, âmbar e vermelho fixos, o app pergunta ao Tema:

| Tom | texto | fundo | borda |
|---|---|---|---|
| Info, Sucesso, Aviso, Perigo | `info`, `success`, `warning`, `danger` | `*-subtle` | `*-border` |
| Neutro | `neutral`, senão `ink-muted` | `neutral-subtle`, senão `surface-3` | `neutral-border`, senão `border` |

Todos os tokens de Tom são **opcionais**: o que falta é derivado (fundo e borda misturam a cor
do Tom com a superfície) e o texto sempre sai com 4,5:1 sobre o fundo (clareado ou escurecido se
o token não chegar lá). Sem Tema no `Context` (widget fora da casca), a derivação parte dos
`Visuals` do egui (`tema::tons::cores_do_tom_dos_visuals`). `TemaAtivo::cores_do_tom(&self, Tom)`
faz o mesmo sem `Context`. Os JSONs de exemplo trazem `success-border` e `danger-border`; Temas
sem eles continuam valendo.

```rust
let c = TemaAtivo::cor_do_tom(ui.ctx(), Tom::Aviso);
ui.label(egui::RichText::new("Vence amanhã").color(c.texto));
faixa_de_tom(ui, Tom::Perigo, "Falhou ao salvar");   // faixa de largura total
selo_de_tom(ui, Tom::Sucesso, "Em dia");             // chip pequeno
```

Cor nunca é o único sinal: o texto ou o ícone diz o Tom.

**Contraste dos Temas.** Cada app tem o seu `temas.json`; a mesma verificação da casca vale para
ele. No teste do app (por exemplo `tests/contraste.rs`):

```rust
use bancada_casca::tema::{CatalogoDeTemas, verificar_catalogo};

#[test]
fn todo_tema_cumpre_o_contraste_minimo() {
    let catalogo = CatalogoDeTemas::ler(TOKENS, TEMAS).unwrap();
    let falhas: Vec<String> = verificar_catalogo(&catalogo)
        .iter()
        .map(|(tema, f)| format!("{tema}: {f}"))
        .collect();
    assert!(falhas.is_empty(), "contraste insuficiente:\n{}", falhas.join("\n"));
}
```

`verificar_contraste(&Paleta) -> Vec<FalhaDeContraste>` confere uma paleta só (`TemaAtivo::paleta`).
O catálogo de exemplo tem 20 Temas: Padrão (Sálvia, Noite), Claros (Ocre, Azul, Linho, Menta,
Papel, Lavanda, Pêssego, Neblina), Escuros (Grafite, Oceano, Floresta, Vinho, Ameixa, Carvão,
Café) e Alto contraste (claro, escuro e âmbar). O campo `contrast` do Tema (`"aa"` por padrão,
ou `"aaa"`; `DescricaoTema::nivel_de_contraste() -> NivelDeContraste`) escolhe o nível que
`verificar_catalogo` aplica. `verificar_contraste_aaa(&Paleta)` e
`verificar_contraste_nivel(&Paleta, NivelDeContraste)` conferem um nível à escolha; o AAA exige
`tinta`, `tinta_suave` e `sobre_destaque` a 7:1 e `tinta_desabilitada`, `borda`, `borda_forte`,
`anel_de_foco` e `destaque` a 4,5:1 nas superfícies 1 e 2. As cores de Tom (`info`, `success`,
`warning`, `danger` e `gold-ink`, cada uma sobre o `-subtle` e sobre `surface-1`, 4,5:1 no AA e
7:1 no AAA) têm `verificar_tons(&TemaResolvido, NivelDeContraste)` e
`verificar_tons_do_catalogo(&CatalogoDeTemas)`. A demonstração abre qualquer Tema com
`BANCADA_CENA=tema:<id>`.
Cada `FalhaDeContraste` traz `papel`, `fundo`, `razao` e `minimo`. Os mínimos: texto (`tinta`,
`tinta_suave`) 4,5:1 nas superfícies 1 a 3; `sobre_destaque` 4,5:1 sobre `destaque`;
`tinta_desabilitada`, `anel_de_foco` e `destaque` 3:1; `borda` 1,5:1.

## Preferências pela casca (opt-in)

Quem não liga nada segue como sempre: a casca chama `ao_mudar_preferencias` e o app grava.
Para a casca gravar sozinha:

```rust
let config = ConfigCasca::nova("Meu App", TOKENS, TEMAS)
    .arquivo_de_preferencias("/caminho/casca.json")   // ou, com id_app definido:
    // .preferencias_no_caminho_padrao()              // ~/.config/<id_app>/casca.json
    .restaurar_rota(true)                             // reabre a última rota do centro
    .lembrar_janela(true);                            // tamanho, posição, maximizada
```

- O arquivo é lido em `Casca::nova` (ausente ou corrompido vale o padrão) e gravado de forma
  atômica 0,6 s depois da última mudança e já ao fechar a janela. `casca.gravar_preferencias_agora()`
  força; o erro da gravação volta como texto e nunca derruba a janela. `ao_mudar_preferencias`
  continua sendo chamado a cada mudança, com ou sem arquivo.
- `Preferencias` ganhou `ultima_rota` e `janela` (`#[serde(default)]`: JSON antigo carrega). Só são
  preenchidos com `restaurar_rota` e `lembrar_janela` ligados, então quem não liga não vê
  `ao_mudar_preferencias` a mais. A rota restaurada abre no primeiro quadro, com `ao_abrir_rota`;
  `AppCasca::pode_restaurar_rota(&Rota)` deixa o app vetar uma rota que não existe mais.
- A janela só entra nas preferências depois de 0,6 s sem mudar (arrastar a borda não vira uma
  gravação por quadro). Tamanho e posição são lógicos, sem o zoom do egui; maximizada guarda o
  último tamanho restaurado. `Casca::executar` usa isso ao abrir; quem monta o `eframe` por
  conta própria chama `JanelaSalva::aplicar(viewport)`.
- **Zoom**: a casca percebe o `zoom_factor` mudado por Ctrl+/Ctrl− (ou `ctx.set_zoom_factor`) e o
  reflete em `escala` (e em `ao_mudar_preferencias`). Não há campo de zoom à parte: `escala` é o
  zoom. Sem laço com `Pedido::Escala`. Vale para todos; `ConfigCasca::acompanhar_zoom(false)`
  desliga.
## Menu lateral em níveis

Três estilos, escolhidos pelo app em `ConfigCasca::estilo_menu` (padrão `EstiloMenu::Plano`,
igual ao de antes) e trocados pelo usuário nas Ações `ids::MENU_PLANO`, `ids::MENU_ACORDEAO` e
`ids::MENU_SUBMENUS` (alternâncias; o app as põe na aba que quiser). A escolha do usuário vai
em `Preferencias::estilo_menu` (`None` = nunca escolheu, vale o do app).

- **Plano**: tudo à mostra, os filhos recuados sob o pai. Só recolhe o grupo que pediu
  `.recolhivel()`; quem não usa nada disso não muda em nada.
- **Acordeão**: todo grupo recolhe e todo item com filhos abre e fecha no lugar (seta à direita).
- **Submenus**: tocar num item com filhos troca o painel pela lista deles, com "‹ pai" no topo
  para voltar.

```rust
GrupoNavegacao::novo("Documentos", vec![
    // Pasta: sem página própria, só abre e fecha.
    ItemNavegacao::pasta("Arquivo", "pasta").filhos(vec![
        // Com rota e filhos: abre a página e também abre/entra nos filhos.
        ItemNavegacao::novo("docs:recebidos", "Recebidos", "caixa").contagem(7).filhos(vec![
            ItemNavegacao::novo("docs:recebidos:fiscais", "Fiscais", "nota").contagem(2),
        ]),
    ]),
])
GrupoNavegacao::novo("Ajuda", itens).recolhido_por_padrao()
```

### Topo do grupo

`GrupoNavegacao::com_topo(id)` reserva um trecho logo abaixo do cabeçalho do grupo, desenhado
pelo app em `AppCasca::desenhar_topo_do_grupo(ui, id)`. O uso típico é um combobox que escolhe o
Curso, com a árvore do Curso logo abaixo. Grupo recolhido não chama o método. Nos três estilos o
topo aparece com o grupo aberto; nos Submenus, enquanto o usuário está dentro de um item com
filhos do grupo, o topo continua no alto do painel, acima da linha "‹ pai". Sem `com_topo` (ou
sem implementar o método, cujo padrão é vazio) nada muda.

```rust
GrupoNavegacao::novo("Curso", itens).id("curso").com_topo("seletor-de-curso")

fn desenhar_topo_do_grupo(&mut self, ui: &mut egui::Ui, id: &str) {
    if id == "seletor-de-curso" {
        egui::ComboBox::from_id_salt("curso")
            .selected_text(&self.curso_atual)
            .show_ui(ui, |ui| { /* escolhe o Curso */ });
    }
}
```

### Controles à direita da trilha

`AppCasca::desenhar_controles_da_trilha(ui, &rota, local)` (padrão vazio) desenha widgets à
direita da trilha, na mesma linha, com layout da direita para a esquerda (o primeiro widget fica
na ponta). `rota` é a página do lugar e `local` diz se é o centro ou um painel flutuante (no
flutuante, ficam junto dos botões dele). Uso típico: uma caixa "Professor fala" da página aberta.

```rust
fn desenhar_controles_da_trilha(&mut self, ui: &mut egui::Ui, rota: &Rota, _local: Local) {
    if self.tem_professor(rota) {
        ui.checkbox(&mut self.professor_fala, "Professor fala");
    }
}
```

Regras:

- **Profundidade**: até 4 níveis de itens, contando o de topo (`PROFUNDIDADE_MAXIMA`). O que passa
  disso não aparece e a barra de status avisa.
- **Item com filhos e rota**: o toque abre a página; no Acordeão a seta alterna sem navegar e o
  toque no corpo, estando fechado, também abre; nos Submenus o toque entra e abre a página. A
  `pasta` só abre/fecha/entra, não tem rota, não fica "ativa" e não aparece na Paleta.
- **`.subitem()`** continua valendo: no Plano recua como sempre; no Acordeão e nos Submenus
  vira filho do item anterior.
- **Recolhível é opt-in** (`.recolhivel()`) nos estilos Plano e Submenus; no Acordeão todos os
  grupos recolhem. Recolhido, o cabeçalho mostra a soma dos contadores dos itens (filhos
  inclusive) e fica destacado se a página aberta está dentro. Item de Acordeão fechado mostra o
  próprio contador ou, sem ele, a soma dos filhos. Se o pai já traz o total, não ponha
  contador nos filhos (a soma do grupo contaria duas vezes).
- **Abrir uma rota** leva o menu até o item: os Submenus vão ao nível dele; o Acordeão abre os
  itens pais, mas não reabre um grupo que o usuário recolheu (o destaque do cabeçalho avisa).
- **Lembrar**: o estado aberto/fechado de grupos e itens vai em `Preferencias::menu_aberto`,
  pela chave estável: `id` do grupo (senão o rótulo) e, nos itens, `id`, senão a rota (a
  pasta usa o rótulo). Dê `.id(..)` se o rótulo for traduzido ou mudar.
- A Paleta (Ctrl+K) oferece os itens filhos; a trilha continua sendo a do app (`AppCasca::trilha`).
- Testes e ferramentas: `casca.estado.linhas_do_menu()` devolve o que o menu desenhou
  (rótulo, chave e retângulo) e `navegacao::linhas` é o modelo puro por trás do desenho.

## Notificações

Mensagens curtas fora da página, com o ícone e o nome do app e um Tom. O app emite de qualquer
lugar do desenho, só com o `egui::Context`, e recebe a Resposta no trait:

```rust
use bancada_casca::{Notificacao, Resposta, TipoResposta, Tom, egui, notificar};

// Em qualquer lugar com o `ctx` (ao executar uma Ação, ao fim de uma varredura...):
let id = notificar(
    ctx,
    Notificacao::nova("Biblioteca", Tom::Aviso, "Faltam 3 doações sem categoria")
        .botao("olhar", "Olhar")
        .acao("triagem.abrir") // o mesmo Botão também executa uma Ação da lista única
        .link_rota("Abrir projeto", "projeto:biblioteca")
        .link_externo("Ajuda", "https://example.org/ajuda"),
);

// No `impl AppCasca` (o padrão não faz nada):
fn ao_responder_notificacao(&mut self, _ctx: &egui::Context, r: Resposta) {
    match r.tipo {
        TipoResposta::Botao(botao) => { /* r.notificacao == id; botao == "olhar" */ }
        TipoResposta::Dispensada | TipoResposta::Expirou => {}
    }
}
```

- **Pilha por Assunto**: a mais nova na frente; até 7 anteriores aparecem como tirinhas. As
  Pilhas sobem em coluna do canto inferior direito, a mais recente embaixo; acima de 4 Pilhas
  as mais antigas viram "+N assuntos" (clicar expande).
- **Expiração**: Neutro, Info e Sucesso somem em 6 s (4, 6, 10 ou 20 s pela Ação
  `ids::NOTIFICACOES_EXPIRACAO`); Aviso e Perigo ficam até Dispensar. Botões não mudam isso e,
  ao expirar, o app recebe `Expirou`. Mouse em cima da Pilha pausa a Expiração dela.
- **Leque**: clicar na Pilha abre todas as folhas, uma abaixo da outra, com ✕ em cada uma e
  "Dispensar tudo". Fecha com Esc ou clicando fora.
- **Repetição**: mesmo Assunto, Tom e texto soma `×N` na folha existente, que volta à frente e
  reinicia a Expiração (a Resposta traz o id da emissão mais recente).
- **Âncora**: `Janela` (canto da janela, por cima de tudo) ou `Monitor` (janela própria sem
  moldura, sempre por cima, `app_id` `<id_app>.notificacoes`). As Ações
  `ids::NOTIFICACOES_JANELA` e `ids::NOTIFICACOES_MONITOR` alternam; o app as põe onde quiser.
  A Âncora e o tempo ficam em `Preferencias` (`ancora_notificacoes`,
  `expiracao_notificacoes_s`; arquivos antigos carregam com os padrões).
- **Monitor no Wayland**: o app não posiciona janelas; o KWin posiciona por regra. Na primeira
  vez que o Monitor é escolhido e a regra não existe, a casca mostra uma Notificação com o
  Botão "Instalar regra do KWin" (grava em `~/.config/kwinrulesrc` e manda o KWin recarregar).
  Nada é instalado sem esse clique. `regra_kwin(id_app, monitor, janela)` devolve só o texto
  da regra. A janela do Monitor tem tamanho fixo (`notificacoes::TAMANHO_MONITOR`) e a parte
  sem Notificações é transparente, mas ainda recebe cliques.
- **Cor do Tom**: um lugar só, `notificacoes::cor_do_tom(visuals, tom)`, derivado de
  `Visuals` (Perigo = `error_fg_color`, Aviso = `warn_fg_color`, Info = `hyperlink_color`).
- **Testes**: o modelo (`notificacoes::Notificacoes`) é puro, com relógio injetado
  (`avancar(agora, ...)`); nos testes de janela o tempo anda por `RawInput.time` e
  `Casca::usar_kwin` troca o KWin por um falso, para nada tocar o sistema.

## Atalhos que valem dentro de um campo de texto

Com um `TextEdit` em foco, a casca só dispara atalhos com Ctrl ou Alt (F5, F6, Esc e teclas
soltas ficam para o campo). Uma Ação pede o contrário com `.dispara_digitando()`: o atalho
dispara mesmo com o campo em foco e a tecla é consumida **antes** de o campo vê-la.

```rust
Acao::nova("celula.executar", "Executar célula")
    .atalho(Atalho::tecla(egui::Key::F5))
    .dispara_digitando()   // F5 funciona de dentro do editor da célula
```

A Paleta e o Mapa de atalhos abertos continuam tendo prioridade sobre qualquer atalho.

**Ctrl+Alt+V e Ctrl+Shift+V.** O egui-winit troca todo Ctrl+V por `Event::Paste` e não manda a
tecla, então um atalho com V e Alt ou Shift nunca chegaria como `Event::Key`. A casca trata o
`Event::Paste` recebido com Ctrl e Alt (ou Shift) segurados como o atalho `Ctrl+Alt+V` (ou
`Ctrl+Shift+V`): se há uma Ação com esse atalho, ela dispara e o Paste é consumido (o campo não
cola); sem a Ação, o Paste segue como sempre. O app lê a área de transferência sob demanda com a
Plataforma (seção abaixo). Ctrl+V simples não muda.

## Maximizar

Mostra o conteúdo de um **painel do dock** ou de uma **região do app** ocupando o centro da
janela, no lugar do menu lateral, do dock e da página. Ribbon e barra de status ficam (combine
com o Modo Foco, F10, para esconder também). Um cabeçalho traz o título e o botão Restaurar.

```rust
use bancada_casca::{maximizado, maximizar, restaurar};

// Em qualquer lugar do desenho, só com o `ctx`:
if ui.button("Maximizar célula").clicked() {
    maximizar(ui.ctx(), "celula:3");    // = pedir(ctx, Pedido::Maximizar("celula:3".into()))
}
if maximizado(ui.ctx()).as_deref() == Some("celula:3") { /* ajusta o desenho */ }

// No impl AppCasca: ids que NÃO são de painel do dock chegam aqui.
fn desenhar_regiao(&mut self, ui: &mut egui::Ui, id: &str) { self.desenhar_celula(ui, id); }
fn titulo_da_regiao(&self, id: &str) -> String { format!("Célula {id}") }
```

- Id de um painel do dock (`AppCasca::paineis`): a casca desenha com `desenhar_painel` e o título
  do painel. Qualquer outro id é uma região: `desenhar_regiao` e `titulo_da_regiao`.
- **Esc restaura**, consumido pela casca, mesmo com um campo de texto em foco. Quando há algo
  aberto que também fecha com Esc (Paleta, Mapa de atalhos, menu de Ação, Leque de Notificações,
  painel de grupo do Ribbon recolhido, popups do egui, bastidores), o Esc fecha isso primeiro e
  o maximizado fica; um segundo Esc restaura. Sem nada maximizado, o Esc não é tocado.
- Estado: `casca.maximizado() -> Option<&str>`, `casca.maximizar(id)`, `casca.restaurar()` e,
  para o app de dentro do desenho, `maximizado(ctx)`. Não vai para as `Preferencias`.
- O pedido vale no fim do quadro em que foi feito (a página ainda é desenhada nele).

## Plataforma: área de transferência e diálogos de arquivo

`trait Plataforma` (`bancada_casca::plataforma`), síncrono, `Send + Sync`:

| Método | O que faz |
|---|---|
| `copiar_texto(&str) -> bool` | copia para a área de transferência |
| `ler_texto() -> Option<String>` | lê a área de transferência **agora**, sob demanda |
| `abrir_arquivo(&[FiltroArquivo]) -> Option<(String, Vec<u8>)>` | diálogo de abrir; devolve nome e bytes |
| `salvar_arquivo(nome, &[u8], &[FiltroArquivo]) -> Option<String>` | diálogo de salvar e grava; devolve o caminho |

`false`/`None` = cancelou, não há suporte ou falhou (a Plataforma não distingue). Diálogos
bloqueiam o quadro enquanto abertos. Implementações:

- `PlataformaNativa`: `arboard` (só texto) e `rfd` (portal XDG no Linux). Feature
  **`plataforma-nativa`, ligada por padrão**; `--no-default-features --features glow` a tira.
- `PlataformaEmMemoria`: para testes (`com_texto`, `com_arquivo_para_abrir`, `texto()`,
  `salvos()`, `filtros_vistos()`).
- `PlataformaNula`: nada disponível. `PlataformaWeb` (wasm): só `salvar_arquivo`, por download.
- Sem configurar, vale `plataforma::plataforma_padrao()` (a nativa no desktop, uma instância por
  processo; a área de transferência do X11 precisa de um dono vivo).

```rust
// main / teste:
let mem = Arc::new(PlataformaEmMemoria::nova().com_texto("colado"));
let config = ConfigCasca::nova("Meu App", TOKENS, TEMAS).plataforma(mem.clone());

// No app, só com o `egui::Context` (desenho ou ao_executar):
fn ao_executar(&mut self, ctx: &egui::Context, id: &str) {
    let p = bancada_casca::plataforma(ctx);
    match id {
        // Ação com atalho Ctrl+Alt+V
        "editar.colar-especial" => if let Some(t) = p.ler_texto() { self.inserir(&t) },
        "arquivo.abrir" => self.aberto = p.abrir_arquivo(&[FiltroArquivo::novo("Caderno", &["json"])]),
        "arquivo.salvar" => { p.salvar_arquivo("caderno.json", &self.bytes(), &[]); }
        _ => {}
    }
}
```

`casca.plataforma()` e `casca.usar_plataforma(p)` dão o mesmo fora do desenho. A casca publica a
Plataforma no `Context` a cada quadro; antes do primeiro quadro `plataforma(ctx)` devolve a padrão.

## Web (`wasm32-unknown-unknown`)

`cargo check -p bancada-casca --target wasm32-unknown-unknown` passa (a toolchain do repo, 1.98,
não traz o alvo: use `cargo +stable` ou `rustup target add wasm32-unknown-unknown --toolchain 1.98`).

- Dependências por alvo: no desktop, `eframe` com `accesskit`, `links`, `wayland` e `x11`, mais
  `arboard` e `rfd`; no wasm, `eframe` com `web_screen_reader`, `web-sys`, `wasm-bindgen` e
  `js-sys`. O renderizador glow serve aos dois.
- `Casca::executar()` existe **só no desktop** e `captura` também. No wasm use
  `casca.executar_web("id-do-canvas").await` (devolve o `eframe::WebRunner`), de uma tarefa
  async (`wasm_bindgen_futures::spawn_local`, dependência do app):

```rust
#[wasm_bindgen(start)]
pub fn iniciar() {
    wasm_bindgen_futures::spawn_local(async {
        let casca = Casca::nova(MeuApp::novo(), MeuApp::config()).expect("temas");
        if let Err(e) = casca.executar_web("canvas-do-app").await {
            web_sys::console::error_1(&e);
        }
    });
}
```

- Preferências: `arquivo_de_preferencias(caminho)` e `preferencias_no_caminho_padrao()` valem no
  web e o "caminho" vira a chave do `localStorage` (`<id_app>/casca.json` no padrão). Sem
  `localStorage`, a gravação falha e o erro volta em `casca.gravar_preferencias_agora()`, como em
  disco. `lembrar_janela` não tem sentido no web.
- Notificações: `KwinNulo` no lugar do KWin. Sem janelas do sistema no web, o Monitor e os
  painéis flutuantes destacados ficam dentro do canvas.
- Não verificado: a casca nunca rodou num navegador (só `cargo check`); o `index.html`, o
  `trunk`/`wasm-bindgen` e o comportamento de fontes, foco e Ctrl+V no navegador são do app.

## Capturas de referência

`bancada_casca::captura` (só no desktop) grava capturas PNG de qualquer app da casca, para comparar o desenho
antes e depois de uma mudança (contraste, ícones, tamanhos). O app liga o mecanismo em três
linhas no `main` e descreve as suas cenas num fechamento:

```rust
use bancada_casca::captura::{OpcoesDeCaptura, executar_com_captura};

let casca = Casca::nova(MeuApp::novo(), MeuApp::config())?;
let Some(opcoes) = OpcoesDeCaptura::do_ambiente() else {
    casca.executar()?; // execução normal
    return Ok(());
};
executar_com_captura(casca, opcoes, |casca, ctx, cena| match cena {
    "escuro" => casca.definir_aparencia(Some("noite"), None, None),
    "paleta" => casca.estado.paleta.abrir(),
    _ => {}
})?;
```

O fechamento roda no primeiro quadro; a captura é pedida no quadro 12 (`OpcoesDeCaptura::quadro`)
e a janela fecha em seguida. Variáveis de ambiente: `BANCADA_CAPTURA` (arquivo; `.ppm` grava PPM,
qualquer outra extensão grava PNG), `BANCADA_CENA`, `BANCADA_LARGURA`, `BANCADA_ALTURA`, e `BANCADA_X`/`BANCADA_Y` (o ponteiro repousa ali e a
captura espera 2 s, para abrir dicas; a cena também pode chamar `captura::fixar_ponteiro(ctx, pos)`). Só com
`BANCADA_CENA` a cena aparece numa janela normal, sem gravar.

`scripts/capturar.sh <binario> <cena> <saida.png> [largura] [altura]` sobe um Xvfb (em display livre,
tela virtual de `BANCADA_XVFB_TELA`), roda o binário e derruba o Xvfb. Fluxo antes e depois:

```sh
cargo build -p bancada-casca --example demonstracao
B=target/debug/examples/demonstracao
for c in "" escuro estados notificacoes; do
  crates/bancada-casca/scripts/capturar.sh $B "$c" /tmp/antes-${c:-inicio}.png
done
# ... mude o código, recompile, e repita com /tmp/depois-...
```

Abra os dois PNG lado a lado. Cenas novas entram no `match` do app; o exemplo está em
`examples/demonstracao.rs`.

## Renderizador e plataformas

- Feature padrão `glow` (OpenGL). `--no-default-features --features wgpu` troca para wgpu.
- Testado no Linux (X11/XWayland), inclusive a janela destacada como janela nativa. No
  Wayland nativo a demonstração não desenhou nenhum quadro dentro do sandbox do agente;
  conferir na sessão do usuário (`WAYLAND_DISPLAY= cargo run …` força o XWayland).

## Decisões

- **Renderizador glow**, não wgpu: compila bem mais rápido e suporta viewports múltiplos.
- **Barra de título**: as decorações são as do sistema; a Barra de Acesso Rápido fica numa faixa
  logo abaixo (barra de título própria, sem decoração, fica para depois).
- **Clique normal num link dentro de um painel flutuante navega o próprio painel** (para
  comparar lado a lado navegando em paralelo); "Abrir no centro" fica no cabeçalho dele.
- **Voltar/Avançar** pelo teclado e pelos botões laterais do mouse valem para o centro; cada
  painel flutuante tem os próprios botões.
- **Conflito de atalho**: o da casca vence; entre duas Ações do app, fica com a primeira.
- **O Ribbon mostra as Ações da área aberta** (ADR-018): o app sabe a rota aberta por
  `ao_abrir_rota` e devolve em `abas()` as abas dela; `Pedido::AbrirAba` troca a aba ativa.

## Testes

`cargo test -p bancada-casca`: modelos puros (Ações, atalhos, Ribbon e modos, KeyTips,
Paleta, histórico, flutuantes, temas) e a janela sem janela (`tests/janela.rs`, com
`egui::Context::run_ui` e entrada sintética), incluindo a carga dos 20 temas a partir do
`temas.json` real do SBF (cópia em `dados-de-exemplo/`).

## Ícones

A casca traz um conjunto-base de ~80 ícones genéricos em português (`assets/icones/svg`, traço 1,5 em grade 24×24, desenhos próprios; fonte e `mapa.txt` gerados por `python3 scripts/gerar-icones.py`). Ele é sempre acrescentado embaixo da família do app (`FamiliaDeIcones::com_base`, aplicado por `Casca::nova`): o glifo do app vence quando o nome existe nos dois. As duas fontes usam a área de uso privado (U+E000…), então cada glifo é desenhado na própria família: use `glifo_e_familia(nome)`, não `get` + `familia`. Folha de contato: `cargo run -p bancada-casca --example icones`.

Nos testes do app: `bancada_casca::teste::acoes_sem_icone(&acoes, &abas, &icones)` lista as Ações da Ribbon sem ícone. Um botão Grande sem ícone mostra um círculo vazado neutro no lugar dele.

## Componentes genéricos (`componentes`)

Sem domínio, só com os tokens do Tema: `botao_de_texto` (`EstiloBotao`: Padrão, Quieto, Primário), `botao_de_valor` com a `Origem` do valor (herdada em tinta suave, própria com ponto e tinta de destaque), `popover` e `secao`, `passo_numerico`, `segmentado`, `CampoComSlider` (slider, caixa livre, atalhos e patamar), `lista_ordenavel` (botões e arrasto), `linha_de_arvore`, `DialogoDeConfirmacao`, `janela_de_ferramentas` e `abas_de_documento` (faixa de abas de documentos: `AbaDeDocumento`, `EventoDeAbas`; Ctrl+Tab, Ctrl+Shift+Tab, Ctrl+W, clique do meio fecha, arrastar move, bolinha de alterado e indicador de ocupado; o componente guarda só a rolagem). No menu lateral, `ItemNavegacao::marca`, `acao_final` (executa uma Ação do app, sem abrir a rota) e `monoespacado`. Em `tema`: `selo_de_estado` (sem contorno) e `faixa_de_tom_com_acoes`. O app guarda o estado; o componente desenha e devolve o evento.
