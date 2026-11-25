import type {
  FulfillmentDocument,
  InvoiceDocument,
  ItemOption,
  ItemSummary,
  Order,
  OrderKind,
} from "./types";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

/** GET one order; idle without an id. `refetch` reloads it after an action. */
export function useOrder(kind: OrderKind, id: string | undefined) {
  const client = useClient();
  return useRemote(
    (signal) => client.get(kind, id ?? "", signal),
    `${kind}/${id ?? ""}`,
    Boolean(id),
  );
}

/** The vendors or customers matching what was typed. */
export function useParties(kind: OrderKind, search: string) {
  const client = useClient();
  return useRemote(
    (signal) => client.parties(kind, search, 20, signal),
    `parties/${kind}/${search}`,
  );
}

/** One vendor or customer. */
export function useParty(kind: OrderKind, id: string | undefined) {
  const client = useClient();
  return useRemote(
    (signal) => client.party(kind, id ?? "", signal),
    `party/${kind}/${id ?? ""}`,
    Boolean(id),
  );
}

/**
 * The names of the vendors or customers of a list, by id: the first hundred in one request, any
 * other one by one. `error` is set when partner refuses or cannot answer.
 */
export function usePartyNames(kind: OrderKind, ids: string[]) {
  const client = useClient();
  const wanted = [...new Set(ids)].sort();
  return useRemote(
    async (signal) => {
      const first = await client.parties(kind, "", 100, signal);
      if (!first.ok) return first;
      const names: Record<string, string> = {};
      for (const party of first.data) names[party.id] = party.name;
      const missing = wanted.filter((id) => !(id in names));
      for (let start = 0; start < missing.length; start += 8) {
        const batch = missing.slice(start, start + 8);
        const results = await Promise.all(batch.map((id) => client.party(kind, id, signal)));
        for (const result of results) if (result.ok) names[result.data.id] = result.data.name;
      }
      return { ok: true as const, data: names };
    },
    `party-names/${kind}/${wanted.join(",")}`,
    wanted.length > 0,
  );
}

/**
 * Open-order figures of the parties shown in a picker, by party id. Left out when the call fails:
 * the options then show without them.
 */
export function useSummaries(kind: OrderKind, ids: string[]) {
  const client = useClient();
  const wanted = [...new Set(ids)].sort().slice(0, 100);
  return useRemote(
    async (signal) => {
      const result = await client.summaries(kind, wanted, signal);
      if (!result.ok) return result;
      const byParty = Object.fromEntries(result.data.rows.map((row) => [row.party_id, row]));
      return { ok: true as const, data: { currency: result.data.currency, byParty } };
    },
    `summaries/${kind}/${wanted.join(",")}`,
    wanted.length > 0,
  );
}

/** What this party was last sold or sold us, by item id; for the hint under a line's item. */
export function usePartyItems(kind: OrderKind, partyId: string | undefined) {
  const client = useClient();
  return useRemote(
    async (signal) => {
      const result = await client.partyItems(kind, partyId ?? "", signal);
      if (!result.ok) return result;
      const byItem: Record<string, ItemSummary> = {};
      for (const row of result.data.rows) if (row.item_id) byItem[row.item_id] = row;
      return { ok: true as const, data: byItem };
    },
    `party-items/${kind}/${partyId ?? ""}`,
    Boolean(partyId),
  );
}

/** The first hundred active vendors or customers, for the large picker. */
export function usePartyChoices(kind: OrderKind) {
  const client = useClient();
  return useRemote((signal) => client.parties(kind, "", 100, signal), `party-choices/${kind}`);
}

/**
 * The items an order's lines name, by id. One that cannot be read (no permission, removed) is just
 * left out: the line keeps its description and shows no code or unit.
 */
export function useLineItems(ids: string[]) {
  const client = useClient();
  const wanted = [...new Set(ids)].sort();
  return useRemote(
    async (signal) => {
      const found: Record<string, ItemOption> = {};
      // A few at a time, so a long order does not send all its requests at once.
      for (let start = 0; start < wanted.length; start += 8) {
        const batch = wanted.slice(start, start + 8);
        const results = await Promise.all(batch.map((id) => client.item(id, signal)));
        for (const result of results) if (result.ok) found[result.data.id] = result.data;
      }
      return { ok: true as const, data: found };
    },
    `line-items/${wanted.join(",")}`,
    wanted.length > 0,
  );
}

/** Items matching what was typed in a line's item picker. */
export function useItemSearch(search: string) {
  const client = useClient();
  return useRemote((signal) => client.items(search, signal), `items/${search}`);
}

/** The accounts for the line pickers. */
export function useAccounts() {
  const client = useClient();
  return useRemote((signal) => client.accounts(signal), "accounts");
}

/** The goods receipts or deliveries of an order, without the cancelled ones; oldest first. */
export function useFulfillmentDocuments(kind: OrderKind, orderId: string, enabled: boolean) {
  const client = useClient();
  return useRemote(
    async (signal) => {
      const result = await client.fulfillmentDocuments(kind, orderId, signal);
      if (!result.ok) return result;
      const dated = (document: FulfillmentDocument) =>
        `${document.received_date ?? document.delivery_date}/${document.number}`;
      const data = result.data
        .filter((document) => document.status !== "cancelled")
        .sort((a, b) => dated(a).localeCompare(dated(b)));
      return { ok: true as const, data };
    },
    `fulfillment-documents/${kind}/${orderId}`,
    enabled,
  );
}

/** Every payment of a vendor or customer, as payment lists them. */
export function usePayments(kind: OrderKind, partyId: string, enabled: boolean) {
  const client = useClient();
  return useRemote(
    (signal) => client.payments(kind, partyId, signal),
    `payments/${kind}/${partyId}`,
    enabled,
  );
}

/**
 * The bills or invoices invoicing lists for an order, without the void ones; oldest first. Still
 * to be narrowed by their lines (see `useBilling`).
 */
export function useInvoiceDocuments(kind: OrderKind, order: Order | undefined, enabled: boolean) {
  const client = useClient();
  const orderId = order?.id ?? "";
  const partyId = order ? ("vendor_id" in order ? order.vendor_id : order.customer_id) : "";
  return useRemote(
    async (signal) => {
      const result = await client.invoiceDocuments(kind, orderId, partyId, signal);
      if (!result.ok) return result;
      const dated = (document: InvoiceDocument) => `${document.invoice_date}/${document.number}`;
      const data = result.data
        .filter((document) => document.status !== "void")
        .sort((a, b) => dated(a).localeCompare(dated(b)));
      return { ok: true as const, data };
    },
    `invoice-documents/${kind}/${orderId}/${partyId}`,
    enabled && Boolean(order),
  );
}
