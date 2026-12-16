use axum::{
    extract::{Request, State},
    http::{HeaderMap, header},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use crate::auth::{
    errors::SessionError, service::SessionService, session_utilities::hash_session_token,
};

const SESSION_COOKIE: &str = "__Host-session";

#[derive(Clone)]
pub(crate) struct AuthenticatedUser {
    pub(crate) id: Uuid,
    pub(crate) token_hash: String,
}

pub(crate) async fn require_auth(
    State(auth): State<SessionService>,
    mut request: Request,
    next: Next,
) -> Result<Response, SessionError> {
    let token = read_session_cookie(request.headers()).ok_or(SessionError::Authentication)?;
    let token_hash = hash_session_token(&token);
    let session = auth.find_unexpired_session(token_hash).await?;
    request.extensions_mut().insert(AuthenticatedUser {
        id: session.user_id,
        token_hash: session.token_hash,
    });
    Ok(next.run(request).await)
}

fn read_session_cookie(headers: &HeaderMap) -> Option<String> {
    let mut token: Option<String> = None;

    for value in headers.get_all(header::COOKIE) {
        let Ok(value) = value.to_str() else {
            continue;
        };

        for part in value.split(";") {
            let Some((name, cookie_value)) = part.trim().split_once('=') else {
                continue;
            };

            if name.trim() == SESSION_COOKIE {
                // Reject ambiguous requests containing the session cookie twice.
                if token.is_some() {
                    return None;
                }

                let cookie_value = cookie_value.trim();
                if cookie_value.is_empty() {
                    return None;
                }

                token = Some(cookie_value.to_owned());
            }
        }
    }

    token
}
