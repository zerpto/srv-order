import { ClipboardDocumentListIcon } from "@heroicons/react/24/outline";
import { DocFigure } from "@zerpto/ui";
import type { SalesOrder } from "../api/types";
import { useBilling } from "../api/use-billing";
import { useLineItems, useParty } from "../api/use-order";
import { useHost } from "../host";
import { formatDate, relativeDay } from "../lib/dates";
import { formatMoney } from "../lib/money";
import { progressOfLines } from "../lib/progress";
import { CreateDocumentButton } from "./create-document-button";
import { OrderDocument } from "./order-document";
import { OrderFlow } from "./order-flow";
import { OrderLinesCard } from "./order-lines-card";
import { OrderPartyLine } from "./party-line";

/** Before confirmation nothing can be delivered or invoiced, and a cancelled order expects nothing. */
const NOT_STARTED: readonly string[] = ["draft", "cancelled"];

/**
 * A sales order as a document. The delivered and invoiced progress is what the order itself reports
 * on its lines. "Create delivery" goes to fulfillment's page and "Create invoice" to invoicing's;
 * the quotation step of the flow bar is shown disabled with a "Soon" badge.
 */
export function SalesOrderView({ order, reload }: { order: SalesOrder; reload: () => void }) {
  const { t, locale } = useHost();
  const tx = t.doc;
  const party = useParty("sales", order.customer_id);
  const items = useLineItems(order.lines.flatMap((line) => (line.item_id ? [line.item_id] : [])));
  const billing = useBilling("sales", order);

  const started = !NOT_STARTED.includes(order.status);
  const delivered = started
    ? progressOfLines(order.lines, (line) => line.delivered_quantity)
    : null;
  const invoiced = started ? progressOfLines(order.lines, (line) => line.invoiced_quantity) : null;
  const open =
    order.status === "confirmed" ||
    order.status === "partially_delivered" ||
    order.status === "delivered";
  const deliverable =
    (order.status === "confirmed" || order.status === "partially_delivered") &&
    (delivered?.openLines ?? 0) > 0;

  const date = (value: string) => formatDate(value, locale);
  const money = (value: string) => formatMoney(value, order.currency, locale);
  const due = order.delivery_date;
  const count = order.lines.length;
  const subtitle = !delivered
    ? tx.lineCount(count)
    : delivered.openLines > 0
      ? tx.linesOpen(count, delivered.openLines)
      : tx.linesAllDelivered(count);

  return (
    <OrderDocument
      kind="sales"
      order={order}
      reload={reload}
      icon={ClipboardDocumentListIcon}
      terms={party.data?.payment_terms_days}
      party={
        <OrderPartyLine
          kind="sales"
          party={party.data}
          failure={party.error}
          currency={order.currency}
        />
      }
      primary={
        started ? (
          <>
            {open && (
              <CreateDocumentButton target="deliveries" orderId={order.id} ready={deliverable}>
                {tx.createDelivery}
              </CreateDocumentButton>
            )}
            <CreateDocumentButton
              target="invoices"
              orderId={order.id}
              ready={billing?.left === true}
            >
              {tx.createInvoice}
            </CreateDocumentButton>
          </>
        ) : undefined
      }
      flow={<OrderFlow kind="sales" order={order} />}
      figures={
        <>
          <DocFigure
            label={tx.orderTotal}
            value={money(order.total)}
            note={tx.lineCount(count)}
            bars={
              delivered && invoiced
                ? [
                    { label: tx.delivered, value: delivered.share },
                    { label: tx.invoiced, value: invoiced.share },
                  ]
                : undefined
            }
          />
          {due && (
            <DocFigure
              label={tx.expectedDelivery}
              value={date(due)}
              note={
                delivered?.openLines === 0
                  ? tx.allDelivered
                  : open
                    ? (relativeDay(due, locale) ?? undefined)
                    : undefined
              }
            />
          )}
        </>
      }
      lines={
        <OrderLinesCard
          order={order}
          items={items.data ?? {}}
          subtitle={subtitle}
          trackStyle="numbers"
          tracks={
            delivered && invoiced
              ? [
                  { id: "delivered", label: tx.delivered, byLine: delivered.byLine },
                  { id: "invoiced", label: tx.invoiced, byLine: invoiced.byLine },
                ]
              : []
          }
        />
      }
    />
  );
}
