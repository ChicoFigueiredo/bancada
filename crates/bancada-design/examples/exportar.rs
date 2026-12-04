//! Regrava `exportado/bancada.css` e `exportado/bancada.tokens.json` a partir da fonte.
//! `cargo run -p bancada-design --example exportar`
use bancada_design::{Catalogo, exportar};

fn main() -> std::io::Result<()> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/exportado");
    let c = Catalogo::embutido();
    std::fs::write(format!("{dir}/bancada.css"), exportar::css(c))?;
    std::fs::write(format!("{dir}/bancada.tokens.json"), exportar::dtcg(c))?;
    Ok(())
}
