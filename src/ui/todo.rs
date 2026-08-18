use chrono::NaiveDate;
use eframe::egui::{self, Theme, Ui};

use crate::state::AppState;

pub fn show(ui: &mut egui::Ui, state: &mut AppState) {
    if !state.is_hide_menubar {
        show_menu_bar(ui, state);
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        show_todos(ui, state);
    });

    show_new_todo_modal(ui, state);

}

fn show_menu_bar(ui: &mut egui::Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
        ui.heading("todo");

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("add").on_hover_text("ctrl+n").clicked() {
                state.open_new_todo_modal();
            }
            ui.menu_button("options", |ui| {
                if ui.button("save").on_hover_text("ctrl+s").clicked() {
                    save_state(state);
                }
                if ui.button("change theme").on_hover_text("ctrl+t").clicked() {
                    toggle_theme(ui.ctx());
                }
                if ui.button("hide checked").on_hover_text("ctrl+c").clicked() {
                    toggle_hide_finished(state);
                }
                if ui.button("hide menubar").on_hover_text("ctrl+w").clicked() {
                    toggle_hide_menubar(state);
                }
            });
        });
    });
}

fn show_todos(ui: &mut Ui, state: &mut AppState) {
    let todos_by_day = state.todos_by_day();

    let mut days: Vec<NaiveDate> = todos_by_day.keys().copied().collect();
    days.sort_by(|a, b| b.cmp(a));

    for day in days {
        ui.group(|ui| {
            ui.label(day.format("%d/%m/%Y").to_string());

            ui.separator();

            let mut to_delete: Option<usize> = None;
            let mut newly_completed_changed = false;

            for &index in &todos_by_day[&day] {
                if index >= state.todos.len() {
                    continue; // stale index from a deletion earlier this frame/last frame
                }

                let mut completed = state.todos[index].completed;
                let mut title = egui::RichText::new(&state.todos[index].title);

                if state.selected_todo_index == Some(index) {
                    title = title.strong();
                }

                ui.horizontal(|ui| {
                    let cb = ui.checkbox(
                        &mut completed,
                        title,
                    );
                    
                    if cb.clicked() {
                        newly_completed_changed = true;
                    }

                    if cb.secondary_clicked() {
                        to_delete = Some(index);
                    }

                    if cb.hovered() {
                        state.selected_todo_index = Some(index);
                    }
                });
                    
                state.todos[index].completed = completed;
            }

            if let Some(index) = to_delete {
                state.open_delete_modal(Some(index));
            }

            if newly_completed_changed {
                state.is_saved = false;
            }
        });

        ui.add_space(8.0);
    }

    show_delete_modal(ui, state);
}

fn show_new_todo_modal(ui: &mut egui::Ui, state: &mut AppState) {
    if !state.new_todo_modal_open {
        return;
    }

    let modal = egui::Modal::new(egui::Id::new("new_todo_modal")).show(ui.ctx(), |ui| {
        ui.set_width(300.0);

        ui.heading("new todo");

        let response = ui.text_edit_multiline(&mut state.new_todo_description);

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
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) && !ui.input(|i| i.modifiers.shift) {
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

fn show_delete_modal(ui: &mut egui::Ui, state: &mut AppState) {
    if !state.delete_modal_open {
        return;
    }

    let modal = egui::Modal::new(egui::Id::new("delete_modal")).show(ui.ctx(), |ui| {
        ui.set_width(300.0);

        ui.heading(format!("delete todo '{}'", state.todos[state.selected_todo_index.unwrap_or(0)].title));

        ui.add_space(12.0);

        ui.horizontal(|ui| {
            if ui.button("cancel").clicked() {
                ui.close();
            }

            if ui.button("confirm").clicked() {
                state.delete_todo();
                ui.close();
            }
        });

        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            state.delete_todo();
            ui.close();
        }

        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            ui.close();
        }
    });

    if modal.should_close() {
        state.delete_modal_open = false;
    }
}

fn create_todo(state: &mut AppState, ui: &mut egui::Ui) {
    let description = state.new_todo_description.trim().to_owned();

    if !description.is_empty() {
        state.add_todo(description);
        ui.close();
    }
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

fn toggle_hide_menubar(state: &mut AppState) {
    state.is_hide_menubar = !state.is_hide_menubar;
}

fn save_state(state: &mut AppState) {
    crate::storage::save(state);
}