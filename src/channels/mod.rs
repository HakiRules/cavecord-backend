use axum::Router;
use sea_orm::DatabaseConnection;

pub(crate) mod dto;
mod errors;
mod repository;
mod routes;
mod service;

pub(crate) use dto::{ChannelDTO, CreateServerChannelRequest, UpdateServerChannelRequest};
pub(crate) use errors::ChannelError;
pub(crate) use repository::ChannelRepository;
pub(crate) use service::ChannelService;

pub fn routes(db: DatabaseConnection) -> Router {
    let repository = ChannelRepository::new(db);
    let service = ChannelService::new(repository);

    routes::router(service)
}
