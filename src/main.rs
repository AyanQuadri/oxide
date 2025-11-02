mod cli;
mod commands;
mod db;
mod models;
use ::clap::Parser;
use cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { task, priority } => {
            if let Err(e) = commands::add::add_task(task, priority) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }

        Commands::List => {
            if let Err(e) = commands::list::list_tasks() {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Done { id } => {
            if let Err(e) = commands::done::update_task(id) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Delete { id } => {
            if let Err(e) = commands::delete::delete_task(id) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Delay { id } => {
            if let Err(e) = commands::delay::delay_task(id) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Delegate { id } => {
            if let Err(e) = commands::delegate::delegate_task(id) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Undo { description } => {
            if let Err(e) = commands::undo::undo_task(description) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    }
}
