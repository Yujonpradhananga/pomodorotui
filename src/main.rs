mod start_button;
mod menu;
use ratatui::run;
use start_button::run_app;

fn main() -> std::io::Result<()> {
    run(run_app)?;
    Ok(())
}
