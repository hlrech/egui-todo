use std::collections::HashMap;

use chrono::{DateTime, Local, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct AppState {
    pub todos: Vec<Todo>,

    #[serde(skip)]
    pub new_todo_modal_open: bool,

    #[serde(skip)]
    pub new_todo_description: String,

    #[serde(skip)]
    pub is_saved: bool,

    #[serde(skip)]
    pub is_hide_finished: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            todos: Vec::new(),
            new_todo_modal_open: false,
            new_todo_description: String::new(),
            is_saved: true,
            is_hide_finished: false,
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

    pub fn add_todo(&mut self, title: impl Into<String>) {
        self.todos.push(Todo::new(title));
        self.is_saved = false;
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
