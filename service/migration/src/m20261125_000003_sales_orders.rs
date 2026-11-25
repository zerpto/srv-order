use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Order headers. `customer_id` is another service's record: a plain UUID with no
/// foreign key. A number is unique within a tenant.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE sales_orders (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                customer_id uuid NOT NULL,
                number varchar NOT NULL,
                status varchar NOT NULL CHECK (status IN ('draft', 'confirmed', 'partially_delivered', 'delivered', 'invoiced', 'cancelled')),
                order_date date NOT NULL,
                delivery_date date NULL,
                currency varchar NOT NULL,
                notes text NULL,
                subtotal numeric(19,2) NOT NULL,
                tax_total numeric(19,2) NOT NULL,
                total numeric(19,2) NOT NULL
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE UNIQUE INDEX idx_sales_orders_tenant_number ON sales_orders (tenant_id, number)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_sales_orders_tenant_status ON sales_orders (tenant_id, status)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_sales_orders_tenant_customer_id ON sales_orders (tenant_id, customer_id)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_sales_orders_tenant_created ON sales_orders (tenant_id, created_at, id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS sales_orders")
            .await?;
        Ok(())
    }
}
