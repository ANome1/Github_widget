//! Dessin du panneau et de la grille, sans fenêtre ni système : le widget s'en sert à
//! chaque image, et `examples/screenshots.rs` pour la capture du README.

use chrono::Datelike;
use egui::{Color32, ColorImage, Pos2, Rect, Sense, Stroke, StrokeKind, TextureId, Vec2};

use crate::data::{Calendar, Day, Level};
use crate::style::{self, Layout, Theme};

/// Fond du panneau, peint d'un seul tenant au pixel près : coins arrondis lissés par
/// distance signée, puis, en verre, image floutée du fond, teinte, reflet et liseré.
/// Peindre chaque couche avec son propre bord adouci laissait des coins granuleux.
///
/// `size` en pixels physiques, `radius` en points.
pub fn panel_image(
    size: [usize; 2],
    pixels_per_point: f32,
    radius: f32,
    theme: Theme,
    backdrop: Option<&ColorImage>,
) -> ColorImage {
    let [width, height] = size;
    let ppp = pixels_per_point;
    let half = Vec2::new(width as f32, height as f32) / 2.0;
    let radius = (radius * ppp).min(half.x).min(half.y);
    let rim_center = 1.0 * ppp;
    let rim_half = 0.5 * ppp;
    let sheen_inset = 1.5 * ppp;
    let sheen_bottom = half.y;

    let panel = rgba(theme.panel());
    let tint = rgba(theme.glass_tint());
    let sheen = rgba(style::SHEEN);
    let rim = rgba(style::RIM);

    let mut pixels = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let d = rounded_rect_distance(p - half, half, radius);
            let coverage = (0.5 - d).clamp(0.0, 1.0);
            if coverage <= 0.0 {
                pixels.push(Color32::TRANSPARENT);
                continue;
            }
            let color = match backdrop {
                Some(image) => {
                    let mut c = sample(image, p.x / width as f32, p.y / height as f32);
                    c = over(tint, c);
                    let inner = (0.5 - (d + sheen_inset)).clamp(0.0, 1.0);
                    let fade = (1.0 - p.y / sheen_bottom).max(0.0);
                    c = over(scale(sheen, inner * fade), c);
                    let ring = (rim_half + 0.5 - (d + rim_center).abs()).clamp(0.0, 1.0);
                    over(scale(rim, ring), c)
                }
                None => panel,
            };
            let [r, g, b, a] = scale(color, coverage).map(|c| (c * 255.0).round() as u8);
            pixels.push(Color32::from_rgba_premultiplied(r, g, b, a));
        }
    }
    ColorImage::new(size, pixels)
}

/// Distance signée au bord d'un rectangle arrondi centré (négative à l'intérieur).
fn rounded_rect_distance(p: Vec2, half: Vec2, radius: f32) -> f32 {
    let q = p.abs() - half + Vec2::splat(radius);
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - radius
}

fn rgba(color: Color32) -> [f32; 4] {
    color.to_array().map(|c| c as f32 / 255.0)
}

fn scale(color: [f32; 4], k: f32) -> [f32; 4] {
    color.map(|c| c * k)
}

/// `top` par-dessus `bottom`, couleurs prémultipliées.
fn over(top: [f32; 4], bottom: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|i| top[i] + bottom[i] * (1.0 - top[3]))
}

/// Échantillon bilinéaire, `u` et `v` de 0 à 1.
fn sample(image: &ColorImage, u: f32, v: f32) -> [f32; 4] {
    let [w, h] = image.resolution();
    let pixels = image.pixels();
    if w == 0 || h == 0 {
        return [0.0; 4];
    }
    let x = (u * w as f32 - 0.5).clamp(0.0, (w - 1) as f32);
    let y = (v * h as f32 - 0.5).clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let px = |x: usize, y: usize| rgba(pixels[y * w + x]);
    let (a, b, c, d) = (px(x0, y0), px(x1, y0), px(x0, y1), px(x1, y1));
    std::array::from_fn(|i| {
        let top = a[i] + (b[i] - a[i]) * fx;
        let bottom = c[i] + (d[i] - c[i]) * fx;
        top + (bottom - top) * fy
    })
}

/// Pose le fond préparé par `panel_image` sur tout le panneau.
pub fn panel(painter: &egui::Painter, panel: Rect, texture: TextureId) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.image(texture, panel, uv, Color32::WHITE);
}

pub fn cell_rect(origin: Pos2, layout: &Layout, col: usize, row: usize) -> Rect {
    let pos = origin + Vec2::new(col as f32, row as f32) * layout.step();
    Rect::from_min_size(pos, Vec2::splat(layout.cell()))
}

pub fn draw_grid(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    panel: Rect,
    layout: &Layout,
    calendar: &Calendar,
    theme: Theme,
) {
    let today = calendar.today().map(|d| d.date);
    let shown = &calendar.weeks[calendar.weeks.len().saturating_sub(layout.weeks)..];
    let empty_cols = layout.weeks - shown.len();
    let origin = panel.min + layout.origin;
    for (i, week) in shown.iter().enumerate() {
        for (row, day) in week.iter().enumerate() {
            let rect = cell_rect(origin, layout, empty_cols + i, row);
            painter.rect_filled(rect, layout.cell_radius(), theme.cell(day.level));
            if Some(day.date) == today {
                painter.rect_stroke(
                    rect,
                    layout.cell_radius(),
                    Stroke::new((1.5 * layout.scale).max(1.0), theme.today()),
                    StrokeKind::Outside,
                );
            }
            ui.allocate_rect(rect, Sense::hover())
                .on_hover_text(tooltip_text(day));
        }
    }
}

pub fn draw_skeleton(painter: &egui::Painter, panel: Rect, layout: &Layout, theme: Theme) {
    let origin = panel.min + layout.origin;
    for col in 0..layout.weeks {
        for row in 0..7 {
            painter.rect_filled(
                cell_rect(origin, layout, col, row),
                layout.cell_radius(),
                theme.cell(Level::None),
            );
        }
    }
}

fn tooltip_text(day: &Day) -> String {
    const MONTHS: [&str; 12] = [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
        "déc.",
    ];
    let date = format!("{} {}", day.date.day(), MONTHS[day.date.month0() as usize]);
    match day.count {
        0 => format!("Aucune contribution le {date}"),
        1 => format!("1 contribution le {date}"),
        n => format!("{n} contributions le {date}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn day(count: u32) -> Day {
        Day {
            date: NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(),
            count,
            level: Level::None,
        }
    }

    #[test]
    fn tooltip_handles_zero_one_and_many() {
        assert_eq!(tooltip_text(&day(0)), "Aucune contribution le 3 déc.");
        assert_eq!(tooltip_text(&day(1)), "1 contribution le 3 déc.");
        assert_eq!(tooltip_text(&day(12)), "12 contributions le 3 déc.");
    }
}
