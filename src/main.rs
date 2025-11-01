mod cli;
mod db;
mod models;
use ::clap::Parser;
use cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { task } => println!("Added task: {}", task),
        Commands::List => println!("Listing all the task!"),
        Commands::Delete { id } => println!("Deleting task {}", id),
        Commands::Done { id } => println!("Marking task {} as done", id),
    }
}
