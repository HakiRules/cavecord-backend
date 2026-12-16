use axum::Router;
use sea_orm::DatabaseConnection;

use crate::{
    channels::{ChannelRepository, ChannelService},
    servers::{repository::ServerRepository, service::ServerService},
};

pub(crate) mod dto;
mod errors;
mod repository;
mod routes;
mod service;

pub fn routes(db: DatabaseConnection) -> Router {
    let repository = ServerRepository::new(db.clone());
    let channel_service = ChannelService::new(ChannelRepository::new(db));
    let service = ServerService::new(repository, channel_service);

    routes::router(service)
}
