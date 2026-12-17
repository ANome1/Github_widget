use std::sync::mpsc::TryRecvError;

use chrono::Datelike;
use eframe::egui::{
    self, Align2, Color32, FontId, Key, Pos2, Rect, Sense, Stroke, StrokeKind, TextEdit, Vec2,
    ViewportCommand,
};

use crate::data::{self, Calendar, Day, Level};
use crate::github::FetchError;
use crate::secrets;
use crate::style;
use crate::worker::{Msg, Worker};

enum State {
    NeedToken { input: String, error: Option<String> },
    Loading,
    Ready { calendar: Calendar, problem: Option<String> },
    Failed(String),
}

pub struct WidgetApp {
    state: State,
    worker: Option<Worker>,
}

impl WidgetApp {
    pub fn new(ctx: &egui::Context) -> Self {
        if std::env::var_os("CONTRIB_DEMO").is_some() {
            return Self {
                state: State::Ready {
                    calendar: data::demo_calendar(style::WEEKS),
                    problem: None,
                },
                worker: None,
            };
        }
        let mut app = Self {
            state: State::Loading,
            worker: None,
        };
        match secrets::load() {
            Some(token) => app.start(token, ctx),
            None => app.ask_token(None),
        }
        app
    }

    fn start(&mut self, token: String, ctx: &egui::Context) {
        self.worker = Some(Worker::spawn(token, style::WEEKS, ctx.clone()));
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
                    secrets::forget();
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
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll();

        let panel = ui.max_rect();
        let painter = ui.painter().clone();

        let panel_resp = ui.allocate_rect(panel, Sense::click_and_drag());
        if panel_resp.drag_started_by(egui::PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        let mut refresh = false;
        let mut change_token = false;
        let has_worker = self.worker.is_some();
        panel_resp.context_menu(|ui| {
            if has_worker && ui.button("Rafraîchir").clicked() {
                refresh = true;
            }
            if ui.button("Changer de jeton").clicked() {
                change_token = true;
            }
            if ui.button("Quitter").clicked() {
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            }
        });

        painter.rect_filled(panel, style::PANEL_RADIUS, style::PANEL_FILL);
        painter.rect_stroke(
            panel.shrink(0.5),
            style::PANEL_RADIUS,
            Stroke::new(1.0, style::PANEL_BORDER),
            StrokeKind::Inside,
        );

        let content = panel.shrink2(style::PADDING);
        let mut submitted = None;

        match &mut self.state {
            State::NeedToken { input, error } => {
                submitted = token_form(ui, &painter, content, input, error.as_deref());
            }
            State::Loading => draw_skeleton(&painter, content.min),
            State::Ready { calendar, problem } => {
                draw_grid(ui, &painter, content.min, calendar);
                if let Some(text) = problem {
                    draw_problem(ui, &painter, panel, text);
                }
            }
            State::Failed(text) => {
                draw_skeleton(&painter, content.min);
                draw_problem(ui, &painter, panel, text);
            }
        }

        if let Some(token) = submitted {
            match secrets::save(&token) {
                Ok(()) => self.start(token, ui.ctx()),
                Err(error) => self.ask_token(Some(format!("Coffre Windows : {error}"))),
            }
        }
        if refresh {
            if let Some(worker) = &self.worker {
                worker.refresh();
            }
        }
        if change_token {
            secrets::forget();
            self.ask_token(None);
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }
}

fn cell_rect(origin: Pos2, col: usize, row: usize) -> Rect {
    let pos = origin + Vec2::new(col as f32, row as f32) * (style::CELL + style::GAP);
    Rect::from_min_size(pos, Vec2::splat(style::CELL))
}

fn draw_grid(ui: &mut egui::Ui, painter: &egui::Painter, origin: Pos2, calendar: &Calendar) {
    let today = calendar.today().map(|d| d.date);
    for (col, week) in calendar.weeks.iter().enumerate() {
        for (row, day) in week.iter().enumerate() {
            let rect = cell_rect(origin, col, row);
            painter.rect_filled(rect, style::CELL_RADIUS, style::level_color(day.level));
            if Some(day.date) == today {
                painter.rect_stroke(
                    rect,
                    style::CELL_RADIUS,
                    Stroke::new(1.5, style::TODAY),
                    StrokeKind::Outside,
                );
            }
            ui.allocate_rect(rect, Sense::hover())
                .on_hover_text(tooltip_text(day));
        }
    }
}

fn draw_skeleton(painter: &egui::Painter, origin: Pos2) {
    for col in 0..style::WEEKS {
        for row in 0..7 {
            painter.rect_filled(
                cell_rect(origin, col, row),
                style::CELL_RADIUS,
                style::level_color(Level::None),
            );
        }
    }
}

fn draw_problem(ui: &mut egui::Ui, painter: &egui::Painter, panel: Rect, text: &str) {
    let center = Pos2::new(panel.right() - 12.0, panel.top() + 10.0);
    painter.circle_filled(center, 3.0, style::TODAY);
    ui.allocate_rect(Rect::from_center_size(center, Vec2::splat(14.0)), Sense::hover())
        .on_hover_text(text);
}

fn token_form(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    content: Rect,
    input: &mut String,
    error: Option<&str>,
) -> Option<String> {
    let dim = Color32::from_white_alpha(150);
    painter.text(
        content.left_top(),
        Align2::LEFT_TOP,
        "J E T O N   G I T H U B",
        FontId::proportional(11.0),
        Color32::from_white_alpha(220),
    );

    let field = Rect::from_min_size(
        content.left_top() + Vec2::new(0.0, 26.0),
        Vec2::new(content.width(), 26.0),
    );
    let resp = ui.put(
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
            style::TODAY,
        );
    }

    let token = input.trim();
    if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !token.is_empty() {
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
