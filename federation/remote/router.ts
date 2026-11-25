import { BASE_ROUTE } from "./extension";
import type { OrderKind } from "./api/types";

export type Route =
  | { page: "list"; kind: OrderKind }
  | { page: "form"; kind: OrderKind; id?: string }
  | { page: "detail"; kind: OrderKind; id: string }
  | { page: "not-found" };

/** App paths of the extension's pages. Build every link with these. */
export const paths = {
  overview: BASE_ROUTE,
  list: (kind: OrderKind) => `${BASE_ROUTE}/${kind}`,
  create: (kind: OrderKind) => `${BASE_ROUTE}/${kind}/new`,
  order: (kind: OrderKind, id: string) => `${BASE_ROUTE}/${kind}/${encodeURIComponent(id)}`,
  edit: (kind: OrderKind, id: string) => `${BASE_ROUTE}/${kind}/${encodeURIComponent(id)}/edit`,
};

/**
 * A vendor (`purchasing`) or customer (`sales`) payment's page in the payment extension, by the id
 * its API gives. Link it only for a user with payment's `ap.read` or `ar.read` respectively.
 */
export const paymentPath = (kind: OrderKind, paymentId: string) =>
  `/payment/${kind === "purchasing" ? "ap" : "ar"}/${encodeURIComponent(paymentId)}`;

const KINDS: readonly string[] = ["purchasing", "sales"];

/** Which page the host's current pathname asks for. `/order` itself opens the purchase orders. */
export function matchRoute(path: string): Route {
  const clean = path.replace(/\/+$/, "") || "/";
  if (clean === BASE_ROUTE) return { page: "list", kind: "purchasing" };
  if (!clean.startsWith(`${BASE_ROUTE}/`)) return { page: "not-found" };
  const [kind, id, action, ...rest] = clean.slice(BASE_ROUTE.length + 1).split("/");
  if (!KINDS.includes(kind) || rest.length > 0) return { page: "not-found" };
  const orderKind = kind as OrderKind;
  if (id === undefined) return { page: "list", kind: orderKind };
  if (id === "new")
    return action === undefined ? { page: "form", kind: orderKind } : { page: "not-found" };
  const orderId = decodeURIComponent(id);
  if (action === undefined) return { page: "detail", kind: orderKind, id: orderId };
  if (action === "edit") return { page: "form", kind: orderKind, id: orderId };
  return { page: "not-found" };
}
