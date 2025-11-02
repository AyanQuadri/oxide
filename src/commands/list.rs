use crate::db;
use crate::models::{Priority, TaskStatus};
use anyhow::Result;

pub fn list_tasks() -> Result<()> {
    let conn = db::init_db()?;
    let tasks = db::list_tasks(&conn)?;

    if tasks.is_empty() {
        println!("No tasks, Add one with `oxide add \"...\"`");
    } else {
        for task in tasks {
            let status_icon = match task.status {
                TaskStatus::Done => "✓",
                TaskStatus::Delegated => "D",
                TaskStatus::Delayed => "~",
                TaskStatus::Pending | TaskStatus::Deleted => " ",
            };

            let priority_prefix = match task.priority {
                Some(Priority::High) => "❗ ",
                Some(Priority::Low) => "🔽 ",
                _ => "",
            };
            println!(
                "[{}] {}{} {}",
                status_icon, priority_prefix, task.id, task.description
            );
        }
    }
    Ok(())
}
