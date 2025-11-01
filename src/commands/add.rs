use crate::db;
use anyhow::Result;

pub fn add_task(description: String) -> Result<()> {
    let conn = db::init_db()?;
    db::insert_task(&conn, &description)?;
    println!("Added task: {}", description);
    Ok(())
}
