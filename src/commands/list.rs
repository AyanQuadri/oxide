use crate::db;
use anyhow::Result;

pub fn list_tasks() -> Result<()> {
    let conn = db::init_db()?;
    let tasks = db::list_tasks(&conn)?;

    if tasks.is_empty() {
        println!("No tasks, Add one with `oxide add \"...\"`");
    } else {
        for task in tasks {
            let status_icon = if task.status == "done" { "✓" } else { " " };
            println!("[{}] {} {}", status_icon, task.id, task.description);
        }
    }
    Ok(())
}
