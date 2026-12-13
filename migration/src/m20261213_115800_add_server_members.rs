use sea_orm_migration::{prelude::*, schema::*, sea_orm::ConnectionTrait};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261213_115800_add_server_members"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(ServerMembers::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(ServerMembers::Id)
                            .uuid()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(ServerMembers::ServerId).uuid().not_null())
                    .col(ColumnDef::new(ServerMembers::UserId).uuid().not_null())
                    .col(timestamp_with_time_zone(ServerMembers::JoinedAt).not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx-server-members-server-user")
                    .table(ServerMembers::Table)
                    .col(ServerMembers::ServerId)
                    .col(ServerMembers::UserId)
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_server_members_server_id")
                    .from(ServerMembers::Table, ServerMembers::ServerId)
                    .to(Servers::Table, Servers::Id)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_server_members_user_id")
                    .from(ServerMembers::Table, ServerMembers::UserId)
                    .to(Users::Table, Users::Id)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        manager
            .get_connection()
            .execute_unprepared(
                "INSERT INTO server_members (id, server_id, user_id, joined_at) \
                 SELECT gen_random_uuid(), id, owner_id, created_at FROM servers",
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(
                Table::drop()
                    .table(ServerMembers::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await
    }
}

#[derive(Iden)]
enum ServerMembers {
    Table,
    Id,
    ServerId,
    UserId,
    JoinedAt,
}

#[derive(Iden)]
enum Servers {
    Table,
    Id,
}

#[derive(Iden)]
enum Users {
    Table,
    Id,
}
