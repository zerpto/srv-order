use std::collections::HashMap;

use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, QueryTrait};

use super::{Column, Entity, Model, Status};
use crate::models::sales_order_lines;

impl Model {
    /// What confirmed and part-delivered orders of the tenant, other than
    /// `except`, still owe of each of `item_ids`.
    pub(super) async fn owed<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        item_ids: Vec<Uuid>,
        except: Uuid,
    ) -> Result<HashMap<Uuid, Decimal>, DbErr> {
        let open = Entity::find()
            .select_only()
            .column(Column::Id)
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.ne(except))
            .filter(Column::Status.is_in([
                Status::Confirmed.as_str(),
                Status::PartiallyDelivered.as_str(),
            ]))
            .into_query();
        let lines = sales_order_lines::Entity::find()
            .filter(sales_order_lines::Column::TenantId.eq(tenant_id))
            .filter(sales_order_lines::Column::ItemId.is_in(item_ids))
            .filter(sales_order_lines::Column::SalesOrderId.in_subquery(open))
            .all(db)
            .await?;
        let mut owed: HashMap<Uuid, Decimal> = HashMap::new();
        for line in lines {
            if let Some(item_id) = line.item_id {
                // What posted deliveries already sent is no longer owed.
                *owed.entry(item_id).or_default() +=
                    (line.quantity - line.delivered_quantity).max(Decimal::ZERO);
            }
        }
        Ok(owed)
    }
}
