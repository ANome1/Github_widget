//! Capture du README, faite sans Windows ni fenêtre : le vrai code de dessin
//! (`src/render.rs`) tourne dans un contexte egui hors écran, sur le calendrier de
//! démonstration, puis un petit rastériseur logiciel pose les triangles sur un fond uni.
//! En verre liquide, le widget s'exclut des vraies captures d'écran.
//!
//! `cargo run --release --example screenshots` écrit docs/styles.png.

#![allow(dead_code)]

#[path = "../src/data.rs"]
mod data;
#[path = "../src/render.rs"]
mod render;
#[path = "../src/style.rs"]
mod style;

use std::collections::HashMap;
use std::path::Path;

use egui::epaint::{ClippedPrimitive, Primitive};
use egui::{ColorImage, ImageData, Pos2, Rect, TextureId, TextureOptions, Vec2};

use style::{Layout, Look, Theme};

/// Pixels par point : capture nette sur un écran à 200 %.
const PPP: f32 = 2.0;
/// Fond visible autour du panneau, en points.
const MARGIN: f32 = 28.0;

fn main() {
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs");
    std::fs::create_dir_all(&out).expect("dossier docs");
    let styles = [(Look::Classic, Theme::Violet), (Look::Glass, Theme::Violet)];
    save(&render_grid(&styles, 2), &out.join("styles.png"));
    let themes: Vec<(Look, Theme)> = Theme::ALL.map(|theme| (Look::Classic, theme)).to_vec();
    save(&render_grid(&themes, 2), &out.join("themes.png"));
}

/// Panneaux en grille de `columns` colonnes, sur un même fond.
fn render_grid(shots: &[(Look, Theme)], columns: usize) -> Canvas {
    let panel_size = style::window_size(style::DEFAULT_WEEKS);
    let calendar = data::demo_calendar(style::DEFAULT_WEEKS);

    let ctx = egui::Context::default();
    let mut textures = Textures::default();
    let mut frame = |size: Vec2, paint: &mut dyn FnMut(&mut egui::Ui)| {
        let output = ctx.run_ui(input(size), |ui| paint(ui));
        for (id, deltas) in &output.textures_delta.set {
            for delta in deltas {
                textures.apply(*id, delta);
            }
        }
        output
    };

    let rows = shots.len().div_ceil(columns);
    let size = Vec2::new(
        MARGIN + columns as f32 * (panel_size.x + MARGIN),
        MARGIN + rows as f32 * (panel_size.y + MARGIN),
    );
    let mut canvas = Canvas::background(size);
    // Le verre floute ce qu'il y a derrière : ici, le fond lui-même.
    let blurred = canvas.blurred(18);

    let panels: Vec<(Rect, Theme, egui::TextureHandle)> = shots
        .iter()
        .enumerate()
        .map(|(index, &(look, theme))| {
            let left = MARGIN + (index % columns) as f32 * (panel_size.x + MARGIN);
            let top = MARGIN + (index / columns) as f32 * (panel_size.y + MARGIN);
            let rect = Rect::from_min_size(Pos2::new(left, top), panel_size);
            let backdrop = (look == Look::Glass).then(|| blurred.crop(rect));
            let pixels = (rect.size() * PPP).round();
            let image = render::panel_image(
                [pixels.x as usize, pixels.y as usize],
                PPP,
                Layout::fit(rect.size()).panel_radius(rect.height()),
                theme,
                backdrop.as_ref(),
            );
            let texture = ctx.load_texture("panneau", image, TextureOptions::NEAREST);
            (rect, theme, texture)
        })
        .collect();

    let mut paint = |ui: &mut egui::Ui| {
        let painter = ui.painter().clone();
        for &(rect, theme, ref texture) in &panels {
            let layout = Layout::fit(rect.size());
            render::panel(&painter, rect, texture.id());
            render::draw_grid(ui, &painter, rect, &layout, &calendar, theme);
        }
    };
    frame(size, &mut paint);
    let output = frame(size, &mut paint);
    for primitive in &ctx.tessellate(output.shapes, PPP) {
        canvas.draw(primitive, &textures);
    }
    canvas
}

fn input(size: Vec2) -> egui::RawInput {
    let mut raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        ..Default::default()
    };
    if let Some(viewport) = raw.viewports.get_mut(&egui::ViewportId::ROOT) {
        viewport.native_pixels_per_point = Some(PPP);
    }
    raw
}

#[derive(Default)]
struct Textures(HashMap<TextureId, ColorImage>);

impl Textures {
    fn apply(&mut self, id: TextureId, delta: &egui::epaint::ImageDelta) {
        let ImageData::Color(image) = &delta.image;
        match delta.pos {
            None => {
                self.0.insert(id, (**image).clone());
            }
            Some([x, y]) => {
                let Some(target) = self.0.get_mut(&id) else {
                    return;
                };
                let width = target.width();
                let [w, h] = image.resolution();
                let source = image.pixels();
                let pixels = target.pixels_mut();
                for row in 0..h {
                    for col in 0..w {
                        pixels[(y + row) * width + x + col] = source[row * w + col];
                    }
                }
            }
        }
    }

    /// Échantillon bilinéaire, couleurs prémultipliées.
    fn sample(&self, id: TextureId, uv: Pos2) -> [f32; 4] {
        let Some(image) = self.0.get(&id) else {
            return [1.0; 4];
        };
        let [w, h] = image.resolution();
        let pixels = image.pixels();
        let x = (uv.x * w as f32 - 0.5).clamp(0.0, (w - 1) as f32);
        let y = (uv.y * h as f32 - 0.5).clamp(0.0, (h - 1) as f32);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let px = |x: usize, y: usize| pixels[y * w + x].to_array().map(|c| c as f32 / 255.0);
        let (a, b, c, d) = (px(x0, y0), px(x1, y0), px(x0, y1), px(x1, y1));
        std::array::from_fn(|i| {
            let top = a[i] + (b[i] - a[i]) * fx;
            let bottom = c[i] + (d[i] - c[i]) * fx;
            top + (bottom - top) * fy
        })
    }
}

/// Image RGBA prémultipliée, en pixels.
struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<[f32; 4]>,
}

impl Canvas {
    /// Fond uni sombre : le panneau seul, sans décor.
    fn background(size: Vec2) -> Self {
        let width = (size.x * PPP) as usize;
        let height = (size.y * PPP) as usize;
        let color = [22.0 / 255.0, 20.0 / 255.0, 28.0 / 255.0, 1.0];
        Self {
            width,
            height,
            pixels: vec![color; width * height],
        }
    }

    /// Flou en boîte, trois passes, de rayon `radius` pixels.
    fn blurred(&self, radius: usize) -> Self {
        let mut pixels = self.pixels.clone();
        for _ in 0..3 {
            pixels = box_blur(&pixels, self.width, self.height, radius, true);
            pixels = box_blur(&pixels, self.width, self.height, radius, false);
        }
        Self {
            width: self.width,
            height: self.height,
            pixels,
        }
    }

    /// Morceau de l'image sous `rect` (en points), en texture egui.
    fn crop(&self, rect: Rect) -> ColorImage {
        let x0 = (rect.left() * PPP) as usize;
        let y0 = (rect.top() * PPP) as usize;
        let w = (rect.width() * PPP) as usize;
        let h = (rect.height() * PPP) as usize;
        let mut rgba = Vec::with_capacity(w * h * 4);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let p = self.pixels[y.min(self.height - 1) * self.width + x.min(self.width - 1)];
                rgba.extend(p.map(|c| (c * 255.0).round() as u8));
            }
        }
        ColorImage::from_rgba_premultiplied([w, h], &rgba)
    }

    fn draw(&mut self, primitive: &ClippedPrimitive, textures: &Textures) {
        let Primitive::Mesh(mesh) = &primitive.primitive else {
            return;
        };
        let clip = primitive.clip_rect;
        let clip = [
            (clip.left() * PPP).max(0.0),
            (clip.top() * PPP).max(0.0),
            (clip.right() * PPP).min(self.width as f32),
            (clip.bottom() * PPP).min(self.height as f32),
        ];
        for tri in mesh.indices.as_chunks::<3>().0 {
            let v = [
                &mesh.vertices[tri[0] as usize],
                &mesh.vertices[tri[1] as usize],
                &mesh.vertices[tri[2] as usize],
            ];
            let p: [Pos2; 3] = v.map(|v| Pos2::new(v.pos.x * PPP, v.pos.y * PPP));
            let area = edge(p[0], p[1], p[2]);
            if area.abs() < 1e-6 {
                continue;
            }
            let min_x = p.iter().map(|p| p.x).fold(f32::MAX, f32::min).max(clip[0]);
            let max_x = p.iter().map(|p| p.x).fold(f32::MIN, f32::max).min(clip[2]);
            let min_y = p.iter().map(|p| p.y).fold(f32::MAX, f32::min).max(clip[1]);
            let max_y = p.iter().map(|p| p.y).fold(f32::MIN, f32::max).min(clip[3]);
            if min_x >= max_x || min_y >= max_y {
                continue;
            }
            let colors = v.map(|v| v.color.to_array().map(|c| c as f32 / 255.0));
            for y in min_y.floor() as usize..max_y.ceil() as usize {
                for x in min_x.floor() as usize..max_x.ceil() as usize {
                    let q = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                    // Règle haut-gauche : un pixel sur l'arête commune de deux
                    // triangles n'est peint qu'une fois.
                    let sign = area.signum();
                    let e = [
                        edge(p[1], p[2], q) * sign,
                        edge(p[2], p[0], q) * sign,
                        edge(p[0], p[1], q) * sign,
                    ];
                    let owned = |e: f32, a: Pos2, b: Pos2| {
                        let (dx, dy) = ((b.x - a.x) * sign, (b.y - a.y) * sign);
                        e > 0.0 || (e == 0.0 && (dy < 0.0 || (dy == 0.0 && dx > 0.0)))
                    };
                    if !(owned(e[0], p[1], p[2])
                        && owned(e[1], p[2], p[0])
                        && owned(e[2], p[0], p[1]))
                    {
                        continue;
                    }
                    let w0 = e[0] / area.abs();
                    let w1 = e[1] / area.abs();
                    let w2 = 1.0 - w0 - w1;
                    let uv = Pos2::new(
                        v[0].uv.x * w0 + v[1].uv.x * w1 + v[2].uv.x * w2,
                        v[0].uv.y * w0 + v[1].uv.y * w1 + v[2].uv.y * w2,
                    );
                    let texel = textures.sample(mesh.texture_id, uv);
                    let src: [f32; 4] = std::array::from_fn(|i| {
                        (colors[0][i] * w0 + colors[1][i] * w1 + colors[2][i] * w2) * texel[i]
                    });
                    let dst = &mut self.pixels[y * self.width + x];
                    for i in 0..4 {
                        dst[i] = src[i] + dst[i] * (1.0 - src[3]);
                    }
                }
            }
        }
    }
}

fn edge(a: Pos2, b: Pos2, c: Pos2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn box_blur(
    pixels: &[[f32; 4]],
    width: usize,
    height: usize,
    radius: usize,
    horizontal: bool,
) -> Vec<[f32; 4]> {
    let (outer, inner) = if horizontal {
        (height, width)
    } else {
        (width, height)
    };
    let index = |o: usize, i: usize| {
        if horizontal {
            o * width + i
        } else {
            i * width + o
        }
    };
    let mut out = vec![[0.0; 4]; pixels.len()];
    let span = (2 * radius + 1) as f32;
    for o in 0..outer {
        let at = |i: isize| pixels[index(o, i.clamp(0, inner as isize - 1) as usize)];
        let mut sum = [0.0f32; 4];
        for i in -(radius as isize)..=radius as isize {
            let p = at(i);
            for c in 0..4 {
                sum[c] += p[c];
            }
        }
        for i in 0..inner {
            out[index(o, i)] = sum.map(|s| s / span);
            let add = at(i as isize + radius as isize + 1);
            let sub = at(i as isize - radius as isize);
            for c in 0..4 {
                sum[c] += add[c] - sub[c];
            }
        }
    }
    out
}

fn save(canvas: &Canvas, path: &Path) {
    let mut rgba = Vec::with_capacity(canvas.pixels.len() * 4);
    for p in &canvas.pixels {
        let a = p[3].max(1e-6);
        rgba.extend(
            [p[0] / a, p[1] / a, p[2] / a, p[3]].map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8),
        );
    }
    image::save_buffer(
        path,
        &rgba,
        canvas.width as u32,
        canvas.height as u32,
        image::ColorType::Rgba8,
    )
    .expect("écriture du PNG");
    println!("{}", path.display());
}
