import {
  ClipboardDocumentListIcon,
  DocumentTextIcon,
  ShoppingCartIcon,
} from "@heroicons/react/24/outline";
import { FlowBar, type FlowStage } from "@zerpto/ui";
import type { Order, OrderKind } from "../api/types";
import { useBilling } from "../api/use-billing";
import { useHost } from "../host";
import { paths } from "../router";
import { soonStage } from "./soon";
import { useBillingStage } from "./use-billing-stage";
import { useFulfillmentStage } from "./use-fulfillment-stage";
import { usePaymentStage } from "./use-payment-stage";

/**
 * The chain an order sits in, as the chevron bar. Live: this service's own step, the receipts or
 * deliveries of fulfillment, the bills or invoices of invoicing and the vendor or customer payments
 * of payment. Quotation is shown dimmed with the "Soon" badge and goes nowhere.
 * `order` is left out on a form that has no saved order yet.
 */
export function OrderFlow({ kind, order }: { kind: OrderKind; order?: Order }) {
  const { t } = useHost();
  const ts = t.soon;
  const tx = t.doc;
  const own: FlowStage = {
    key: "order",
    label: tx.kinds[kind],
    icon: kind === "purchasing" ? ShoppingCartIcon : ClipboardDocumentListIcon,
    state: order && order.status !== "draft" && order.status !== "cancelled" ? "done" : "open",
    href: order ? paths.order(kind, order.id) : undefined,
    documents: order ? [{ id: order.id, number: order.number }] : [],
  };
  const fulfillment = useFulfillmentStage(kind, order);
  const invoicing = useBilling(kind, order);
  const billing = useBillingStage(kind, order, invoicing);
  const payment = usePaymentStage(kind, order, invoicing);
  const soon = (key: string, label: string, icon: FlowStage["icon"]) =>
    soonStage({ key, label, icon, hint: ts.flowHint }, ts.badge);
  const stages: FlowStage[] = [
    soon("quotation", kind === "purchasing" ? tx.rfq : tx.quotation, DocumentTextIcon),
    own,
    fulfillment,
    billing,
    payment,
  ];
  return <FlowBar compact stages={stages} current="order" anchor={order ? "order" : undefined} />;
}
