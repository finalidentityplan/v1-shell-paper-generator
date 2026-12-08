use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;
use v1_shell_paper_generator::{render_png, Lang};

#[derive(Parser, Debug)]
#[command(name = "v1-shell-paper-generator")]
#[command(about = "Render a Final Identity Plan v1 certificate to an A4 PNG")]
struct Cli {
    /// Label and line-breaking language
    #[arg(long, value_enum)]
    lang: Lang,

    /// Raw certificate bytes: FIP01CRT || H || Z
    certificate: PathBuf,

    /// Output PNG path
    output: PathBuf,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let raw = std::fs::read(&cli.certificate)
        .with_context(|| format!("read {}", cli.certificate.display()))?;
    let png = render_png(&raw, cli.lang)?;
    std::fs::write(&cli.output, png)
        .with_context(|| format!("write {}", cli.output.display()))?;
    Ok(())
}
