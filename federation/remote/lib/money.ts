/**
 * Decimal strings with two decimals, worked as scaled integers (hundredths) so no float is ever
 * involved. The API sends and takes `"52000.00"`.
 */

const DECIMAL = /^\d+(\.\d{1,2})?$/;

/** `"12.5"` is `1250n`; `null` when the text is not a non-negative decimal of at most two places. */
export function toHundredths(text: string): bigint | null {
  const value = text.trim();
  if (!DECIMAL.test(value)) return null;
  const [whole, fraction = ""] = value.split(".");
  return BigInt(whole) * 100n + BigInt(fraction.padEnd(2, "0"));
}

/** `1250n` is `"12.50"`. */
export function fromHundredths(value: bigint): string {
  const negative = value < 0n;
  const abs = negative ? -value : value;
  const whole = abs / 100n;
  const fraction = (abs % 100n).toString().padStart(2, "0");
  return `${negative ? "-" : ""}${whole}.${fraction}`;
}

/** `quantity x unit price`, rounded half up to two decimals, or `null` when either is invalid. */
export function lineSubtotal(quantity: string, unitPrice: string): bigint | null {
  const q = toHundredths(quantity);
  const p = toHundredths(unitPrice);
  if (q === null || p === null) return null;
  return (q * p + 50n) / 100n;
}

/** `"1234567.5"` shown as `1,234,567.50` (`en`) or `1.234.567,50` (`id`). */
export function formatDecimal(text: string, locale: "en" | "id"): string {
  const hundredths = toHundredths(text.replace(/^-/, ""));
  if (hundredths === null) return text;
  const [whole, fraction] = fromHundredths(hundredths).split(".");
  const [group, point] = locale === "id" ? [".", ","] : [",", "."];
  const grouped = whole.replace(/\B(?=(\d{3})+(?!\d))/g, group);
  return `${text.startsWith("-") ? "-" : ""}${grouped}${point}${fraction}`;
}

/** `formatDecimal` without a fraction of zeros: `100`, `2.50`. For quantities. */
export function formatQuantity(text: string, locale: "en" | "id"): string {
  return formatDecimal(text, locale).replace(locale === "id" ? /,00$/ : /\.00$/, "");
}

/** `formatDecimal` with the currency code in front: `IDR 1,234.00`. */
export function formatMoney(text: string, currency: string, locale: "en" | "id"): string {
  return `${currency} ${formatDecimal(text, locale)}`;
}
