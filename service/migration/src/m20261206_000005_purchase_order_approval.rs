use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The IAM approval request that covers a purchase order. IAM's record: a plain
/// UUID with no foreign key. Null until a rule covers the order at submit.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("ALTER TABLE purchase_orders ADD COLUMN approval_id uuid NULL")
            .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("ALTER TABLE purchase_orders DROP COLUMN IF EXISTS approval_id")
            .await?;
        Ok(())
    }
}
