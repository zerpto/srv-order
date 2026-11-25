import { ShoppingCartIcon } from "@heroicons/react/24/outline";
import { DocFigure } from "@zerpto/ui";
import type { PurchaseOrder } from "../api/types";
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

/** Before approval nothing can arrive or be billed, and a cancelled order expects nothing. */
const NOT_STARTED: readonly string[] = ["draft", "pending_approval", "cancelled"];

/**
 * A purchase order as a document. The received and billed progress is what the order itself reports
 * on its lines. "Receive goods" goes to fulfillment's page and "Create bill" to invoicing's; the
 * quotation and payment steps of the flow bar are shown disabled with a "Soon" badge.
 */
export function PurchaseOrderView({ order, reload }: { order: PurchaseOrder; reload: () => void }) {
  const { t, locale } = useHost();
  const tx = t.doc;
  const party = useParty("purchasing", order.vendor_id);
  const items = useLineItems(order.lines.flatMap((line) => (line.item_id ? [line.item_id] : [])));
  const billing = useBilling("purchasing", order);

  const started = !NOT_STARTED.includes(order.status);
  const received = started ? progressOfLines(order.lines, (line) => line.received_quantity) : null;
  const billed = started ? progressOfLines(order.lines, (line) => line.billed_quantity) : null;
  const open = order.status === "approved" || order.status === "partially_received";

  const date = (value: string) => formatDate(value, locale);
  const money = (value: string) => formatMoney(value, order.currency, locale);
  const expected = order.expected_date;
  const count = order.lines.length;
  const subtitle = !received
    ? tx.lineCount(count)
    : received.openLines > 0
      ? tx.linesOpen(count, received.openLines)
      : tx.linesAllReceived(count);

  return (
    <OrderDocument
      kind="purchasing"
      order={order}
      reload={reload}
      icon={ShoppingCartIcon}
      terms={party.data?.payment_terms_days}
      party={
        <OrderPartyLine
          kind="purchasing"
          party={party.data}
          failure={party.error}
          currency={order.currency}
        />
      }
      primary={
        started ? (
          <>
            {open && (
              <CreateDocumentButton
                target="receipts"
                orderId={order.id}
                ready={(received?.openLines ?? 0) > 0}
              >
                {tx.receiveGoods}
              </CreateDocumentButton>
            )}
            <CreateDocumentButton target="bills" orderId={order.id} ready={billing?.left === true}>
              {tx.createBill}
            </CreateDocumentButton>
          </>
        ) : undefined
      }
      flow={<OrderFlow kind="purchasing" order={order} />}
      figures={
        <>
          <DocFigure
            label={tx.orderTotal}
            value={money(order.total)}
            note={tx.lineCount(count)}
            bars={
              received && billed
                ? [
                    { label: tx.received, value: received.share },
                    { label: tx.billed, value: billed.share },
                  ]
                : undefined
            }
          />
          {expected && (
            <DocFigure
              label={tx.expectedDelivery}
              value={date(expected)}
              note={
                received?.openLines === 0
                  ? tx.allReceived
                  : open
                    ? (relativeDay(expected, locale) ?? undefined)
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
          trackStyle="bars"
          tracks={
            received && billed
              ? [
                  { id: "received", label: tx.received, byLine: received.byLine },
                  { id: "billed", label: tx.billed, byLine: billed.byLine },
                ]
              : []
          }
        />
      }
    />
  );
}
