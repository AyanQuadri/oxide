use anyhow::{Context, Result};
use rusqlite::{Connection, params};
use std::fs;
use std::path::PathBuf;

use crate::models::Task;

fn get_db_path() -> Result<PathBuf> {
    // Get the user's home directory from the environment.
    let home_dire = std::env::var("HOME").context("Failed to read home environment variable!")?;

    let path = PathBuf::from(home_dire).join(".local/share/oxide/tasks.db");

    Ok(path)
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
    conn.execute(
        "CREATE TABLE IF NOT EXISTS tasks (
            id INTEGER PRIMARY KEY,
            description TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending'
        )",
        [],
    )
    .context("Failed to create tasks table")?;

    Ok(conn)
}

pub fn insert_task(conn: &Connection, description: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO tasks (description, status) VALUES (?, ?)",
        params![description, "pending"],
    )?;

    Ok(())
}

pub fn list_tasks(conn: &Connection) -> Result<Vec<Task>> {
    let mut stmt = conn.prepare("SELECT id, description, status FROM tasks")?;
    let tasks = stmt
        .query_map([], |row| {
            Ok(Task {
                id: row.get("id")?,
                description: row.get("description")?,
                status: row.get("status")?,
            })
        })?
        .collect::<rusqlite::Result<Vec<Task>>>()?;
    Ok(tasks)
}

pub fn mark_done(conn: &Connection, id: i32) -> Result<bool> {
    let changed = conn.execute("UPDATE tasks SET status = 'done' WHERE id = ?", params![id])?;
    Ok(changed > 0)
}

pub fn delete_task(conn: &Connection, id: i32) -> Result<bool> {
    let changed = conn.execute("DELETE FROM tasks WHERE id = ?", params![id])?;
    Ok(changed > 0)
}
