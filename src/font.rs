use fontdue::{Font, FontSettings};
use image::{Rgba, RgbaImage};

pub struct TextRenderer {
    font: Font,
}

#[derive(Clone, Copy, Debug)]
pub enum Align {
    Right,
}

impl TextRenderer {
    pub fn new(bytes: &[u8]) -> Self {
        let font = Font::from_bytes(bytes, FontSettings::default())
            .expect("embedded Noto Sans CJK SC font must parse");
        Self { font }
    }

    pub fn ascent(&self, size: f32) -> f32 {
        self.font
            .horizontal_line_metrics(size)
            .map(|m| m.ascent)
            .unwrap_or(size * 0.8)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_top(
        &self,
        img: &mut RgbaImage,
        text: &str,
        x: f32,
        top: f32,
        size: f32,
        bold: bool,
        color: Rgba<u8>,
    ) {
        self.draw(img, text, x, top + self.ascent(size), size, bold, color);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_top_aligned(
        &self,
        img: &mut RgbaImage,
        text: &str,
        x: f32,
        right: f32,
        top: f32,
        size: f32,
        bold: bool,
        color: Rgba<u8>,
        align: Align,
    ) {
        self.draw_aligned(
            img,
            text,
            x,
            right,
            top + self.ascent(size),
            size,
            bold,
            color,
            align,
        );
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        text.chars()
            .map(|c| self.font.metrics(c, size).advance_width)
            .sum()
    }

    pub fn draw(
        &self,
        img: &mut RgbaImage,
        text: &str,
        x: f32,
        baseline: f32,
        size: f32,
        bold: bool,
        color: Rgba<u8>,
    ) {
        let mut pen = x;
        for ch in text.chars() {
            let (m, bitmap) = self.font.rasterize(ch, size);
            let gx = pen + m.xmin as f32;
            let gy = baseline - m.ymin as f32 - m.height as f32;
            blit_glyph(img, gx, gy, m.width, m.height, &bitmap, color);
            if bold {
                blit_glyph(img, gx + 1.0, gy, m.width, m.height, &bitmap, color);
            }
            pen += m.advance_width;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_aligned(
        &self,
        img: &mut RgbaImage,
        text: &str,
        _x: f32,
        right: f32,
        baseline: f32,
        size: f32,
        bold: bool,
        color: Rgba<u8>,
        align: Align,
    ) {
        let w = self.width(text, size);
        let start = match align {
            Align::Right => right - w,
        };
        self.draw(img, text, start, baseline, size, bold, color);
    }
}

fn blit_glyph(
    img: &mut RgbaImage,
    x: f32,
    y: f32,
    w: usize,
    h: usize,
    bitmap: &[u8],
    color: Rgba<u8>,
) {
    let x0 = x.round() as i32;
    let y0 = y.round() as i32;
    for gy in 0..h {
        for gx in 0..w {
            let a = bitmap[gy * w + gx] as u16;
            if a == 0 {
                continue;
            }
            let px = x0 + gx as i32;
            let py = y0 + gy as i32;
            if px < 0 || py < 0 || px >= img.width() as i32 || py >= img.height() as i32 {
                continue;
            }
            let dst = img.get_pixel_mut(px as u32, py as u32);
            let inv = 255 - a;
            dst.0[0] = ((dst.0[0] as u16 * inv + color.0[0] as u16 * a) / 255) as u8;
            dst.0[1] = ((dst.0[1] as u16 * inv + color.0[1] as u16 * a) / 255) as u8;
            dst.0[2] = ((dst.0[2] as u16 * inv + color.0[2] as u16 * a) / 255) as u8;
            dst.0[3] = 255;
        }
    }
}
