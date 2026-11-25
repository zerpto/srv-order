import {
  ComboboxField,
  EditableTable,
  MoneyField,
  SelectField,
  TableTotals,
  TextField,
  useDebouncedValue,
} from "@zerpto/ui";
import { useState } from "react";
import type { ItemOption, OrderKind } from "../api/types";
import { useAccounts, useItemSearch, useLineItems, usePartyItems } from "../api/use-order";
import { useHost } from "../host";
import { moneyPlaces } from "../lib/currency";
import { formatDate } from "../lib/dates";
import { formatDecimal, formatMoney, fromHundredths } from "../lib/money";
import {
  type LineErrors,
  type LineValues,
  linesTotal,
  lineSubtotalText,
  newLine,
} from "../lib/order-form";
import { SoonBadge } from "./soon";

/**
 * The lines of a draft, in the shared `EditableTable`: item (frozen, searched in inventory),
 * description, quantity, the item's unit, unit price, account and each line's amount, with the
 * totals under it. Amounts are typed as decimal text and worked out as integers (see
 * `lib/money.ts`); tax is the server's. `cellErrors[index]` marks the cells of that line; `error`
 * is the message of the table.
 */
export function LinesEditor({
  kind,
  partyId,
  lines,
  onChange,
  currency,
  disabled,
  error,
  cellErrors,
}: {
  kind: OrderKind;
  /** The vendor or customer, for the last price under each item. */
  partyId?: string;
  lines: LineValues[];
  onChange: (lines: LineValues[]) => void;
  currency: string;
  disabled?: boolean;
  error?: string;
  cellErrors?: LineErrors[];
}) {
  const { t, locale } = useHost();
  const tf = t.form;
  const [query, setQuery] = useState("");
  const search = useDebouncedValue(query.trim());
  const found = useItemSearch(search);
  const accounts = useAccounts();
  const history = usePartyItems(kind, partyId || undefined);
  // The items already on the lines, which a search may no longer list.
  const named = useLineItems(lines.map((line) => line.itemId).filter(Boolean));
  const [picked, setPicked] = useState<Record<string, ItemOption>>({});

  const itemOf = (id: string) =>
    picked[id] ?? named.data?.[id] ?? found.data?.find((item) => item.id === id);
  const option = (item: ItemOption) => ({
    value: item.id,
    label: item.name,
    description: item.sku,
  });
  const itemOptions = [{ value: "", label: tf.itemNone }, ...(found.data ?? []).map(option)];
  const accountOptions = [
    { value: "", label: tf.accountDefault },
    ...(accounts.data ?? [])
      .filter((account) => account.is_postable)
      .map((account) => ({ value: account.id, label: `${account.code} · ${account.name}` })),
  ];

  const places = moneyPlaces(currency);
  const validCurrency = /^[A-Z]{3}$/.test(currency);

  const patch = (key: string, change: Partial<LineValues>) =>
    onChange(lines.map((line) => (line.key === key ? { ...line, ...change } : line)));

  function pickItem(line: LineValues, itemId: string) {
    const item = itemOf(itemId);
    if (!item) return patch(line.key, { itemId });
    setPicked((current) => ({ ...current, [item.id]: item }));
    const price = kind === "purchasing" ? item.purchase_price : item.sales_price;
    patch(line.key, {
      itemId,
      description: item.name,
      // Item prices are in their own currency: nothing is converted.
      unitPrice: price && price.currency === currency ? price.amount : "",
    });
  }

  const sum = fromHundredths(linesTotal(lines));
  const total = /^[A-Z]{3}$/.test(currency)
    ? formatMoney(sum, currency, locale)
    : formatDecimal(sum, locale);

  return (
    <>
      {(found.isError || accounts.isError) && (
        <p role="alert" className="text-danger-700 dark:text-danger-400 px-5 pb-2 text-sm">
          {tf.lookupFailed}
        </p>
      )}
      <EditableTable<LineValues>
        frozenWidth="18rem"
        columns={[
          {
            id: "item",
            header: tf.item,
            frozen: true,
            cell: ({ row, index, disabled: off }) => {
              const item = row.itemId ? itemOf(row.itemId) : undefined;
              const last = row.itemId ? history.data?.[row.itemId] : undefined;
              return (
                <>
                  <ComboboxField
                    seamless
                    label={tf.item}
                    value={row.itemId}
                    selected={
                      row.itemId ? (item ? option(item) : { value: row.itemId, label: "…" }) : null
                    }
                    onChange={(value) => pickItem(row, value)}
                    onSearch={setQuery}
                    loading={found.isPending}
                    options={itemOptions}
                    placeholder={tf.itemPlaceholder}
                    emptyText={tf.noItems}
                    error={cellErrors?.[index]?.item}
                    disabled={off}
                  />
                  {row.itemId && history.isSuccess && (
                    <p className="px-3 pb-1.5 text-xs whitespace-normal text-zinc-500 dark:text-zinc-400">
                      {last
                        ? tf.lastPrice[kind](
                            formatMoney(last.last_unit_price, currency, locale),
                            formatDate(last.last_order_date, locale),
                          )
                        : tf.neverOrdered[kind]}
                    </p>
                  )}
                </>
              );
            },
          },
          {
            id: "description",
            header: tf.description,
            cell: ({ row, index, disabled: off }) => (
              <TextField
                seamless
                label={tf.description}
                value={row.description}
                onChange={(event) => patch(row.key, { description: event.target.value })}
                error={cellErrors?.[index]?.description}
                disabled={off}
              />
            ),
          },
          {
            id: "quantity",
            header: tf.quantity,
            align: "right",
            className: "w-24",
            cell: ({ row, index, disabled: off }) => (
              <TextField
                seamless
                label={tf.quantity}
                inputMode="decimal"
                align="right"
                value={row.quantity}
                onChange={(event) => patch(row.key, { quantity: event.target.value })}
                error={cellErrors?.[index]?.quantity}
                disabled={off}
              />
            ),
          },
          {
            id: "unit",
            header: tf.unit,
            className: "w-20",
            cell: ({ row }) => (
              <span className="block px-3 py-2 text-zinc-500 dark:text-zinc-400">
                {(row.itemId && itemOf(row.itemId)?.unit) || ""}
              </span>
            ),
          },
          {
            id: "unit_price",
            header: tf.unitPrice,
            align: "right",
            className: "w-48",
            cell: ({ row, index, disabled: off }) => (
              <MoneyField
                seamless
                label={tf.unitPrice}
                currency={validCurrency ? currency : undefined}
                decimals={places}
                value={row.unitPrice}
                onChange={(value) => patch(row.key, { unitPrice: value })}
                error={cellErrors?.[index]?.unit_price}
                disabled={off}
              />
            ),
          },
          {
            id: "tax",
            header: (
              <span title={t.soon.taxHint} className="inline-flex items-center gap-1.5">
                {tf.tax}
                <SoonBadge />
              </span>
            ),
            className: "w-40",
            // Waits for a tax service. A rate a line already carries stays selected, and is saved.
            cell: ({ row }) => (
              <SelectField
                seamless
                label={tf.tax}
                value={row.taxRateId}
                onChange={() => {}}
                options={[
                  { value: row.taxRateId, label: row.taxRateId ? tf.taxKept : tf.taxDefault },
                ]}
                disabled
              />
            ),
          },
          {
            id: "account",
            header: tf.account,
            className: "w-56",
            cell: ({ row, disabled: off }) => (
              <SelectField
                seamless
                label={tf.account}
                value={row.accountId}
                onChange={(value) => patch(row.key, { accountId: value })}
                options={accountOptions}
                disabled={off}
              />
            ),
          },
          {
            id: "line_total",
            header: tf.lineTotal,
            align: "right",
            className: "w-36",
            cell: ({ row }) => (
              <span className="block px-3 py-2 font-medium text-zinc-900 dark:text-white">
                {lineSubtotalText(row) ? formatDecimal(lineSubtotalText(row), locale) : "—"}
              </span>
            ),
          },
        ]}
        rows={lines}
        rowKey={(line) => line.key}
        onAddRow={() => onChange([...lines, newLine()])}
        onRemoveRow={(index) => onChange(lines.filter((_, i) => i !== index))}
        addLabel={tf.addLine}
        disabled={disabled}
        error={error}
        footer={
          <TableTotals
            rows={[
              { label: tf.subtotal, value: total },
              { label: tf.tax, value: "—" },
              { label: tf.total, value: total, strong: true },
            ]}
            note={tf.taxNote}
          />
        }
      />
    </>
  );
}
