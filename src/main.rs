use axum::Router;
use migration::{Migrator, MigratorTrait};
mod auth;
mod channels;
mod db;
mod entities;
mod servers;
mod users;

//Check docs of axum, tokio and tower

#[tokio::main]
async fn main() {
    let db = db::connect().await.unwrap();

    Migrator::up(&db, None)
        .await
        .expect("Failed to run up migration");

    let app = Router::new()
        .nest("/auth", auth::routes(db.clone()))
        .nest("/users", users::routes(db.clone()))
        .nest(
            "/servers",
            auth::protect_routes(servers::routes(db.clone()), db.clone()),
        )
        .nest(
            "/channels",
            auth::protect_routes(channels::routes(db.clone()), db),
        );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
