use std::collections::HashMap;

use chrono::{DateTime, Local, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct AppState {
    pub todos: Vec<Todo>,

    #[serde(skip)]
    pub selected_todo_index: Option<usize>,

    #[serde(skip)]
    pub new_todo_modal_open: bool,

    #[serde(skip)]
    pub new_todo_description: String,

    #[serde(skip)]
    pub delete_modal_open: bool,

    #[serde(skip)]
    pub is_saved: bool,

    #[serde(skip)]
    pub is_hide_finished: bool,

    #[serde(skip)]
    pub is_hide_menubar: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            todos: Vec::new(),
            selected_todo_index: None,
            new_todo_modal_open: false,
            new_todo_description: String::new(),
            delete_modal_open: false,
            is_saved: true,
            is_hide_finished: false,
            is_hide_menubar: false,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Todo {
    pub title: String,
    pub completed: bool,

    #[serde(with = "system_time_format")]
    pub created_at: std::time::SystemTime,
}

impl Todo {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            completed: false,
            created_at: std::time::SystemTime::now(),
        }
    }
}

impl AppState {
    pub fn open_new_todo_modal(&mut self) {
        self.new_todo_description.clear();
        self.new_todo_modal_open = true;
    }

    pub fn open_delete_modal(&mut self, force_index: Option<usize>) {
        self.delete_modal_open = true;
        if let Some(force_index) = force_index {
            self.selected_todo_index = Some(force_index);
        }
    }
    pub fn add_todo(&mut self, title: impl Into<String>) {
        self.todos.push(Todo::new(title));
        self.is_saved = false;
    }

    pub fn check_todo(&mut self) {
        if let Some(index) = self.selected_todo_index {
            if index < self.todos.len() {
                self.todos[index].completed = !self.todos[index].completed;
                self.is_saved = false;
            }
        }
    }
    
    pub fn delete_todo(&mut self) {
        if let Some(index) = self.selected_todo_index.take() {
            if index < self.todos.len() {
                self.todos.remove(index);
                self.is_saved = false;
            }
        }
    }

    fn visible_todo_indices(&self) -> Vec<usize> {
        self.todos
            .iter()
            .enumerate()
            .filter(|(_, todo)| !self.is_hide_finished || !todo.completed)
            .map(|(index, _)| index)
            .collect()
    }

    pub fn goto_next_todo(&mut self) {
        let visible = self.visible_todo_indices();

        if visible.is_empty() {
            self.selected_todo_index = None;
            return;
        }

        match self.selected_todo_index {
            Some(current) => {
                let pos = visible.iter().position(|&i| i == current);
                let next_pos = match pos {
                    Some(p) => (p + 1) % visible.len(),
                    None => 0,
                };
                self.selected_todo_index = Some(visible[next_pos]);
            }
            None => {
                self.selected_todo_index = Some(visible[0]);
            }
        }
    }

    pub fn goto_prev_todo(&mut self) {
        let visible = self.visible_todo_indices();

        if visible.is_empty() {
            self.selected_todo_index = None;
            return;
        }

        match self.selected_todo_index {
            Some(current) => {
                let pos = visible.iter().position(|&i| i == current);
                let prev_pos = match pos {
                    Some(0) => visible.len() - 1,
                    Some(p) => p - 1,
                    None => visible.len() - 1,
                };
                self.selected_todo_index = Some(visible[prev_pos]);
            }
            None => {
                self.selected_todo_index = Some(visible[visible.len() - 1]);
            }
        }
    }

    pub fn todos_by_day(&self) -> HashMap<NaiveDate, Vec<usize>> {
        let mut todos_by_day = HashMap::new();

        for (index, todo) in self.todos.iter().enumerate() {
            if self.is_hide_finished && todo.completed {
                continue;
            }

            let date: DateTime<Local> = todo.created_at.into();
            let day = date.date_naive();

            todos_by_day.entry(day).or_insert_with(Vec::new).push(index);
        }

        todos_by_day
    }
}

mod system_time_format {
    use chrono::{Local, NaiveDate, TimeZone};
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(time: &std::time::SystemTime, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let date: chrono::DateTime<Local> = (*time).into();

        serializer.serialize_str(&date.format("%d/%m/%Y").to_string())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<std::time::SystemTime, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;

        let date =
            NaiveDate::parse_from_str(&value, "%d/%m/%Y").map_err(serde::de::Error::custom)?;

        let datetime = Local
            .from_local_datetime(&date.and_hms_opt(0, 0, 0).unwrap())
            .single()
            .ok_or_else(|| serde::de::Error::custom("invalid local date"))?;

        Ok(datetime.into())
    }
}
