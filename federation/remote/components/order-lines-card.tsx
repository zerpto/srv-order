import { ListBulletIcon } from "@heroicons/react/24/outline";
import { type Column, DataTable, DocCard, DocFooter, EmptyState, type TableList } from "@zerpto/ui";
import { useState } from "react";
import type { ItemOption, Order, PurchaseOrderLine, SalesOrderLine } from "../api/types";
import { useHost } from "../host";
import { formatDecimal, formatMoney, formatQuantity, fromHundredths } from "../lib/money";
import { LineProgress, type ProgressTrack } from "./line-progress";
import { TABLE_BODY } from "./table-card";

/** All the lines are loaded with the order: nothing pending, no further pages. */
function staticList<T>(rows: T[]): TableList<T> {
  return {
    rows,
    isPending: false,
    isError: false,
    error: null,
    refetch: () => {},
    hasNextPage: false,
    isFetchingNextPage: false,
    fetchNextPage: () => {},
  };
}

type Row = { no: number; line: PurchaseOrderLine | SalesOrderLine; item: ItemOption | undefined };

/**
 * The lines of an order with a search over names and codes, the note and the totals.
 *
 * `tracks` are the quantities the page knows have moved or been billed; a quantity it cannot read
 * has no track. `trackStyle` draws them as bars in one column, or as a column of numbers each.
 */
export function OrderLinesCard({
  order,
  items,
  tracks,
  trackStyle,
  subtitle,
}: {
  order: Order;
  items: Record<string, ItemOption>;
  tracks: ProgressTrack[];
  trackStyle: "bars" | "numbers";
  subtitle: string;
}) {
  const { t, locale } = useHost();
  const td = t.detail;
  const tx = t.doc;
  const [query, setQuery] = useState("");

  const rows: Row[] = order.lines.map((line, index) => ({
    no: index + 1,
    line,
    item: line.item_id ? items[line.item_id] : undefined,
  }));
  const wanted = query.trim().toLocaleLowerCase();
  const shown = rows.filter(
    (row) =>
      !wanted ||
      [row.line.description, row.item?.sku].some((text) =>
        text?.toLocaleLowerCase().includes(wanted),
      ),
  );
  const hasCodes = rows.some((row) => row.item);
  const money = (value: string) => formatMoney(value, order.currency, locale);

  const progressColumns: Column<Row>[] =
    tracks.length === 0
      ? []
      : trackStyle === "bars"
        ? [
            {
              id: "progress",
              header: tx.progress,
              hideBelow: "sm",
              cell: (row) => (
                <LineProgress
                  lineId={row.line.id}
                  quantity={row.line.quantity}
                  unit={row.item?.unit}
                  tracks={tracks}
                  locale={locale}
                />
              ),
            },
          ]
        : tracks.map((track) => ({
            id: track.id,
            header: track.label,
            align: "right",
            hideBelow: "lg",
            cell: (row) =>
              formatQuantity(fromHundredths(track.byLine.get(row.line.id) ?? 0n), locale),
          }));

  const columns: Column<Row>[] = [
    {
      // Frozen: stays at the card's edge while the figures scroll sideways under it. Only a first
      // column can be frozen, so the line number sits inside it.
      id: "item",
      header: tx.item,
      frozen: true,
      cell: (row) => (
        <span className="flex max-w-[26rem] min-w-0 items-baseline gap-2">
          <span className="w-6 shrink-0 text-zinc-400 tabular-nums">{row.no}</span>
          <span
            className="truncate font-medium text-zinc-900 dark:text-white"
            title={row.line.description}
          >
            {row.line.description}
          </span>
          {row.item && (
            <span className="shrink-0 font-mono text-[11px] text-zinc-500 xl:hidden dark:text-zinc-400">
              {row.item.sku}
            </span>
          )}
        </span>
      ),
    },
    ...(hasCodes
      ? [
          {
            id: "code",
            header: tx.code,
            hideBelow: "xl",
            cell: (row) => (
              <span className="font-mono text-[11px] text-zinc-500 dark:text-zinc-400">
                {row.item?.sku}
              </span>
            ),
          } satisfies Column<Row>,
        ]
      : []),
    {
      id: "qty",
      header: tx.qty,
      align: "right",
      cell: (row) => (
        <>
          <span className="text-zinc-900 dark:text-white">
            {formatQuantity(row.line.quantity, locale)}
          </span>
          {row.item?.unit && (
            <span className="text-zinc-500 dark:text-zinc-400"> {row.item.unit}</span>
          )}
        </>
      ),
    },
    ...(trackStyle === "numbers" ? progressColumns : []),
    {
      id: "price",
      header: tx.unitPrice(order.currency),
      align: "right",
      hideBelow: "md",
      cell: (row) => formatDecimal(row.line.unit_price, locale),
    },
    ...(trackStyle === "bars" ? progressColumns : []),
    {
      id: "amount",
      header: tx.amount(order.currency),
      align: "right",
      cell: (row) => (
        <span className="font-medium text-zinc-900 dark:text-white">
          {formatDecimal(row.line.line_subtotal, locale)}
        </span>
      ),
    },
  ];

  return (
    <DocCard title={tx.items} subtitle={subtitle} bodyClassName={TABLE_BODY}>
      <DataTable
        list={staticList(shown)}
        columns={columns}
        rowKey={(row) => row.line.id}
        empty={<EmptyState icon={ListBulletIcon} title={td.noLines} />}
        filtered={wanted !== ""}
        isSearchable
        searchValue={query}
        onSearchChange={setQuery}
        searchPlaceholder={tx.search}
        searchLabel={tx.search}
      />
      {/* The order has one free-text note: shown as written, not as a bulleted list. */}
      <div className="[&_li]:whitespace-pre-wrap [&_ul]:list-none [&_ul]:pl-0">
        <DocFooter
          notesTitle={order.notes ? td.notes : ""}
          notes={order.notes ? [order.notes] : []}
          totals={[
            { label: td.subtotal, value: money(order.subtotal) },
            { label: td.taxTotal, value: money(order.tax_total) },
            { label: td.total, value: money(order.total), emphasis: "grand" },
          ]}
        />
      </div>
    </DocCard>
  );
}
