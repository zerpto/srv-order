import { ReceiptPercentIcon } from "@heroicons/react/24/outline";
import { Badge, type FlowStage } from "@zerpto/ui";
import type { InvoiceDocument, Order, OrderKind } from "../api/types";
import type { Billing } from "../api/use-billing";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { formatMoney } from "../lib/money";

const TONES = {
  draft: "neutral",
  pending_approval: "brand",
  posted: "brand",
  partially_paid: "brand",
  paid: "success",
  void: "warning",
} as const satisfies Record<InvoiceDocument["status"], string>;

/**
 * The bill (purchasing) or invoice (sales) step of an order's flow bar, with invoicing's documents
 * (`billing`, from `useBilling`). Its pages are read from IAM's menu, never written here.
 *
 * When the documents cannot be shown (see `useBilling`) the step is `unavailable`, so it never
 * claims there are none. Without an order (not saved yet) it is an empty step.
 */
export function useBillingStage(
  kind: OrderKind,
  order: Order | undefined,
  billing: Billing | null,
): FlowStage {
  const { t, locale } = useHost();

  const stage: FlowStage = {
    key: kind === "purchasing" ? "bill" : "invoice",
    label: kind === "purchasing" ? t.doc.bill : t.doc.invoice,
    icon: ReceiptPercentIcon,
    state: "none",
    documents: [],
  };
  if (!order) return stage;
  if (!billing) return { ...stage, unavailable: true };

  const { route } = billing;
  const documents = billing.documents.map((document) => ({
    id: document.id,
    number: document.number,
    status: (
      <Badge dot tone={TONES[document.status]}>
        {t.invoiceStatus[document.status]}
      </Badge>
    ),
    date: formatDate(document.invoice_date, locale),
    amount: formatMoney(document.total, document.currency, locale),
    href: `${route}/${encodeURIComponent(document.id)}`,
  }));
  const all = new URLSearchParams({ order: order.id });
  return {
    ...stage,
    state: billing.state ?? (documents.length > 0 ? "open" : "none"),
    documents,
    href: documents.length === 1 ? documents[0].href : undefined,
    listHref: `${route}${route.includes("?") ? "&" : "?"}${all}`,
  };
}
