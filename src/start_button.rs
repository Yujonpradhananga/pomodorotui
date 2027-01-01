use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::symbols::{self, border};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, List, ListItem, StatefulWidget, Widget};
use ratatui::{DefaultTerminal, Frame, widgets::Paragraph};
use std::io;
use std::time::{Duration, Instant};

use crate::menu::{self, MenuList};
use crate::start_button::State::Running;

pub enum State {
    Menu,
    Running,
}

pub struct App {
    total_seconds: i32, //will be used when the menu is added, menu i.e to select the time
    remaining: i32,
    tick_rate: Duration,
    last_tick: Instant,
    exit: bool,
    current_screen: State,
    menu: MenuList,
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|test| self.draw(test))?;
            self.handle_events()?;
            let state = &self.current_screen;
            match &state {
                State::Menu => {
                    self.last_tick = Instant::now();
                }
                Running => {
                    self.tick();
                }
            }
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        let timeout = self.tick_rate.saturating_sub(self.last_tick.elapsed());
        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    self.handle_key_event(key_event)
                }
                _ => {}
            };
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        if let KeyCode::Char('q') = key_event.code {
            self.exit = true;
        }
        if let KeyCode::Enter = key_event.code {
            self.current_screen = State::Running;
            self.last_tick = Instant::now();
        }
        MenuList::default();
    }

    fn tick(&mut self) {
        if self.last_tick.elapsed() >= self.tick_rate {
            self.last_tick = Instant::now();
            if self.remaining > 0 {
                self.remaining -= 1;
            } else {
                self.exit = true;
            }
        }
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from("pomodoro");
        let block = Block::bordered()
            .title(title.centered())
            .border_set(border::THICK);
        let state = &self.current_screen;
        match state {
            State::Menu => {
                let counter_text = "menu".to_string();
                let test = MenuList::default();
                let mut menu_list = test.selected_minutes();
                menu_list.unwrap();
            }
            State::Running => {
                let minutes = self.remaining / 60;
                let seconds = self.remaining % 60;
                let counter_text = format!("{:02}:{:02}", minutes, seconds);

                Paragraph::new(counter_text)
                    .centered()
                    .block(block)
                    .render(area, buf);
            }
        }
    }
}

pub fn run_app(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let mut app = App {
        total_seconds: 1500,
        remaining: 1500,
        menu: MenuList::default(),
        tick_rate: Duration::from_secs(1),
        last_tick: Instant::now(),
        current_screen: State::Menu,
        exit: false,
    };
    app.run(terminal)
}
