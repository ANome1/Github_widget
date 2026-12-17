use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};

use eframe::egui;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::app::Action;

pub struct Tray {
    _icon: TrayIcon,
    rx: Receiver<Action>,
    visible: CheckMenuItem,
    locked: CheckMenuItem,
    autostart: CheckMenuItem,
}

impl Tray {
    pub fn new(ctx: &egui::Context, locked: bool, autostart: bool) -> Result<Self, String> {
        let visible_item = CheckMenuItem::new("Afficher le widget", true, true, None);
        let refresh = MenuItem::new("Rafraîchir", true, None);
        let locked_item = CheckMenuItem::new("Verrouiller la position", true, locked, None);
        let autostart_item = CheckMenuItem::new("Démarrer avec Windows", true, autostart, None);
        let token = MenuItem::new("Changer de jeton", true, None);
        let quit = MenuItem::new("Quitter", true, None);

        let menu = Menu::new();
        menu.append_items(&[
            &visible_item,
            &refresh,
            &PredefinedMenuItem::separator(),
            &locked_item,
            &autostart_item,
            &token,
            &PredefinedMenuItem::separator(),
            &quit,
        ])
        .map_err(|e| e.to_string())?;

        let ids: Vec<(MenuId, Action)> = vec![
            (visible_item.id().clone(), Action::ToggleVisible),
            (refresh.id().clone(), Action::Refresh),
            (locked_item.id().clone(), Action::ToggleLock),
            (autostart_item.id().clone(), Action::ToggleAutostart),
            (token.id().clone(), Action::ChangeToken),
            (quit.id().clone(), Action::Quit),
        ];

        let (tx, rx) = mpsc::channel();
        let menu_tx = tx.clone();
        let menu_ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if let Some((_, action)) = ids.iter().find(|(id, _)| *id == event.id) {
                let _ = menu_tx.send(*action);
                menu_ctx.request_repaint();
            }
        })));

        let click_ctx = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = tx.send(Action::ToggleVisible);
                click_ctx.request_repaint();
            }
        }));

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip("Contributions")
            .with_icon(grid_icon()?)
            .build()
            .map_err(|e| e.to_string())?;

        Ok(Self {
            _icon: icon,
            rx,
            visible: visible_item,
            locked: locked_item,
            autostart: autostart_item,
        })
    }

    pub fn actions(&self) -> Vec<Action> {
        self.rx.try_iter().collect()
    }

    pub fn set_visible(&self, value: bool) {
        self.visible.set_checked(value);
    }

    pub fn set_locked(&self, value: bool) {
        self.locked.set_checked(value);
    }

    pub fn set_autostart(&self, value: bool) {
        self.autostart.set_checked(value);
    }
}

fn grid_icon() -> Result<Icon, String> {
    const SIZE: usize = 32;
    const ALPHAS: [[u8; 3]; 3] = [[90, 255, 140], [255, 60, 200], [140, 200, 255]];
    let mut rgba = vec![0u8; SIZE * SIZE * 4];
    for y in 1..SIZE {
        for x in 1..SIZE {
            let (cx, cy) = ((x - 1) / 11, (y - 1) / 11);
            if cx < 3 && cy < 3 && (x - 1) % 11 < 8 && (y - 1) % 11 < 8 {
                let i = (y * SIZE + x) * 4;
                rgba[i..i + 4].copy_from_slice(&[255, 255, 255, ALPHAS[cy][cx]]);
            }
        }
    }
    Icon::from_rgba(rgba, SIZE as u32, SIZE as u32).map_err(|e| e.to_string())
}
