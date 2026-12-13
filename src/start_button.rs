use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{DefaultTerminal, layout::Alignment, widgets::Paragraph};
use std::io;
use std::time::{Duration, Instant};


struct App{
    total_seconds: i32 = 1500;
    mut remaining = total_seconds;
    tick_rate = Duration::from_secs(1);
    mut last_tick = Instant::now();
}

impl App{
    fn new(){
    }

    fn run(){
    }

    fn keyevent(){
    }
}

pub fn button(terminal: &mut DefaultTerminal) -> io::Result<()> {

    loop {
        terminal.draw(|frame| {
            let minutes = remaining / 60;
            let seconds = remaining % 60;
            let text = format!("{:02}:{:02}", minutes, seconds);
            let paragraph = Paragraph::new(text).alignment(Alignment::Center);
            frame.render_widget(paragraph, frame.area());
        })?;

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
            && key.code == KeyCode::Char('q')
        {
            return Ok(());
        }

        if last_tick.elapsed() >= tick_rate {
            last_tick = Instant::now();
            if remaining > 0 {
                remaining -= 1;
            } else {
                break;
            }
        }
    }

    Ok(())
}
