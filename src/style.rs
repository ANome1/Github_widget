use eframe::egui::{Color32, Vec2};
use serde::{Deserialize, Serialize};

use crate::data::Level;

pub const CELL: f32 = 14.0;
pub const GAP: f32 = 4.0;
pub const CELL_RADIUS: u8 = 4;

pub const PANEL_RADIUS: u8 = 30;
pub const PADDING: Vec2 = Vec2::new(22.0, 18.0);

pub const SHEEN: Color32 = Color32::from_rgba_premultiplied(22, 22, 22, 22);
pub const RIM: Color32 = Color32::from_rgba_premultiplied(40, 40, 40, 40);
pub const ALERT: Color32 = Color32::from_rgb(255, 122, 122);

const PANEL_ALPHA: u8 = 107;
const GLASS_TINT_ALPHA: u8 = 77;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Look {
    Classic,
    #[default]
    Glass,
}

impl Look {
    pub const ALL: [Look; 2] = [Look::Classic, Look::Glass];

    pub fn label(self) -> &'static str {
        match self {
            Look::Classic => "Classique",
            Look::Glass => "Verre liquide",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Violet,
    Blue,
    Green,
    Pink,
    Amber,
    Graphite,
}

struct Palette {
    panel: [u8; 3],
    cell: [u8; 3],
    today: [u8; 3],
}

impl Theme {
    pub const ALL: [Theme; 6] = [
        Theme::Violet,
        Theme::Blue,
        Theme::Green,
        Theme::Pink,
        Theme::Amber,
        Theme::Graphite,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Theme::Violet => "Violet",
            Theme::Blue => "Bleu nuit",
            Theme::Green => "Vert",
            Theme::Pink => "Rose",
            Theme::Amber => "Ambre",
            Theme::Graphite => "Graphite",
        }
    }

    fn palette(self) -> Palette {
        let (panel, cell, today) = match self {
            Theme::Violet => ([19, 12, 69], [255, 255, 255], [255, 122, 122]),
            Theme::Blue => ([8, 24, 70], [175, 212, 255], [255, 196, 102]),
            Theme::Green => ([6, 40, 24], [110, 230, 150], [255, 122, 122]),
            Theme::Pink => ([62, 12, 42], [255, 178, 214], [255, 228, 140]),
            Theme::Amber => ([56, 32, 6], [255, 204, 120], [130, 200, 255]),
            Theme::Graphite => ([22, 22, 26], [235, 235, 240], [255, 122, 122]),
        };
        Palette { panel, cell, today }
    }

    pub fn panel(self) -> Color32 {
        let [r, g, b] = self.palette().panel;
        Color32::from_rgba_unmultiplied(r, g, b, PANEL_ALPHA)
    }

    pub fn glass_tint(self) -> Color32 {
        let [r, g, b] = self.palette().panel;
        Color32::from_rgba_unmultiplied(r, g, b, GLASS_TINT_ALPHA)
    }

    /// Case selon son niveau : la couleur du thème dont l'opacité monte avec l'activité.
    pub fn cell(self, level: Level) -> Color32 {
        let alpha = match level {
            Level::None => 20,
            Level::First => 71,
            Level::Second => 128,
            Level::Third => 189,
            Level::Fourth => 245,
        };
        let [r, g, b] = self.palette().cell;
        Color32::from_rgba_unmultiplied(r, g, b, alpha)
    }

    pub fn today(self) -> Color32 {
        let [r, g, b] = self.palette().today;
        Color32::from_rgb(r, g, b)
    }
}

/// Taille de la fenêtre = grille + marges, rien de plus.
pub fn window_size(weeks: usize) -> Vec2 {
    let cols = weeks as f32;
    Vec2::new(
        PADDING.x * 2.0 + cols * CELL + (cols - 1.0) * GAP,
        PADDING.y * 2.0 + 7.0 * CELL + 6.0 * GAP,
    )
}

pub const DEFAULT_WEEKS: usize = 15;
pub const MAX_WEEKS: usize = 53;
pub const MIN_SIZE: Vec2 = Vec2::new(120.0, 80.0);
pub const MAX_SIZE: Vec2 = Vec2::new(2400.0, 640.0);

pub struct Layout {
    pub scale: f32,
    pub weeks: usize,
    pub origin: Vec2,
}

impl Layout {
    pub fn fit(size: Vec2) -> Self {
        let scale = (size.y / window_size(1).y).max(0.1);
        let step = (CELL + GAP) * scale;
        let available = size.x - 2.0 * PADDING.x * scale + GAP * scale;
        let weeks = ((available / step).floor() as usize).clamp(1, MAX_WEEKS);
        let grid_width = weeks as f32 * step - GAP * scale;
        Self {
            scale,
            weeks,
            origin: Vec2::new((size.x - grid_width) / 2.0, PADDING.y * scale),
        }
    }

    pub fn cell(&self) -> f32 {
        CELL * self.scale
    }

    pub fn step(&self) -> f32 {
        (CELL + GAP) * self.scale
    }

    pub fn cell_radius(&self) -> f32 {
        CELL_RADIUS as f32 * self.scale
    }

    pub fn panel_radius(&self, height: f32) -> f32 {
        (PANEL_RADIUS as f32 * self.scale).min(height / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_window_fits_default_weeks_at_scale_one() {
        let layout = Layout::fit(window_size(DEFAULT_WEEKS));
        assert_eq!(layout.weeks, DEFAULT_WEEKS);
        assert!((layout.scale - 1.0).abs() < 1e-4);
    }

    #[test]
    fn taller_window_scales_cells_up() {
        let base = window_size(DEFAULT_WEEKS);
        let layout = Layout::fit(Vec2::new(base.x * 2.0, base.y * 2.0));
        assert!((layout.scale - 2.0).abs() < 1e-4);
        assert_eq!(layout.weeks, DEFAULT_WEEKS);
    }

    #[test]
    fn weeks_are_clamped_between_one_and_a_year() {
        assert_eq!(Layout::fit(Vec2::new(10.0, 158.0)).weeks, 1);
        assert_eq!(Layout::fit(Vec2::new(10_000.0, 158.0)).weeks, MAX_WEEKS);
    }

    #[test]
    fn grid_is_centered_horizontally() {
        let size = Vec2::new(window_size(DEFAULT_WEEKS).x + 7.0, window_size(1).y);
        let layout = Layout::fit(size);
        let grid_width = layout.weeks as f32 * layout.step() - GAP * layout.scale;
        let right_margin = size.x - layout.origin.x - grid_width;
        assert!((layout.origin.x - right_margin).abs() < 1e-3);
    }
}
