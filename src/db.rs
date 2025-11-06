use crate::models::{Priority, Task, TaskStatus};
use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension, params};
use std::fs;
use std::path::PathBuf;

#[allow(dead_code)]
fn status_to_str(status: &TaskStatus) -> &'static str {
    match status {
        TaskStatus::Pending => "Pending",
        TaskStatus::Done => "Done",
        TaskStatus::Deleted => "Deleted",
        TaskStatus::Delegated => "Delegated",
        TaskStatus::Delayed => "Delayed",
    }
}

fn str_to_status(s: &str) -> anyhow::Result<TaskStatus> {
    match s {
        "Pending" => Ok(TaskStatus::Pending),
        "Done" => Ok(TaskStatus::Done),
        "Deleted" => Ok(TaskStatus::Deleted),
        "Delegated" => Ok(TaskStatus::Delegated),
        "Delayed" => Ok(TaskStatus::Delayed),
        _ => Err(anyhow::anyhow!("Unknown status: {}", s)),
    }
}

#[allow(dead_code)]
fn priority_to_str(p: &Priority) -> &'static str {
    match p {
        Priority::Low => "Low",
        Priority::Normal => "Normal",
        Priority::High => "High",
    }
}

fn str_to_priority(s: &str) -> Option<Priority> {
    match s {
        "Low" => Some(Priority::Low),
        "Normal" => Some(Priority::Normal),
        "High" => Some(Priority::High),
        _ => None,
    }
}


fn get_db_path() -> Result<PathBuf> {
    // Try to get cross-platform user data directory
    let data_dir = dirs::data_dir()
        .ok_or_else(|| anyhow::anyhow!("Failed to determine data directory"))?
        .join("oxide");

    // Ensure the folder exists before returning
    std::fs::create_dir_all(&data_dir)
        .with_context(|| format!("Failed to create data directory: {}", data_dir.display()))?;

    Ok(data_dir.join("tasks.db"))
}

pub fn init_db_for_connection(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS tasks (
            id INTEGER PRIMARY KEY,
            description TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'Pending',
            priority TEXT
        )",
        [],
    )
    .context("Failed to create tasks table")?;
    Ok(())
}

pub fn init_db() -> Result<Connection> {
    let db_path = get_db_path()?;

    // Ensure the parent directory exist
    if let Some(parent) = db_path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create DB directory: {}", parent.display()))?;
    }

    // Open the database file (creates it if it doesn't exist).
    let conn = Connection::open(&db_path)
        .with_context(|| format!("Failed to open the Database at {}", db_path.display()))?;

    // Create the tasks table if it doesn't exist.
    init_db_for_connection(&conn)?;
    Ok(conn)
}

pub fn insert_task_with_priority(
    conn: &Connection,
    description: &str,
    priority: Option<Priority>,
) -> Result<()> {
    // Convert priority enum to string (or NULL)
    let priority_str: Option<&str> = priority.map(|p| priority_to_str(&p));

    conn.execute(
        "INSERT INTO tasks (description, status, priority) VALUES (?, ?, ?)",
        params![description, "Pending", priority_str],
    )?;
    Ok(())
}

pub fn list_tasks(conn: &Connection) -> Result<Vec<Task>> {
    let mut stmt = conn
        .prepare("SELECT id, description, status, priority FROM tasks WHERE status != 'Deleted'")?;
    let mut rows = stmt.query([])?;

    let mut tasks = Vec::new();
    while let Some(row) = rows.next()? {
        let id: i32 = row.get("id")?;
        let description: String = row.get("description")?;
        let status_str: String = row.get("status")?;
        let priority: Option<String> = row.get("priority")?;

        let status = str_to_status(&status_str)?;
        let priority = priority.as_deref().and_then(str_to_priority);

        tasks.push(Task {
            id,
            description,
            status,
            priority,
        });
    }

    Ok(tasks)
}

pub fn mark_done(conn: &Connection, id: i32) -> Result<bool> {
    let changed = conn.execute(
        "UPDATE tasks SET status = 'Done' WHERE id = ? AND status != 'Deleted'",
        params![id],
    )?;
    Ok(changed > 0)
}

pub fn mark_delegated(conn: &Connection, id: i32) -> Result<bool> {
    let changed = conn.execute(
        "UPDATE tasks SET status = 'Delegated' WHERE id = ? AND status != 'Deleted'",
        params![id],
    )?;
    Ok(changed > 0)
}

pub fn mark_delayed(conn: &Connection, id: i32) -> Result<bool> {
    let changed = conn.execute(
        "UPDATE tasks SET status = 'Delayed' WHERE id = ? AND status != 'Deleted'",
        params![id],
    )?;
    Ok(changed > 0)
}

pub fn delete_task(conn: &Connection, id: i32) -> Result<bool> {
    let changed = conn.execute(
        "UPDATE tasks SET status = 'Deleted' WHERE id = ? AND status != 'Deleted'",
        params![id],
    )?;
    Ok(changed > 0)
}

pub fn restore_task_by_description(conn: &Connection, description: &str) -> Result<Option<i32>> {
    // First, get the ID of the deleted task with this description
    let mut stmt =
        conn.prepare("SELECT id FROM tasks WHERE description = ? AND status = 'Deleted' LIMIT 1")?;
    let id: Option<i32> = stmt
        .query_row(params![description], |row| row.get(0))
        .optional()?;

    if let Some(task_id) = id {
        // Then restore it
        let changed = conn.execute(
            "UPDATE tasks SET status = 'Pending' WHERE id = ?",
            params![task_id],
        )?;
        if changed > 0 {
            Ok(Some(task_id))
        } else {
            Ok(None)
        }
    } else {
        Ok(None)
    }
}

pub fn restore_most_recent_deleted(conn: &Connection) -> Result<Option<i32>> {
    // Get the ID of the most recently deleted task (highest ID)
    let mut stmt =
        conn.prepare("SELECT id FROM tasks WHERE status = 'Deleted' ORDER BY id DESC LIMIT 1")?;
    let id: Option<i32> = stmt.query_row([], |row| row.get(0)).optional()?;

    if let Some(task_id) = id {
        let changed = conn.execute(
            "UPDATE tasks SET status = 'Pending' WHERE id = ?",
            params![task_id],
        )?;
        if changed > 0 {
            Ok(Some(task_id))
        } else {
            Ok(None)
        }
    } else {
        Ok(None)
    }
}

pub fn get_task_description(conn: &Connection, id: i32) -> Result<Option<String>> {
    let mut stmt = conn.prepare("SELECT description FROM tasks WHERE id = ?")?;
    let desc: Option<String> = stmt.query_row(params![id], |row| row.get(0)).optional()?;
    Ok(desc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> Connection {
        let conn = Connection::open(":memory:").unwrap();
        init_db_for_connection(&conn).unwrap();
        conn
    }

    #[test]
    fn test_insert_and_list() {
        let conn = setup();
        insert_task_with_priority(&conn, "Test task", None).unwrap();
        let tasks = list_tasks(&conn).unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].description, "Test task");
        assert_eq!(tasks[0].status, TaskStatus::Pending);
        assert_eq!(tasks[0].priority, None);
    }

    #[test]
    fn test_insert_with_priority() {
        let conn = setup();
        insert_task_with_priority(&conn, "High priority", Some(Priority::High)).unwrap();
        let tasks = list_tasks(&conn).unwrap();
        assert_eq!(tasks[0].priority, Some(Priority::High));
    }

    #[test]
    fn test_mark_done() {
        let conn = setup();
        insert_task_with_priority(&conn, "To do", None).unwrap();
        mark_done(&conn, 1).unwrap();
        let tasks = list_tasks(&conn).unwrap();
        assert_eq!(tasks[0].status, TaskStatus::Done);
    }

    #[test]
    fn test_delete_and_undo_by_description() {
        let conn = setup();
        insert_task_with_priority(&conn, "To delete", None).unwrap();
        delete_task(&conn, 1).unwrap();

        // Verify it's gone from list
        assert!(list_tasks(&conn).unwrap().is_empty());

        // Restore by description
        let restored_id = restore_task_by_description(&conn, "To delete").unwrap();
        assert!(restored_id.is_some());

        // Verify it's back
        let tasks = list_tasks(&conn).unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].description, "To delete");
    }

    #[test]
    fn test_delete_and_undo_latest() {
        let conn = setup();
        insert_task_with_priority(&conn, "Task A", None).unwrap();
        insert_task_with_priority(&conn, "Task B", None).unwrap();
        delete_task(&conn, 1).unwrap();
        delete_task(&conn, 2).unwrap();

        // Undo latest (Task B)
        let restored_id = restore_most_recent_deleted(&conn).unwrap();
        assert!(restored_id.is_some());

        let tasks = list_tasks(&conn).unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].description, "Task B");
    }
}
