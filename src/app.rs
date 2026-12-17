use std::sync::mpsc::TryRecvError;

use chrono::Datelike;
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Key, Pos2, Rect, ResizeDirection, Sense, Stroke,
    StrokeKind, TextEdit, TextFormat, Vec2, ViewportCommand, text::LayoutJob,
};

use crate::autostart;
use crate::backdrop::Backdrop;
use crate::config::Config;
use crate::data::{self, Calendar, Day, Level};
use crate::github::FetchError;
use crate::borderless;
use crate::journal;
use crate::secrets;
use crate::style::{self, Layout, Look, Theme};
use crate::tray::Tray;
use crate::worker::{Msg, Worker};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Refresh,
    ToggleVisible,
    ToggleLock,
    ToggleAutostart,
    ChangeToken,
    SetLook(Look),
    SetTheme(Theme),
    Quit,
}

enum State {
    NeedToken { input: String, error: Option<String> },
    Loading,
    Ready { calendar: Calendar, problem: Option<String> },
    Failed(String),
}

pub struct WidgetApp {
    state: State,
    worker: Option<Worker>,
    config: Config,
    tray: Option<Tray>,
    visible: bool,
    restyle: bool,
    backdrop: Backdrop,
}

impl WidgetApp {
    pub fn new(ctx: &egui::Context, config: Config) -> Self {
        let tray = match Tray::new(
            ctx,
            config.locked,
            autostart::is_enabled(),
            config.look,
            config.theme,
        ) {
            Ok(tray) => Some(tray),
            Err(error) => {
                journal::error("icône de notification indisponible", error);
                None
            }
        };
        let mut app = Self {
            state: State::Loading,
            worker: None,
            config,
            tray,
            visible: true,
            restyle: true,
            backdrop: Backdrop::new(),
        };
        if std::env::var_os("CONTRIB_DEMO").is_some() {
            app.state = State::Ready {
                calendar: data::demo_calendar(style::MAX_WEEKS),
                problem: None,
            };
            return app;
        }
        match secrets::load() {
            Ok(Some(token)) => app.start(token, ctx),
            Ok(None) => app.ask_token(None),
            Err(error) => {
                journal::error("jeton illisible", &error);
                app.ask_token(Some("Coffre Windows inaccessible, recolle ton jeton".into()));
            }
        }
        app
    }

    fn start(&mut self, token: String, ctx: &egui::Context) {
        self.worker = Some(Worker::spawn(token, style::MAX_WEEKS, ctx.clone()));
        self.state = State::Loading;
    }

    fn ask_token(&mut self, error: Option<String>) {
        self.worker = None;
        self.state = State::NeedToken {
            input: String::new(),
            error,
        };
    }

    fn poll(&mut self) {
        loop {
            let Some(worker) = &self.worker else { return };
            match worker.rx.try_recv() {
                Ok(Msg::Loaded(calendar)) => {
                    self.state = State::Ready {
                        calendar,
                        problem: None,
                    }
                }
                Ok(Msg::Failed(FetchError::Unauthorized)) => {
                    self.forget_token();
                    self.ask_token(Some(FetchError::Unauthorized.to_string()));
                    return;
                }
                Ok(Msg::Failed(error)) => self.mark_problem(error.to_string()),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    self.worker = None;
                    self.mark_problem("Le rafraîchissement s'est arrêté".into());
                    return;
                }
            }
        }
    }

    fn apply(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::Refresh => {
                if let Some(worker) = &self.worker {
                    worker.refresh();
                }
            }
            Action::ToggleVisible => self.set_visible(!self.visible, ctx),
            Action::ToggleLock => {
                self.config.locked = !self.config.locked;
                ctx.send_viewport_cmd(ViewportCommand::Resizable(!self.config.locked));
                self.restyle = true;
                self.save_config();
                if let Some(tray) = &self.tray {
                    tray.set_locked(self.config.locked);
                }
            }
            Action::ToggleAutostart => {
                let wanted = !autostart::is_enabled();
                if let Err(error) = autostart::set(wanted) {
                    journal::error("démarrage automatique non modifié", error);
                }
                if let Some(tray) = &self.tray {
                    tray.set_autostart(autostart::is_enabled());
                }
            }
            Action::ChangeToken => {
                self.forget_token();
                self.ask_token(None);
                self.set_visible(true, ctx);
            }
            Action::SetLook(look) => {
                self.config.look = look;
                if look == Look::Classic {
                    self.backdrop.stop();
                }
                self.restyle = true;
                self.save_config();
                if let Some(tray) = &self.tray {
                    tray.set_look(look);
                }
            }
            Action::SetTheme(theme) => {
                self.config.theme = theme;
                self.save_config();
                if let Some(tray) = &self.tray {
                    tray.set_theme(theme);
                }
            }
            Action::Quit => ctx.send_viewport_cmd(ViewportCommand::Close),
        }
    }

    fn forget_token(&self) {
        if let Err(error) = secrets::forget() {
            journal::error("jeton non supprimé du coffre", error);
        }
    }

    fn set_visible(&mut self, visible: bool, ctx: &egui::Context) {
        self.visible = visible;
        ctx.send_viewport_cmd(ViewportCommand::Visible(visible));
        if let Some(tray) = &self.tray {
            tray.set_visible(visible);
        }
    }

    fn remember_window(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        let (outer, inner) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().inner_rect));
        let mut next = self.config.clone();
        if let Some(outer) = outer {
            next.x = Some(outer.min.x.round());
            next.y = Some(outer.min.y.round());
        }
        if let Some(inner) = inner {
            next.width = inner.width().round();
            next.height = inner.height().round();
        }
        if next != self.config {
            self.config = next;
            self.save_config();
        }
    }

    fn save_config(&self) {
        if let Err(error) = self.config.save() {
            journal::error("config non enregistrée", error);
        }
    }

    fn mark_problem(&mut self, text: String) {
        self.state = match std::mem::replace(&mut self.state, State::Loading) {
            State::Ready { calendar, .. } => State::Ready {
                calendar,
                problem: Some(text),
            },
            _ => State::Failed(text),
        };
    }
}

impl eframe::App for WidgetApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
        let actions = self.tray.as_ref().map(Tray::actions).unwrap_or_default();
        for action in actions {
            self.apply(action, ctx);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if std::mem::take(&mut self.restyle) {
            borderless::apply(frame, self.config.look == Look::Glass);
        }
        self.remember_window(ui.ctx());

        let panel = ui.max_rect();
        let layout = Layout::fit(panel.size());
        let painter = ui.painter().clone();
        let locked = self.config.locked;

        let panel_resp = ui.allocate_rect(panel, Sense::click_and_drag());
        if !locked && panel_resp.drag_started_by(egui::PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if panel_resp.secondary_clicked()
            && let Some(tray) = &self.tray
        {
            tray.show_menu(frame);
        }

        let radius = layout.panel_radius(panel.height());
        let theme = self.config.theme;
        if self.config.look == Look::Glass {
            self.backdrop.update(ui.ctx(), frame);
        }
        match self.backdrop.texture() {
            Some(texture) if self.config.look == Look::Glass => {
                let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                painter.add(
                    egui::epaint::RectShape::filled(panel, radius, Color32::WHITE)
                        .with_texture(texture.id(), uv),
                );
                painter.rect_filled(panel, radius, theme.glass_tint());
                painter.add(sheen(panel.shrink(1.5), radius - 1.5));
                painter.rect_stroke(
                    panel.shrink(0.5),
                    radius,
                    Stroke::new(1.0, style::RIM),
                    StrokeKind::Inside,
                );
            }
            _ => {
                painter.rect_filled(panel, radius, theme.panel());
            }
        }

        let mut submitted = None;
        match &mut self.state {
            State::NeedToken { input, error } => {
                let content = panel.shrink2(style::PADDING);
                submitted = token_form(ui, &painter, content, input, error.as_deref());
            }
            State::Loading => draw_skeleton(&painter, panel, &layout, theme),
            State::Ready { calendar, problem } => {
                draw_grid(ui, &painter, panel, &layout, calendar, theme);
                if let Some(text) = problem {
                    draw_problem(ui, &painter, panel, text);
                }
            }
            State::Failed(text) => {
                draw_skeleton(&painter, panel, &layout, theme);
                draw_problem(ui, &painter, panel, text);
            }
        }

        if !locked && panel_resp.contains_pointer() {
            resize_grip(ui, &painter, panel, radius);
        }

        if let Some(token) = submitted {
            match secrets::save(&token) {
                Ok(()) => self.start(token, ui.ctx()),
                Err(error) => self.ask_token(Some(format!("Coffre Windows : {error}"))),
            }
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }
}

fn sheen(panel: Rect, radius: f32) -> egui::Shape {
    let top = panel.top();
    let bottom = panel.center().y;
    let r = radius.min(bottom - top);
    let mut outline = vec![Pos2::new(panel.left(), bottom)];
    let steps = 8;
    for (cx, from) in [(panel.left() + r, 180.0f32), (panel.right() - r, 270.0)] {
        for i in 0..=steps {
            let angle = (from + 90.0 * i as f32 / steps as f32).to_radians();
            outline.push(Pos2::new(cx + r * angle.cos(), top + r + r * angle.sin()));
        }
    }
    outline.push(Pos2::new(panel.right(), bottom));
    let color = |y: f32| style::SHEEN.gamma_multiply(1.0 - (y - top) / (bottom - top));
    let mut mesh = egui::Mesh::default();
    let center = Pos2::new(panel.center().x, (top + bottom) / 2.0);
    mesh.colored_vertex(center, color(center.y));
    for point in &outline {
        mesh.colored_vertex(*point, color(point.y));
    }
    for i in 1..outline.len() as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    egui::Shape::mesh(mesh)
}

fn cell_rect(origin: Pos2, layout: &Layout, col: usize, row: usize) -> Rect {
    let pos = origin + Vec2::new(col as f32, row as f32) * layout.step();
    Rect::from_min_size(pos, Vec2::splat(layout.cell()))
}

fn draw_grid(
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

fn draw_skeleton(painter: &egui::Painter, panel: Rect, layout: &Layout, theme: Theme) {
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

fn draw_problem(ui: &mut egui::Ui, painter: &egui::Painter, panel: Rect, text: &str) {
    let center = Pos2::new(panel.right() - 12.0, panel.top() + 10.0);
    painter.circle_filled(center, 3.0, style::ALERT);
    ui.allocate_rect(Rect::from_center_size(center, Vec2::splat(14.0)), Sense::hover())
        .on_hover_text(text);
}

fn resize_grip(ui: &mut egui::Ui, painter: &egui::Painter, panel: Rect, radius: f32) {
    let inset = radius * 0.29 + 6.0;
    let center = panel.max - Vec2::splat(inset);
    let grip = ui
        .allocate_rect(Rect::from_center_size(center, Vec2::splat(18.0)), Sense::drag())
        .on_hover_cursor(CursorIcon::ResizeNwSe);
    let color = Color32::from_white_alpha(if grip.hovered() { 200 } else { 110 });
    let stroke = Stroke::new(1.5, color);
    painter.line_segment([center + Vec2::new(-5.0, 5.0), center + Vec2::new(5.0, -5.0)], stroke);
    painter.line_segment([center + Vec2::new(0.0, 5.0), center + Vec2::new(5.0, 0.0)], stroke);
    if grip.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::BeginResize(ResizeDirection::SouthEast));
    }
}

fn token_form(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    content: Rect,
    input: &mut String,
    error: Option<&str>,
) -> Option<String> {
    let dim = Color32::from_white_alpha(150);
    let mut title = LayoutJob::default();
    title.append(
        "JETON GITHUB",
        0.0,
        TextFormat {
            font_id: FontId::proportional(11.0),
            color: Color32::from_white_alpha(220),
            extra_letter_spacing: 3.0,
            ..Default::default()
        },
    );
    painter.galley(content.left_top(), painter.layout_job(title), Color32::WHITE);

    let field = Rect::from_min_size(
        content.left_top() + Vec2::new(0.0, 26.0),
        Vec2::new(content.width(), 26.0),
    );
    let field_resp = ui.put(
        field,
        TextEdit::singleline(input)
            .password(true)
            .hint_text("github_pat_…")
            .desired_width(content.width()),
    );

    painter.text(
        field.left_bottom() + Vec2::new(0.0, 10.0),
        Align2::LEFT_TOP,
        "Entrée pour valider · gardé dans le coffre Windows",
        FontId::proportional(10.0),
        dim,
    );
    if let Some(text) = error {
        painter.text(
            field.left_bottom() + Vec2::new(0.0, 28.0),
            Align2::LEFT_TOP,
            text,
            FontId::proportional(11.0),
            style::ALERT,
        );
    }

    let token = input.trim();
    if field_resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !token.is_empty() {
        return Some(token.to_owned());
    }
    None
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
