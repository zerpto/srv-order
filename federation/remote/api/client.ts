import type { ExtensionApiFetch } from "@zerpto/ui/extension";
import { type ApiResult, type Listed, send } from "./result";
import type {
  AccountOption,
  FulfillmentDocument,
  InvoiceDocument,
  ItemOption,
  ListParams,
  Menu,
  Order,
  OrderAction,
  OrderInput,
  OrderKind,
  OrderUpdate,
  Pagination,
  Party,
  Payment,
  ItemSummary,
  OrderSummary,
} from "./types";

/** `/v1/purchasing/orders` or `/v1/sales/orders`. */
export function ordersPath(kind: OrderKind) {
  return kind === "purchasing" ? "/v1/purchasing/orders" : "/v1/sales/orders";
}

/** Partner path of the other side: vendors for purchasing, customers for sales. */
export function partiesPath(kind: OrderKind) {
  return kind === "purchasing" ? "/v1/partner/vendors" : "/v1/partner/customers";
}

const JSON_HEADERS = { "Content-Type": "application/json" };

/** The most pages of 100 read of one list. */
const MAX_PAGES = 20;

/**
 * The calls of the order screens, over the host's `apiFetch` (which adds and renews the access
 * token: this code never sees it). Typed by hand from the spec; to be replaced by `@zerpto/sdk`.
 */
export function createClient(apiFetch: ExtensionApiFetch) {
  async function unwrap<T>(result: Promise<ApiResult<{ data: T }>>): Promise<ApiResult<T>> {
    const done = await result;
    return done.ok ? { ok: true, data: done.data.data } : done;
  }

  /**
   * Every row of a list, a hundred a page. A list longer than `MAX_PAGES` pages fails rather than
   * be shown in part.
   */
  async function every<T>(
    path: string,
    filters: Record<string, string>,
    signal?: AbortSignal,
  ): Promise<ApiResult<T[]>> {
    const rows: T[] = [];
    for (let page = 1; page <= MAX_PAGES; page += 1) {
      const query = new URLSearchParams({ ...filters, page: String(page), per_page: "100" });
      const result = await send<Listed<T, { pagination: Pagination }>>(
        apiFetch,
        `${path}?${query}`,
        { signal },
      );
      if (!result.ok) return result;
      rows.push(...result.data.data);
      if (page >= result.data.meta.pagination.total_pages) return { ok: true, data: rows };
    }
    return { ok: false, code: "api_error", message: "" };
  }

  return {
    /** GET /v1/{purchasing|sales}/orders: one page. */
    list(
      kind: OrderKind,
      { status, partyId, sort, from, to, page, perPage }: ListParams,
      signal?: AbortSignal,
    ): Promise<ApiResult<Listed<Order, { pagination: Pagination }>>> {
      const query = new URLSearchParams({
        page: String(page),
        per_page: String(perPage),
        sort,
      });
      if (status) query.set("status", status);
      if (partyId) query.set(kind === "purchasing" ? "vendor_id" : "customer_id", partyId);
      if (from) query.set("created_after", `${from}T00:00:00Z`);
      if (to) query.set("created_before", `${to}T23:59:59Z`);
      return send(apiFetch, `${ordersPath(kind)}?${query}`, { signal });
    },

    /** GET /v1/{purchasing|sales}/orders/{id}. */
    get(kind: OrderKind, id: string, signal?: AbortSignal): Promise<ApiResult<Order>> {
      return unwrap(send(apiFetch, `${ordersPath(kind)}/${encodeURIComponent(id)}`, { signal }));
    },

    /** POST /v1/{purchasing|sales}/orders. A retry with the same key returns the first result. */
    create(kind: OrderKind, body: OrderInput, idempotencyKey: string): Promise<ApiResult<Order>> {
      return unwrap(
        send(apiFetch, ordersPath(kind), {
          method: "POST",
          headers: { ...JSON_HEADERS, "Idempotency-Key": idempotencyKey },
          body: JSON.stringify(body),
        }),
      );
    },

    /** PATCH /v1/{purchasing|sales}/orders/{id}: a draft only. */
    update(kind: OrderKind, id: string, body: OrderUpdate): Promise<ApiResult<Order>> {
      return unwrap(
        send(apiFetch, `${ordersPath(kind)}/${encodeURIComponent(id)}`, {
          method: "PATCH",
          headers: JSON_HEADERS,
          body: JSON.stringify(body),
        }),
      );
    },

    /**
     * POST .../{id}/submit, cancel, close (purchasing) or confirm, cancel (sales). `override` is
     * `override_credit_limit` of a sales confirm.
     */
    act(
      kind: OrderKind,
      id: string,
      action: OrderAction,
      idempotencyKey: string,
      override = false,
    ): Promise<ApiResult<Order>> {
      return unwrap(
        send(apiFetch, `${ordersPath(kind)}/${encodeURIComponent(id)}/${action}`, {
          method: "POST",
          headers: override
            ? { ...JSON_HEADERS, "Idempotency-Key": idempotencyKey }
            : { "Idempotency-Key": idempotencyKey },
          ...(override ? { body: JSON.stringify({ override_credit_limit: true }) } : {}),
        }),
      );
    },

    /** GET /v1/partner/{vendors|customers}: active ones, narrowed by what was typed. */
    parties(
      kind: OrderKind,
      search: string,
      perPage: number,
      signal?: AbortSignal,
    ): Promise<ApiResult<Party[]>> {
      const query = new URLSearchParams({
        status: "active",
        per_page: String(perPage),
        sort: "name",
      });
      if (search) query.set("q", search);
      return unwrap(send(apiFetch, `${partiesPath(kind)}?${query}`, { signal }));
    },

    /** GET /v1/partner/{vendors|customers}/{id}: name, contact details, terms and credit limit. */
    party(kind: OrderKind, id: string, signal?: AbortSignal): Promise<ApiResult<Party>> {
      return unwrap(send(apiFetch, `${partiesPath(kind)}/${encodeURIComponent(id)}`, { signal }));
    },

    /** GET /v1/catalog/items (inventory): active items, narrowed by what was typed. */
    items(search: string, signal?: AbortSignal): Promise<ApiResult<ItemOption[]>> {
      const query = new URLSearchParams({ status: "active", per_page: "50" });
      if (search) query.set("q", search);
      return unwrap(send(apiFetch, `/v1/catalog/items?${query}`, { signal }));
    },

    /** GET /v1/catalog/items/{id} (inventory): the code and unit of an order line's item. */
    item(id: string, signal?: AbortSignal): Promise<ApiResult<ItemOption>> {
      return unwrap(send(apiFetch, `/v1/catalog/items/${encodeURIComponent(id)}`, { signal }));
    },

    /** GET /v1/{sales/customer|purchasing/vendor}-summaries (this service): open orders per party. */
    summaries(
      kind: OrderKind,
      ids: string[],
      signal?: AbortSignal,
    ): Promise<ApiResult<{ currency: string; rows: OrderSummary[] }>> {
      const path =
        kind === "sales" ? "/v1/sales/customer-summaries" : "/v1/purchasing/vendor-summaries";
      const query = new URLSearchParams({
        [kind === "sales" ? "customer_ids" : "vendor_ids"]: ids.join(","),
      });
      return unwrap(send(apiFetch, `${path}?${query}`, { signal }));
    },

    /** GET /v1/{sales/customer|purchasing/vendor}-items (this service): what was last ordered of whom. */
    partyItems(
      kind: OrderKind,
      partyId: string,
      signal?: AbortSignal,
    ): Promise<ApiResult<{ rows: ItemSummary[] }>> {
      const path = kind === "sales" ? "/v1/sales/customer-items" : "/v1/purchasing/vendor-items";
      const query = new URLSearchParams({
        [kind === "sales" ? "customer_id" : "vendor_id"]: partyId,
      });
      return unwrap(send(apiFetch, `${path}?${query}`, { signal }));
    },

    /** GET /v1/iam/menu (IAM): where the other extensions' pages are, for this user. */
    menu(signal?: AbortSignal): Promise<ApiResult<Menu>> {
      return unwrap(send(apiFetch, "/v1/iam/menu", { signal }));
    },

    /**
     * GET /v1/purchasing/receipts or /v1/sales/deliveries (fulfillment): every receipt or delivery
     * of one order, page after page.
     */
    fulfillmentDocuments(
      kind: OrderKind,
      orderId: string,
      signal?: AbortSignal,
    ): Promise<ApiResult<FulfillmentDocument[]>> {
      const [path, filter] =
        kind === "purchasing"
          ? ["/v1/purchasing/receipts", "purchase_order_id"]
          : ["/v1/sales/deliveries", "sales_order_id"];
      return every<FulfillmentDocument>(path, { [filter]: orderId }, signal);
    },

    /**
     * GET /v1/ap/invoices or /v1/ar/invoices (invoicing): the bills or invoices of one order, page
     * after page. A server without the order filter answers with all of the party's documents, so
     * the caller must still check each one's lines.
     */
    invoiceDocuments(
      kind: OrderKind,
      orderId: string,
      partyId: string,
      signal?: AbortSignal,
    ): Promise<ApiResult<InvoiceDocument[]>> {
      const query: Record<string, string> =
        kind === "purchasing"
          ? { purchase_order_id: orderId, vendor_id: partyId }
          : { sales_order_id: orderId, customer_id: partyId };
      const path = kind === "purchasing" ? "/v1/ap/invoices" : "/v1/ar/invoices";
      return every<InvoiceDocument>(path, query, signal);
    },

    /**
     * GET /v1/ap/payments (posted) or /v1/ar/payments (payment): every payment of one vendor or
     * customer, page after page. Which bills or invoices each one paid is in its allocations, and a
     * vendor down payment names its order in `purchase_order_id`.
     */
    payments(
      kind: OrderKind,
      partyId: string,
      signal?: AbortSignal,
    ): Promise<ApiResult<Payment[]>> {
      return kind === "purchasing"
        ? every<Payment>("/v1/ap/payments", { vendor_id: partyId, status: "posted" }, signal)
        : every<Payment>("/v1/ar/payments", { customer_id: partyId }, signal);
    },

    /** GET /v1/accounting/accounts: accounts for a picker (first 100). */
    accounts(signal?: AbortSignal): Promise<ApiResult<AccountOption[]>> {
      const query = new URLSearchParams({ per_page: "100" });
      return unwrap(send(apiFetch, `/v1/accounting/accounts?${query}`, { signal }));
    },
  };
}

export type Client = ReturnType<typeof createClient>;
