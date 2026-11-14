use axum::Router;
use migration::{Migrator, MigratorTrait};
mod db;
mod entities;
mod users;

//Check docs of axum, tokio and tower

#[tokio::main]
async fn main() {
    let db = db::connect().await.unwrap();

    Migrator::up(&db, None)
        .await
        .expect("Failed to run up migration");

    let app = Router::new().nest("/users", users::routes(db));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
