use axum::{
    Router,
    http::{StatusCode, header},
    response::IntoResponse,
    routing::get,
};
use migration::{Migrator, MigratorTrait};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
mod api_docs;
mod auth;
mod channels;
mod db;
mod entities;
mod servers;
mod users;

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
        )
        .route("/api-docs/openapi.yaml", get(openapi_yaml))
        .merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-docs/openapi.json", api_docs::ApiDoc::openapi()),
        );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn openapi_yaml() -> Result<impl IntoResponse, (StatusCode, String)> {
    let yaml = api_docs::ApiDoc::openapi()
        .to_yaml()
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;

    Ok((
        [(header::CONTENT_TYPE, "application/yaml; charset=utf-8")],
        yaml,
    ))
}
