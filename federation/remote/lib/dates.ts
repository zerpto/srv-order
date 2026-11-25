import type { ExtensionLocale } from "@zerpto/ui/extension";

const LOCALES: Record<ExtensionLocale, string> = { en: "en-GB", id: "id-ID" };

/**
 * A date as people read it in the user's language: `6 Dec 2026` / `6 Des 2026`. Takes a date-only
 * `"2026-12-06"` (read as that calendar day, never shifted by the time zone) or a full timestamp.
 * Anything it can't read is returned as it came.
 */
export function formatDate(text: string, locale: ExtensionLocale): string {
  const day = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text);
  const date = day ? new Date(Number(day[1]), Number(day[2]) - 1, Number(day[3])) : new Date(text);
  if (Number.isNaN(date.getTime())) return text;
  return new Intl.DateTimeFormat(LOCALES[locale], {
    day: "numeric",
    month: "short",
    year: "numeric",
  }).format(date);
}

/** How far a date-only `"2026-12-06"` is from today, in words: `in 3 days`, `2 days ago`. */
export function relativeDay(text: string, locale: ExtensionLocale): string | null {
  const day = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text);
  if (!day) return null;
  const now = new Date();
  const days = Math.round(
    (Date.UTC(Number(day[1]), Number(day[2]) - 1, Number(day[3])) -
      Date.UTC(now.getFullYear(), now.getMonth(), now.getDate())) /
      86_400_000,
  );
  return new Intl.RelativeTimeFormat(LOCALES[locale], { numeric: "auto" }).format(days, "day");
}
