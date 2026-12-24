use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Null until the refresh task loads them for wikis registered earlier.
        manager
            .alter_table(
                Table::alter()
                    .table(Wikis::Table)
                    .add_column_if_not_exists(string_len_null(Wikis::ContentLanguage, 35))
                    .add_column_if_not_exists(boolean_null(Wikis::Rtl))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Wikis::Table)
                    .drop_column(Wikis::ContentLanguage)
                    .drop_column(Wikis::Rtl)
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum Wikis {
    Table,
    ContentLanguage,
    Rtl,
}
