#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;

mod m20261125_000001_purchase_orders;
mod m20261125_000002_purchase_order_lines;
mod m20261125_000003_sales_orders;
mod m20261125_000004_sales_order_lines;
mod m20261206_000005_purchase_order_approval;
mod m20261206_000006_handled_events;
mod m20261213_000007_fulfilled_quantities;
mod m20261214_000008_invoiced_quantities;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            // Core migrations first (the transactional outbox).
            Box::new(zerpto_core::events::outbox::Migration),
            Box::new(m20261125_000001_purchase_orders::Migration),
            Box::new(m20261125_000002_purchase_order_lines::Migration),
            Box::new(m20261125_000003_sales_orders::Migration),
            Box::new(m20261125_000004_sales_order_lines::Migration),
            Box::new(m20261206_000005_purchase_order_approval::Migration),
            Box::new(m20261206_000006_handled_events::Migration),
            Box::new(m20261213_000007_fulfilled_quantities::Migration),
            Box::new(m20261214_000008_invoiced_quantities::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
