use eframe::egui::{self, CentralPanel, Theme};

use crate::{
    state::AppState,
    storage, style,
    ui::{menu, todo},
};

pub struct MyApp {
    state: AppState,
}

impl MyApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        style::setup(&cc.egui_ctx);

        cc.egui_ctx.set_theme(Theme::Dark);

        Self {
            state: storage::load(),
        }
    }

    fn handle_shortcuts(&mut self, ui: &mut egui::Ui) {
        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::N)) {
            self.state.open_new_todo_modal();
        }

        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            crate::storage::save(&mut self.state);
            if self.state.is_saved == false {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Title("todos".to_owned()));
            }
            self.state.is_saved = true;
        }

        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::H)) {
            self.state.is_hide_finished = !self.state.is_hide_finished;
        }

        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::T)) {
            let new_theme = match ui.ctx().theme() {
                Theme::Dark => Theme::Light,
                Theme::Light => Theme::Dark,
            };

            ui.ctx().set_theme(new_theme);
        }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.handle_shortcuts(ui);

        menu::show(ui, &mut self.state);

        CentralPanel::default().show(ui, |ui| {
            todo::show(ui, &mut self.state);
        });

    }
}
