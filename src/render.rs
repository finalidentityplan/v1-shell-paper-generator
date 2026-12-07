use anyhow::{bail, Result};
use datamatrix::{DataMatrix, SymbolSize};
use image::{Rgba, RgbaImage};

use crate::cert::Certificate;
use crate::font::{Align, TextRenderer};
use crate::icons::IconStore;
use crate::shell;
use crate::Lang;

const W: u32 = 2480;
const H: u32 = 3508;
const MARGIN: u32 = 140;
const INK: Rgba<u8> = Rgba([17, 24, 39, 255]);
const PAPER: Rgba<u8> = Rgba([255, 255, 255, 255]);

const FONT_REGULAR: &[u8] = include_bytes!("../fonts/NotoSansCJKsc-Regular.otf");
const FONT_BOLD: &[u8] = include_bytes!("../fonts/NotoSansCJKsc-Bold.otf");
const FONT_MONO: &[u8] = include_bytes!("../fonts/DejaVuSansMono.ttf");

pub fn render(cert: &Certificate, lang: Lang) -> Result<RgbaImage> {
    let mut img = RgbaImage::from_pixel(W, H, PAPER);
    let regular = TextRenderer::new(FONT_REGULAR);
    let bold = TextRenderer::new(FONT_BOLD);
    let mono = TextRenderer::new(FONT_MONO);
    let labels = Labels::new(lang);

    draw_header(&mut img, &regular, &bold, lang, &labels);
    draw_summary(&mut img, &regular, &bold, &labels);

    let frags = shell::fragments(&cert.raw, 120);
    if frags.len() > 8 {
        bail!("certificate needs more than 8 DM52 fragments");
    }
    draw_dm(&mut img, &frags)?;

    let b32 = shell::base32(&cert.raw);
    draw_base32(&mut img, &mono, &b32);

    draw_info(&mut img, &regular, cert, &labels)?;
    Ok(img)
}

struct Labels {
    header: &'static str,
    title: &'static str,
    subtitle: &'static str,
    version_after_title: bool,
    summary: Vec<(&'static str, f32, bool)>,
    valid_from: &'static str,
    valid_until: &'static str,
}

impl Labels {
    fn new(lang: Lang) -> Self {
        match lang {
            Lang::Mixed => Self {
                header: "最终身份计划 / FINAL IDENTITY PLAN",
                title: "公钥分发函",
                subtitle: "Public Key Distribution Letter",
                version_after_title: true,
                summary: vec![
                    ("身份不可伪造性 / IDENTITY UNFORGEABILITY", 30.0, true),
                    ("基于 / BASED ON", 28.0, true),
                    ("SHA-2 · SHAKE · BLAKE2b · Skein", 28.0, false),
                    ("四个构造不同的哈希中，至少一个未被攻破，", 28.0, false),
                    ("且密钥未泄露、实现正确", 28.0, false),
                    (
                        "At least one of four differently constructed hashes",
                        32.0,
                        false,
                    ),
                    ("remains unbroken, with keys uncompromised and", 32.0, false),
                    ("implementation correct", 32.0, false),
                ],
                valid_from: "生效 / Valid from",
                valid_until: "过期 / Valid until",
            },
            Lang::En => Self {
                header: "FINAL IDENTITY PLAN",
                title: "Public Key Distribution Letter",
                subtitle: "",
                version_after_title: true,
                summary: vec![
                    ("IDENTITY UNFORGEABILITY", 30.0, true),
                    ("BASED ON", 28.0, true),
                    ("SHA-2 · SHAKE · BLAKE2b · Skein", 28.0, false),
                    (
                        "At least one of four differently constructed hashes",
                        28.0,
                        false,
                    ),
                    ("remains unbroken, with keys uncompromised", 28.0, false),
                    ("and implementation correct", 28.0, false),
                ],
                valid_from: "Valid from",
                valid_until: "Valid until",
            },
            Lang::Zh => Self {
                header: "最终身份计划",
                title: "公钥分发函",
                subtitle: "",
                version_after_title: true,
                summary: vec![
                    ("身份不可伪造性", 30.0, true),
                    ("基于", 28.0, true),
                    ("SHA-2 · SHAKE · BLAKE2b · Skein", 28.0, false),
                    ("四个构造不同的哈希中，至少一个未被攻破，", 28.0, false),
                    ("且密钥未泄露、实现正确", 28.0, false),
                ],
                valid_from: "生效",
                valid_until: "过期",
            },
        }
    }
}

fn draw_header(
    img: &mut RgbaImage,
    regular: &TextRenderer,
    bold: &TextRenderer,
    _lang: Lang,
    labels: &Labels,
) {
    img.fill_rect(0, 0, W, 10, INK);
    regular.draw_top(img, labels.header, MARGIN as f32, 60.0, 50.0, false, INK);

    bold.draw(img, labels.title, MARGIN as f32, 238.0, 78.0, false, INK);
    if labels.version_after_title {
        let title_w = bold.width(labels.title, 78.0);
        bold.draw(
            img,
            "V1",
            MARGIN as f32 + title_w + 16.0,
            238.0,
            78.0,
            false,
            INK,
        );
    }

    if !labels.subtitle.is_empty() {
        regular.draw(img, labels.subtitle, MARGIN as f32, 292.0, 36.0, false, INK);
        let subtitle_w = regular.width(labels.subtitle, 36.0);
        regular.draw(
            img,
            "V1",
            MARGIN as f32 + subtitle_w + 10.0,
            292.0,
            36.0,
            false,
            INK,
        );
    }

    regular.draw_top(
        img,
        "https://finalidentityplan.org/",
        MARGIN as f32,
        322.0,
        34.0,
        false,
        INK,
    );
    img.fill_rect(MARGIN, 390, W - 2 * MARGIN, 3, INK);
}

fn draw_summary(img: &mut RgbaImage, regular: &TextRenderer, bold: &TextRenderer, labels: &Labels) {
    const LINE_H: f32 = 34.0;
    const GAP_TO_RULE: f32 = 34.0;
    let start = 390.0 - GAP_TO_RULE - 32.0 - (labels.summary.len() as f32 - 1.0) * LINE_H;
    let right = (W - MARGIN) as f32;
    let mut y = start;
    for (line, size, is_bold) in &labels.summary {
        let r = if *is_bold { bold } else { regular };
        r.draw_top_aligned(img, line, 0.0, right, y, *size, false, INK, Align::Right);
        y += LINE_H;
    }
}

fn draw_dm(img: &mut RgbaImage, frags: &[shell::Fragment]) -> Result<()> {
    let scale = 9u32;
    let symbol = 52u32;
    let quiet = 2u32;
    let cell = (symbol + 2 * quiet) * scale; // 504
    let y0 = 543u32;
    const PAIR_GAP: u32 = 42;
    let col_x = [
        MARGIN,
        MARGIN + cell + PAIR_GAP,
        W - MARGIN - cell - PAIR_GAP - cell,
        W - MARGIN - cell,
    ];
    for (i, f) in frags.iter().enumerate() {
        let row = i / 4;
        let col = i % 4;
        let x = col_x[col];
        let y = y0 + row as u32 * (cell + 50);
        img.fill_rect(x, y, cell, cell, PAPER);
        let code = DataMatrix::encode(&f.payload, SymbolSize::Square52)
            .map_err(|e| anyhow::anyhow!("Data Matrix encode: {:?}", e))?;
        let bmp = code.bitmap();
        if bmp.width() as u32 != symbol {
            bail!("unexpected Data Matrix size");
        }
        for (mx, my) in bmp.pixels() {
            let px = x + (mx as u32 + quiet) * scale;
            let py = y + (my as u32 + quiet) * scale;
            img.fill_rect(px, py, scale, scale, INK);
        }
    }
    Ok(())
}

fn draw_base32(img: &mut RgbaImage, mono: &TextRenderer, b32: &str) {
    const TOP: f32 = 1907.0;
    const LINE_H: f32 = 42.0;
    const RIGHT: f32 = (W - MARGIN) as f32;
    let groups: Vec<String> = b32
        .as_bytes()
        .chunks(5)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect();
    for (row_idx, row) in groups.chunks(16).enumerate() {
        let y = TOP + row_idx as f32 * LINE_H;
        let left = row[..row.len().min(8)].join(" ");
        let right = if row.len() > 8 {
            row[8..].join(" ")
        } else {
            String::new()
        };
        mono.draw_top(img, &left, MARGIN as f32, y, 37.0, false, INK);
        if !right.is_empty() {
            mono.draw_top_aligned(img, &right, 0.0, RIGHT, y, 37.0, false, INK, Align::Right);
        }
    }
}

fn draw_info(
    img: &mut RgbaImage,
    regular: &TextRenderer,
    cert: &Certificate,
    labels: &Labels,
) -> Result<()> {
    const BOX_TOP: f32 = 2870.0;
    const BOX_H: f32 = 540.0;
    const LEFT_X: f32 = 165.0;
    const META_MAXW: f32 = 1000.0;
    const META_FONT: f32 = 38.0;
    const META_LINE_H: f32 = 44.0;
    const MAX_LINES: usize = 12;

    let mut lines = vec![
        format!("{}: {}", labels.valid_from, format_time(cert.not_before)),
        format!("{}: {}", labels.valid_until, format_time(cert.not_after)),
    ];
    for entry in &cert.metadata {
        lines.push(format!("{}: {}", entry.prefix, entry.value));
    }
    if lines.len() > MAX_LINES {
        lines.truncate(MAX_LINES - 1);
        lines.push("…".to_string());
    }
    let meta_y = BOX_TOP + (BOX_H - lines.len() as f32 * META_LINE_H) / 2.0;
    for (i, line) in lines.iter().enumerate() {
        let line = fit_line(regular, line, META_FONT, META_MAXW);
        regular.draw_top(
            img,
            &line,
            LEFT_X,
            meta_y + i as f32 * META_LINE_H,
            META_FONT,
            false,
            INK,
        );
    }

    let mut icons = IconStore::new(56);
    let cell = 56u32;
    let gap = 4u32;
    let pad = 8u32;
    let grid = 8 * cell + 7 * gap + 2 * pad; // 492
    let right_box_x = 1290u32;
    let icon_total = 2 * grid + 60;
    let gx1 = right_box_x + (1050 - icon_total) / 2;
    let gx2 = gx1 + grid + 60;
    let gy = 2870 + (540 - grid) / 2;
    icons.draw_grid(img, &cert.h[..64], gx1, gy, gap, pad)?;
    icons.draw_grid(img, &cert.h[64..], gx2, gy, gap, pad)?;
    Ok(())
}

fn fit_line(font: &TextRenderer, text: &str, size: f32, max_width: f32) -> String {
    if font.width(text, size) <= max_width {
        return text.to_string();
    }
    let mut out: String = text.to_string();
    while !out.is_empty() && font.width(&(out.clone() + "…"), size) > max_width {
        out.pop();
    }
    out.push('…');
    out
}

fn format_time(secs: u64) -> String {
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let (y, m, d) = civil_from_days(days);
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    format!("{:04}-{:02}-{:02} {:02}:{:02} UTC", y, m, d, hh, mm)
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

trait FillRect {
    fn fill_rect(&mut self, x: u32, y: u32, w: u32, h: u32, color: Rgba<u8>);
}

impl FillRect for RgbaImage {
    fn fill_rect(&mut self, x: u32, y: u32, w: u32, h: u32, color: Rgba<u8>) {
        for yy in y..(y + h).min(self.height()) {
            for xx in x..(x + w).min(self.width()) {
                self.put_pixel(xx, yy, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_all_languages() {
        let raw = include_bytes!("../tests/fixtures/cert.bin");
        let cert = Certificate::parse(raw).expect("fixture");
        for lang in [Lang::Mixed, Lang::En, Lang::Zh] {
            let img = render(&cert, lang).expect("render");
            assert_eq!(img.width(), W);
            assert_eq!(img.height(), H);
        }
    }
}
