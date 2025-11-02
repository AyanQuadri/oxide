use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "oxide")]
#[command(about = "A command line todo manager", long_about = None)]
pub struct Cli {
    #[command[subcommand]]
    pub command: Commands,
}

#[derive(clap::ValueEnum, Clone)]
pub enum CliPriority {
    Low,
    Normal,
    High,
}

#[derive(Subcommand)]
pub enum Commands {
    // Add a new task
    Add {
        task: String,
        #[arg(long, value_enum)]
        priority: Option<CliPriority>,
    },

    // List all task
    List,

    // Mark a task as done
    Done {
        id: i32,
    },

    // Delete a task
    Delete {
        id: i32,
    },

    /// Delegate a task
    Delegate {
        id: i32,
    },

    /// Delay a task
    Delay {
        id: i32,
    },
    Undo {
        /// Description of the task to restore (if omitted, restores the most recent)
        description: Option<String>,
    },
}
