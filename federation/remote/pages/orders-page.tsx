import { ClipboardDocumentListIcon, ShoppingCartIcon } from "@heroicons/react/24/outline";
import {
  DocumentDuplicateIcon,
  EyeIcon,
  PencilSquareIcon,
  PlusIcon,
} from "@heroicons/react/20/solid";
import {
  Alert,
  type Column,
  ComboboxField,
  DataTable,
  EmptyState,
  PageContainer,
  PageHeader,
  QueryError,
  RowMenu,
  Section,
  Stat,
  SegmentedControl,
  TextField,
  TextLink,
  useDebouncedValue,
} from "@zerpto/ui";
import { useState } from "react";
import type { Order, OrderKind, OrderSort, OrderStatus } from "../api/types";
import { PURCHASE_STATUSES, SALES_STATUSES } from "../api/types";
import { useParties, usePartyNames } from "../api/use-order";
import { useOrderList } from "../api/use-order-list";
import { StatusBadge } from "../components/status-badge";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { type Notice, takeFlash } from "../lib/flash";
import { formatDecimal, formatMoney, fromHundredths, toHundredths } from "../lib/money";
import { dueDateOf, isEditable, partyIdOf } from "../lib/order-view";
import { useUrlParam } from "../lib/use-url-param";
import { orderAccess } from "../permissions";
import { paths } from "../router";

/** What the API can sort by; a column's id is its field. */
const SORTS: readonly OrderSort[] = [
  "-created_at",
  "created_at",
  "-order_date",
  "order_date",
  "-number",
  "number",
];

/** `/order/purchasing` or `/order/sales`: the list with search by party, status and dates. */
export function OrdersPage({ kind }: { kind: OrderKind }) {
  const { permissions } = useHost();
  if (!orderAccess(permissions, kind).read) {
    return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  }
  return <OrderList kind={kind} />;
}

function OrderList({ kind }: { kind: OrderKind }) {
  const { t, permissions, locale, navigate } = useHost();
  const tk = t[kind];
  const { manage } = orderAccess(permissions, kind);
  const statuses: readonly string[] = kind === "purchasing" ? PURCHASE_STATUSES : SALES_STATUSES;
  const [status, setStatus] = useUrlParam<string>("status", "all", ["all", ...statuses]);
  const [sort, setSort] = useUrlParam<OrderSort>("sort", "-created_at", SORTS);
  const [partyId, setPartyId] = useState("");
  const [query, setQuery] = useState("");
  const [search, setSearch] = useState("");
  const [from, setFrom] = useState("");
  const [to, setTo] = useState("");
  // The notice left by the page that sent the user here, on a host without toasts.
  const [notice, setNotice] = useState<Notice | null>(takeFlash);

  const list = useOrderList(kind, {
    status: status === "all" ? undefined : (status as OrderStatus),
    partyId: partyId || undefined,
    sort,
    from: from || undefined,
    to: to || undefined,
  });
  const parties = useParties(kind, useDebouncedValue(query.trim()));
  const names = usePartyNames(kind, list.rows.map(partyIdOf));
  // A user who may not read vendors or customers gets no column and no filter for them.
  const canNameParties = parties.error?.status !== 403 && names.error?.status !== 403;
  const nameOf = (order: Order) => names.data?.[partyIdOf(order)] ?? "—";
  const [chosen, setChosen] = useState<{ value: string; label: string } | null>(null);

  const date = (value: string | null) => (value ? formatDate(value, locale) : "—");
  const number = (value: string) => formatDecimal(value, locale);

  // The API cannot search orders, so the box searches what is loaded: number, party, note, lines.
  const wanted = search.trim().toLocaleLowerCase();
  const shown = list.rows.filter(
    (order) =>
      !wanted ||
      [order.number, nameOf(order), order.notes, ...order.lines.map((line) => line.description)]
        .filter(Boolean)
        .some((text) => String(text).toLocaleLowerCase().includes(wanted)),
  );
  const currencies = new Set(list.rows.map((order) => order.currency));
  const sameCurrency = currencies.size === 1 ? [...currencies][0] : null;
  const valueShown = sameCurrency
    ? fromHundredths(list.rows.reduce((sum, order) => sum + (toHundredths(order.total) ?? 0n), 0n))
    : null;
  const draftsShown = list.rows.filter((order) => order.status === "draft").length;

  const columns: Column<Order>[] = [
    {
      id: "number",
      header: t.columns.number,
      frozen: true,
      sortable: true,
      cell: (order) => (
        <>
          <TextLink href={paths.order(kind, order.id)} className="font-mono font-medium">
            {order.number}
          </TextLink>
          <span className="mt-1 flex flex-col items-start gap-1 text-zinc-500 lg:hidden dark:text-zinc-400">
            {canNameParties && <span>{nameOf(order)}</span>}
            <span>
              {tk.dueDate}: {date(dueDateOf(order))}
            </span>
            <StatusBadge status={order.status} />
          </span>
        </>
      ),
    },
    ...(canNameParties
      ? [
          {
            id: "party",
            header: tk.party,
            hideBelow: "lg",
            cell: (order) => <span className="block max-w-56 truncate">{nameOf(order)}</span>,
          } satisfies Column<Order>,
        ]
      : []),
    {
      id: "order_date",
      header: t.columns.orderDate,
      hideBelow: "xl",
      sortable: true,
      cell: (order) => date(order.order_date),
    },
    {
      id: "due",
      header: tk.dueDate,
      hideBelow: "lg",
      cell: (order) => date(dueDateOf(order)),
    },
    {
      id: "status",
      header: t.common.status,
      hideBelow: "lg",
      cell: (order) => <StatusBadge status={order.status} />,
    },
    {
      id: "lines",
      header: t.columns.lines,
      align: "right",
      hideBelow: "xl",
      cell: (order) => order.lines.length,
    },
    {
      id: "subtotal",
      header: t.detail.subtotal,
      align: "right",
      hideBelow: "xl",
      cell: (order) => number(order.subtotal),
    },
    {
      id: "tax",
      header: t.detail.taxTotal,
      align: "right",
      hideBelow: "xl",
      cell: (order) => number(order.tax_total),
    },
    {
      id: "total",
      header: t.columns.total,
      align: "right",
      cell: (order) => (
        <span className="font-medium text-zinc-900 dark:text-white">
          {formatMoney(order.total, order.currency, locale)}
        </span>
      ),
    },
    {
      id: "updated",
      header: t.columns.updated,
      hideBelow: "xl",
      cell: (order) => date(order.updated_at),
    },
    {
      id: "menu",
      header: t.columns.actions,
      srOnly: true,
      narrow: true,
      cell: (order) => (
        <RowMenu
          items={[
            {
              label: t.common.open,
              icon: EyeIcon,
              onClick: () => navigate(paths.order(kind, order.id)),
            },
            {
              label: t.common.edit,
              icon: PencilSquareIcon,
              hidden: !manage || !isEditable(order.status),
              onClick: () => navigate(paths.edit(kind, order.id)),
            },
            {
              label: t.doc.duplicate,
              icon: DocumentDuplicateIcon,
              hidden: !manage,
              onClick: () =>
                navigate(`${paths.create(kind)}?duplicate=${encodeURIComponent(order.id)}`),
            },
          ]}
        />
      ),
    },
  ];

  const createButton = manage ? (
    <TextLink href={paths.create(kind)} variant="primary">
      <PlusIcon aria-hidden="true" className="size-4" />
      {tk.create}
    </TextLink>
  ) : undefined;

  const filtered = status !== "all" || partyId !== "" || from !== "" || to !== "";
  const sortField = sort.replace(/^-/, "");

  return (
    <PageContainer>
      <PageHeader
        icon={kind === "purchasing" ? ShoppingCartIcon : ClipboardDocumentListIcon}
        title={tk.title}
        actions={createButton}
      />
      {notice && (
        <Alert tone={notice.tone} className="mb-3">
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
      <div className="mb-3 grid gap-3 sm:grid-cols-3">
        <Stat
          label={t.summary.orders}
          value={list.isPending ? "…" : String(list.totalItems)}
          note={filtered ? t.summary.filtered : undefined}
        />
        <Stat
          label={t.summary.value}
          value={valueShown && sameCurrency ? formatMoney(valueShown, sameCurrency, locale) : "—"}
          note={t.summary.ofLoaded(list.rows.length)}
        />
        <Stat
          label={t.summary.drafts}
          value={String(draftsShown)}
          note={t.summary.ofLoaded(list.rows.length)}
        />
      </div>
      <Section>
        <DataTable
          list={{ ...list, rows: shown }}
          isSearchable
          searchValue={search}
          onSearchChange={setSearch}
          searchPlaceholder={t.summary.search}
          searchLabel={t.summary.search}
          columns={columns}
          rowKey={(order) => order.id}
          filtered={filtered || wanted !== ""}
          sort={
            sortField === "created_at"
              ? []
              : [{ id: sortField, direction: sort.startsWith("-") ? "desc" : "asc" }]
          }
          // The API sorts by one field: the column pressed last wins.
          onSortChange={(next) => {
            const last = next.at(-1);
            if (!last) return setSort("-created_at");
            setSort(`${last.direction === "desc" ? "-" : ""}${last.id}` as OrderSort);
          }}
          filters={
            <div className="flex flex-wrap items-center gap-3">
              <SegmentedControl
                label={t.common.status}
                size="sm"
                value={status}
                onChange={setStatus}
                options={[
                  { value: "all", label: t.common.all },
                  ...statuses.map((value) => ({ value, label: t.status[value] ?? value })),
                ]}
              />
              {canNameParties && (
                <div className="w-56">
                  <ComboboxField
                    compact
                    label={tk.party}
                    value={partyId}
                    selected={partyId ? chosen : null}
                    onChange={(value) => {
                      const party = parties.data?.find((candidate) => candidate.id === value);
                      setChosen(party ? { value, label: party.name } : null);
                      setPartyId(value);
                    }}
                    onSearch={setQuery}
                    loading={parties.isPending}
                    options={[
                      { value: "", label: tk.partyAll },
                      ...(parties.data ?? []).map((party) => ({
                        value: party.id,
                        label: party.name,
                        description: party.code,
                      })),
                    ]}
                    placeholder={tk.partyAll}
                    emptyText={t.form.noParties}
                  />
                </div>
              )}
              <TextField
                label={t.common.from}
                type="date"
                compact
                value={from}
                onChange={(event) => setFrom(event.target.value)}
              />
              <TextField
                label={t.common.to}
                type="date"
                compact
                value={to}
                onChange={(event) => setTo(event.target.value)}
              />
            </div>
          }
          empty={
            <EmptyState
              icon={ClipboardDocumentListIcon}
              title={tk.empty}
              description={tk.emptyBody}
              action={createButton}
            />
          }
        />
      </Section>
    </PageContainer>
  );
}
