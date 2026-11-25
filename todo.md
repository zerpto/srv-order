# Order: what the design has and the contracts do not serve yet

This file records the gap between the **design** and what the **contracts** give the screens in `federation/`.

- Design: `web.app/src/components/dummy/`, routes `/dummy/po/` and `/dummy/sales/orders/`.
- Contracts: `contract.openapi/specs/services/order.yaml`, `contract.proto`, `contract.event`.

Nothing in the gap is built or faked. Each item is either skipped, or shown disabled with a "Soon" badge (see
[Soon in the UI](#soon-in-the-ui)).

This file only describes changes; it applies none. "Owner" is who has to act.

## Contents

1. [API](#api): 12 items
2. [gRPC](#grpc): 1 item
3. [Events](#events): 2 items
4. [Soon in the UI](#soon-in-the-ui): what is shown disabled, what is skipped, ideas for `@zerpto/ui`
5. [Needs from other services](#needs-from-other-services)
6. [Open questions](#open-questions): 4 decisions to make

---

## API

Status of each item:

- **New**: the endpoint does not exist yet.
- **Enhance**: the endpoint exists; its request or response needs a change.

| #   | Endpoint affected                                                                       | Status                         |
| --- | --------------------------------------------------------------------------------------- | ------------------------------ |
| A1  | `GET/POST/DELETE /v1/purchasing/orders/{id}/attachments` and the sales twin             | New                            |
| A2  | `POST/PATCH` of purchase and sales orders (`quotation_id` / `rfq_id`) + a quote list    | Enhance + New (quotation)      |
| A3  | `PurchaseOrder` and `SalesOrder` schemas (delivery and commercial fields)               | Enhance                        |
| A4  | `GET /v1/purchasing/orders`, `GET /v1/sales/orders` (`q`, `meta.counts`)                | Enhance                        |
| A5  | `GET /v1/purchasing/approval-check`                                                     | New (IAM rules read via order) |
| A6  | `tax_rate_id` on order lines + the unit of `TaxRate.rate`                               | Enhance (order, tax)           |
| A7  | `GET /v1/sales/orders/{id}/credit-check`                                                | New                            |
| A8  | Error body (`code` such as `credit_limit_exceeded`)                                     | Enhance (common errors)        |
| A9  | `GET /v1/purchasing/orders[/{id}]`, `GET /v1/sales/orders[/{id}]` (created/approved by) | Enhance                        |
| A10 | `GET /v1/purchasing/orders`, `GET /v1/sales/orders` (more `sort` values)                | Enhance                        |
| A11 | Both order lists and details (paid, open, next due)                                     | Enhance (order, invoicing)     |
| A12 | `GET /v1/purchasing/orders/{id}/pdf` and the sales twin                                 | New                            |

### A1. Files on an order

- **Endpoint:** `/v1/purchasing/orders/{id}/attachments` and `/v1/sales/orders/{id}/attachments`. **New**.
- **Calls:** `GET/POST/DELETE`, with a `kind` on every file.
- **Why:** the form's shelf and the "files" card of the view page.
  - Purchase order kinds: order confirmation, approval memo (required to submit), specification, contract, other.
  - Sales order kinds: customer PO, signed quotation, other.
- **Owner:** order service + `contract.openapi`. File storage itself is gRPC in relay.

### A2. Quotation on a new order

- **Endpoint:** `POST /v1/purchasing/orders` and `POST /v1/sales/orders`. **Enhance**: accept `rfq_id` / `quotation_id` in
  `PurchaseOrderInput` and `SalesOrderInput`. A quotation list to pick from is **New** (quotation service).
- **Today:** the id is only read, and it is always null.
- **Why:** the second field of the form, and the Quotation step of the flow bar.
- **Owner:** order service + quotation service.

### A3. Delivery and commercial fields

- **Endpoint:** the `PurchaseOrder` and `SalesOrder` schemas and their inputs. **Enhance**.
- **Fields:** ship-to warehouse, attention, delivery terms, payment terms, requested by (and the sales twins:
  salesperson, customer reference, delivery address).
- **Why:** the dummy side panel shows them. None is in the order schemas.
- **Owner:** order service + `contract.openapi`.

### A4. Search and counts on the lists

- **Endpoint:** `GET /v1/purchasing/orders` and `GET /v1/sales/orders`. **Enhance**.
- **Calls:**
  - `q` (number, party name, note, item).
  - `meta.counts` per status, e.g. `{ all, draft, open, closed }`. Next-step tabs would also need `?next_step=`.
- **Why:** the search box only searches the loaded rows, and the filter tabs show no counts.
- **Owner:** order service.

### A5. Approval figure

- **Endpoint:** e.g. `GET /v1/purchasing/approval-check?total=&currency=`. **New**.
- **Returns:** whether the total needs approval, and who approves.
- **Why:** "Approval needed above limits" on the purchase order form.
- **Owner:** IAM (it owns the rules), reached through order.

### A6. Tax rate on a line

- **Endpoint:** the line of `POST/PATCH` orders. **Enhance**.
- **Today:** there is no tax service and no gateway route for `/v1/tax-rates`, so the screens do not call it. The line's
  tax picker is shown disabled as "Soon" until a tax service exists; a `tax_rate_id` already on a line is sent back
  unchanged on save. `tax_rate_id` is in the contract, but the service refuses every id. The unit of `TaxRate.rate`
  (percent or fraction) is not stated either, so the form shows no tax estimate.
- **Owner:** order service, tax.

### A7. Credit check before confirming

- **Endpoint:** `GET /v1/sales/orders/{id}/credit-check` returning limit, used and this order. **New**.
- **Why:** the form can only warn from confirmed, uninvoiced orders. The server decides at confirm (`409`).
- **Owner:** order service.

### A8. Machine code on errors

- **Endpoint:** the error body. **Enhance**: add `code` (`credit_limit_exceeded` and others).
- **Why:** the "confirm anyway" offer matches the word "credit" in the message today.
- **Owner:** `contract.openapi` common errors.

### A9. Created by, approved by

- **Endpoint:** list and detail of both orders. **Enhance**: add `created_by` and `approved_by`.
- **Why:** the dummy list columns and the activity card name a person.
- **Owner:** order service + `contract.openapi`.

### A10. More sort values

- **Endpoint:** `GET /v1/purchasing/orders` and `GET /v1/sales/orders`. **Enhance**.
- **Add:** sort by expected date, total and party name.
- **Why:** the list columns sort by header; only the supported values can be offered.
- **Owner:** order service.

### A11. Paid, open and next due on an order

- **Endpoint:** both lists and both details. **Enhance**: a `payment_summary` on each order.
- **Why:** the Paid, Open and Next due figures.
- **Today:** no payment list served today filters by sales order; the vendor payment list filters by
  `purchase_order_id` (down payments only, not payments of the order's bills). The payment step of the flow bar reads all
  of the party's payments and keeps those allocated to the order's invoices or bills, and the order's down payments.
- **Owner:** order service and invoicing.

### A12. Download PDF

- **Endpoint:** `GET /v1/purchasing/orders/{id}/pdf` and `GET /v1/sales/orders/{id}/pdf`. **New**.
- **Why:** the "Download PDF" button of the view page. Print uses the browser meanwhile.
- **Owner:** order service + `contract.openapi`.

---

## gRPC

### G1. Nothing needed by the screens

The screens use REST. Invoiced quantities follow invoicing's events; billed and down-payment quantities are not fed yet. Until they are,
those fields stay `0.00` (see `service/README.md`). `SalesOrderLine` of `zerpto.order.v1` has no
`delivered_quantity`; a caller that needs it needs that field added.

---

## Events

### E1. Events the order service publishes

`zerpto.order.purchase_order.approved` and `zerpto.order.sales_order.confirmed` have schemas in `contract.event` now.
What is open is on the consumer side: other services need them for their own flow bars.

- **Owner:** the consuming services.

### E2. Events the order service has to consume

Bill events must reach the order, or the billed progress bar stays at 0%. Posted and voided customer invoices, posted goods receipts and
deliveries are consumed.

- **From fulfillment:** purchase returns (`purchase_return.posted`).
- **From invoicing:** bill posted and voided (`ap_invoice.posted`, `ap_invoice.voided`).
- **From payment:** down payments.
- **Owner:** order service, then each producer.

---

## Soon in the UI

### How it is shown

A small "Soon" badge (`Segera`) from `federation/remote/components/soon.tsx`:

- `SoonFigure`: a header figure with "—".
- `SoonCard`: a card with heading, badge and a one-line note.
- `soonStage`: a flow-bar step that is shown but not reachable.

Texts are in `messages.ts` under `soon`. Shown on the view and form pages of both orders.

### What is shown as "Soon"

| Item                          | Where                               | Why not live                       | Unblocked by                       |
| ----------------------------- | ----------------------------------- | ---------------------------------- | ---------------------------------- |
| Flow step Quotation           | flow bar of the view and edit pages | Other service; no route agreement  | Agreed routes (see proposal below) |
| Quotation picker              | new form                            | A2                                 | Quotation service + order input    |
| Tax rate picker on a line     | new and edit forms                  | No tax service (A6)                | Tax service + order input          |
| Approval figure               | purchase order form                 | A5                                 | IAM rules read                     |
| Files card                    | forms and view pages                | A1                                 | Attachment endpoints               |
| Activity card                 | view pages                          | No audit service                   | Audit service                      |

"Receive goods" and "Create delivery" are live: they open the `create_route` of fulfillment's menu entry
(`GET /v1/iam/menu`) with `?order=<id>`. The receipts and deliveries steps of the flow bar are live too, with
fulfillment's documents and the entry's `route`.

"Create bill" and "Create invoice", and the bill and invoice steps, are live the same way, with invoicing's menu
entries. Still missing on invoicing's side: its new bill and new invoice forms and its lists do not read `?order=<id>`
(the invoice form takes `?source=so-…` or `?delivery=`, the bill form `?receipt=`), so the buttons open an empty form
and "see all" shows every document. Bill lines carry no purchase order id, so the order page matches them through the
order's goods receipts, and the bill step needs fulfillment's `purchasing.read` as well.

**Proposed "new from source" addresses** (flat, with a query):

- Order: `/order/purchasing/new?quotation=<id>`, `/order/sales/new?quotation=<id>`.
- Other services: `/fulfillment/receipts/new?order=<id>`, `/fulfillment/deliveries/new?order=<id>`,
  `/invoicing/bills/new?order=<id>`, `/invoicing/invoices/new?order=<id>`.

The new form does not read `?quotation` yet.

### What is skipped (not shown, because leaving it out does not confuse)

- Outstanding, overdue and credit-left figures in the rich party options (invoicing's data).
- Stock on hand under a line (inventory stock is not read here).
- Ship-to and terms fields (A3).
- The "approval memo required to submit" rule (no files, A1).
- Counts on the filter tabs (A4).
- The purchasing settings screen (`/v1/purchasing/settings`; no route in the manifest).

### Candidates for `@zerpto/ui`

Not edited here. Report to the web.ui owner.

1. `FlowStage` **soon flag**, so a step can be shown but not reachable.
2. `RichPicker` **server search**. It loads the first 100 active parties today; a prop that calls the partner list with
   `q` would fix it.
3. `SegmentedControl` option **`disabled`**.
4. A shared **`SoonBadge`** and disabled-with-badge button, so every extension marks an unavailable feature the same way.
5. `DocFooter` option to **omit the notes column** and to **keep line breaks** in a note.

---

## Needs from other services

Describe only; none of this is applied here.

- **partner:** nothing missing. A vendor's `credit_limit` may be absent (customers have it).
- **invoicing:**
  - Per-customer outstanding, overdue and unpaid, for the rich options and the credit warning.
  - `?order=<id>` on the new bill and new invoice forms and on both lists.
  - `purchase_order_id` on `ApInvoice` lines, so a bill can be matched to an order without reading its receipts.
  - `POST /v1/purchasing/orders/{id}/bill` is in the order contract and not built here; "Create bill" opens invoicing's
    page instead.
- **payment:** payments listed by the order of the invoices or bills they paid (`?sales_order_id=`; `?purchase_order_id=`
  matches down payments only).
- **quotation:** a list for the picker, and `?quotation=` handling.
- **tax:** state whether `rate` is a percent.
- **inventory:** items by ids in one call (`GET /v1/catalog/items?ids=`). Item code and unit cost one request per item.
- **iam:**
  - Add `zerpto.order.credit-limits.override` to the manifest permissions. The form reads it; it is not in
    `manifest.yaml`.
  - Approvals filtered by `document_id`, for "requested by" and "approved by".
- **audit:** `GET /v1/audit/activities?subject_id=po-…|so-…` for the Activity card.
- **web.ui:** see the candidates above.

---

## Open questions

Each has a recommendation.

1. **Progress bars use the order's own `received_quantity`** and the like. Received and delivered follow
   fulfillment's events and invoiced follows invoicing's; billed is `0.00` until the bill events are consumed,
   even where the flow bar already lists the bills.
   Recommended: keep.
2. **Unit price decimals.** The field takes 0 decimals for IDR, JPY, KRW and VND, and 2 elsewhere; a loaded price with
   cents shows rounded.
   Recommended: take the places from the currency list of reference-data.
3. **A credit refusal on confirm after save** leaves the order a draft; the user confirms again from its page with
   "Confirm anyway".
   Recommended: keep.
4. **Permission for the credit override** is read as `zerpto.order.credit-limits.override`.
   Recommended: declare it in the manifest.
