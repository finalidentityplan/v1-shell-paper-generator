mod cert;
mod font;
mod icons;
mod render;
mod shell;

use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Lang {
    Mixed,
    En,
    Zh,
}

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
    let cert = cert::Certificate::parse(&raw)?;
    let page = render::render(&cert, cli.lang)?;
    let gray = image::DynamicImage::ImageRgba8(page).to_luma8();
    gray.save(&cli.output)
        .with_context(|| format!("write {}", cli.output.display()))?;
    Ok(())
}
