use axum::{
    Router,
    extract::Request,
    http::{
        Method, StatusCode,
        header::{self, HeaderValue},
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use migration::{Migrator, MigratorTrait};
use tower_http::cors::{AllowOrigin, CorsLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
mod api_docs;
mod auth;
mod channels;
mod db;
mod entities;
mod servers;
mod users;

const TRUSTED_ORIGINS: [&str; 3] = [
    "http://localhost:1420",
    "http://tauri.localhost",
    "tauri://localhost",
];

#[tokio::main]
async fn main() {
    let db = db::connect().await.unwrap();

    Migrator::up(&db, None)
        .await
        .expect("Failed to run up migration");

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(
            TRUSTED_ORIGINS.map(HeaderValue::from_static),
        ))
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([header::CONTENT_TYPE]);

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
        )
        .layer(cors)
        .layer(middleware::from_fn(reject_untrusted_origin));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn reject_untrusted_origin(request: Request, next: Next) -> Response {
    let method = request.method();
    let is_state_changing = matches!(
        *method,
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    );
    if is_state_changing && !has_trusted_origin(request.headers()) {
        return StatusCode::FORBIDDEN.into_response();
    }

    next.run(request).await
}

fn has_trusted_origin(headers: &axum::http::HeaderMap) -> bool {
    headers.get(header::ORIGIN).is_some_and(is_trusted_origin)
}

fn is_trusted_origin(origin: &HeaderValue) -> bool {
    origin
        .to_str()
        .ok()
        .is_some_and(|origin| TRUSTED_ORIGINS.contains(&origin))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trusts_only_known_desktop_origins() {
        assert!(is_trusted_origin(&HeaderValue::from_static(
            "http://tauri.localhost"
        )));
        assert!(is_trusted_origin(&HeaderValue::from_static(
            "tauri://localhost"
        )));
        assert!(!is_trusted_origin(&HeaderValue::from_static(
            "https://untrusted.example"
        )));
        assert!(!is_trusted_origin(&HeaderValue::from_static("null")));
    }

    #[test]
    fn requires_origin_header_for_mutating_requests() {
        assert!(!has_trusted_origin(&axum::http::HeaderMap::new()));

        let mut headers = axum::http::HeaderMap::new();
        headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("http://tauri.localhost"),
        );
        assert!(has_trusted_origin(&headers));
    }
}
