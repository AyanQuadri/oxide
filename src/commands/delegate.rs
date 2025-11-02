use crate::db;
use anyhow::Result;

pub fn delegate_task(id: i32) -> Result<()> {
    let conn = db::init_db()?;
    let found = db::mark_delegated(&conn, id)?;

    if found {
        println!("Delegated task {}", id);
    } else {
        eprintln!("Error: No active task found with ID {}", id);
        std::process::exit(1);
    }
    Ok(())
}
