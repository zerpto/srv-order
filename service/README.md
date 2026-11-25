# Zerpto order service

The order microservice of Zerpto: orders in both directions: purchase orders (draft, submit, approval, cancel, close, billing from a PO), the purchasing settings (tolerances and GL accounts), and sales orders (draft, confirm, cancel, invoice from an order). Rust on [Loco](https://loco.rs), with
everything shared across services in the `zerpto-core` crate
([`srv.core`](../srv.core), a `path` dependency for now). Agents and
contributors: read [AGENTS.md](AGENTS.md) first.

## REST contract

The API this service implements is specified in
[`contract.openapi/specs/services/order.yaml`](../contract.openapi/specs/services/order.yaml).
The spec is the source of truth: change it first, then the code.

| Endpoint | State |
|---|---|
| `GET`, `POST /v1/purchasing/orders` | Implemented |
| `GET`, `PATCH /v1/purchasing/orders/{id}` | Implemented |
| `POST /v1/purchasing/orders/{id}/submit`, `/cancel`, `/close` | Implemented |
| `GET`, `POST /v1/sales/orders` | Implemented |
| `GET`, `PATCH /v1/sales/orders/{id}` | Implemented |
| `POST /v1/sales/orders/{id}/confirm`, `/cancel` | Implemented |
| `POST /v1/purchasing/orders/{id}/bill` | Not built |
| `GET`, `PATCH /v1/purchasing/settings` | Not built |
| `POST /v1/sales/orders/{id}/invoice` | Not built |

Reading needs `purchasing.read` or `purchasing.manage` (`sales.read` or
`sales.manage`); changing needs the `.manage` key. The create endpoints and the
actions take an `Idempotency-Key`.

What the implemented endpoints do not do yet, because the owner of the data or
the event does not exist (see "Service dependencies"):

- `billed_quantity`, `down_payment_paid` and
  `down_payment_balance` are always `0.00`; `rfq_id` and `quotation_id` are always `null`;
  `receipt_line_id` and `tax_rate_id` are always `null`.
- Approving a purchase order and confirming a sales order record
  `purchase_order.approved` and `sales_order.confirmed` in the outbox, in the
  transaction of the change (`src/events/`).
- The received and delivered statuses follow fulfillment's events (see
  "Fulfillment events"), so until an event is consumed, cancel and close do not
  see the goods yet. `invoiced_quantity` and the status `invoiced` follow
  invoicing's (see "Invoicing events").
- Purchase returns (`purchase_return.posted`) are not consumed, and
  `purchase_order.progress_changed` and `sales_order.progress_changed` are not
  published.
- A pending purchase order cannot be withdrawn from IAM (no contract for it):
  cancelling makes no call, so the approval request stays open there and its
  later decision is ignored. A decision that arrives before the submit commits
  is ignored too (the order is still a draft), which would leave the order
  pending; this needs an approver to act within milliseconds of the request.
- Any `tax_rate_id` is refused as unknown. There are no backorders.

Confirming a sales order asks inventory which items are stocked and how much is
on hand, then, in one transaction holding a per-tenant Postgres advisory lock,
subtracts what other confirmed and part-delivered orders still owe. Two confirms
of a tenant therefore never take the same stock. What posted deliveries already
sent is no longer owed. The stock on hand is read before the lock and the
delivered quantities inside it, so two gaps remain: stock that has left but whose
event is not consumed yet is subtracted twice (a confirm can be refused
wrongly), and a delivery posted and consumed between the two reads can let an
order be promised stock that has already left.

## Approvals

Submitting a draft with lines first asks IAM (`zerpto.iam.v1` `Approvals/RequestApproval`,
outside any transaction, only for an order that can be submitted) whether a rule covers its
total. `NOT_REQUIRED` approves the order at once and records `purchase_order.approved` with
`approval_id` null. `PENDING` stores IAM's `approval_id` and moves the order to
`pending_approval`; nothing is published yet. If IAM cannot answer, submit is `503
iam_unavailable` and the order stays a draft. The call is idempotent in IAM per order, so a
retry never opens a second request.

The decision comes back as the event `zerpto.iam.approval.decided` (stream `IAM`), through the
durable consumer `order-approval-decided` (`src/events/approval_decided.rs`). It is applied in
one transaction that also writes the envelope id to `handled_events`, so a redelivery changes
nothing. Only `document_type: purchase_order` is read. The decision is ignored when the order is
gone, is no longer `pending_approval`, or waits on a different `approval_id`. `approved` moves
the order to `approved`, keeps the `approval_id` and records `purchase_order.approved` with it;
`rejected` returns the order to `draft` and clears the `approval_id` (the reason stays in IAM).
Fields and values it does not know are ignored.

## What fulfillment needs

The contract is `zerpto.order.v1` in `contract.proto`
([`purchase_orders.proto`](../contract.proto/proto/zerpto/order/v1/purchase_orders.proto),
[`sales_orders.proto`](../contract.proto/proto/zerpto/order/v1/sales_orders.proto)).
Reads go over gRPC and results come back as events.

### Served: the gRPC reads

Three rpcs, all read-only, served on `GRPC_PORT` from `src/grpc/purchase_orders/`
and `src/grpc/sales_orders/` (registered in `src/grpc/server.rs`). Each is
scoped by the request's `tenant_id` and takes plain UUIDs. An unknown id, an id
of another tenant, a malformed or prefixed id (or tenant id) is a normal
answer: left out of a batch, or no `sales_order`. More ids than the limit is
`INVALID_ARGUMENT`; a failed query, or a stored status the contract has no
value for, is `INTERNAL`. Quantities and amounts are decimal strings with two
decimals.

| Rpc | Fulfillment uses it for |
|---|---|
| `PurchaseOrders/BatchGetPurchaseOrderLines` (at most 500 ids) | Creating, updating and confirming goods receipts |
| `PurchaseOrders/BatchGetPurchaseOrders` (at most 100 ids) | `include=purchase_orders` on receipts |
| `SalesOrders/GetSalesOrder` | Creating and confirming deliveries |

`billed_quantity` of `BatchGetPurchaseOrders`, and its down payments, are
`0.00` for the same reasons as on `/v1` (see above). `GetSalesOrder` carries no
delivered quantity: the contract has no field for it.

## Fulfillment events

Two durable consumers read fulfillment's stream `FULFILLMENT` (`src/events/subscriptions.rs`;
schemas in `contract.event/events/fulfillment/`):

| Subject | Durable | What order does |
|---|---|---|
| `zerpto.fulfillment.goods_receipt.posted` | `order-goods-receipt-posted` | Adds to `received_quantity`; moves the purchase order to `partially_received` or `received` |
| `zerpto.fulfillment.delivery.posted` | `order-delivery-posted` | Adds to `delivered_quantity`; moves the sales order to `partially_delivered` or `delivered` |

- Only `data.lines` is read, not `movements` (stocked items only). Quantities are per document and add up.
- The envelope id is written to `handled_events` in the transaction that adds the quantities, so a redelivery
  counts nothing. Each order row is locked while it is counted.
- An order or line the tenant does not have, an unreadable line and an unreadable event are logged and dropped.
- The goods have moved, so they are counted whatever the status, but only an open order changes status (as in
  the monolith): a purchase order closed or cancelled before the event arrived stays so, and so does a
  cancelled or invoiced sales order.
- A purchase order is `received`, and a sales order `delivered`, once every line has at least its quantity. A
  sales order whose invoices were counted first goes straight to `invoiced`.
- Cancel is refused once a receipt (`order_has_receipts`) or delivery (`has_deliveries`) is counted; a
  `partially_received` purchase order can be closed, a `received` one cannot.
- They run only with `EVENTS_ENABLED=true`, and a consumer whose stream does not exist when the service
  starts stops until the next restart (`zerpto-core`), so fulfillment must have created `FULFILLMENT` first.

## Invoicing events

Two durable consumers read invoicing's stream `INVOICING` (`src/events/subscriptions.rs`; schemas in
`contract.event/events/invoicing/`):

| Subject | Durable | What order does |
|---|---|---|
| `zerpto.invoicing.ar_invoice.posted` | `order-ar-invoice-posted` | Adds each line's quantity to the `invoiced_quantity` of its `sales_order_line_id` |
| `zerpto.invoicing.ar_invoice.voided` | `order-ar-invoice-voided` | Takes the same quantities back |

- Lines without a `sales_order_line_id` are ignored. So are orders and lines the tenant does not have, unreadable
  lines and unreadable events (logged).
- The envelope id is written to `handled_events`, and the invoice id to `counted_invoices`, in the transaction that
  changes the quantities. An invoice is counted once and taken back once. A void that arrives before its posting
  is remembered, and the posting then counts nothing.
- A confirmed order is `invoiced` once every line is both delivered and invoiced in full, `delivered` once every
  line is delivered, `partially_delivered` once anything is, else `confirmed`; so the order of the two services'
  events does not matter, and a void moves an `invoiced` order back. A draft or cancelled order keeps its status.
  The contract lists the statuses but does not say when `invoiced` is reached; this is the rule of this service.
- A new durable consumer starts at the oldest message of the stream (deliver policy `all`), so invoices posted
  before these consumers existed are counted on their first run, as long as `INVOICING` still holds them
  (`zerpto-core` sets no age or size limit).
- They run only with `EVENTS_ENABLED=true`, and `INVOICING` must exist when the service starts.

## Ports

| What | Port | Setting |
|---|---|---|
| HTTP (REST `/v1`, health probes) | `4009` | `PORT` |
| gRPC (service to service) | `5009` | `GRPC_PORT` |

Every Zerpto service has its own pair, so all of them run side by side: Kong
gateway `4000`, then HTTP `400N` and gRPC `500N` for service number N (see the
table in the monorepo README). Peer services are reached through the
`*_GRPC_URL` variables, which default to the peer's gRPC port.

## Run it

```sh
docker compose up -d                       # Postgres, Redis, NATS
cargo loco start --server-and-worker       # HTTP on :4009, gRPC on :5009
curl localhost:4009/_health                # {"ok":true}
```

Health probes are Loco's built-ins: `/_ping` and `/_health` (the process is up) and
`/_readiness` (also pings Postgres, Redis and the cache; `503` when one is down).
They use Loco's plain `{"ok": bool}` body, not the `/v1` envelope.

Other `cargo loco` commands, such as `cargo loco routes` (lists the mounted
routes), also connect to Postgres when they start, so the database must be up.

Needs `protoc` (`brew install protobuf`). Config is in `config/*.yaml` and every
value comes from an env var, so nothing is hard-coded per machine. Put local values
in a `.env` file (copy `.env.example`); it is read at startup and real environment
variables win over it.

| Variable | Used for |
|---|---|
| `DATABASE_URL` | This service's own Postgres database |
| `JWT_SECRET` | Token check; identical in every service |
| `REDIS_URL` | Queue jobs and (production) the idempotency cache |
| `IAM_GRPC_URL` | The IAM service: permission checks and the tenant's base currency |
| `PARTNER_GRPC_URL` | Partner: vendor and customer checks |
| `ACCOUNTING_GRPC_URL` | Accounting: line account checks |
| `INVENTORY_GRPC_URL` | Inventory: item checks and stock on hand |
| `EVENTS_ENABLED`, `NATS_URL` | Event streaming (off by default in development) |
| `SENTRY_DSN` | Error reporting (off when empty) |
| `WEB_APP_URL` | CORS origin of the web app |

## Service dependencies

The gRPC contracts live in `contract.proto`; peers are reached through the
`*_GRPC_URL` variables (see the Ports table for their defaults). Keep both
tables current when a call is added or removed.

Status: **Wired** means this side makes the call for real (the other side may
not serve it yet, as noted), **Stub** means a placeholder stands in, **Not
built** means neither a contract nor code exists here.

### Services that depend on this service

Who calls or listens to this service, and what they need from it. This service
serves `zerpto.order.v1` (`PurchaseOrders`, `SalesOrders`) next to health.
It records its events (`purchase_order.approved`, `sales_order.confirmed`) in the outbox; `purchase_order.approved` carries the `approval_id` (null when no rule covered the order).

| Service | Communication | What it needs | Status now |
| --- | --- | --- | --- |
| Fulfillment | gRPC `zerpto.order.v1` `PurchaseOrders/BatchGetPurchaseOrderLines` | Goods receipts (`POST`, `PATCH /v1/purchasing/receipts`, `POST .../{id}/confirm`): each PO line's order, status, vendor, item, quantity, line subtotal and currency, to check that the order is `approved` or `partially_received` (`order_not_receivable`, `unknown_po_line`, `over_receipt`) and to cost the goods | Wired: served (`src/grpc/purchase_orders/`), at most 500 ids |
| Fulfillment | gRPC `zerpto.order.v1` `PurchaseOrders/BatchGetPurchaseOrders` | `include=purchase_orders` on receipts: the whole orders with lines and totals | Wired: served (`src/grpc/purchase_orders/`), at most 100 ids; billed and down payment amounts are `0.00` until their events are consumed |
| Fulfillment | gRPC `zerpto.order.v1` `SalesOrders/GetSalesOrder` | Delivery notes (`POST /v1/sales/deliveries` and confirm): the order's status and lines, to check that it is `confirmed` or `partially_delivered` (`unknown_sales_order`, `order_not_confirmed`, `unknown_order_line`, `over_delivery`) | Wired: served (`src/grpc/sales_orders/`); `partially_delivered` follows fulfillment's `delivery.posted` |
| Invoicing | gRPC `zerpto.order.v1` `SalesOrders/GetSalesOrder`, `PurchaseOrders/BatchGetPurchaseOrderLines` | Customer invoices and bills that name order lines: the sales order's status, customer, currency and line prices and accounts; the purchase order line's order, vendor, price and account | Wired: served (`src/grpc/`), called by invoicing's `grpc/peers`. The bill match and the purchasing tolerances of the settings are not built here |
| Invoicing | gRPC or event (not decided) | To tell this service what was billed (`billed_quantity`), including a void | Not built |
| Payment | gRPC `zerpto.order.v1` `PurchaseOrders/BatchGetPurchaseOrders` | Down payments (AP payments with `purchase_order_id`): that the order exists in the tenant and is of the same vendor | Wired: served (`src/grpc/purchase_orders/`), called by payment's `purchase_order_vendors` |
| Quotation | gRPC (no contract yet) | `POST /v1/purchasing/rfqs/{id}/convert`: create a draft purchase order from the awarded quote and learn its id (`rfq_id` on the order) | Not built |
| Quotation | gRPC (no contract yet) | `POST /v1/sales/quotations/{id}/convert`: create a draft sales order from the quotation, keeping its line subtotals, and learn its id (`quotation_id` on the order) | Not built |
| IAM | gRPC `zerpto.iam.v1` `Approvals/RequestApproval` (served by IAM, called from here), and event `zerpto.iam.approval.decided` (IAM publishes, this service consumes) | Approvals (`document_type: purchase_order`): approving moves the order from `pending_approval` to `approved`, rejecting returns it to `draft`; the approval list shows the document number | See the matching row below: Wired on this side |
| _TBD_ (the spec names no consumer) | event `zerpto.order.purchase_order.approved`, `zerpto.order.sales_order.confirmed` | The two events the spec says are emitted | Wired: written to the outbox in the transaction of the change (published when `EVENTS_ENABLED`); no schema in `contract.event` yet, no known consumer |

### Services this service depends on

What this service needs from other services. Every gRPC call fails closed with
`503` when the peer cannot answer, `unimplemented` included, and is made outside
database transactions.

| Affected endpoint | Service needed | Communication | Reason | Status now |
| --- | --- | --- | --- | --- |
| All 13 order endpoints | IAM | gRPC `zerpto.iam.v1` `Authorization/Authorize` (through `zerpto-core`, `IAM_GRPC_URL`) | Permission checks (`purchasing.*`, `sales.*`) | Wired; `srv.iam` does not serve it yet, so every endpoint answers `503` |
| `POST /v1/purchasing/orders`, `POST /v1/sales/orders`; both `PATCH`es when `currency` is sent | IAM | gRPC `zerpto.iam.v1` `Tenants/GetTenant` (`IAM_GRPC_URL`) | The currency must be the tenant's base currency | Wired; the server does not exist yet |
| `POST /v1/purchasing/orders`; `PATCH` when `vendor_id` is sent | Partner | gRPC `zerpto.partner.v1` `Vendors/GetVendor` (`PARTNER_GRPC_URL`) | The vendor exists and is not archived | Wired; the server does not exist yet |
| `POST /v1/sales/orders`; `PATCH` when `customer_id` is sent | Partner | gRPC `zerpto.partner.v1` `Customers/GetCustomer` (`PARTNER_GRPC_URL`) | The customer exists and is not archived | Wired; the server does not exist yet |
| Both creates; both `PATCH`es when `lines` name items; `POST /v1/sales/orders/{id}/confirm` | Inventory | gRPC `zerpto.inventory.v1` `Items/BatchGetItems` (`INVENTORY_GRPC_URL`) | Items exist and are active, their purchase or sales account, and whether they are stocked | Wired; the server does not exist yet |
| `POST /v1/sales/orders/{id}/confirm` (stocked items only) | Inventory | gRPC `zerpto.inventory.v1` `Stock/BatchGetStockOnHand` (`INVENTORY_GRPC_URL`) | `insufficient_stock` | Wired; the server does not exist yet |
| Both creates; both `PATCH`es when `lines` are sent | Accounting | gRPC `zerpto.accounting.v1` `Accounts/BatchGetAccounts` (`ACCOUNTING_GRPC_URL`) | Each line's account (its own or the item's) accepts postings | Wired; the server does not exist yet |
| Federated screens: order forms, lists and pages | Partner | REST through the host's `apiFetch`: `GET /v1/partner/vendors`, `/customers` (list with `q`, one) | Vendor and customer pickers, names, contact, terms and credit limit | Wired in the UI (standalone mock only until `web.app` can load the extension) |
| Federated screens: line pickers and order pages | Inventory | REST through `apiFetch`: `GET /v1/catalog/items` (`q`), `/{id}` (one per item on the order) | Item picker, prices, code and unit | Wired in the UI (standalone mock only until `web.app` can load the extension) |
| Federated screens: line pickers | Accounting | REST through `apiFetch`: `GET /v1/accounting/accounts` | Account picker (first 100) | Wired in the UI (standalone mock only until `web.app` can load the extension) |
| Federated screens: line tax column | Tax | REST through `apiFetch`: the list of active rates (no service or gateway route yet) | Per-line tax rate select | Not built: no call is made; the picker is disabled and marked "Soon", and a saved `tax_rate_id` is sent back unchanged |
| Federated screens: party picker and line hints | Order (own API) | `GET /v1/sales/customer-summaries`, `/v1/purchasing/vendor-summaries`, `/customer-items`, `/vendor-items` | Open orders and last price in the rich options and under each line item | Wired in the UI (standalone mock only) |
| Federated screens: purchase order page | Fulfillment | Navigation to its `create_route` with `?order=<po-id>` (the address comes from IAM's menu) | "Receive goods" | Wired (standalone mock only until `web.app` can load the extension); shown only when the menu has `zerpto.fulfillment.goods-receipts` with a `create_route` and the user holds `zerpto.fulfillment.purchasing.manage` |
| Federated screens: purchase order view and edit pages | Fulfillment | REST through `apiFetch`: `GET /v1/purchasing/receipts?purchase_order_id=` (all pages); links to the menu entry's `route` | The receipts step of the flow bar | Wired (standalone mock only until `web.app` can load the extension); not called without `zerpto.fulfillment.purchasing.read` |
| Federated screens: sales order page | Fulfillment | Navigation to its `create_route` with `?order=<so-id>` (the address comes from IAM's menu) | "Create delivery" | Wired (standalone mock only until `web.app` can load the extension); shown only when the menu has `zerpto.fulfillment.deliveries` with a `create_route` and the user holds `zerpto.fulfillment.sales.manage` |
| Federated screens: sales order view and edit pages | Fulfillment | REST through `apiFetch`: `GET /v1/sales/deliveries?sales_order_id=` (all pages); links to the menu entry's `route` | The deliveries step of the flow bar | Wired (standalone mock only until `web.app` can load the extension); not called without `zerpto.fulfillment.sales.read` |
| Federated screens: purchase and sales order pages | IAM | REST through `apiFetch`: `GET /v1/iam/menu` | Where fulfillment's and invoicing's pages are | Wired in the UI (standalone mock only until `web.app` can load the extension) |
| Federated screens: purchase order page | Invoicing | Navigation to its `create_route` with `?order=<po-id>` (the address comes from IAM's menu) | "Create bill" | Wired (standalone mock only until `web.app` can load the extension); invoicing's form does not read `?order` yet. Shown only when the menu has `zerpto.invoicing.bills` with a `create_route`, the user holds `zerpto.invoicing.ap.manage` and `zerpto.fulfillment.purchasing.read`, and a posted receipt line is on no bill |
| Federated screens: purchase order view and edit pages | Invoicing | REST through `apiFetch`: `GET /v1/ap/invoices?purchase_order_id=&vendor_id=` (all pages, at most 20); links to the menu entry's `route` | The bill step of the flow bar | Wired (standalone mock only until `web.app` can load the extension); bills are also matched on the client by their receipt lines; not called without `zerpto.invoicing.ap.read` and `zerpto.fulfillment.purchasing.read` |
| Federated screens: sales order page | Invoicing | Navigation to its `create_route` with `?order=<so-id>` (the address comes from IAM's menu) | "Create invoice" | Wired (standalone mock only until `web.app` can load the extension); invoicing's form does not read `?order` yet. Shown only when the menu has `zerpto.invoicing.invoices` with a `create_route`, the user holds `zerpto.invoicing.ar.manage`, and a line is delivered beyond what is invoiced |
| Federated screens: sales order view and edit pages | Invoicing | REST through `apiFetch`: `GET /v1/ar/invoices?sales_order_id=&customer_id=` (all pages, at most 20); links to the menu entry's `route` | The invoice step of the flow bar | Wired (standalone mock only until `web.app` can load the extension); invoices are also matched on the client by their lines; not called without `zerpto.invoicing.ar.read` |
| Federated screens: purchase order view and edit pages | Payment | REST through `apiFetch`: `GET /v1/ap/payments?vendor_id=&status=posted` (all pages, at most 20), kept when allocated to one of the order's bills or a down payment of the order (`purchase_order_id`); links to `/payment/ap/{id}` | The payment step of the flow bar | Wired (standalone mock only until `web.app` can load the extension); not called without `zerpto.payment.ap.read`; the step also needs the bills (`zerpto.invoicing.ap.read`, `zerpto.fulfillment.purchasing.read`) |
| Federated screens: sales order view and edit pages | Payment | REST through `apiFetch`: `GET /v1/ar/payments?customer_id=` (all pages, at most 20), kept when allocated to one of the order's invoices; links to `/payment/ar/{id}` | The payment step of the flow bar | Wired (standalone mock only until `web.app` can load the extension); not called without `zerpto.payment.ar.read`, `zerpto.invoicing.ar.read` and a posted invoice on the order |
| Every purchase order response; `cancel`, `close` | Fulfillment | Event `zerpto.fulfillment.goods_receipt.posted` (JSON over NATS, stream `FULFILLMENT`, durable consumer `order-goods-receipt-posted`), idempotent on the envelope id (`handled_events`) | `received_quantity`; the statuses `partially_received` and `received`, which block cancel (`order_has_receipts`); `partially_received` allows close | Wired; needs `EVENTS_ENABLED` and the `FULFILLMENT` stream to exist at startup |
| Every purchase order response | Fulfillment | Event `zerpto.fulfillment.purchase_return.posted` (schema in `contract.event`) | A return reduces `received_quantity` | Not built: no consumer |
| Every sales order response; `cancel`, `confirm` | Fulfillment | Event `zerpto.fulfillment.delivery.posted` (JSON over NATS, stream `FULFILLMENT`, durable consumer `order-delivery-posted`), idempotent on the envelope id (`handled_events`) | `delivered_quantity` (also reduces what open orders still owe at confirm); the delivery statuses, which block cancel (`has_deliveries`) | Wired; needs `EVENTS_ENABLED` and the `FULFILLMENT` stream to exist at startup |
| Every sales order response | Invoicing | Events `zerpto.invoicing.ar_invoice.posted` and `.voided` (JSON over NATS, stream `INVOICING`, durable consumers `order-ar-invoice-posted` and `order-ar-invoice-voided`), idempotent on the envelope id (`handled_events`) and the invoice id (`counted_invoices`) | `invoiced_quantity`; the status `invoiced`, which blocks cancel (`has_deliveries`) | Wired; needs `EVENTS_ENABLED` and the `INVOICING` stream to exist at startup |
| Every purchase order response | Invoicing | Event `zerpto.invoicing.ap_invoice.posted` and `.voided` (schemas in `contract.event`) | `billed_quantity` | Not built: zero |
| Every purchase order response | Payment | gRPC or event (not decided) | `down_payment_paid`, `down_payment_balance` | Not built: zero |
| `POST /v1/purchasing/orders/{id}/submit` | IAM | gRPC `zerpto.iam.v1` `Approvals/RequestApproval` (`IAM_GRPC_URL`) | Whether an approval rule covers the order's total; opens the request and gives `approval_id`. `503 iam_unavailable` when IAM cannot answer | Wired; `srv.iam` is being built, until it serves it submit answers `503` |
| Purchase order responses (`status`, `approval_id`) | IAM | Event `zerpto.iam.approval.decided` (JSON over NATS, stream `IAM`, durable consumer `order-approval-decided`), idempotent on the envelope id (`handled_events`) | The approver's decision: `approved` or `rejected` moves a `pending_approval` order on; also publishes `purchase_order.approved` | Wired; consumer registered in `src/events/subscriptions.rs`, needs `EVENTS_ENABLED` and the `IAM` stream to exist |
| Purchase order responses | Quotation | gRPC (not decided) | `rfq_id` | Not built: `null` |
| Sales order responses | Quotation | gRPC (not decided) | `quotation_id` | Not built: `null` |
| Both creates and `PATCH`es, when a line has `tax_rate_id` | Tax | gRPC (no contract yet) | Tax rates and line tax | Not built: any `tax_rate_id` is refused, tax is zero |

## The HTTP layer

Every endpoint lives under `src/http/<version>/` in three folders, and the
pieces they use come from `zerpto_core::http`:

```
src/http/v1/
  requests/     what the client sends, with validate()
  response/     what the service returns (DTOs)
  controllers/  handlers: parse, call a model method, render
  routing.rs    which handler answers which path
```

Adding an endpoint, for example `POST /v1/widgets` (names are illustrative):

**1. Response** (`response/widgets.rs`). DTOs derive `TS` for TypeScript
bindings, and ids leave the service in their prefixed form.

```rust
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::models::widgets;

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Widget {
    pub id: String,
    pub name: String,
}

impl From<&widgets::Model> for Widget {
    fn from(widget: &widgets::Model) -> Self {
        Self { id: ApiIds::new(widgets::PREFIX).encode(&widget.id), name: widget.name.clone() }
    }
}
```

**2. Request** (`requests/widgets.rs`). Rules go on the fields with the
`validator` crate, and `ValidatedJson` checks them before the handler runs.
Shared rules (`name`, `code`, `amount`, `tax_id`, `date`) are in
`zerpto_core::validation::rules`; a rule that spans fields is one struct-level
`schema` rule (for example `rules::date_range`). `into_domain()` then trims and
parses the checked body into the value the model takes.

```rust
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateWidgetRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    pub name: String,
}

impl CreateWidgetRequest {
    #[must_use]
    pub fn into_domain(self) -> String {
        self.name.trim().to_string()
    }
}
```

A failed rule never reaches the handler. The client gets a `422` with every
problem listed (see "What the client sees"). Rules that need the database, such
as uniqueness, belong on the model and return a `409`.

**3. Controller** (`controllers/widgets.rs`). Keep it thin: check who is calling,
take the checked body, call the model, render with `json(status, data, meta)`.

```rust
use axum::{extract::State, http::StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::EmptyMeta, ids::ApiIds, problem::ApiResult,
        session::CurrentSession,
    },
    validation::ValidatedJson,
};

use crate::{http::v1::{requests::widgets::CreateWidgetRequest, response::widgets::Widget}, models::widgets};

#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    ValidatedJson(body): ValidatedJson<CreateWidgetRequest>,
) -> ApiResult {
    // Asks the IAM service, every time; 403 if not allowed.
    session.require_any(&ctx, &["widgets.manage"]).await?;
    // `ten` is the tenant prefix; keep it in a const of this service.
    let tenant_id = ApiIds::new("ten").require(session.require_tenant()?)?;

    let widget = widgets::Model::create(&ctx.db, tenant_id, body.into_domain()).await?;
    Ok(json(StatusCode::CREATED, Widget::from(&widget), EmptyMeta::default()))
}
```

**4. Route** (`routing.rs`). A route group has one prefix, so add one `Routes`
per controller to the returned list. Keep the `with_request_id` layer so errors
quote the request id.

```rust
Routes::new()
    .prefix("/v1/widgets")
    .add("/", post(widgets::create))
    .layer(from_fn(with_request_id)),
```

Declare each new file in its folder's `mod.rs`; a handler that is not routed
returns 404.

### What the client sees

Success is always `{ "data": ..., "meta": {...} }`. Errors are always
`{ "error": { "message", "request_id" } }`, plus `details` (a list of
`{field, message}`) on a failed validation (`422`); there is no `code` or
`field`, so clients go by the HTTP status. Build errors with `Problem::bad_request`, `unauthorized`, `forbidden`,
`not_found`, `conflict` or `unprocessable`. Any other error (a database failure,
for instance) becomes a generic `500 internal_error`, is logged and goes to
Sentry with the request id.

### Lists and paging

```rust
Query(paging): Query<Paging>,     // ?page=2&per_page=25 (default 25, max 100)
uri: Uri,
// ...
let page = widgets::Model::list(&ctx.db, tenant_id, &paging.resolve()?).await?;
Ok(json(
    StatusCode::OK,
    page.page.iter().map(Widget::from).collect::<Vec<_>>(),
    PageListMeta { pagination: PagePagination::new(&page.meta, &uri) },
))
```

For long or fast-changing lists use `CursorPaging` (`?limit=&cursor=`) and
`CursorListMeta` instead. `meta.pagination` carries `self`, `first`, `prev`,
`next` and `last` links.

### Ids

Inside the service, an id is a plain UUIDv7. Over HTTP it is prefixed:
`wdg-0191a3c2-...`. Encode with `ApiIds::new(PREFIX).encode(&id)`, decode with
`ApiIds::new(PREFIX).require(text)?` (a wrong prefix or a malformed id is a `404`).
This service defines its own prefixes (`zerpto-core` registers none) in
`src/http/id_kind.rs`, with the references it reads and writes: `po`, `pol`,
`so` and `sol` are its own; `ten`, `vnd`, `cus`, `itm`, `acc`, `tax` and `quo`
belong to other services. Each prefix is unique across all services.

### Other helpers

- **Create endpoints that must not run twice:** `idempotency::IdempotencyKey`
  (`from_headers`, `recall`, `remember`) (the `Idempotency-Key` header, kept 24 hours).
- **PATCH bodies:** `Nullable<T>` tells a missing field from `null` from a value.
- **Query-string dates and timestamps:** `filters::QueryParam::new(value, name, code).timestamp()` / `.date()`.
- **Money and quantity:** strings, never floats; see `helpers::{format_amount,
  format_price, format_quantity, parse_amount}`.

### Testing an endpoint

Request tests boot the app against the test Postgres (`config/test.yaml`, which
recreates the database on each run). See `tests/requests/health.rs`, which checks the built-in probes:

```rust
request::<App, _, _>(|request, _ctx| async move {
    let response = request.get("/_health").await;
    assert_eq!(response.status_code(), 200);
}).await;
```

Endpoints that need a signed-in caller need a token signed with the test
`JWT_SECRET` (`tests/requests/support/token_for.rs`), and stand-ins for IAM and
the peers, since permission and record checks call them over gRPC.
`tests/requests/support/stubs.rs` serves them on port `18790`, which
`config/test.yaml` points at.

## More

- [AGENTS.md](AGENTS.md): architecture, rules and every building block (events,
  queue jobs, scheduler, relay, Sentry).
- [Loco documentation](https://loco.rs/docs/)
