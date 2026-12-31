//! Headless egui reference painter for visual tests. Supply all frames in order.
//! Hardware callbacks require deterministic UI fixtures instead.
use egui::{
    ColorImage, Context, FullOutput, TextureId,
    epaint::{ImageDelta, Primitive, Vertex},
};
use std::{
    collections::HashMap,
    fs,
    io::{BufReader, BufWriter},
    path::Path,
    sync::Arc,
};

#[derive(Default)]
pub struct Renderer {
    textures: HashMap<TextureId, Arc<ColorImage>>,
    free: Vec<TextureId>,
}

// egui 0.33 stores individual updates; 0.37 batches them by texture.
trait Upload {
    fn upload(&self, painter: &mut Renderer, id: TextureId);
}
impl Upload for [ImageDelta] {
    fn upload(&self, painter: &mut Renderer, id: TextureId) {
        for d in self {
            d.upload(painter, id);
        }
    }
}
impl Upload for ImageDelta {
    fn upload(&self, painter: &mut Renderer, id: TextureId) {
        let egui::ImageData::Color(src) = &self.image;
        if let Some([x, y]) = self.pos {
            let dst = Arc::make_mut(
                painter
                    .textures
                    .get_mut(&id)
                    .expect("partial update before allocation"),
            );
            let [w, h] = src.size;
            assert!(x + w <= dst.size[0] && y + h <= dst.size[1]);
            for row in 0..h {
                let offset = x + (y + row) * dst.size[0];
                dst.pixels[offset..offset + w].copy_from_slice(&src.pixels[row * w..row * w + w]);
            }
        } else {
            painter.textures.insert(id, src.clone());
        }
    }
}
impl Renderer {
    pub fn update(&mut self, output: &mut FullOutput) {
        for id in self.free.drain(..) {
            self.textures.remove(&id);
        }
        let delta = &mut output.textures_delta;
        for (id, batch) in &delta.set {
            batch.upload(self, *id);
        }
        self.free.extend(delta.free.iter().copied());
        delta.clear();
    }
    /// Capture the settled frame in physical pixels, given the logical viewport.
    pub fn render(&mut self, ctx: &Context, mut output: FullOutput, points: [f32; 2]) -> Image {
        if !output.textures_delta.is_empty() {
            self.update(&mut output);
        }
        let scale = output.pixels_per_point;
        let [width, height] = points.map(|p| (p * scale).round() as usize);
        let mut image = Image {
            width,
            height,
            rgba: vec![0; width * height * 4],
        };
        for item in ctx.tessellate(output.shapes, scale) {
            let Primitive::Mesh(mesh) = item.primitive else {
                panic!("hardware callback in visual test")
            };
            let tex = self
                .textures
                .get(&mesh.texture_id)
                .unwrap_or_else(|| panic!("missing texture {:?}", mesh.texture_id));
            let px = |p: egui::Pos2| {
                [
                    (p.x * scale).round() as usize,
                    (p.y * scale).round() as usize,
                ]
            };
            let [l, t] = px(item.clip_rect.min);
            let [r, b] = px(item.clip_rect.max);
            for tri in mesh.indices.chunks_exact(3) {
                let v = [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[i as usize]);
                image.triangle(v, scale, [l, t, r.min(width), b.min(height)], tex);
            }
        }
        for pixel in image.rgba.chunks_exact_mut(4) {
            let a = u32::from(pixel[3]);
            if (1..255).contains(&a) {
                for c in &mut pixel[..3] {
                    *c = ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        image
    }
}
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}
fn sample(tex: &ColorImage, u: f32, v: f32) -> [f32; 4] {
    let [w, h] = tex.size;
    let x = (u * w as f32 - 0.5).clamp(0., (w - 1) as f32);
    let y = (v * h as f32 - 0.5).clamp(0., (h - 1) as f32);
    let x0 = x as usize;
    let y0 = y as usize;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let a = x.fract();
    let b = y.fract();
    let color = |x: usize, y: usize| tex.pixels[y * w + x].to_array().map(f32::from);
    let (tl, tr, bl, br) = (color(x0, y0), color(x1, y0), color(x0, y1), color(x1, y1));
    std::array::from_fn(|i| {
        (tl[i] * (1. - a) + tr[i] * a) * (1. - b) + (bl[i] * (1. - a) + br[i] * a) * b
    })
}
impl Image {
    fn triangle(&mut self, mut v: [Vertex; 3], scale: f32, clip: [usize; 4], tex: &ColorImage) {
        // Fixed-point edges and top-left ownership avoid seams and double blending.
        let mut pos = v.map(|v| {
            [
                (v.pos.x * scale * 256.).round() as i64,
                (v.pos.y * scale * 256.).round() as i64,
            ]
        });
        let edge = |[x, y]: [i64; 2], [u, v]: [i64; 2], [a, b]: [i64; 2]| {
            (u - x) * (b - y) - (v - y) * (a - x)
        };
        let area = edge(pos[0], pos[1], pos[2]);
        if area == 0 {
            return;
        }
        if area < 0 {
            pos.swap(1, 2);
            v.swap(1, 2);
        }
        let [a, b, c] = pos;
        let bounds = |axis: usize| {
            let min = a[axis].min(b[axis]).min(c[axis]);
            let max = a[axis].max(b[axis]).max(c[axis]);
            clip[axis].max((min.max(0) / 256) as usize)
                ..clip[axis + 2].min(((max.max(0) + 255) / 256) as usize)
        };
        let xs = bounds(0);
        let edges = [(b, c), (c, a), (a, b)];
        let limits = edges.map(|([x, y], [u, v])| i64::from(!(v < y || (v == y && u > x))));
        let [va, vb, vc] = v;
        let colors = v.map(|v| v.color.to_array().map(f32::from));
        let solid = va.uv == vb.uv && va.uv == vc.uv;
        let tint = va.color == vb.color && va.color == vc.color;
        let constant = sample(tex, va.uv.x, va.uv.y);
        let inv = 1. / area.abs() as f32;
        for y in bounds(1) {
            for x in xs.clone() {
                let p = [x as i64 * 256 + 128, y as i64 * 256 + 128];
                let w = edges.map(|(a, b)| edge(a, b, p));
                if w[0] < limits[0] || w[1] < limits[1] || w[2] < limits[2] {
                    continue;
                }
                let [wa, wb, wc] = w.map(|w| w as f32 * inv);
                let color = if tint {
                    colors[0]
                } else {
                    std::array::from_fn(|i| {
                        wa * colors[0][i] + wb * colors[1][i] + wc * colors[2][i]
                    })
                };
                let texture = if solid {
                    constant
                } else {
                    sample(
                        tex,
                        va.uv.x * wa + vb.uv.x * wb + vc.uv.x * wc,
                        va.uv.y * wa + vb.uv.y * wb + vc.uv.y * wc,
                    )
                };
                let alpha = color[3] * texture[3] / 65025.;
                let offset = (y * self.width + x) * 4;
                for i in 0..4 {
                    let dst = &mut self.rgba[offset + i];
                    *dst = (color[i] * texture[i] / 255. + f32::from(*dst) * (1. - alpha)).round()
                        as u8;
                }
            }
        }
    }
    pub fn write_png(&self, path: impl AsRef<Path>) {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let mut enc = png::Encoder::new(
            BufWriter::new(fs::File::create(path).unwrap()),
            self.width as u32,
            self.height as u32,
        );
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().unwrap();
        writer.write_image_data(&self.rgba).unwrap();
        writer.finish().unwrap();
    }
    pub fn assert_golden(&self, path: impl AsRef<Path>) {
        let path = path.as_ref();
        if std::env::var_os("OVENLING_UPDATE_GOLDENS").as_deref() == Some(std::ffi::OsStr::new("1"))
        {
            self.write_png(path);
            return;
        }
        let input = fs::File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut reader = png::Decoder::new(BufReader::new(input))
            .read_info()
            .unwrap();
        let mut expected = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut expected).unwrap();
        assert_eq!(
            (self.width, self.height),
            (info.width as usize, info.height as usize),
            "dimensions of {}",
            path.display()
        );
        assert_eq!(info.color_type, png::ColorType::Rgba);
        assert_eq!(info.bit_depth, png::BitDepth::Eight);
        let mut changes = self
            .rgba
            .chunks_exact(4)
            .zip(expected.chunks_exact(4))
            .enumerate()
            .filter(|(_, (got, want))| got != want);
        if let Some((i, (actual, expected))) = changes.next() {
            if let Some(dir) = std::env::var_os("OVENLING_VISUAL_OUTPUT") {
                self.write_png(Path::new(&dir).join(path.file_name().unwrap()));
            }
            panic!(
                "{}: {} pixels differ, first at ({}, {}), expected {expected:?}, got {actual:?}",
                path.display(),
                1 + changes.count(),
                i % self.width,
                i / self.width
            );
        }
    }
}
