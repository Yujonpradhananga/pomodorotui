use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{DefaultTerminal, layout::Alignment, widgets::Paragraph};
use std::io;
use std::time::{Duration, Instant};

pub struct app_config {
    total_seconds: i32,
    tick_rate: Duration,
    last_tick: Instant,
}

impl app_config {
    fn new() {}
}

pub fn render(test: i32) {}

pub fn key_event(test: i32) {}

pub fn button(terminal: &mut DefaultTerminal) -> io::Result<()> {
    loop {}

    Ok(())
}
