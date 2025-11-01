use crate::db;
use anyhow::Result;

pub fn update_task(id: i32) -> Result<()> {
    let conn = db::init_db()?;
    let found = db::mark_done(&conn, id)?;

    if found {
        println!("Marked task {} as done", id);
    } else {
        eprintln!("Error no task found with id {}", id);
        std::process::exit(1);
    }

    Ok(())
}
