use clap::Parser;
use std::io;
use std::path::PathBuf;
use ptree::{config, error, tui};

#[derive(Parser)]
#[command(name = "ptree", version, about = "Modern tree-based file manager")]
struct Cli {
    /// Directory to open (defaults to current directory)
    #[arg(default_value = ".")]
    path: PathBuf,
}

fn main() {
    // Install panic hook that restores terminal before printing panic info
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = restore_terminal();
        default_hook(panic_info);
    }));

    // Set up file-based logging (don't log to terminal)
    let log_dir = dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("ptree");
    let _ = std::fs::create_dir_all(&log_dir);
    let file_appender = tracing_appender::rolling::daily(&log_dir, "ptree.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    tracing_subscriber::fmt()
        .with_writer(non_blocking)
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("ptree=info".parse().unwrap()),
        )
        .init();

    let cli = Cli::parse();

    // Resolve path
    let root_path = dunce::canonicalize(&cli.path)
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    if !root_path.is_dir() {
        eprintln!("Error: {} is not a directory", root_path.display());
        std::process::exit(1);
    }

    let config = config::Config::load();

    if let Err(e) = run_app(root_path, config) {
        let _ = restore_terminal();
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn run_app(root_path: PathBuf, config: config::Config) -> error::Result<()> {
    // Set up terminal
    crossterm::terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    crossterm::execute!(
        stdout,
        crossterm::terminal::EnterAlternateScreen,
        crossterm::event::EnableMouseCapture,
    )?;

    let backend = ratatui::backend::CrosstermBackend::new(stdout);
    let mut terminal = ratatui::Terminal::new(backend)?;
    terminal.clear()?;

    let mut app = tui::app::App::new(root_path, config);
    let result = app.run(&mut terminal);

    // Restore terminal
    restore_terminal()?;

    result
}

fn restore_terminal() -> error::Result<()> {
    crossterm::terminal::disable_raw_mode()?;
    crossterm::execute!(
        io::stdout(),
        crossterm::terminal::LeaveAlternateScreen,
        crossterm::event::DisableMouseCapture,
    )?;
    Ok(())
}
