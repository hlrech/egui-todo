use eframe::egui::{self, CentralPanel, Theme};

use crate::{
    state::AppState,
    storage, style,
    ui::todo,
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

    fn update_window_title(&self, ctx: &egui::Context) {
        let title = if self.state.is_saved {
            "todos"
        } else {
            "todos *"
        };

        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.to_owned()));
    }


    fn handle_shortcuts(&mut self, ui: &mut egui::Ui) {

        // top bar
        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::N)) {
            self.state.open_new_todo_modal();
        }

        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            crate::storage::save(&mut self.state);
            self.update_window_title(ui.ctx());
        }

        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::W)) {
            self.state.is_hide_menubar = !self.state.is_hide_menubar;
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

        if self.state.new_todo_modal_open
            || self.state.delete_modal_open
            || self.state.rename_modal_open
        {
            return;
        }

        // help popup (match the typed character so it works on any keyboard layout)
        let help_pressed = ui.input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::Text(t) if t == "?"))
        });
        if help_pressed {
            self.state.help_modal_open = !self.state.help_modal_open;
        }

        if self.state.help_modal_open {
            return;
        }

        // todo list
        if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            self.state.goto_prev_todo();
        }

        if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            self.state.goto_next_todo();
        }
        
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.state.check_todo();
            self.update_window_title(ui.ctx());
        }
        
        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::D)) {
            self.state.open_delete_modal(None);
            self.update_window_title(ui.ctx());
        }

        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::R)) {
            self.state.open_rename_modal(None);
        }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.handle_shortcuts(ui);

        let was_saved = self.state.is_saved;

        CentralPanel::default().show(ui, |ui| {
            todo::show(ui, &mut self.state);
        });

        if was_saved != self.state.is_saved {
            self.update_window_title(ui.ctx());
        }

    }
}
