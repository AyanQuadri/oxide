use crate::db;
use anyhow::Result;

pub fn delay_task(id: i32) -> Result<()> {
    let conn = db::init_db()?;
    let found = db::mark_delayed(&conn, id)?;

    if found {
        println!("Delayed task {}", id);
    } else {
        eprintln!("Error: No active task found with ID {}", id);
        std::process::exit(1);
    }
    Ok(())
}
