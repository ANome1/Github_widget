use std::fs;
use std::io;
use std::path::PathBuf;

use eframe::egui::{Pos2, Vec2};
use serde::{Deserialize, Serialize};

use crate::style;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub width: f32,
    pub height: f32,
    pub locked: bool,
}

impl Default for Config {
    fn default() -> Self {
        let size = style::window_size(15);
        Self {
            x: None,
            y: None,
            width: size.x,
            height: size.y,
            locked: false,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|text| serde_json::from_str::<Config>(&text).ok())
            .unwrap_or_default()
            .sanitized()
    }

    pub fn save(&self) -> io::Result<()> {
        let Some(path) = path() else {
            return Err(io::Error::new(io::ErrorKind::NotFound, "APPDATA absent"));
        };
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        fs::rename(tmp, path)
    }

    pub fn size(&self) -> Vec2 {
        Vec2::new(self.width, self.height)
    }

    pub fn position(&self) -> Option<Pos2> {
        Some(Pos2::new(self.x?, self.y?))
    }

    fn sanitized(mut self) -> Self {
        let defaults = Config::default();
        let valid = |v: f32, min: f32, max: f32| v.is_finite() && (min..=max).contains(&v);
        if !valid(self.width, style::MIN_SIZE.x, style::MAX_SIZE.x) {
            self.width = defaults.width;
        }
        if !valid(self.height, style::MIN_SIZE.y, style::MAX_SIZE.y) {
            self.height = defaults.height;
        }
        let on_screen = |v: Option<f32>| v.filter(|v| valid(*v, -10_000.0, 20_000.0));
        self.x = on_screen(self.x);
        self.y = on_screen(self.y);
        if self.x.is_none() || self.y.is_none() {
            self.x = None;
            self.y = None;
        }
        self
    }
}

fn path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(appdata).join("contrib-widget").join("config.json"))
}
