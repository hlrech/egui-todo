use eframe::egui::{self, MenuBar, Theme, Ui};

use crate::state::AppState;

pub fn show(ui: &mut Ui, state: &mut AppState) {
    egui::Panel::top("menu_bar").show(ui, |ui| {
        MenuBar::new().ui(ui, |ui| {
            ui.menu_button("options", |ui| {
                if ui.button("change theme").clicked() {
                    toggle_theme(ui.ctx());
                }
                if ui.button("toggle hide finished").clicked() {
                    toggle_hide_finished(state);
                }
            });
        });
    });
}

fn toggle_theme(ctx: &egui::Context) {
    let new_theme = match ctx.theme() {
        Theme::Dark => Theme::Light,
        Theme::Light => Theme::Dark,
    };

    ctx.set_theme(new_theme);
}

fn toggle_hide_finished(state: &mut AppState) {
    state.is_hide_finished = !state.is_hide_finished;
}