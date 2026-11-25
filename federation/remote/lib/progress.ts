import { toHundredths } from "./money";

/** How much of an order has moved or been billed. Quantities in hundredths. */
export type Progress = {
  /** Quantity done, by order line id. */
  byLine: Map<string, bigint>;
  /** Share of the order done, 0 to 1, by value (by quantity when nothing has a price). */
  share: number;
  /** Lines not yet done in full. */
  openLines: number;
};

/** A share of two integers as a number from 0 to 1, for a progress bar. */
export function shareOf(part: bigint, whole: bigint): number {
  if (whole <= 0n) return 0;
  const capped = part < 0n ? 0n : part > whole ? whole : part;
  return Number((capped * 10_000n) / whole) / 10_000;
}

/**
 * Progress from the order's own lines: `pick` names the quantity of a line that counts (received,
 * billed, delivered or invoiced), as the order service reports it.
 */
export function progressOfLines<L extends { id: string; quantity: string; unit_price: string }>(
  lines: L[],
  pick: (line: L) => string | undefined,
): Progress {
  const done = new Map<string, bigint>();
  let value = 0n;
  let valueDone = 0n;
  let quantity = 0n;
  let quantityDone = 0n;
  let openLines = 0;
  for (const line of lines) {
    const ordered = toHundredths(line.quantity) ?? 0n;
    const price = toHundredths(line.unit_price) ?? 0n;
    const moved = toHundredths(pick(line) ?? "0") ?? 0n;
    done.set(line.id, moved);
    // More than ordered on one line never makes up for less on another.
    const counted = moved > ordered ? ordered : moved;
    if (counted < ordered) openLines += 1;
    value += ordered * price;
    valueDone += counted * price;
    quantity += ordered;
    quantityDone += counted;
  }
  const share = value > 0n ? shareOf(valueDone, value) : shareOf(quantityDone, quantity);
  // Never rounds up to "100%" while a line is still open.
  return { byLine: done, share: openLines > 0 ? Math.min(share, 0.99) : 1, openLines };
}
