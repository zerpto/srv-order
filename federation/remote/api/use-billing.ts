import { useHost } from "../host";
import { toHundredths } from "../lib/money";
import { otherAccess } from "../permissions";
import type { FulfillmentDocument, InvoiceDocument, Order, OrderKind } from "./types";
import { OTHER_MENU, useMenuEntry } from "./use-menu-entry";
import { useFulfillmentDocuments, useInvoiceDocuments } from "./use-order";

/** What invoicing holds of an order. */
export type Billing = {
  /** The list page of the bills or invoices, from IAM's menu. */
  route: string;
  /** The order's documents, without the void ones; oldest first. */
  documents: InvoiceDocument[];
  /** How much of the order is on posted documents; `undefined` when nothing is. */
  state: "done" | "partial" | undefined;
  /** Something was received or delivered that is on no document yet, a draft included. */
  left: boolean;
};

/** Quantities by id, in hundredths. */
type Quantities = Map<string, bigint>;

const units = (quantity: string | undefined) => toHundredths(quantity ?? "0") ?? 0n;

function add(into: Quantities, id: string, quantity: bigint) {
  into.set(id, (into.get(id) ?? 0n) + quantity);
}

/** Done when every order line is on a posted document in full. */
function stateOf(order: Order, billed: Quantities): Billing["state"] {
  if (![...billed.values()].some((quantity) => quantity > 0n)) return undefined;
  const complete = order.lines.every((line) => (billed.get(line.id) ?? 0n) >= units(line.quantity));
  return complete ? "done" : "partial";
}

const isPosted = (document: InvoiceDocument) =>
  document.status !== "draft" && document.status !== "pending_approval";

/**
 * A sales invoice line names its order and order line, so what is left is the order's delivered
 * quantity less what the documents hold.
 */
function salesBilling(order: Order, listed: InvoiceDocument[]) {
  const documents = listed.filter((document) =>
    document.lines.some((line) => line.sales_order_id === order.id),
  );
  const held: Quantities = new Map();
  const billed: Quantities = new Map();
  for (const document of documents) {
    for (const line of document.lines) {
      if (line.sales_order_id !== order.id || !line.sales_order_line_id) continue;
      add(held, line.sales_order_line_id, units(line.quantity));
      if (isPosted(document)) add(billed, line.sales_order_line_id, units(line.quantity));
    }
  }
  const left = order.lines.some(
    (line) =>
      "delivered_quantity" in line && units(line.delivered_quantity) > (held.get(line.id) ?? 0n),
  );
  return { documents, state: stateOf(order, billed), left };
}

/**
 * A bill line only names the goods receipt line it bills, so the order's receipts say which bills
 * are its own, and which receipt lines no bill holds yet (a receipt line is billed once).
 */
function purchaseBilling(order: Order, listed: InvoiceDocument[], receipts: FulfillmentDocument[]) {
  const lines = new Map(
    receipts.flatMap((receipt) =>
      (receipt.lines ?? []).map((line) => [line.id, { ...line, receipt }] as const),
    ),
  );
  const documents = listed.filter((document) =>
    document.lines.some((line) => lines.has(line.receipt_line_id ?? "")),
  );
  const held = new Set<string>();
  const billed: Quantities = new Map();
  for (const document of documents) {
    for (const line of document.lines) {
      const source = lines.get(line.receipt_line_id ?? "");
      if (!source) continue;
      held.add(source.id);
      if (isPosted(document) && source.po_line_id) {
        add(billed, source.po_line_id, units(line.quantity));
      }
    }
  }
  const left = [...lines.values()].some(
    (line) =>
      line.receipt.status === "posted" &&
      !held.has(line.id) &&
      units(line.quantity) > units(line.returned_quantity),
  );
  return { documents, state: stateOf(order, billed), left };
}

/**
 * The bills (purchasing) or invoices (sales) of an order, read from invoicing and checked line by
 * line against the order. `null` while they cannot be shown: no order, no read permission, no menu
 * entry, still loading or a failed call. For bills that includes not being able to read the order's
 * goods receipts.
 */
export function useBilling(kind: OrderKind, order: Order | undefined): Billing | null {
  const { permissions } = useHost();
  const purchasing = kind === "purchasing";
  const target = purchasing ? "bills" : "invoices";
  const readable =
    Boolean(order) &&
    otherAccess(permissions, target).read &&
    (!purchasing || otherAccess(permissions, "receipts").read);
  const entry = useMenuEntry(OTHER_MENU[target], readable);
  const route = entry.data?.route;
  const enabled = readable && Boolean(route);
  const list = useInvoiceDocuments(kind, order, enabled);
  const receipts = useFulfillmentDocuments(kind, order?.id ?? "", enabled && purchasing);

  if (!order || !route || !list.data) return null;
  if (!purchasing) return { route, ...salesBilling(order, list.data) };
  if (!receipts.data) return null;
  return { route, ...purchaseBilling(order, list.data, receipts.data) };
}
