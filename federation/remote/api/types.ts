/**
 * The wire shapes of `contract.openapi/specs/services/order.yaml` and the schemas it uses
 * (snake_case, as the API sends them). Written by hand because `@zerpto/sdk` is not regenerated
 * for order yet: replace this file and `client.ts` with the SDK once it is.
 */

/** The two kinds of order, named as in the path: `/v1/purchasing/orders`, `/v1/sales/orders`. */
export type OrderKind = "purchasing" | "sales";

export const PURCHASE_STATUSES = [
  "draft",
  "pending_approval",
  "approved",
  "partially_received",
  "received",
  "closed",
  "cancelled",
] as const;
export const SALES_STATUSES = [
  "draft",
  "confirmed",
  "partially_delivered",
  "delivered",
  "invoiced",
  "cancelled",
] as const;
export type PurchaseStatus = (typeof PURCHASE_STATUSES)[number];
export type SalesStatus = (typeof SALES_STATUSES)[number];
export type OrderStatus = PurchaseStatus | SalesStatus;

/** Decimal string such as `"52000.00"`. Never a number. */
export type Decimal = string;

type LineBase = {
  id: string;
  item_id: string | null;
  description: string;
  quantity: Decimal;
  unit_price: Decimal;
  tax_rate_id: string | null;
  account_id: string;
  line_subtotal: Decimal;
  line_tax: Decimal;
  line_total: Decimal;
};

export type PurchaseOrderLine = LineBase & {
  received_quantity: Decimal;
  billed_quantity: Decimal;
};
export type SalesOrderLine = LineBase & {
  delivered_quantity: Decimal;
  invoiced_quantity: Decimal;
};

type OrderBase = {
  id: string;
  number: string;
  order_date: string;
  currency: string;
  notes: string | null;
  subtotal: Decimal;
  tax_total: Decimal;
  total: Decimal;
  created_at: string;
  updated_at: string;
};

/** `PurchaseOrder` of the shared schemas. */
export type PurchaseOrder = OrderBase & {
  vendor_id: string;
  status: PurchaseStatus;
  expected_date: string | null;
  lines: PurchaseOrderLine[];
  down_payment_paid?: Decimal;
  down_payment_balance?: Decimal;
  approval_id?: string | null;
  rfq_id?: string | null;
};

/** `SalesOrder` of the shared schemas. */
export type SalesOrder = OrderBase & {
  customer_id: string;
  status: SalesStatus;
  delivery_date: string | null;
  quotation_id?: string | null;
  lines: SalesOrderLine[];
};

export type Order = PurchaseOrder | SalesOrder;

/** `InvoiceLineInput`. */
export type LineInput = {
  item_id?: string | null;
  description: string;
  quantity: Decimal;
  unit_price: Decimal;
  tax_rate_id?: string | null;
  account_id?: string;
};

/** `PurchaseOrderInput` / `SalesOrderInput`: the counterparty and second date differ by kind. */
export type OrderInput = {
  vendor_id?: string;
  customer_id?: string;
  order_date: string;
  expected_date?: string;
  delivery_date?: string;
  currency: string;
  notes?: string | null;
  lines: LineInput[];
};

/** `PurchaseOrderUpdate` / `SalesOrderUpdate`: only what is sent changes. */
export type OrderUpdate = Partial<Omit<OrderInput, "expected_date" | "delivery_date">> & {
  expected_date?: string | null;
  delivery_date?: string | null;
};

/** The moves of an order that need no body. */
export type OrderAction = "submit" | "cancel" | "close" | "confirm";

/** `PageListMeta.pagination`. */
export type Pagination = {
  page: number;
  per_page: number;
  total_items: number;
  total_pages: number;
  self: string;
  first: string;
  prev: string | null;
  next: string | null;
  last: string;
};

export type OrderSort =
  "-created_at" | "created_at" | "-order_date" | "order_date" | "-number" | "number";

export type ListParams = {
  status?: OrderStatus;
  /** `vendor_id` or `customer_id`, prefixed. */
  partyId?: string;
  sort: OrderSort;
  /** `YYYY-MM-DD`, sent as the start / end of that day (UTC). */
  from?: string;
  to?: string;
  page: number;
  perPage: number;
};

/** What the pickers need of a vendor or customer (`BusinessPartner`). */
export type PartyOption = { id: string; code: string; name: string; status: "active" | "archived" };

/** The address of a vendor or customer (`Address`); every part but `line1` can be missing. */
export type PartyAddress = {
  line1?: string | null;
  line2?: string | null;
  village?: string | null;
  sub_district?: string | null;
  district?: string | null;
  province?: string | null;
  postal_code?: string | null;
  country?: string | null;
};

/** A vendor or customer as the partner service gives it (`BusinessPartner`). Shown, never stored. */
export type Party = PartyOption & {
  email?: string | null;
  phone?: string | null;
  tax_id?: string | null;
  address?: PartyAddress | null;
  payment_terms_days?: number | null;
  category_name?: string | null;
  logo_url?: string | null;
  /** In the base currency; `null` is no limit. */
  credit_limit?: Decimal | null;
  /** The primary one first. */
  contacts?: { name: string; primary: boolean }[];
};

/** `Money`: an amount with its currency. */
export type Money = { amount: Decimal; currency: string };

/** What the order screens need of an item (`Item`). */
export type ItemOption = {
  id: string;
  sku: string;
  name: string;
  unit?: string | null;
  status: "active" | "archived";
  sales_price?: Money | null;
  purchase_price?: Money | null;
};

/** `OrderSummary` of `GET /v1/{sales|purchasing}/{customer|vendor}-summaries`. */
export type OrderSummary = {
  party_id: string;
  open_orders_count: number;
  open_amount: Decimal;
  uninvoiced_amount: Decimal;
  ordered_amount: Decimal;
  orders_count: number;
  last_order_date: string | null;
};

/** `ItemSummary` of `GET /v1/{sales|purchasing}/{customer|vendor}-items`. */
export type ItemSummary = {
  item_id: string | null;
  description: string;
  last_unit_price: Decimal;
  last_order_date: string;
};

/** What the pickers need of an account (`Account`). */
export type AccountOption = {
  id: string;
  code: string;
  name: string;
  is_postable: boolean;
  status: string;
};

/** An entry of IAM's menu, as far as this extension reads it. */
export type MenuEntry = { key: string; route: string; create_route?: string | null };

/** `GET /v1/iam/menu`: the sidebar entries, top level and inside the groups. */
export type Menu = { items: MenuEntry[]; groups: { items: MenuEntry[] }[] };

/** What the flow bar needs of a `GoodsReceipt` or a `Delivery` (fulfillment). Shown, never stored. */
export type FulfillmentDocument = {
  id: string;
  number: string;
  status: "draft" | "posted" | "cancelled";
  /** A receipt's date. */
  received_date?: string;
  /** A delivery's date. */
  delivery_date?: string;
  /** A receipt's lines: what a bill line points at with `receipt_line_id`. */
  lines?: { id: string; po_line_id?: string; quantity: Decimal; returned_quantity?: Decimal }[];
};

/**
 * What the flow bar needs of an `ArPayment` or an `ApPayment` (payment). `number` and a customer
 * payment's `status` are in the contract and not sent by every server. `amount` and
 * `purchase_order_id` (a down payment against that order) are read of vendor payments only. Shown,
 * never stored.
 */
export type Payment = {
  id: string;
  number?: string;
  amount?: Decimal;
  purchase_order_id?: string | null;
  status?: "draft" | "posted" | "cancelled" | "void";
  payment_date: string;
  currency: string;
  reference?: string | null;
  allocations: { invoice_id: string; amount: Decimal }[];
};

/**
 * What the order screens need of a customer invoice (`ArInvoice`) or a vendor bill (`ApInvoice`,
 * invoicing). A line is tied to a sales order by its own `sales_order_id`, and to a purchase order
 * only through the goods receipt line it bills. Shown, never stored.
 */
export type InvoiceDocument = {
  id: string;
  number: string;
  status: "draft" | "pending_approval" | "posted" | "partially_paid" | "paid" | "void";
  invoice_date: string;
  currency: string;
  total: Decimal;
  /** What is still unpaid, as invoicing keeps it from payment's events. */
  amount_due: Decimal;
  lines: {
    quantity: Decimal;
    sales_order_id?: string | null;
    sales_order_line_id?: string | null;
    receipt_line_id?: string | null;
  }[];
};
