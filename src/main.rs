mod start_button;
use ratatui::run;
use start_button::run_app;

fn main() -> std::io::Result<()> {
    run(run_app)?;
    Ok(())
}
