mod app;
mod editor;
mod ui;

use app::App;

use clap::Parser;
use ratatui::Terminal;
use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, MouseButton,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::prelude::{Backend, CrosstermBackend};
use std::error::Error;
use std::io;

#[derive(Parser, Debug)]
#[command(version = version(), about = "hexxit is a simple hex editor in Rust")]
struct Args {
    // File to open as the first argument
    #[arg()]
    file: Option<String>,
}

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn help() -> &'static str {
    "Usage: hexxit <file path>"
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Args = Args::parse();
    if let None = args.file {
        // No file included, so there's nothing to do
        println!("No file included! ");
        println!("{}", help());
        return Ok(());
    }

    // setup terminal
    enable_raw_mode()?;
    let mut stderr: io::Stderr = io::stderr(); // This is a special case. Normally using stdout is fine
    execute!(stderr, EnterAlternateScreen, EnableMouseCapture)?;
    let backend: CrosstermBackend<io::Stderr> = CrosstermBackend::new(stderr);
    let mut terminal: Terminal<CrosstermBackend<io::Stderr>> = Terminal::new(backend)?;

    // create app and run it
    let mut app: App = App::new();
    if let Some(file_path) = args.file {
        let err: Result<(), Box<dyn Error>> = app.open_file(&file_path);
        if let Err(e) = err {
            println!("Error opening file {}: {}", file_path, e);
            return Ok(());
        }
    }
    let _ = run_app(&mut terminal, &mut app)?;

    // restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}

fn run_app<B>(terminal: &mut Terminal<B>, app: &mut App) -> Result<(), Box<dyn std::error::Error>>
where
    B: Backend,
    B::Error: std::error::Error + 'static,
{
    loop {
        terminal.draw(|f: &mut ratatui::Frame<'_>| ui::ui(f, app))?;
        match event::read()? {
            Event::Key(key) => match app.current_screen {
                app::CurrentScreen::Main => {
                    handle_input(key, app);
                }
                app::CurrentScreen::Editing => {}
                app::CurrentScreen::Settings => {}
            },
            Event::Mouse(mouse) => {
                if mouse.kind == event::MouseEventKind::ScrollDown {
                    app.scroll_current_editor(-1);
                }
                if mouse.kind == event::MouseEventKind::ScrollUp {
                    app.scroll_current_editor(1);
                }
            }
            _ => {}
        }

        if app.exit {
            return Ok(());
        }
    }
}

fn handle_input(key: event::KeyEvent, app: &mut App) {
    if key.code == event::KeyCode::Char('q') {
        app.exit = true;
    }

    if key.code == event::KeyCode::Left {
        app.move_current_editor(-1);
    }
    if key.code == event::KeyCode::Right {
        app.move_current_editor(1);
    }
    if key.code == event::KeyCode::Up {
        app.move_current_editor(-16);
    }
    if key.code == event::KeyCode::Down {
        app.move_current_editor(16);
    }
}
