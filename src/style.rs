use eframe::egui::{Color32, Vec2};

use crate::data::Level;

/// Nombre de semaines (colonnes) affichées.
pub const WEEKS: usize = 15;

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
