import { EXTENSION_KEY } from "./extension";
import type { OrderKind } from "./api/types";

/** The permissions `manifest.yaml` declares, as the host passes them. */
export const permissionKeys = [
  "purchasing.read",
  "purchasing.manage",
  "sales.read",
  "sales.manage",
].map((permission) => `zerpto.${EXTENSION_KEY}.${permission}`);

/**
 * What the user may do with purchase orders (`purchasing`) or sales orders (`sales`), from the
 * `permissions` the host passes. For showing and hiding controls only; the API enforces access.
 * `.manage` also reads.
 */
export function orderAccess(permissions: readonly string[], kind: OrderKind) {
  return access(permissions, EXTENSION_KEY, kind);
}

/**
 * The other extensions whose records an order page shows or links to. A company without one of
 * them has no such keys, and the page leaves that part out.
 */
export const OTHER_ACCESS = {
  vendors: ["partner", "vendors"],
  customers: ["partner", "customers"],
  /** Fulfillment's new goods receipt and new delivery: its own keys, not the order ones. */
  receipts: ["fulfillment", "purchasing"],
  deliveries: ["fulfillment", "sales"],
  /** Invoicing's vendor bills and customer invoices. */
  bills: ["invoicing", "ap"],
  invoices: ["invoicing", "ar"],
  /** Payment's vendor and customer payments. */
  vendorPayments: ["payment", "ap"],
  customerPayments: ["payment", "ar"],
} as const;

export function otherAccess(permissions: readonly string[], what: keyof typeof OTHER_ACCESS) {
  const [extension, resource] = OTHER_ACCESS[what];
  return access(permissions, extension, resource);
}

/** Confirming a sales order past the customer's credit limit (`zerpto.order.credit-limits.override`). */
export function canOverrideCredit(permissions: readonly string[]) {
  return permissions.includes(`zerpto.${EXTENSION_KEY}.credit-limits.override`);
}

function access(permissions: readonly string[], extension: string, resource: string) {
  const manage = permissions.includes(`zerpto.${extension}.${resource}.manage`);
  return { manage, read: manage || permissions.includes(`zerpto.${extension}.${resource}.read`) };
}
