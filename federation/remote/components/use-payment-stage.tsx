import { BanknotesIcon } from "@heroicons/react/24/outline";
import type { FlowStage, FlowState } from "@zerpto/ui";
import type { InvoiceDocument, Order, OrderKind, Payment } from "../api/types";
import type { Billing } from "../api/use-billing";
import { usePayments } from "../api/use-order";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { formatMoney, fromHundredths, toHundredths } from "../lib/money";
import { otherAccess } from "../permissions";
import { paymentPath } from "../router";

const OWING: readonly InvoiceDocument["status"][] = ["posted", "partially_paid", "paid"];

/**
 * How far the order's invoices are paid, by their own total and amount due. A draft among them is
 * not paid. `undefined` when nothing is paid.
 */
function paidState(
  invoices: InvoiceDocument[],
): Extract<FlowState, "done" | "partial"> | undefined {
  const amounts = invoices.map((invoice) => {
    const total = toHundredths(invoice.total) ?? 0n;
    const owing = OWING.includes(invoice.status);
    const due = owing ? (toHundredths(invoice.amount_due) ?? total) : total;
    return { owing, total, due };
  });
  if (!amounts.some(({ total, due }) => due < total)) return undefined;
  return amounts.every(({ owing, due }) => owing && due === 0n) ? "done" : "partial";
}

const sum = (shares: Payment["allocations"]) =>
  shares.reduce((total, share) => total + (toHundredths(share.amount) ?? 0n), 0n);

/**
 * Each posted payment of the order, once, oldest first: one that went to one of its bills or
 * invoices, with the sum it put on them, and a down payment made against the purchase order
 * (`orderId`) itself, with what of it is not on another document (applied to this order's bills or
 * not yet applied).
 */
function paymentsOf(payments: Payment[], invoiceIds: Set<string>, orderId: string) {
  return payments
    .filter((payment) => !payment.status || payment.status === "posted")
    .flatMap((payment) => {
      const applied = payment.allocations.filter(({ invoice_id }) => invoiceIds.has(invoice_id));
      const down = payment.purchase_order_id === orderId;
      const elsewhere = payment.allocations.filter(({ invoice_id }) => !invoiceIds.has(invoice_id));
      const amount = down
        ? (toHundredths(payment.amount ?? "") ?? 0n) - sum(elsewhere)
        : sum(applied);
      if (amount <= 0n) return [];
      return [{ payment, down, amount: fromHundredths(amount) }];
    })
    .sort((a, b) => a.payment.payment_date.localeCompare(b.payment.payment_date));
}

/**
 * The payment step of an order's flow bar: payment's vendor or customer payments applied to the
 * order's bills or invoices (`billing`, from `useBilling`), and for a purchase order also the down
 * payments made against it. It is done or partial by what those documents still owe; a down payment
 * alone makes it partial.
 *
 * Without payment's read permission, while the documents or payments can't be shown (loading or
 * failed), the step is `unavailable`. Without an order it is an empty step.
 */
export function usePaymentStage(
  kind: OrderKind,
  order: Order | undefined,
  billing: Billing | null,
): FlowStage {
  const { t, locale, permissions } = useHost();
  const purchasing = kind === "purchasing";
  const target = purchasing ? "vendorPayments" : "customerPayments";
  const readable = Boolean(order) && otherAccess(permissions, target).read;
  const partyId = order ? ("vendor_id" in order ? order.vendor_id : order.customer_id) : "";
  const invoices = billing?.documents ?? [];
  // Only a posted invoice can have payments. A purchase order can have a down payment before any.
  const payable = purchasing || invoices.some((invoice) => OWING.includes(invoice.status));
  const list = usePayments(kind, partyId, readable && payable);

  const stage: FlowStage = {
    key: "payment",
    label: t.doc.payment,
    icon: BanknotesIcon,
    state: "none",
    documents: [],
  };
  if (!order) return stage;
  const payments = payable ? list.data : [];
  if (!readable || !billing || !payments) return { ...stage, unavailable: true };

  const found = paymentsOf(payments, new Set(invoices.map((invoice) => invoice.id)), order.id);
  const documents = found.map(({ payment, amount }) => {
    const date = formatDate(payment.payment_date, locale);
    return {
      id: payment.id,
      number: payment.number || payment.reference || date,
      date,
      amount: formatMoney(amount, payment.currency, locale),
      href: paymentPath(kind, payment.id),
    };
  });
  const unpaid = found.some(({ down }) => down) ? "partial" : found.length > 0 ? "open" : "none";
  return {
    ...stage,
    state: paidState(invoices) ?? unpaid,
    documents,
    href: documents.length === 1 ? documents[0].href : undefined,
  };
}
