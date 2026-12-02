//! A regra de janela do KWin para a Âncora Monitor. No Wayland o app não posiciona as próprias
//! janelas; o KWin posiciona por regra. Aqui ficam o texto da regra (função pura), a mescla no
//! `kwinrulesrc` (função pura) e a instalação, que só acontece quando o usuário clica em
//! "Instalar regra do KWin" na Notificação que a casca oferece.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Quanto a janela do Monitor fica acima da borda de baixo (cobre uma barra de tarefas comum).
const FOLGA_INFERIOR: f32 = 48.0;

/// O `app_id` da janela do Monitor: `<id_app>.notificacoes`.
pub fn app_id_do_monitor(id_app: &str) -> String {
    format!("{id_app}.notificacoes")
}

/// Nome do grupo da regra no `kwinrulesrc`.
pub fn nome_do_grupo(id_app: &str) -> String {
    let limpo: String = id_app
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    format!("bancada-notificacoes-{limpo}")
}

/// O texto do grupo da regra: casa a janela pelo `app_id` e força posição no canto inferior
/// direito do monitor, acima de todas, sem barra de tarefas, sem moldura e sem foco.
/// `monitor` e `janela` em pixels lógicos.
pub fn regra_kwin(id_app: &str, monitor: (f32, f32), janela: (f32, f32)) -> String {
    let x = (monitor.0 - janela.0).max(0.0).round() as i32;
    let y = (monitor.1 - janela.1 - FOLGA_INFERIOR).max(0.0).round() as i32;
    let mut t = String::new();
    t.push_str(&format!("[{}]\n", nome_do_grupo(id_app)));
    t.push_str(&format!("Description=Notificações de {id_app}\n"));
    t.push_str(&format!("wmclass={}\n", app_id_do_monitor(id_app)));
    t.push_str("wmclasscomplete=false\nwmclassmatch=1\n");
    t.push_str(&format!("position={x},{y}\npositionrule=2\n"));
    for (chave, valor) in [
        ("above", "true"),
        ("skiptaskbar", "true"),
        ("skippager", "true"),
        ("skipswitcher", "true"),
        ("acceptfocus", "false"),
        ("noborder", "true"),
    ] {
        t.push_str(&format!("{chave}={valor}\n{chave}rule=2\n"));
    }
    t
}

/// Acrescenta (ou troca) a regra no conteúdo de um `kwinrulesrc`, mantendo as demais regras e
/// atualizando `[General]` (`count` e `rules`).
pub fn mesclar_regra(existente: &str, id_app: &str, regra: &str) -> String {
    let grupo = nome_do_grupo(id_app);
    // Divide em seções: (nome, linhas); a antes de qualquer cabeçalho tem nome vazio.
    let mut secoes: Vec<(String, Vec<&str>)> = vec![(String::new(), Vec::new())];
    for linha in existente.lines() {
        let t = linha.trim();
        if t.starts_with('[') && t.ends_with(']') {
            secoes.push((t[1..t.len() - 1].to_owned(), Vec::new()));
        } else if let Some((_, corpo)) = secoes.last_mut() {
            corpo.push(linha);
        }
    }
    secoes.retain(|(nome, _)| *nome != grupo);
    let mut regras: Vec<String> = Vec::new();
    let mut outras_chaves_geral: Vec<&str> = Vec::new();
    for (nome, corpo) in &secoes {
        if nome == "General" {
            for linha in corpo {
                match linha.split_once('=') {
                    Some((k, v)) if k.trim() == "rules" => {
                        regras.extend(
                            v.split(',')
                                .map(str::trim)
                                .filter(|r| !r.is_empty())
                                .map(str::to_owned),
                        );
                    }
                    Some((k, _)) if k.trim() == "count" => {}
                    _ if linha.trim().is_empty() => {}
                    _ => outras_chaves_geral.push(linha),
                }
            }
        }
    }
    regras.retain(|r| *r != grupo);
    regras.push(grupo);

    let mut saida = String::new();
    // Texto solto antes do primeiro cabeçalho.
    for linha in &secoes[0].1 {
        saida.push_str(linha);
        saida.push('\n');
    }
    saida.push_str("[General]\n");
    saida.push_str(&format!("count={}\n", regras.len()));
    saida.push_str(&format!("rules={}\n", regras.join(",")));
    for linha in outras_chaves_geral {
        saida.push_str(linha);
        saida.push('\n');
    }
    for (nome, corpo) in secoes.iter().skip(1).filter(|(n, _)| n != "General") {
        saida.push_str(&format!("\n[{nome}]\n"));
        for linha in corpo.iter().filter(|l| !l.trim().is_empty()) {
            saida.push_str(linha);
            saida.push('\n');
        }
    }
    saida.push('\n');
    saida.push_str(regra.trim_end());
    saida.push('\n');
    saida
}

/// O conteúdo do `kwinrulesrc` já tem a regra deste app?
pub fn regra_presente(conteudo: &str, id_app: &str) -> bool {
    let cabecalho = format!("[{}]", nome_do_grupo(id_app));
    conteudo.lines().any(|l| l.trim() == cabecalho)
}

/// O `kwinrulesrc` do usuário (`$XDG_CONFIG_HOME` ou `~/.config`).
pub fn caminho_do_kwinrulesrc() -> Result<PathBuf, String> {
    let base = match std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        Some(v) => PathBuf::from(v),
        None => {
            let home = std::env::var_os("HOME")
                .filter(|v| !v.is_empty())
                .ok_or("a variável HOME não está definida")?;
            PathBuf::from(home).join(".config")
        }
    };
    Ok(base.join("kwinrulesrc"))
}

/// Grava a regra em `caminho` (mesclando com o que houver) e chama `recarregar`. Separada de
/// [`instalar_regra_kwin`] para os testes não tocarem o sistema.
pub fn instalar_em(
    caminho: &Path,
    id_app: &str,
    monitor: (f32, f32),
    janela: (f32, f32),
    recarregar: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let existente = match std::fs::read_to_string(caminho) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("não consegui ler {}: {e}", caminho.display())),
    };
    let novo = mesclar_regra(&existente, id_app, &regra_kwin(id_app, monitor, janela));
    if let Some(pai) = caminho.parent() {
        std::fs::create_dir_all(pai)
            .map_err(|e| format!("não consegui criar {}: {e}", pai.display()))?;
    }
    std::fs::write(caminho, novo)
        .map_err(|e| format!("não consegui gravar {}: {e}", caminho.display()))?;
    recarregar()
}

/// Pede ao KWin que releia as regras (`qdbus6`, ou `dbus-send` se não houver).
fn recarregar_kwin() -> Result<(), String> {
    let tentativas: [(&str, &[&str]); 2] = [
        ("qdbus6", &["org.kde.KWin", "/KWin", "reconfigure"]),
        (
            "dbus-send",
            &[
                "--session",
                "--type=method_call",
                "--dest=org.kde.KWin",
                "/KWin",
                "org.kde.KWin.reconfigure",
            ],
        ),
    ];
    let mut ultimo_erro = String::new();
    for (programa, args) in tentativas {
        match Command::new(programa).args(args).output() {
            Ok(saida) if saida.status.success() => return Ok(()),
            Ok(saida) => {
                ultimo_erro = format!(
                    "{programa} falhou: {}",
                    String::from_utf8_lossy(&saida.stderr).trim()
                );
            }
            Err(e) => ultimo_erro = format!("não consegui rodar {programa}: {e}"),
        }
    }
    Err(format!(
        "a regra foi gravada, mas o KWin não recarregou ({ultimo_erro}); \
         saia e entre na sessão ou rode `qdbus6 org.kde.KWin /KWin reconfigure`"
    ))
}

/// Instala a regra no `~/.config/kwinrulesrc` e manda o KWin recarregar. Só a casca chama,
/// depois do clique do usuário.
pub fn instalar_regra_kwin(id_app: &str, monitor: (f32, f32)) -> Result<(), String> {
    let caminho = caminho_do_kwinrulesrc()?;
    instalar_em(
        &caminho,
        id_app,
        monitor,
        super::TAMANHO_MONITOR,
        recarregar_kwin,
    )
}

/// O que a casca precisa do KWin; trocável para os testes não tocarem o sistema.
pub trait Kwin: std::fmt::Debug + Send + Sync {
    /// Faz sentido oferecer a regra (sessão Wayland no KDE)?
    fn aplicavel(&self) -> bool;
    /// A regra deste app já está instalada?
    fn regra_existe(&self, id_app: &str) -> bool;
    /// Instala a regra e recarrega o KWin; o erro vem legível.
    fn instalar(&self, id_app: &str, monitor: (f32, f32)) -> Result<(), String>;
}

/// Sem KWin (web e qualquer lugar sem regras de janela): nunca oferece a regra.
#[derive(Debug, Clone, Copy, Default)]
pub struct KwinNulo;

impl Kwin for KwinNulo {
    fn aplicavel(&self) -> bool {
        false
    }

    fn regra_existe(&self, _id_app: &str) -> bool {
        false
    }

    fn instalar(&self, _id_app: &str, _monitor: (f32, f32)) -> Result<(), String> {
        Err("sem KWin neste ambiente".to_owned())
    }
}

/// O KWin de verdade: lê e grava o `kwinrulesrc` do usuário.
#[derive(Debug, Clone, Copy, Default)]
pub struct KwinDoSistema;

impl Kwin for KwinDoSistema {
    fn aplicavel(&self) -> bool {
        let var = |nome: &str| std::env::var(nome).unwrap_or_default().to_lowercase();
        var("XDG_SESSION_TYPE") == "wayland" && var("XDG_CURRENT_DESKTOP").contains("kde")
    }

    fn regra_existe(&self, id_app: &str) -> bool {
        caminho_do_kwinrulesrc()
            .ok()
            .and_then(|c| std::fs::read_to_string(c).ok())
            .is_some_and(|t| regra_presente(&t, id_app))
    }

    fn instalar(&self, id_app: &str, monitor: (f32, f32)) -> Result<(), String> {
        instalar_regra_kwin(id_app, monitor)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn texto_da_regra_casa_o_app_id_e_forca_a_posicao() {
        let t = regra_kwin("br.exemplo.dag", (1920.0, 1080.0), (372.0, 560.0));
        assert!(t.starts_with("[bancada-notificacoes-br.exemplo.dag]\n"));
        assert!(t.contains("wmclass=br.exemplo.dag.notificacoes\n"));
        assert!(t.contains("wmclassmatch=1\n"));
        // x = 1920 - 372; y = 1080 - 560 - folga.
        assert!(t.contains("position=1548,472\npositionrule=2\n"));
        for par in [
            "above=true\naboverule=2",
            "skiptaskbar=true\nskiptaskbarrule=2",
            "acceptfocus=false\nacceptfocusrule=2",
            "noborder=true\nnoborderrule=2",
        ] {
            assert!(t.contains(par), "falta {par}");
        }
    }

    #[test]
    fn nome_do_grupo_so_tem_caracteres_seguros() {
        assert_eq!(nome_do_grupo("meu app/ê"), "bancada-notificacoes-meu-app--");
        assert_eq!(app_id_do_monitor("a.b"), "a.b.notificacoes");
    }

    #[test]
    fn mescla_em_arquivo_vazio_cria_general() {
        let regra = regra_kwin("app", (1000.0, 800.0), (100.0, 100.0));
        let r = mesclar_regra("", "app", &regra);
        assert!(r.starts_with("[General]\ncount=1\nrules=bancada-notificacoes-app\n"));
        assert!(r.contains("[bancada-notificacoes-app]\n"));
        assert!(regra_presente(&r, "app"));
        assert!(!regra_presente(&r, "outro"));
    }

    #[test]
    fn mescla_preserva_regras_alheias_e_nao_duplica() {
        let existente = "[General]\ncount=1\nrules=1\n\n[1]\nDescription=Minha\nwmclass=firefox\n";
        let regra = regra_kwin("app", (1000.0, 800.0), (100.0, 100.0));
        let uma = mesclar_regra(existente, "app", &regra);
        assert!(uma.contains("count=2\nrules=1,bancada-notificacoes-app\n"));
        assert!(uma.contains("[1]\nDescription=Minha\nwmclass=firefox\n"));
        // De novo: troca no lugar, sem duplicar nem na lista nem no arquivo.
        let regra2 = regra_kwin("app", (3000.0, 2000.0), (100.0, 100.0));
        let duas = mesclar_regra(&uma, "app", &regra2);
        assert!(duas.contains("count=2\nrules=1,bancada-notificacoes-app\n"));
        assert_eq!(duas.matches("[bancada-notificacoes-app]").count(), 1);
        assert!(duas.contains("position=2900,1852"));
        assert!(!duas.contains("position=900,"));
    }

    #[test]
    fn instalar_em_grava_no_caminho_dado_e_recarrega() {
        let dir = std::env::temp_dir().join(format!(
            "bancada-casca-kwin-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let caminho = dir.join("config").join("kwinrulesrc");
        let mut recarregou = false;
        instalar_em(&caminho, "app", (1000.0, 800.0), (100.0, 100.0), || {
            recarregou = true;
            Ok(())
        })
        .unwrap();
        assert!(recarregou);
        let t = std::fs::read_to_string(&caminho).unwrap();
        assert!(regra_presente(&t, "app"));
        // Erro ao recarregar volta como Err legível, com a regra já gravada.
        let e = instalar_em(&caminho, "app", (1000.0, 800.0), (100.0, 100.0), || {
            Err("sem dbus".into())
        })
        .unwrap_err();
        assert_eq!(e, "sem dbus");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
