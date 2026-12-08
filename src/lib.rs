//! Final Identity Plan v1 — shell paper generator.
//!
//! The same code renders the A4 distribution letter for the native CLI
//! (`src/main.rs`) and for `wasm32-unknown-unknown` (`src/wasm.rs`), so the
//! browser and desktop outputs are byte-identical.

pub mod cert;
pub mod font;
pub mod icons;
pub mod render;
pub mod shell;

#[cfg(target_arch = "wasm32")]
mod wasm;

use anyhow::Result;

/// Label and line-breaking language.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Lang {
    Mixed,
    En,
    Zh,
}

impl Lang {
    /// Numeric ABI encoding used by [`fip1_paper_render`](wasm): 0 mixed, 1 en, 2 zh.
    pub fn from_abi(v: u32) -> Option<Self> {
        match v {
            0 => Some(Lang::Mixed),
            1 => Some(Lang::En),
            2 => Some(Lang::Zh),
            _ => None,
        }
    }
}

/// Render a raw certificate (`FIP01CRT || H || Z`) to PNG bytes.
///
/// This is the single entry point shared by the CLI and the wasm export, so
/// both produce exactly the same file.
pub fn render_png(raw: &[u8], lang: Lang) -> Result<Vec<u8>> {
    let cert = cert::Certificate::parse(raw)?;
    let page = render::render(&cert, lang)?;
    let gray = image::DynamicImage::ImageRgba8(page).to_luma8();
    let mut out = Vec::new();
    image::DynamicImage::ImageLuma8(gray)
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)?;
    Ok(out)
}
