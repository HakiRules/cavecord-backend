pub use sea_orm_migration::prelude::*;

mod m20261113_142053_create_table;
mod m20261213_115800_add_server_members;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261113_142053_create_table::Migration),
            Box::new(m20261213_115800_add_server_members::Migration),
        ]
    }
}
