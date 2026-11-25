//! `SeaORM` entity for the `sales_order_lines` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "sales_order_lines")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub sales_order_id: Uuid,
    pub position: i64,
    pub item_id: Option<Uuid>,
    pub account_id: Uuid,
    pub description: String,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub quantity: Decimal,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub unit_price: Decimal,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub line_subtotal: Decimal,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub line_tax: Decimal,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub line_total: Decimal,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub delivered_quantity: Decimal,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub invoiced_quantity: Decimal,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
