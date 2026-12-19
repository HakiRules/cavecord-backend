use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::{HeaderValue, StatusCode, header::SET_COOKIE},
    middleware,
    response::{IntoResponse, Response},
    routing::{get, post},
};

use crate::{
    auth::{
        dto::RegisterRequest,
        middleware::require_auth,
        password_utilities::{hash_password, verify_password},
    },
    users::{dto::UserDTO, errors::UserError},
};
use crate::{
    auth::{
        dto::{CreateSessionInput, LoginRequest},
        errors::SessionError,
        session_utilities::new_session_token,
    },
    users::service::UserService,
};
use crate::{
    auth::{service::SessionService, session_utilities::hash_session_token},
    users::dto::CreateUserInput,
};

use axum::extract::Extension;

use crate::auth::middleware::AuthenticatedUser;

#[derive(Clone)]
pub struct AppState {
    pub session_service: SessionService,
    pub user_service: UserService,
}

pub fn router(user_service: UserService, session_service: SessionService) -> Router {
    let state = AppState {
        session_service: session_service.clone(),
        user_service,
    };

    let public_routes = Router::new()
        .route("/register", post(register))
        .route("/login", post(login));

    let protected_routes = Router::new()
        .route("/me", get(get_me))
        .route("/logout", post(logout))
        .route_layer(middleware::from_fn_with_state(
            session_service,
            require_auth,
        ));

    public_routes.merge(protected_routes).with_state(state)
}

async fn register(
    State(service): State<AppState>,
    axum::Json(body): Json<RegisterRequest>,
) -> Result<Json<UserDTO>, UserError> {
    let password_hash = hash_password(&body.password).expect("Error hashing");
    let user_dto = service
        .user_service
        .create_user(CreateUserInput {
            username: body.username,
            email: body.email,
            password_hash,
        })
        .await?;
    Ok(Json(user_dto))
}

async fn login(
    State(service): State<AppState>,
    axum::Json(body): Json<LoginRequest>,
) -> Result<Response<Body>, SessionError> {
    let user = service
        .user_service
        .get_auth_user_by_username(body.username)
        .await?
        .ok_or(SessionError::Authentication)?;

    let password_matches = verify_password(&body.password, &user.password_hash)
        .map_err(|_| SessionError::PasswordHash)?;
    if !password_matches {
        return Err(SessionError::Authentication);
    }

    let token = new_session_token();
    let token_hash = hash_session_token(&token);

    service
        .session_service
        .create_session(CreateSessionInput {
            user_id: user.id,
            token_hash,
        })
        .await?;

    let cookie = HeaderValue::from_str(&format!(
        "__Host-session={token}; Path=/; HttpOnly; Secure; SameSite=None; Max-Age=604800"
    ))?;

    let mut response = Json(UserDTO {
        id: user.id,
        username: user.username,
    })
    .into_response();
    response.headers_mut().insert(SET_COOKIE, cookie);
    Ok(response)
}

async fn get_me(
    State(service): State<AppState>,
    Extension(user): Extension<AuthenticatedUser>,
) -> Result<Json<UserDTO>, UserError> {
    let user = service
        .user_service
        .get_user(user.id)
        .await?
        .ok_or(UserError::NotFound)?;

    Ok(Json(user))
}

async fn logout(
    State(service): State<AppState>,
    Extension(user): Extension<AuthenticatedUser>,
) -> Result<Response<Body>, SessionError> {
    service
        .session_service
        .delete_session(user.token_hash)
        .await?;

    let mut response = StatusCode::OK.into_response();
    response.headers_mut().insert(
        SET_COOKIE,
        HeaderValue::from_static(
            "__Host-session=; Path=/; HttpOnly; Secure; SameSite=None; Max-Age=0",
        ),
    );
    Ok(response)
}
