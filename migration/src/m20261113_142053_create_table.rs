use sea_orm_migration::{
    prelude::{sea_query::extension::postgres::Type, *},
    schema::*,
    sea_orm::{ConnectionTrait, DbBackend},
};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261113_142053_create_table"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        if _manager.get_connection().get_database_backend() == DbBackend::Postgres {
            _manager
                .create_type(
                    Type::create()
                        .as_enum("channel_type")
                        .values(["text", "voice", "direct_message", "group_direct_message"])
                        .to_owned(),
                )
                .await?;
        }

        _manager
            .create_table(
                Table::create()
                    .table(Users::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Users::Id).uuid().not_null().primary_key())
                    .col(string(Users::Username).not_null())
                    .col(string(Users::Email).not_null())
                    .col(string(Users::PasswordHash).not_null())
                    .col(string(Users::Avatar).null())
                    .col(timestamp_with_time_zone(Users::CreatedAt).not_null())
                    .to_owned(),
            )
            .await?;

        _manager
            .create_index(
                Index::create()
                    .name("idx-user-email")
                    .table(Users::Table)
                    .col(Users::Email)
                    .unique()
                    .to_owned(),
            )
            .await?;
        _manager
            .create_index(
                Index::create()
                    .name("idx-user-username")
                    .table(Users::Table)
                    .col(Users::Username)
                    .unique()
                    .to_owned(),
            )
            .await?;

        _manager
            .create_table(
                Table::create()
                    .table(Sessions::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Sessions::Id).uuid().not_null().primary_key())
                    .col(string(Sessions::TokenHash).not_null())
                    .col(ColumnDef::new(Sessions::UserId).uuid().not_null())
                    .col(timestamp_with_time_zone(Sessions::ExpiresAt).not_null())
                    .col(timestamp_with_time_zone(Sessions::CreatedAt).not_null())
                    .to_owned(),
            )
            .await?;

        _manager
            .create_index(
                Index::create()
                    .name("idx-sessions-token-hash")
                    .table(Sessions::Table)
                    .col(Sessions::TokenHash)
                    .unique()
                    .to_owned(),
            )
            .await?;

        _manager
            .create_table(
                Table::create()
                    .table(Servers::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Servers::Id).uuid().not_null().primary_key())
                    .col(string(Servers::Name).not_null())
                    .col(ColumnDef::new(Servers::OwnerId).uuid().not_null())
                    .col(string(Servers::IconUrl).not_null())
                    .col(timestamp_with_time_zone(Servers::CreatedAt).not_null())
                    .to_owned(),
            )
            .await?;

        _manager
            .create_table(
                Table::create()
                    .table(Channels::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Channels::Id).uuid().not_null().primary_key())
                    .col(string_null(Channels::Name))
                    .col(enumeration(
                        Channels::ChannelType,
                        "channel_type",
                        ["text", "voice", "direct_message", "group_direct_message"],
                    ))
                    .col(integer(Channels::Position).not_null())
                    .col(ColumnDef::new(Channels::ServerId).uuid().null())
                    .col(timestamp_with_time_zone(Channels::CreatedAt).not_null())
                    .to_owned(),
            )
            .await?;

        _manager
            .create_table(
                Table::create()
                    .table(ChannelParticipants::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(ChannelParticipants::Id)
                            .uuid()
                            .not_null()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(ChannelParticipants::ChannelId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ChannelParticipants::UserId)
                            .uuid()
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await?;

        _manager
            .create_index(
                Index::create()
                    .name("idx-channel-participants-channel-user")
                    .table(ChannelParticipants::Table)
                    .col(ChannelParticipants::ChannelId)
                    .col(ChannelParticipants::UserId)
                    .unique()
                    .to_owned(),
            )
            .await?;

        _manager
            .create_table(
                Table::create()
                    .table(Messages::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Messages::Id).uuid().not_null().primary_key())
                    .col(string(Messages::Content).not_null())
                    .col(ColumnDef::new(Messages::AuthorId).uuid().not_null())
                    .col(ColumnDef::new(Messages::ChannelId).uuid().not_null())
                    .col(timestamp_with_time_zone(Messages::CreatedAt).not_null())
                    .col(timestamp_with_time_zone(Messages::EditedAt).not_null())
                    .to_owned(),
            )
            .await?;

        _manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_servers_owner_id")
                    .from(Servers::Table, Servers::OwnerId)
                    .to(Users::Table, Users::Id)
                    .on_delete(ForeignKeyAction::Restrict)
                    .to_owned(),
            )
            .await?;
        _manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_messages_author_id")
                    .from(Messages::Table, Messages::AuthorId)
                    .to(Users::Table, Users::Id)
                    .on_delete(ForeignKeyAction::Restrict)
                    .to_owned(),
            )
            .await?;
        _manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_channels_server_id")
                    .from(Channels::Table, Channels::ServerId)
                    .to(Servers::Table, Servers::Id)
                    .on_delete(ForeignKeyAction::Restrict)
                    .to_owned(),
            )
            .await?;
        _manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_messages_channel_id")
                    .from(Messages::Table, Messages::ChannelId)
                    .to(Channels::Table, Channels::Id)
                    .on_delete(ForeignKeyAction::Restrict)
                    .to_owned(),
            )
            .await?;
        _manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_channel_participants_channel_id")
                    .from(ChannelParticipants::Table, ChannelParticipants::ChannelId)
                    .to(Channels::Table, Channels::Id)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;
        _manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_channel_participants_user_id")
                    .from(ChannelParticipants::Table, ChannelParticipants::UserId)
                    .to(Users::Table, Users::Id)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        _manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_sessions_user_id")
                    .from(Sessions::Table, Sessions::UserId)
                    .to(Users::Table, Users::Id)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        _manager
            .drop_table(Table::drop().table(Messages::Table).if_exists().to_owned())
            .await?;
        _manager
            .drop_table(
                Table::drop()
                    .table(ChannelParticipants::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        _manager
            .drop_table(Table::drop().table(Channels::Table).if_exists().to_owned())
            .await?;
        _manager
            .drop_table(Table::drop().table(Sessions::Table).if_exists().to_owned())
            .await?;
        _manager
            .drop_table(Table::drop().table(Servers::Table).if_exists().to_owned())
            .await?;
        _manager
            .drop_table(Table::drop().table(Users::Table).if_exists().to_owned())
            .await?;

        if _manager.get_connection().get_database_backend() == DbBackend::Postgres {
            _manager
                .drop_type(Type::drop().name("channel_type").to_owned())
                .await?;
        }

        Ok(())
    }
}

#[derive(Iden)]
enum Users {
    Table,
    Id,
    Username,
    Email,
    PasswordHash,
    Avatar,
    CreatedAt,
}

#[derive(Iden)]
enum Sessions {
    Table,
    Id,
    UserId,
    TokenHash,
    ExpiresAt,
    CreatedAt,
}

#[derive(Iden)]
enum Servers {
    Table,
    Id,
    Name,
    OwnerId,
    IconUrl,
    CreatedAt,
}

#[derive(Iden)]
enum Channels {
    Table,
    Id,
    ServerId,
    Name,
    ChannelType,
    Position,
    CreatedAt,
}

#[derive(Iden)]
enum ChannelParticipants {
    Table,
    Id,
    ChannelId,
    UserId,
}

#[derive(Iden)]
enum Messages {
    Table,
    Id,
    AuthorId,
    Content,
    CreatedAt,
    EditedAt,
    ChannelId,
}
