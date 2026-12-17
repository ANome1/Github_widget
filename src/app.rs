use eframe::egui::{self, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, ViewportCommand};

use crate::data::{Calendar, Day};
use crate::style;

pub struct WidgetApp {
    calendar: Calendar,
}

impl WidgetApp {
    pub fn new(calendar: Calendar) -> Self {
        Self { calendar }
    }
}

impl eframe::App for WidgetApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let panel = ui.max_rect();
        let painter = ui.painter().clone();

        let panel_resp = ui.allocate_rect(panel, Sense::click_and_drag());
        if panel_resp.drag_started_by(egui::PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        panel_resp.context_menu(|ui| {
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

        let origin = panel.min + style::PADDING;
        let today = self.calendar.today().map(|d| d.date);

        for (col, week) in self.calendar.weeks.iter().enumerate() {
            for (row, day) in week.iter().enumerate() {
                let pos = origin
                    + Vec2::new(col as f32, row as f32) * (style::CELL + style::GAP);
                let rect = Rect::from_min_size(Pos2::new(pos.x, pos.y), Vec2::splat(style::CELL));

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

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }
}

fn tooltip_text(day: &Day) -> String {
    // TODO(human)
    format!("{} : {}", day.date.format("%d/%m/%Y"), day.count)
}
