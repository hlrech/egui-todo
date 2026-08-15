use chrono::NaiveDate;
use eframe::egui::{self, Ui};

use crate::state::AppState;

pub fn show(ui: &mut egui::Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
        ui.heading("todo");

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("add").clicked() {
                state.open_new_todo_modal();
            }
        });
    });

    egui::ScrollArea::vertical().show(ui, |ui| {
        show_todos(ui, state);
    });

    show_new_todo_modal(ui, state);

}

fn show_todos(ui: &mut Ui, state: &mut AppState) {
    let todos_by_day = state.todos_by_day();

    let mut days: Vec<NaiveDate> = todos_by_day.keys().copied().collect();
    days.sort_by(|a, b| b.cmp(a));

    for day in days {
        ui.group(|ui| {
            ui.label(day.format("%d/%m/%Y").to_string());

            ui.separator();

            for index in &todos_by_day[&day] {
                let todo = &mut state.todos[*index];

                ui.checkbox(&mut todo.completed, &todo.title)
                    .clicked()
                    .then(|| {
                        if state.is_saved == true {
                            ui.ctx()
                                .send_viewport_cmd(egui::ViewportCommand::Title("todos *".to_owned()));
                        }
                        state.is_saved = false;
                    });
            }
        });

        ui.add_space(8.0);
    }
}

fn show_new_todo_modal(ui: &mut egui::Ui, state: &mut AppState) {
    if !state.new_todo_modal_open {
        return;
    }

    let modal = egui::Modal::new(egui::Id::new("new_todo_modal")).show(ui.ctx(), |ui| {
        ui.set_width(300.0);

        ui.heading("new todo");

        let response = ui.text_edit_singleline(&mut state.new_todo_description);

        ui.add_space(12.0);

        ui.horizontal(|ui| {
            if ui.button("cancel").clicked() {
                ui.close();
            }

            if ui.button("create").clicked() {
                create_todo(state, ui);
            }
        });

        // Enter = create
        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            create_todo(state, ui);
        }

        // Escape = cancel
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            ui.close();
        }

        response.request_focus();
    });

    if modal.should_close() {
        state.new_todo_modal_open = false;
    }
}

fn create_todo(state: &mut AppState, ui: &mut egui::Ui) {
    let description = state.new_todo_description.trim().to_owned();

    if !description.is_empty() {
        state.add_todo(description);
        ui.close();
    }
}
