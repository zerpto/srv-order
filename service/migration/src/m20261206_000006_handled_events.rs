use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The events this service has consumed, by envelope id. Delivery is
/// at-least-once, so a handler writes the id in the same transaction as its
/// change and ignores an event whose id is already here.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared(
                "CREATE TABLE handled_events (
                    event_id uuid PRIMARY KEY,
                    event_type varchar NOT NULL,
                    handled_at timestamptz NOT NULL DEFAULT now()
                )",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS handled_events")
            .await?;
        Ok(())
    }
}
