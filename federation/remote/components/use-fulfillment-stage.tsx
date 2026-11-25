import { TruckIcon } from "@heroicons/react/24/outline";
import { Badge, type FlowStage, type FlowState } from "@zerpto/ui";
import type { Order, OrderKind } from "../api/types";
import { OTHER_MENU, useMenuEntry } from "../api/use-menu-entry";
import { useFulfillmentDocuments } from "../api/use-order";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { toHundredths } from "../lib/money";
import { progressOfLines } from "../lib/progress";
import { otherAccess } from "../permissions";

/** How far the order's own lines say the goods have moved; `undefined` when not at all. */
function movedState(order: Order): Extract<FlowState, "done" | "partial"> | undefined {
  const progress =
    "vendor_id" in order
      ? progressOfLines(order.lines, (line) => line.received_quantity)
      : progressOfLines(order.lines, (line) => line.delivered_quantity);
  const moved = [...progress.byLine.values()].some((quantity) => quantity > 0n);
  if (!moved) return undefined;
  const complete = order.lines.every((line) => {
    const done = progress.byLine.get(line.id) ?? 0n;
    return done >= (toHundredths(line.quantity) ?? 0n);
  });
  return complete ? "done" : "partial";
}

/**
 * The receipts (purchasing) or deliveries (sales) step of an order's flow bar, with fulfillment's
 * documents. Its pages are read from IAM's menu, never written here.
 *
 * When the documents cannot be shown (no read permission, no menu entry, still loading, a failed
 * call) the step is `unavailable`: dimmed, with no count, progress word or link, so it never
 * claims there are none. Without an order (not saved yet) it is an empty step.
 */
export function useFulfillmentStage(kind: OrderKind, order: Order | undefined): FlowStage {
  const { t, locale, permissions } = useHost();
  const target = kind === "purchasing" ? "receipts" : "deliveries";
  const readable = Boolean(order) && otherAccess(permissions, target).read;
  const entry = useMenuEntry(OTHER_MENU[target], readable);
  const route = entry.data?.route;
  const list = useFulfillmentDocuments(kind, order?.id ?? "", readable && Boolean(route));

  const stage: FlowStage = {
    key: target,
    label: kind === "purchasing" ? t.doc.receipts : t.doc.deliveries,
    icon: TruckIcon,
    state: "none",
    documents: [],
  };
  if (!order) return stage;
  if (!route || !list.data) return { ...stage, unavailable: true };

  const documents = list.data.map((document) => {
    const date = document.received_date ?? document.delivery_date;
    const posted = document.status === "posted";
    return {
      id: document.id,
      number: document.number,
      status: (
        <Badge dot tone={posted ? "success" : "neutral"}>
          {posted ? t.doc.posted : t.status.draft}
        </Badge>
      ),
      date: date ? formatDate(date, locale) : undefined,
      href: `${route}/${encodeURIComponent(document.id)}`,
    };
  });
  const all = new URLSearchParams({ order: order.id });
  return {
    ...stage,
    state: movedState(order) ?? (documents.length > 0 ? "open" : "none"),
    documents,
    href: documents.length === 1 ? documents[0].href : undefined,
    listHref: `${route}${route.includes("?") ? "&" : "?"}${all}`,
  };
}
