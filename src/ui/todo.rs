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
    show_help_modal(ui, state);
    show_rename_modal(ui, state);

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
                if ui.button("hide checked").on_hover_text("ctrl+h").clicked() {
                    toggle_hide_finished(state);
                }
                if ui.button("hide menubar").on_hover_text("ctrl+w").clicked() {
                    toggle_hide_menubar(state);
                }
                if ui.button("shortcuts").on_hover_text("?").clicked() {
                    state.help_modal_open = true;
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
            let mut to_rename: Option<usize> = None;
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

                {
                    // a vertical layout (not `ui.horizontal`) lets long titles wrap
                    let cb = ui.checkbox(&mut completed, title);

                    if cb.clicked() {
                        newly_completed_changed = true;
                    }

                    cb.context_menu(|ui| {
                        if ui.button("rename").on_hover_text("ctrl+r").clicked() {
                            to_rename = Some(index);
                            ui.close();
                        }
                        if ui.button("delete").on_hover_text("ctrl+d").clicked() {
                            to_delete = Some(index);
                            ui.close();
                        }
                    });

                    if cb.hovered() {
                        state.selected_todo_index = Some(index);
                    }
                }
                    
                state.todos[index].completed = completed;
            }

            if let Some(index) = to_delete {
                state.open_delete_modal(Some(index));
            }

            if let Some(index) = to_rename {
                state.open_rename_modal(Some(index));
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

        let response = ui.add(title_edit(&mut state.new_todo_description));

        ui.add_space(12.0);

        ui.horizontal(|ui| {
            if ui.button("cancel").clicked() {
                ui.close();
            }

            if ui.button("create").clicked() {
                create_todo(state, ui);
            }
        });

        // Enter = create (shift+enter = new line)
        if ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift) {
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

const SHORTCUTS: &[(&str, &str)] = &[
    ("ctrl+n", "new todo"),
    ("ctrl+s", "save"),
    ("ctrl+t", "change theme"),
    ("ctrl+h", "hide checked"),
    ("ctrl+w", "hide menubar"),
    ("up / down", "select previous / next todo"),
    ("enter", "check / uncheck selected todo"),
    ("ctrl+r", "rename selected todo"),
    ("ctrl+d", "delete selected todo"),
    ("?", "show / hide this help"),
];

fn show_help_modal(ui: &mut egui::Ui, state: &mut AppState) {
    if !state.help_modal_open {
        return;
    }

    let modal = egui::Modal::new(egui::Id::new("help_modal")).show(ui.ctx(), |ui| {
        ui.set_width(300.0);

        ui.heading("keyboard shortcuts");

        ui.add_space(8.0);

        egui::Grid::new("shortcuts_grid")
            .num_columns(2)
            .spacing([24.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                for (keys, action) in SHORTCUTS {
                    ui.label(egui::RichText::new(*keys).monospace().strong());
                    ui.label(*action);
                    ui.end_row();
                }
            });

        ui.add_space(12.0);

        if ui.button("close").clicked() {
            ui.close();
        }

        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            ui.close();
        }
    });

    if modal.should_close() {
        state.help_modal_open = false;
    }
}

fn show_rename_modal(ui: &mut egui::Ui, state: &mut AppState) {
    if !state.rename_modal_open {
        return;
    }

    let modal = egui::Modal::new(egui::Id::new("rename_modal")).show(ui.ctx(), |ui| {
        ui.set_width(300.0);

        ui.heading("rename todo");

        let response = ui.add(title_edit(&mut state.rename_title));

        ui.add_space(12.0);

        ui.horizontal(|ui| {
            if ui.button("cancel").clicked() {
                ui.close();
            }

            if ui.button("rename").clicked() {
                confirm_rename(state, ui);
            }
        });

        // Enter = rename (shift+enter = new line)
        if ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift) {
            confirm_rename(state, ui);
        }

        // Escape = cancel
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            ui.close();
        }

        response.request_focus();
    });

    if modal.should_close() {
        state.rename_modal_open = false;
    }
}

fn confirm_rename(state: &mut AppState, ui: &mut egui::Ui) {
    let title = clean_title(&state.rename_title);

    if !title.is_empty() {
        state.rename_todo(title);
        ui.close();
    }
}

/// Multiline box where only shift+enter inserts a newline. Plain enter is left
/// to the modal (submit); by default egui would also insert a newline into the text.
fn title_edit(text: &mut String) -> egui::TextEdit<'_> {
    egui::TextEdit::multiline(text).return_key(egui::KeyboardShortcut::new(
        egui::Modifiers::SHIFT,
        egui::Key::Enter,
    ))
}

/// Trims the title and trailing whitespace on each line, keeping explicit newlines.
fn clean_title(text: &str) -> String {
    text.trim()
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
}

fn create_todo(state: &mut AppState, ui: &mut egui::Ui) {
    let description = clean_title(&state.new_todo_description);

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