use std::io;

use ratatui::widgets::ListState;

pub struct MenuList {
    state: ListState,
    list_items: Vec<TimeOption>,
}

pub struct TimeOption {
    label: String,
    minutes: i32,
}

impl Default for MenuList {
    fn default() -> Self {
        Self {
            state: ListState::default().with_selected(Some(1)),
            list_items: vec![
                TimeOption {
                    label: String::from("Short"),
                    minutes: 10,
                },
                TimeOption {
                    label: String::from("Medium"),
                    minutes: 25,
                },
                TimeOption {
                    label: String::from("Long"),
                    minutes: 50,
                },
                TimeOption {
                    label: String::from("Long"),
                    minutes: 50,
                },
            ],
        }
    }
}

impl MenuList {
    pub fn selected_minutes(&self) -> Option<i32> {
        let index = self.state.selected()?;
        self.list_items.get(index).map(|option| option.minutes)
    }
}
