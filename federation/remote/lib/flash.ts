export type Notice = { message: string; tone: "success" | "error" };

/**
 * A one-shot notice carried across a navigation (after saving, the order page shows "saved"). It
 * lives in memory only: the host keeps the extension mounted while moving between its pages, and a
 * reload simply drops it.
 */
let pending: Notice | null = null;

/** The notice set before the last navigation, once. */
export function takeFlash(): Notice | null {
  const notice = pending;
  pending = null;
  return notice;
}

/**
 * Tells the user how something went: as a toast when the host offers one (`notify`), otherwise as
 * a flash the next page shows in a banner.
 */
export function announce(
  notify: ((message: string, tone?: Notice["tone"]) => void) | undefined,
  message: string,
  tone: Notice["tone"] = "success",
) {
  if (notify) notify(message, tone);
  else pending = { message, tone };
}
