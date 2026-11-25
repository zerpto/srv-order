import { PageContainer, QueryError, Section } from "@zerpto/ui";
import type { OrderKind, PurchaseOrder, SalesOrder } from "../api/types";
import { useOrder } from "../api/use-order";
import { PurchaseOrderView } from "../components/purchase-order-view";
import { SalesOrderView } from "../components/sales-order-view";
import { useHost } from "../host";
import { useBreadcrumbs } from "../lib/use-breadcrumbs";
import { orderAccess } from "../permissions";
import { paths } from "../router";

/**
 * `/order/{kind}/{id}`: one order as a document, with its lines, progress, totals and the moves it
 * allows.
 */
export function OrderDetailPage({ kind, id }: { kind: OrderKind; id: string }) {
  const { permissions, t } = useHost();
  const { read } = orderAccess(permissions, kind);
  const order = useOrder(kind, read ? id : undefined);
  const tk = t[kind];

  // Never a raw id in the trail: "…" until the number is known.
  useBreadcrumbs([
    { label: tk.group },
    { label: tk.title, href: paths.list(kind) },
    { label: order.data?.number ?? "…" },
  ]);

  if (!read) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  if (order.isPending) {
    return (
      <div
        aria-busy="true"
        className="h-80 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
      />
    );
  }
  if (order.isError || !order.data) {
    return (
      <PageContainer>
        <Section>
          <QueryError error={order.error} onRetry={() => order.refetch()} />
        </Section>
      </PageContainer>
    );
  }
  const reload = () => order.refetch();
  return kind === "purchasing" ? (
    <PurchaseOrderView order={order.data as PurchaseOrder} reload={reload} />
  ) : (
    <SalesOrderView order={order.data as SalesOrder} reload={reload} />
  );
}
