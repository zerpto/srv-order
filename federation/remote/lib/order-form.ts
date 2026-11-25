import type { LineInput, Order, OrderInput, OrderKind, OrderUpdate } from "../api/types";
import type { Messages } from "../messages";
import { dueDateOf, partyIdOf } from "./order-view";
import { fromHundredths, lineSubtotal, toHundredths } from "./money";

export type LineValues = {
  /** Only for React keys. */
  key: string;
  itemId: string;
  description: string;
  quantity: string;
  unitPrice: string;
  /** Empty to take the item's account. */
  accountId: string;
  /** Empty to let the server take the item's or the default tax rate. */
  taxRateId: string;
};

export type OrderValues = {
  partyId: string;
  orderDate: string;
  /** Expected date (purchase) or delivery date (sales). */
  dueDate: string;
  currency: string;
  notes: string;
  lines: LineValues[];
};

/** The cells of a line that can carry an error. */
export type LineField = "item" | "description" | "quantity" | "unit_price";

/** The errors of one line, by cell. */
export type LineErrors = Partial<Record<LineField, string>>;

export type FormField = "partyId" | "orderDate" | "dueDate" | "currency" | "lines";

/**
 * Field errors of the form. `lines` is the message of the table as a whole; `lineCells[index]` holds
 * the errors of that line's cells (the array is sparse: lines without errors are empty).
 */
export type OrderErrors = Partial<Record<FormField, string>> & { lineCells?: LineErrors[] };

let counter = 0;
export function newLine(): LineValues {
  counter += 1;
  return {
    key: `line-${counter}`,
    itemId: "",
    description: "",
    quantity: "1",
    unitPrice: "",
    accountId: "",
    taxRateId: "",
  };
}

export function emptyOrder(): OrderValues {
  return {
    partyId: "",
    orderDate: new Date().toISOString().slice(0, 10),
    dueDate: "",
    currency: "IDR",
    notes: "",
    lines: [newLine()],
  };
}

export function orderToValues(order: Order): OrderValues {
  return {
    partyId: partyIdOf(order),
    orderDate: order.order_date,
    dueDate: dueDateOf(order) ?? "",
    currency: order.currency,
    notes: order.notes ?? "",
    lines: order.lines.map((line) => ({
      ...newLine(),
      itemId: line.item_id ?? "",
      description: line.description,
      quantity: line.quantity,
      unitPrice: line.unit_price,
      accountId: line.account_id,
      taxRateId: line.tax_rate_id ?? "",
    })),
  };
}

/** The values of a new draft copied from `order`: today's date, no expected or delivery date. */
export function duplicateValues(order: Order): OrderValues {
  return { ...orderToValues(order), orderDate: emptyOrder().orderDate, dueDate: "" };
}

/** The sum of the lines' subtotals, in hundredths; lines that do not parse count as zero. */
export function linesTotal(lines: LineValues[]): bigint {
  return lines.reduce((sum, line) => sum + (lineSubtotal(line.quantity, line.unitPrice) ?? 0n), 0n);
}

export function lineSubtotalText(line: LineValues): string {
  const subtotal = lineSubtotal(line.quantity, line.unitPrice);
  return subtotal === null ? "" : fromHundredths(subtotal);
}

const DATE = /^\d{4}-\d{2}-\d{2}$/;

/** Mirrors the API's rules so most mistakes are caught before sending. */
export function validateOrder(values: OrderValues, t: Messages["validation"]): OrderErrors {
  const errors: OrderErrors = {};
  if (!values.partyId) errors.partyId = t.partyRequired;
  if (!DATE.test(values.orderDate)) errors.orderDate = t.dateRequired;
  if (values.dueDate && !DATE.test(values.dueDate)) errors.dueDate = t.dateInvalid;
  else if (values.dueDate && values.dueDate < values.orderDate) errors.dueDate = t.dueBeforeOrder;
  if (!/^[A-Za-z]{3}$/.test(values.currency.trim())) errors.currency = t.currencyInvalid;
  if (values.lines.length === 0) {
    errors.lines = t.linesRequired;
  } else {
    const cells: LineErrors[] = [];
    values.lines.forEach((line, index) => {
      const found: LineErrors = {};
      const quantity = toHundredths(line.quantity);
      if (!line.description.trim()) found.description = t.lineDescription;
      if (quantity === null || quantity === 0n) found.quantity = t.lineQuantity;
      if (toHundredths(line.unitPrice) === null) found.unit_price = t.linePrice;
      if (!line.itemId && !line.accountId) found.item = t.lineAccount;
      if (Object.keys(found).length > 0) cells[index] = found;
    });
    const first = cells.find((found) => found !== undefined);
    if (first) {
      errors.lineCells = cells;
      // The table also says why, once, in words: the first problem found.
      errors.lines = Object.values(first)[0];
    }
  }
  return errors;
}

function lineBody(line: LineValues): LineInput {
  return {
    item_id: line.itemId || null,
    description: line.description.trim(),
    quantity: fromHundredths(toHundredths(line.quantity) ?? 0n),
    unit_price: fromHundredths(toHundredths(line.unitPrice) ?? 0n),
    ...(line.accountId ? { account_id: line.accountId } : {}),
    ...(line.taxRateId ? { tax_rate_id: line.taxRateId } : {}),
  };
}

/** `PurchaseOrderInput` or `SalesOrderInput`. */
export function orderToBody(kind: OrderKind, values: OrderValues): OrderInput {
  return {
    ...(kind === "purchasing" ? { vendor_id: values.partyId } : { customer_id: values.partyId }),
    order_date: values.orderDate,
    ...(values.dueDate
      ? kind === "purchasing"
        ? { expected_date: values.dueDate }
        : { delivery_date: values.dueDate }
      : {}),
    currency: values.currency.trim().toUpperCase(),
    notes: values.notes.trim() || null,
    lines: values.lines.map(lineBody),
  };
}

/** `PurchaseOrderUpdate` or `SalesOrderUpdate`: the whole form, with `null` clearing a date or note. */
export function orderToUpdate(kind: OrderKind, values: OrderValues): OrderUpdate {
  const body = orderToBody(kind, values);
  const due = values.dueDate || null;
  return {
    ...(kind === "purchasing" ? { vendor_id: body.vendor_id } : { customer_id: body.customer_id }),
    order_date: body.order_date,
    ...(kind === "purchasing" ? { expected_date: due } : { delivery_date: due }),
    currency: body.currency,
    notes: body.notes,
    lines: body.lines,
  };
}

/** The line cell an API detail such as `lines.2.unit_price` names. */
function lineCellOf(field: string): { index: number; cell: LineField } | undefined {
  const match = /^lines(?:\.|\[)(\d+)\]?\.([a-z_]+)$/.exec(field);
  if (!match) return undefined;
  const index = Number(match[1]);
  switch (match[2]) {
    case "item_id":
    case "account_id":
      return { index, cell: "item" };
    case "description":
      return { index, cell: "description" };
    case "quantity":
      return { index, cell: "quantity" };
    case "unit_price":
      return { index, cell: "unit_price" };
    default:
      return undefined;
  }
}

/** The form field an API validation detail (`vendor_id`, `lines.quantity`, ...) belongs to. */
export function formFieldOf(field: string | null): FormField | undefined {
  if (!field) return undefined;
  if (field.startsWith("lines")) return "lines";
  switch (field) {
    case "vendor_id":
    case "customer_id":
      return "partyId";
    case "order_date":
      return "orderDate";
    case "expected_date":
    case "delivery_date":
      return "dueDate";
    case "currency":
      return "currency";
    default:
      return undefined;
  }
}

/**
 * Places the details of a `422` on the form: `lines.N.field` on that line's cell, any other line
 * problem (no index, or a field with no cell) on the table as a whole, the rest on their fields.
 */
export function placeDetails(details: { field: string | null; message: string }[]): OrderErrors {
  const placed: OrderErrors = {};
  for (const detail of details) {
    const cell = detail.field ? lineCellOf(detail.field) : undefined;
    if (cell) {
      const cells = placed.lineCells ?? [];
      cells[cell.index] = { ...cells[cell.index], [cell.cell]: detail.message };
      placed.lineCells = cells;
      continue;
    }
    const field = formFieldOf(detail.field);
    if (field) placed[field] = detail.message;
  }
  return placed;
}
