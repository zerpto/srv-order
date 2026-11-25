use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// How much of each order line fulfillment has moved: received on a purchase
/// order, delivered on a sales order. Counted from its posted events, so it
/// starts at zero.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "ALTER TABLE purchase_order_lines ADD COLUMN received_quantity numeric(19,2) NOT NULL DEFAULT 0",
        )
        .await?;
        db.execute_unprepared(
            "ALTER TABLE sales_order_lines ADD COLUMN delivered_quantity numeric(19,2) NOT NULL DEFAULT 0",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "ALTER TABLE purchase_order_lines DROP COLUMN IF EXISTS received_quantity",
        )
        .await?;
        db.execute_unprepared(
            "ALTER TABLE sales_order_lines DROP COLUMN IF EXISTS delivered_quantity",
        )
        .await?;
        Ok(())
    }
}
