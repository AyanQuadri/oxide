use crate::db;
use anyhow::Result;

pub fn delete_task(id: i32) -> Result<()> {
    let conn = db::init_db()?;
    let found = db::delete_task(&conn, id)?;

    if found {
        println!("Deleted task {}", id);
    } else {
        eprintln!("Error: No task found with ID {}", id);
        std::process::exit(1);
    }

    Ok(())
}
