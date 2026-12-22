use sea_orm_migration::prelude::*;

mod m20260908_000001_create_projects;
mod m20261001_000002_create_jobs;
mod m20261005_000003_create_saved_rules;
mod m20261005_000004_create_wikis;
mod m20261006_000005_create_user_preferences;
mod m20261024_000006_add_last_wiki_to_user_preferences;
mod m20261102_075649_in_use_template;
mod m20261124_000008_remove_review_statuses;
mod m20261222_000009_add_wiki_direction;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260908_000001_create_projects::Migration),
            Box::new(m20261001_000002_create_jobs::Migration),
            Box::new(m20261005_000003_create_saved_rules::Migration),
            Box::new(m20261005_000004_create_wikis::Migration),
            Box::new(m20261006_000005_create_user_preferences::Migration),
            Box::new(m20261024_000006_add_last_wiki_to_user_preferences::Migration),
            Box::new(m20261102_075649_in_use_template::Migration),
            Box::new(m20261124_000008_remove_review_statuses::Migration),
            Box::new(m20261222_000009_add_wiki_direction::Migration),
        ]
    }
}
