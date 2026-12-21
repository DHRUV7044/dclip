use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "dclip", version, about = "Lightweight clipboard history manager")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Run the background clipboard watcher daemon
    Daemon,
    /// Open the clipboard history UI (default)
    Ui,
}

fn main() {
    let cli = Cli::parse();
    match cli.command.unwrap_or(Commands::Ui) {
        Commands::Daemon => dclip::daemon::run(),
        Commands::Ui => {
            if let Err(err) = dclip::ui::run() {
                eprintln!("dclip ui error: {err}");
                std::process::exit(1);
            }
        }
    }
}
