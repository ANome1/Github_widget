use eframe::egui::{Color32, Vec2};

use crate::data::Level;

pub const CELL: f32 = 14.0;
pub const GAP: f32 = 4.0;
pub const CELL_RADIUS: u8 = 4;

pub const PANEL_RADIUS: u8 = 30;
pub const PADDING: Vec2 = Vec2::new(22.0, 18.0);

/// Fond du panneau : indigo foncé à ~42 % d'opacité.
pub const PANEL_FILL: Color32 = Color32::from_rgba_premultiplied(8, 5, 29, 107);
/// Liseré blanc très discret autour du panneau.
pub const PANEL_BORDER: Color32 = Color32::from_rgba_premultiplied(31, 31, 31, 31);
/// Contour de la case « aujourd'hui » : corail, comme le reflet de l'œil.
pub const TODAY: Color32 = Color32::from_rgb(255, 122, 122);

/// Couleur d'une case selon son niveau : du blanc dont l'opacité monte avec l'activité,
/// pour que les cases prennent la teinte de ce qu'il y a derrière.
pub fn level_color(level: Level) -> Color32 {
    let alpha = match level {
        Level::None => 20,
        Level::First => 71,
        Level::Second => 128,
        Level::Third => 189,
        Level::Fourth => 245,
    };
    Color32::from_white_alpha(alpha)
}

/// Taille de la fenêtre = grille + marges, rien de plus.
pub fn window_size(weeks: usize) -> Vec2 {
    let cols = weeks as f32;
    Vec2::new(
        PADDING.x * 2.0 + cols * CELL + (cols - 1.0) * GAP,
        PADDING.y * 2.0 + 7.0 * CELL + 6.0 * GAP,
    )
}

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
