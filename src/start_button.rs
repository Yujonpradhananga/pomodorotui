use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::symbols::border;
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Widget};
use ratatui::{DefaultTerminal, Frame, widgets::Paragraph};
use std::io;
use std::time::{Duration, Instant};

pub struct App {
    total_seconds: i32,
    tick_rate: Duration,
    last_tick: Instant,
    exit: bool,
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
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
            self.exit()
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from("pomodoro");
        let block = Block::bordered()
            .title(title.centered())
            .border_set(border::THICK);

        let counter_text = Text::from(vec![Line::from(vec!["niga".into()])]);

        Paragraph::new(counter_text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

pub fn button(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let mut app = App {
        total_seconds: 1500,
        tick_rate: Duration::from_secs(1),
        last_tick: Instant::now(),
        exit: false,
    };
    app.run(terminal)
}
