use std::fs;
use std::path::Path;

use crate::state::AppState;

const TODOS_FILE: &str = "todos.json";

pub fn load() -> AppState {
    if !Path::new(TODOS_FILE).exists() {
        return AppState::default();
    }

    match fs::read_to_string(TODOS_FILE) {
        Ok(contents) => match serde_json::from_str(&contents) {
            Ok(todos) => AppState {
                todos,
                selected_todo_index: None,
                new_todo_modal_open: false,
                new_todo_description: String::new(),
                delete_modal_open: false,
                is_saved: true,
                is_hide_finished: false,
                is_hide_menubar: false,
            },
            Err(error) => {
                eprintln!("Failed to parse {TODOS_FILE}: {error}");
                AppState::default()
            }
        },
        Err(error) => {
            eprintln!("Failed to read {TODOS_FILE}: {error}");
            AppState::default()
        }
    }
}

pub fn save(state: &mut AppState) {
    let json = match serde_json::to_string_pretty(&state.todos) {
        Ok(json) => json,
        Err(error) => {
            eprintln!("Failed to serialize todos: {error}");
            return;
        }
    };

    if let Err(error) = fs::write(TODOS_FILE, json) {
        eprintln!("Failed to write {TODOS_FILE}: {error}");
        return;
    }

    state.is_saved = true;
}