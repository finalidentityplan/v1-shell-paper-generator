use anyhow::{Context, Result};
use image::{Rgba, RgbaImage};
use include_dir::{include_dir, Dir};

static ICON_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/spec/icons-spec/icons");

pub struct IconStore {
    cache: Vec<Option<RgbaImage>>,
    cell: u32,
}

impl IconStore {
    pub fn new(cell: u32) -> Self {
        Self {
            cache: vec![None; 256],
            cell,
        }
    }

    pub fn icon(&mut self, byte: u8) -> Result<&RgbaImage> {
        if self.cache[byte as usize].is_none() {
            let name = format!("byte_{}.svg", byte);
            let file = ICON_DIR
                .get_file(&name)
                .with_context(|| format!("missing embedded icon {}", name))?;
            let svg = String::from_utf8_lossy(file.contents()).replace("currentColor", "#000000");
            let tree =
                resvg::usvg::Tree::from_data(svg.as_bytes(), &resvg::usvg::Options::default())
                    .with_context(|| format!("invalid SVG {}", name))?;
            let size = tree.size();
            let mut pixmap = resvg::tiny_skia::Pixmap::new(self.cell, self.cell)
                .context("allocate icon pixmap")?;
            let sx = self.cell as f32 / size.width();
            let sy = self.cell as f32 / size.height();
            resvg::render(
                &tree,
                resvg::tiny_skia::Transform::from_scale(sx, sy),
                &mut pixmap.as_mut(),
            );
            let mut img = RgbaImage::new(self.cell, self.cell);
            for (i, p) in pixmap.pixels().iter().enumerate() {
                let x = (i as u32) % self.cell;
                let y = (i as u32) / self.cell;
                let a = p.alpha();
                img.put_pixel(x, y, Rgba([p.red(), p.green(), p.blue(), a]));
            }
            self.cache[byte as usize] = Some(img);
        }
        Ok(self.cache[byte as usize].as_ref().unwrap())
    }

    pub fn draw_grid(
        &mut self,
        dst: &mut RgbaImage,
        data: &[u8],
        x: u32,
        y: u32,
        gap: u32,
        pad: u32,
    ) -> Result<()> {
        for (i, &byte) in data.iter().enumerate().take(64) {
            let row = i / 8;
            let col = i % 8;
            let cell = self.cell;
            let icon = self.icon(byte)?;
            let px = x + pad + col as u32 * (cell + gap);
            let py = y + pad + row as u32 * (cell + gap);
            for (ix, iy, p) in icon.enumerate_pixels() {
                let a = p.0[3] as u16;
                if a == 0 {
                    continue;
                }
                let dx = px + ix;
                let dy = py + iy;
                if dx >= dst.width() || dy >= dst.height() {
                    continue;
                }
                let d = dst.get_pixel_mut(dx, dy);
                let inv = 255 - a;
                d.0[0] = ((d.0[0] as u16 * inv + p.0[0] as u16 * a) / 255) as u8;
                d.0[1] = ((d.0[1] as u16 * inv + p.0[1] as u16 * a) / 255) as u8;
                d.0[2] = ((d.0[2] as u16 * inv + p.0[2] as u16 * a) / 255) as u8;
                d.0[3] = 255;
            }
        }
        Ok(())
    }
}
