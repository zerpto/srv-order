/**
 * How many digits a money input takes after the decimal separator: the currencies without a minor
 * unit take none, every other has cents.
 */
const WHOLE = new Set(["IDR", "JPY", "KRW", "VND"]);

export const moneyPlaces = (currency: string) => (WHOLE.has(currency) ? 0 : 2);
