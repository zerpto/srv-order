import { Alert, PageContainer, PageHeader, QueryError, Section, TextLink } from "@zerpto/ui";
import type { OrderKind } from "../api/types";
import { useOrder, useParty } from "../api/use-order";
import { OrderFlow } from "../components/order-flow";
import { OrderForm } from "../components/order-form";
import { OrderPartyLine } from "../components/party-line";
import { useHost } from "../host";
import { isEditable, partyIdOf } from "../lib/order-view";
import { useBreadcrumbs } from "../lib/use-breadcrumbs";
import { orderAccess } from "../permissions";
import { paths } from "../router";

/**
 * `/order/{kind}/new` (no id) or `/order/{kind}/{id}/edit`: write a draft, or change one. A new order
 * can start from another with `?duplicate=<order id>`, or else from its party with `?vendor=<id>`
 * (purchase) or `?customer=<id>` (sales).
 */
export function OrderFormPage({ kind, id }: { kind: OrderKind; id?: string }) {
  const { permissions, t, search } = useHost();
  const { manage } = orderAccess(permissions, kind);
  const existing = useOrder(kind, manage ? id : undefined);
  const query = new URLSearchParams(search);
  const copyOf = id ? null : query.get("duplicate");
  const source = useOrder(kind, manage && copyOf ? copyOf : undefined);
  const partyParam = kind === "purchasing" ? "vendor" : "customer";
  const startWith = id || copyOf ? null : query.get(partyParam);
  const startParty = useParty(kind, manage && startWith ? startWith : undefined);
  const tk = t[kind];
  const notDraftParty = useParty(
    kind,
    existing.data && !isEditable(existing.data.status) ? partyIdOf(existing.data) : undefined,
  );

  // Editing: "… › Sales orders › SO-0001 › Edit" (never the raw id). A new order keeps the host's trail,
  // which already reads "… › New".
  useBreadcrumbs(
    id
      ? [
          { label: tk.group },
          { label: tk.title, href: paths.list(kind) },
          { label: existing.data?.number ?? "…", href: paths.order(kind, id) },
          { label: t.common.edit },
        ]
      : [],
  );

  // Writing needs `manage`; the API checks too.
  if (!manage) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  // The form waits for what it starts from, so a late answer never replaces what the user chose.
  if (
    (id && existing.isPending) ||
    (copyOf && source.isPending) ||
    (startWith && startParty.isPending)
  ) {
    return (
      <div
        aria-busy="true"
        className="h-80 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
      />
    );
  }
  if (id && existing.isError) {
    return (
      <PageContainer>
        <Section>
          <QueryError error={existing.error} onRetry={() => existing.refetch()} />
        </Section>
      </PageContainer>
    );
  }
  if (copyOf && source.isError) {
    return (
      <PageContainer>
        <Section>
          <QueryError error={source.error} onRetry={() => source.refetch()} />
        </Section>
      </PageContainer>
    );
  }
  const order = existing.data;
  if (order && !isEditable(order.status)) {
    return (
      <PageContainer>
        <PageHeader title={t.doc.notDraftTitle(order.number)} />
        <Alert tone="info" className="mb-3">
          {tk.notEditable}
        </Alert>
        <div className="mb-3 flex flex-col gap-3">
          <OrderFlow kind={kind} order={order} />
          <OrderPartyLine
            kind={kind}
            party={notDraftParty.data}
            failure={notDraftParty.error}
            currency={order.currency}
          />
        </div>
        <TextLink href={paths.order(kind, order.id)} variant="secondary">
          {t.doc.openOrder}
        </TextLink>
      </PageContainer>
    );
  }
  return (
    <OrderForm
      key={id ?? copyOf ?? startWith ?? "new"}
      kind={kind}
      order={order}
      source={source.data}
      // An unknown, archived or unreadable party leaves the form empty.
      partyId={startParty.data?.status === "active" ? startParty.data.id : undefined}
    />
  );
}
