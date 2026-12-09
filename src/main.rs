mod start_button;
use ratatui::run;
use start_button::button;

fn main() -> std::io::Result<()> {
    run(button)?;
    Ok(())
}
