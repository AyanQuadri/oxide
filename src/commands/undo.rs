use crate::db;
use anyhow::Result;

pub fn undo_task(description: Option<String>) -> Result<()> {
    let conn = db::init_db()?;

    if let Some(desc) = description {
        // Restore by exact description
        match db::restore_task_by_description(&conn, &desc)? {
            Some(_task_id) => {
                println!("Restored task: {}", desc);
            }
            None => {
                eprintln!("Error: No deleted task found with description: {}", desc);
                std::process::exit(1);
            }
        }
    } else {
        // Restore most recent deleted task
        if let Some(_task_id) = db::restore_most_recent_deleted(&conn)? {
            // Fetch the description to show user
            if let Some(desc) = db::get_task_description(&conn, _task_id)? {
                println!("Restored task: {}", desc);
            } else {
                println!("Restored task ID: {}", _task_id);
            }
        } else {
            println!("No deleted tasks to undo.");
        }
    }

    Ok(())
}
