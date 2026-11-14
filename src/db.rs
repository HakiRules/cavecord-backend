use dotenv::dotenv;
use std::env;

use sea_orm::{Database, DatabaseConnection};

pub async fn connect() -> Result<DatabaseConnection, Box<dyn std::error::Error>> {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL")?;
    println!("URL ddbb: {}", database_url);
    let db = Database::connect(&database_url).await?;
    Ok(db)
}
