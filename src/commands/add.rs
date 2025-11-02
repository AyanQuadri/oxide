use crate::db;
use crate::models::Priority as TaskPriority;
use anyhow::Result;

// Helper: convert CLI priority to internal priority
fn cli_to_task_priority(cli_prio: Option<crate::cli::CliPriority>) -> Option<TaskPriority> {
    match cli_prio {
        Some(crate::cli::CliPriority::Low) => Some(TaskPriority::Low),
        Some(crate::cli::CliPriority::Normal) => Some(TaskPriority::Normal),
        Some(crate::cli::CliPriority::High) => Some(TaskPriority::High),
        None => None,
    }
}

pub fn add_task(description: String, priority: Option<crate::cli::CliPriority>) -> Result<()> {
    let conn = db::init_db()?;
    let task_priority = cli_to_task_priority(priority);
    db::insert_task_with_priority(&conn, &description, task_priority)?;
    println!("Added task: {}", description);
    Ok(())
}
