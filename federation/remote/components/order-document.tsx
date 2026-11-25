import { InformationCircleIcon, PencilSquareIcon } from "@heroicons/react/16/solid";
import { DocumentDuplicateIcon } from "@heroicons/react/20/solid";
import {
  Alert,
  Button,
  DocAside,
  DocAsideSection,
  DocumentPage,
  FactRows,
  type RowMenuItem,
  TextLink,
} from "@zerpto/ui";
import { useState } from "react";
import type { Order, OrderAction, OrderKind } from "../api/types";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { type Notice, takeFlash } from "../lib/flash";
import { ACTION_ICONS, MENU_ACTIONS } from "../lib/order-action-looks";
import { actionsFor, dueDateOf, isEditable } from "../lib/order-view";
import { orderAccess } from "../permissions";
import { paths } from "../router";
import { OrderActionDialog } from "./order-action-dialog";
import { SoonCard } from "./soon";
import { StatusBadge } from "./status-badge";

export type AsideSection = { title: string; rows: [string, React.ReactNode][] };

/**
 * The page of one order, read only: header with the party, flow and figures; the lines; the facts
 * beside them. Changes are made on the edit page. What differs between a purchase and a sales
 * order is passed in.
 */
export function OrderDocument({
  kind,
  order,
  reload,
  icon,
  party,
  flow,
  figures,
  lines,
  primary,
  menuItems = [],
  terms,
  sections = [],
  alert,
}: {
  kind: OrderKind;
  order: Order;
  reload: () => void;
  icon: React.ComponentType<React.SVGProps<SVGSVGElement>>;
  party: React.ReactNode;
  flow: React.ReactNode;
  figures: React.ReactNode;
  lines: React.ReactNode;
  /** The next step, besides the order's own moves. */
  primary?: React.ReactNode;
  /** More entries of the "…" menu. */
  menuItems?: RowMenuItem[];
  /** The party's payment terms in days, when known. */
  terms?: number | null;
  /** More sections of the side panel. */
  sections?: AsideSection[];
  /** A problem of one of the page's own calls. */
  alert?: string | null;
}) {
  const { t, permissions, locale, notify, navigate } = useHost();
  const td = t.detail;
  const tx = t.doc;
  const tk = t[kind];
  const { manage } = orderAccess(permissions, kind);
  const [acting, setActing] = useState<OrderAction | null>(null);
  // Only on a host without toasts: the notice left by the page that sent the user here.
  const [notice, setNotice] = useState<Notice | null>(takeFlash);

  const actions = manage ? actionsFor(kind, order.status) : [];
  const mainActions = actions.filter((action) => !MENU_ACTIONS.includes(action));
  const menuActions = actions.filter((action) => MENU_ACTIONS.includes(action));
  const date = (value: string) => formatDate(value, locale);
  const due = dueDateOf(order);

  const buttons =
    mainActions.length > 0 || primary ? (
      <>
        {mainActions.map((action) => {
          const Icon = ACTION_ICONS[action];
          return (
            <Button key={action} onClick={() => setActing(action)}>
              <Icon aria-hidden="true" className="size-4" />
              {t.actions[action].label}
            </Button>
          );
        })}
        {primary}
      </>
    ) : undefined;

  return (
    <>
      <DocumentPage
        icon={icon}
        kind={tx.kinds[kind]}
        title={order.number}
        pills={<StatusBadge status={order.status} />}
        action={buttons}
        tools={
          manage && isEditable(order.status) ? (
            <TextLink href={paths.edit(kind, order.id)} variant="secondary">
              <PencilSquareIcon aria-hidden="true" className="size-4" />
              {t.common.edit}
            </TextLink>
          ) : undefined
        }
        onPrint={() => window.print()}
        menu={[
          ...menuItems,
          ...(manage
            ? [
                {
                  label: tx.duplicate,
                  icon: DocumentDuplicateIcon,
                  onClick: () =>
                    navigate(`${paths.create(kind)}?duplicate=${encodeURIComponent(order.id)}`),
                },
              ]
            : []),
          ...menuActions.map((action) => ({
            label: t.actions[action].label,
            icon: ACTION_ICONS[action],
            tone: action === "cancel" ? ("danger" as const) : undefined,
            onClick: () => setActing(action),
          })),
        ]}
        party={party}
        flow={flow}
        figures={figures}
        main={
          <>
            {order.status === "draft" && manage && (
              <p className="flex items-start gap-1.5 text-sm text-zinc-600 dark:text-zinc-400">
                <InformationCircleIcon
                  aria-hidden="true"
                  className="text-brand-600 dark:text-brand-400 mt-0.5 size-4 shrink-0"
                />
                {tk.draftHint}
              </p>
            )}
            {alert && <Alert>{alert}</Alert>}
            {notice && (
              <Alert tone={notice.tone}>
                <span className="flex items-center justify-between gap-3">
                  {notice.message}
                  <button
                    type="button"
                    onClick={() => setNotice(null)}
                    className="text-xs underline underline-offset-2"
                  >
                    {t.common.dismiss}
                  </button>
                </span>
              </Alert>
            )}
            {lines}
            <SoonCard title={tx.files} note={t.soon.filesNote[kind]} />
          </>
        }
        aside={
          <DocAside title={tx.about}>
            <DocAsideSection title={tx.dates}>
              <FactRows
                rows={[
                  [td.orderDate, date(order.order_date)],
                  ...(due ? [[tx.expectedDelivery, date(due)] as [string, string]] : []),
                ]}
              />
            </DocAsideSection>
            <DocAsideSection title={tx.commercial}>
              <FactRows
                rows={[
                  ...(typeof terms === "number"
                    ? [[td.paymentTerms, td.days(terms)] as [string, string]]
                    : []),
                  [td.currency, order.currency],
                ]}
              />
            </DocAsideSection>
            {sections.map((section) => (
              <DocAsideSection key={section.title} title={section.title}>
                <FactRows rows={section.rows} />
              </DocAsideSection>
            ))}
          </DocAside>
        }
        after={
          <div className="flex flex-col gap-3">
            <SoonCard title={tx.activity} note={t.soon.activityNote} />
            <p className="text-xs text-zinc-500 dark:text-zinc-400">
              {td.audit(date(order.created_at), date(order.updated_at))}
            </p>
          </div>
        }
      />

      <OrderActionDialog
        kind={kind}
        order={order}
        action={acting}
        onClose={() => setActing(null)}
        onDone={(_updated, action) => {
          const message = t.actions[action].done(order.number);
          if (notify) notify(message);
          else setNotice({ message, tone: "success" });
          reload();
        }}
      />
    </>
  );
}
