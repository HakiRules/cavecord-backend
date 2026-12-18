#![allow(dead_code)]

use utoipa::{
    Modify, OpenApi,
    openapi::{
        Components,
        security::{ApiKey, ApiKeyValue, SecurityScheme},
    },
};

use crate::{
    auth::dto::{LoginRequest, RegisterRequest},
    channels::dto::{
        AddChannelParticipantRequest, ChannelDTO, ChannelMessageDTO, ChannelParticipantDTO,
        CreateChannelMessageRequest, CreateDirectMessageRequest, CreateServerChannelRequest,
        UpdateChannelMessageRequest, UpdateServerChannelRequest,
    },
    servers::dto::{
        AddServerMemberRequest, CreateMessageRequest, CreateServerRequest, MessageDTO, ServerDTO,
        ServerMemberDTO, UpdateServerRequest,
    },
    users::dto::UserDTO,
};

#[derive(utoipa::ToSchema)]
struct ApiError {
    error: String,
}

#[derive(OpenApi)]
#[openapi(
    servers(
        (url = "http://localhost:3000")
    ),
    info(
        title = "Cavecord Backend API",
        version = env!("CARGO_PKG_VERSION"),
        description = "HTTP API for the Cavecord Discord-like application. Login sets the __Host-session cookie used by protected endpoints."
    ),
    paths(
        register,
        login,
        get_me,
        logout,
        list_users,
        get_user,
        list_servers,
        create_server,
        get_server,
        update_server,
        delete_server,
        list_server_members,
        add_server_member,
        remove_server_member,
        list_server_channels,
        create_server_channel,
        get_server_channel,
        update_server_channel,
        delete_server_channel,
        create_server_message,
        list_channels,
        create_direct_message,
        get_channel,
        list_channel_participants,
        add_channel_participant,
        leave_channel,
        list_channel_messages,
        create_channel_message,
        get_channel_message,
        update_channel_message,
        delete_channel_message
    ),
    components(schemas(
        ApiError,
        RegisterRequest,
        LoginRequest,
        UserDTO,
        CreateServerRequest,
        UpdateServerRequest,
        ServerDTO,
        AddServerMemberRequest,
        ServerMemberDTO,
        CreateServerChannelRequest,
        UpdateServerChannelRequest,
        ChannelDTO,
        CreateMessageRequest,
        MessageDTO,
        CreateDirectMessageRequest,
        AddChannelParticipantRequest,
        ChannelParticipantDTO,
        CreateChannelMessageRequest,
        UpdateChannelMessageRequest,
        ChannelMessageDTO
    )),
    tags(
        (name = "Authentication", description = "Registration, login, and current session"),
        (name = "Users", description = "Public user lookup"),
        (name = "Servers", description = "Server and membership management"),
        (name = "Channels", description = "Server channels and direct-message channels"),
        (name = "Messages", description = "Messages in server channels and DMs")
    ),
    modifiers(&SessionCookieSecurity)
)]
pub struct ApiDoc;

struct SessionCookieSecurity;

impl Modify for SessionCookieSecurity {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Components::new);
        components.add_security_scheme(
            "session_cookie",
            SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::with_description(
                "__Host-session",
                "Session cookie returned by POST /auth/login",
            ))),
        );
    }
}

#[utoipa::path(
    post,
    path = "/auth/register",
    tag = "Authentication",
    request_body = RegisterRequest,
    responses(
        (status = 200, description = "Account created", body = UserDTO),
        (status = 409, description = "Username or email is already in use", body = ApiError),
        (status = 500, description = "Database or password hashing failure", body = ApiError)
    )
)]
fn register() {}

#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "Authentication",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login succeeded; sets the __Host-session cookie", body = UserDTO),
        (status = 401, description = "Invalid credentials", body = ApiError),
        (status = 500, description = "Session or password verification failure", body = ApiError)
    )
)]
fn login() {}

#[utoipa::path(
    get,
    path = "/auth/me",
    tag = "Authentication",
    security(("session_cookie" = [])),
    responses(
        (status = 200, description = "Current authenticated user", body = UserDTO),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 404, description = "User no longer exists", body = ApiError)
    )
)]
fn get_me() {}

#[utoipa::path(
    post,
    path = "/auth/logout",
    tag = "Authentication",
    security(("session_cookie" = [])),
    responses(
        (status = 200, description = "Session revoked and session cookie cleared"),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 500, description = "Session revocation failed", body = ApiError)
    )
)]
fn logout() {}

#[utoipa::path(
    get,
    path = "/users",
    tag = "Users",
    responses((status = 200, description = "Users", body = [UserDTO]))
)]
fn list_users() {}

#[utoipa::path(
    get,
    path = "/users/{id}",
    tag = "Users",
    params(("id" = uuid::Uuid, Path, description = "User ID")),
    responses(
        (status = 200, description = "User found", body = UserDTO),
        (status = 404, description = "User not found", body = ApiError)
    )
)]
fn get_user() {}

#[utoipa::path(
    get,
    path = "/servers",
    tag = "Servers",
    security(("session_cookie" = [])),
    responses(
        (status = 200, description = "Servers the current user belongs to", body = [ServerDTO]),
        (status = 401, description = "Authentication required", body = ApiError)
    )
)]
fn list_servers() {}

#[utoipa::path(
    post,
    path = "/servers",
    tag = "Servers",
    security(("session_cookie" = [])),
    request_body = CreateServerRequest,
    responses(
        (status = 200, description = "Server created; creator becomes owner and member", body = ServerDTO),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 500, description = "Database error", body = ApiError)
    )
)]
fn create_server() {}

#[utoipa::path(
    get,
    path = "/servers/{server_id}",
    tag = "Servers",
    security(("session_cookie" = [])),
    params(("server_id" = uuid::Uuid, Path, description = "Server ID")),
    responses(
        (status = 200, description = "Server details", body = ServerDTO),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller is not a server member", body = ApiError),
        (status = 404, description = "Server not found", body = ApiError)
    )
)]
fn get_server() {}

#[utoipa::path(
    patch,
    path = "/servers/{server_id}",
    tag = "Servers",
    security(("session_cookie" = [])),
    params(("server_id" = uuid::Uuid, Path, description = "Server ID")),
    request_body = UpdateServerRequest,
    responses(
        (status = 200, description = "Server updated", body = ServerDTO),
        (status = 400, description = "No fields supplied", body = ApiError),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Only the owner can update the server", body = ApiError),
        (status = 404, description = "Server not found", body = ApiError)
    )
)]
fn update_server() {}

#[utoipa::path(
    delete,
    path = "/servers/{server_id}",
    tag = "Servers",
    security(("session_cookie" = [])),
    params(("server_id" = uuid::Uuid, Path, description = "Server ID")),
    responses(
        (status = 200, description = "Server and its channels, messages, and memberships deleted"),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Only the owner can delete the server", body = ApiError),
        (status = 404, description = "Server not found", body = ApiError)
    )
)]
fn delete_server() {}

#[utoipa::path(
    get,
    path = "/servers/{server_id}/members",
    tag = "Servers",
    security(("session_cookie" = [])),
    params(("server_id" = Uuid, Path, description = "Server ID")),
    responses(
        (status = 200, description = "Server members", body = [ServerMemberDTO]),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller is not a server member", body = ApiError),
        (status = 404, description = "Server not found", body = ApiError)
    )
)]
fn list_server_members() {}

#[utoipa::path(
    post,
    path = "/servers/{server_id}/members",
    tag = "Servers",
    security(("session_cookie" = [])),
    params(("server_id" = Uuid, Path, description = "Server ID")),
    request_body = AddServerMemberRequest,
    responses(
        (status = 200, description = "User added as a server member", body = ServerMemberDTO),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Only the owner can add members", body = ApiError),
        (status = 404, description = "Server or user not found", body = ApiError),
        (status = 409, description = "User is already a member", body = ApiError)
    )
)]
fn add_server_member() {}

#[utoipa::path(
    delete,
    path = "/servers/{server_id}/members/{target_user_id}",
    tag = "Servers",
    security(("session_cookie" = [])),
    params(
        ("server_id" = uuid::Uuid, Path, description = "Server ID"),
        ("target_user_id" = uuid::Uuid, Path, description = "Member to remove; members may use their own user ID to leave")
    ),
    responses(
        (status = 200, description = "Member removed or left the server"),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller cannot remove this member; server owners cannot leave", body = ApiError),
        (status = 404, description = "Server or membership not found", body = ApiError)
    )
)]
fn remove_server_member() {}

#[utoipa::path(
    get,
    path = "/servers/{server_id}/channels",
    tag = "Channels",
    security(("session_cookie" = [])),
    params(("server_id" = uuid::Uuid, Path, description = "Server ID")),
    responses(
        (status = 200, description = "Channels in the server", body = [ChannelDTO]),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller is not a server member", body = ApiError),
        (status = 404, description = "Server not found", body = ApiError)
    )
)]
fn list_server_channels() {}

#[utoipa::path(
    post,
    path = "/servers/{server_id}/channels",
    tag = "Channels",
    security(("session_cookie" = [])),
    params(("server_id" = uuid::Uuid, Path, description = "Server ID")),
    request_body = CreateServerChannelRequest,
    responses(
        (status = 200, description = "Text or voice channel created", body = ChannelDTO),
        (status = 400, description = "Server channels must have type text or voice", body = ApiError),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Only the owner can create channels", body = ApiError),
        (status = 404, description = "Server not found", body = ApiError)
    )
)]
fn create_server_channel() {}

#[utoipa::path(
    get,
    path = "/servers/{server_id}/channels/{channel_id}",
    tag = "Channels",
    security(("session_cookie" = [])),
    params(
        ("server_id" = uuid::Uuid, Path, description = "Server ID"),
        ("channel_id" = uuid::Uuid, Path, description = "Channel ID")
    ),
    responses(
        (status = 200, description = "Channel details", body = ChannelDTO),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller is not a server member", body = ApiError),
        (status = 404, description = "Server or channel not found", body = ApiError)
    )
)]
fn get_server_channel() {}

#[utoipa::path(
    patch,
    path = "/servers/{server_id}/channels/{channel_id}",
    tag = "Channels",
    security(("session_cookie" = [])),
    params(
        ("server_id" = uuid::Uuid, Path, description = "Server ID"),
        ("channel_id" = uuid::Uuid, Path, description = "Channel ID")
    ),
    request_body = UpdateServerChannelRequest,
    responses(
        (status = 200, description = "Channel updated", body = ChannelDTO),
        (status = 400, description = "No fields supplied", body = ApiError),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Only the owner can update channels", body = ApiError),
        (status = 404, description = "Server or channel not found", body = ApiError)
    )
)]
fn update_server_channel() {}

#[utoipa::path(
    delete,
    path = "/servers/{server_id}/channels/{channel_id}",
    tag = "Channels",
    security(("session_cookie" = [])),
    params(
        ("server_id" = uuid::Uuid, Path, description = "Server ID"),
        ("channel_id" = uuid::Uuid, Path, description = "Channel ID")
    ),
    responses(
        (status = 200, description = "Channel and its messages deleted"),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Only the owner can delete channels", body = ApiError),
        (status = 404, description = "Server or channel not found", body = ApiError)
    )
)]
fn delete_server_channel() {}

#[utoipa::path(
    post,
    path = "/servers/{server_id}/channels/{channel_id}/messages",
    tag = "Messages",
    security(("session_cookie" = [])),
    params(
        ("server_id" = uuid::Uuid, Path, description = "Server ID"),
        ("channel_id" = uuid::Uuid, Path, description = "Channel ID")
    ),
    request_body = CreateMessageRequest,
    responses(
        (status = 200, description = "Message created by the authenticated member", body = MessageDTO),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller is not a server member", body = ApiError),
        (status = 404, description = "Server or channel not found", body = ApiError)
    )
)]
fn create_server_message() {}

#[utoipa::path(
    get,
    path = "/channels",
    tag = "Channels",
    security(("session_cookie" = [])),
    responses(
        (status = 200, description = "Channels accessible to the current user", body = [ChannelDTO]),
        (status = 401, description = "Authentication required", body = ApiError)
    )
)]
fn list_channels() {}

#[utoipa::path(
    post,
    path = "/channels/direct-messages",
    tag = "Channels",
    security(("session_cookie" = [])),
    request_body = CreateDirectMessageRequest,
    responses(
        (status = 200, description = "DM or group DM created; current user is added automatically", body = ChannelDTO),
        (status = 400, description = "Participant list is empty, duplicated, or includes current user", body = ApiError),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 404, description = "A participant user was not found", body = ApiError)
    )
)]
fn create_direct_message() {}

#[utoipa::path(
    get,
    path = "/channels/{channel_id}",
    tag = "Channels",
    security(("session_cookie" = [])),
    params(("channel_id" = Uuid, Path, description = "Channel ID")),
    responses(
        (status = 200, description = "Channel details", body = ChannelDTO),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller cannot access this channel", body = ApiError),
        (status = 404, description = "Channel not found", body = ApiError)
    )
)]
fn get_channel() {}

#[utoipa::path(
    get,
    path = "/channels/{channel_id}/participants",
    tag = "Channels",
    security(("session_cookie" = [])),
    params(("channel_id" = uuid::Uuid, Path, description = "DM channel ID")),
    responses(
        (status = 200, description = "DM participants", body = [ChannelParticipantDTO]),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller is not a participant or this is not a DM", body = ApiError),
        (status = 404, description = "Channel not found", body = ApiError)
    )
)]
fn list_channel_participants() {}

#[utoipa::path(
    post,
    path = "/channels/{channel_id}/participants",
    tag = "Channels",
    security(("session_cookie" = [])),
    params(("channel_id" = uuid::Uuid, Path, description = "Group DM channel ID")),
    request_body = AddChannelParticipantRequest,
    responses(
        (status = 200, description = "Participant added; a direct DM is promoted to a group DM", body = ChannelParticipantDTO),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller is not a DM participant", body = ApiError),
        (status = 404, description = "Channel or user not found", body = ApiError),
        (status = 409, description = "User is already a participant", body = ApiError)
    )
)]
fn add_channel_participant() {}

#[utoipa::path(
    delete,
    path = "/channels/{channel_id}/participants/me",
    tag = "Channels",
    security(("session_cookie" = [])),
    params(("channel_id" = uuid::Uuid, Path, description = "DM channel ID")),
    responses(
        (status = 200, description = "Current user left the DM"),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller is not a DM participant", body = ApiError),
        (status = 404, description = "Channel not found", body = ApiError)
    )
)]
fn leave_channel() {}

#[utoipa::path(
    get,
    path = "/channels/{channel_id}/messages",
    tag = "Messages",
    security(("session_cookie" = [])),
    params(("channel_id" = uuid::Uuid, Path, description = "Channel ID")),
    responses(
        (status = 200, description = "Messages in the channel, oldest first", body = [ChannelMessageDTO]),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller cannot access this channel", body = ApiError),
        (status = 404, description = "Channel not found", body = ApiError)
    )
)]
fn list_channel_messages() {}

#[utoipa::path(
    post,
    path = "/channels/{channel_id}/messages",
    tag = "Messages",
    security(("session_cookie" = [])),
    params(("channel_id" = uuid::Uuid, Path, description = "Channel ID")),
    request_body = CreateChannelMessageRequest,
    responses(
        (status = 200, description = "Message created by the authenticated user", body = ChannelMessageDTO),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller cannot access this channel", body = ApiError),
        (status = 404, description = "Channel not found", body = ApiError)
    )
)]
fn create_channel_message() {}

#[utoipa::path(
    get,
    path = "/channels/{channel_id}/messages/{message_id}",
    tag = "Messages",
    security(("session_cookie" = [])),
    params(
        ("channel_id" = uuid::Uuid, Path, description = "Channel ID"),
        ("message_id" = uuid::Uuid, Path, description = "Message ID")
    ),
    responses(
        (status = 200, description = "Message details", body = ChannelMessageDTO),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller cannot access this channel", body = ApiError),
        (status = 404, description = "Channel or message not found", body = ApiError)
    )
)]
fn get_channel_message() {}

#[utoipa::path(
    patch,
    path = "/channels/{channel_id}/messages/{message_id}",
    tag = "Messages",
    security(("session_cookie" = [])),
    params(
        ("channel_id" = uuid::Uuid, Path, description = "Channel ID"),
        ("message_id" = uuid::Uuid, Path, description = "Message ID")
    ),
    request_body = UpdateChannelMessageRequest,
    responses(
        (status = 200, description = "Message updated by its author", body = ChannelMessageDTO),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Only the message author can edit it", body = ApiError),
        (status = 404, description = "Channel or message not found", body = ApiError)
    )
)]
fn update_channel_message() {}

#[utoipa::path(
    delete,
    path = "/channels/{channel_id}/messages/{message_id}",
    tag = "Messages",
    security(("session_cookie" = [])),
    params(
        ("channel_id" = uuid::Uuid, Path, description = "Channel ID"),
        ("message_id" = uuid::Uuid, Path, description = "Message ID")
    ),
    responses(
        (status = 200, description = "Message deleted by its author or the server owner"),
        (status = 401, description = "Authentication required", body = ApiError),
        (status = 403, description = "Caller cannot delete this message", body = ApiError),
        (status = 404, description = "Channel or message not found", body = ApiError)
    )
)]
fn delete_channel_message() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openapi_documents_every_registered_route() {
        let openapi = ApiDoc::openapi();
        let expected_paths = [
            "/auth/register",
            "/auth/login",
            "/auth/me",
            "/auth/logout",
            "/users",
            "/users/{id}",
            "/servers",
            "/servers/{server_id}",
            "/servers/{server_id}/members",
            "/servers/{server_id}/members/{target_user_id}",
            "/servers/{server_id}/channels",
            "/servers/{server_id}/channels/{channel_id}",
            "/servers/{server_id}/channels/{channel_id}/messages",
            "/channels",
            "/channels/direct-messages",
            "/channels/{channel_id}",
            "/channels/{channel_id}/participants",
            "/channels/{channel_id}/participants/me",
            "/channels/{channel_id}/messages",
            "/channels/{channel_id}/messages/{message_id}",
        ];

        assert_eq!(openapi.paths.paths.len(), expected_paths.len());
        for path in expected_paths {
            assert!(openapi.paths.paths.contains_key(path), "missing {path}");
        }

        let value = serde_json::to_value(openapi).unwrap();
        let paths = value["paths"].as_object().unwrap();
        let operation_count: usize = paths
            .values()
            .map(|item| {
                [
                    "get", "post", "put", "patch", "delete", "options", "head", "trace",
                ]
                .iter()
                .filter(|method| item.get(**method).is_some())
                .count()
            })
            .sum();
        assert_eq!(operation_count, 31);
        assert_eq!(
            value["components"]["securitySchemes"]["session_cookie"]["in"],
            "cookie"
        );
        assert!(value["paths"]["/servers"]["get"]["security"].is_array());
        assert!(value["paths"]["/auth/login"]["post"]["security"].is_null());
    }
}
