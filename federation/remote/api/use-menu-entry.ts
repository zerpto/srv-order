import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

/** The entry keys, in IAM's menu, of the other extensions' pages the order screens lead to. */
export const OTHER_MENU = {
  receipts: "zerpto.fulfillment.goods-receipts",
  deliveries: "zerpto.fulfillment.deliveries",
  bills: "zerpto.invoicing.bills",
  invoices: "zerpto.invoicing.invoices",
} as const;

/**
 * Another extension's entry in IAM's menu, by key: where its pages are for this user. `null` when
 * the menu has no such entry. Idle while `enabled` is false.
 */
export function useMenuEntry(entryKey: string, enabled: boolean) {
  const client = useClient();
  return useRemote(
    async (signal) => {
      const menu = await client.menu(signal);
      if (!menu.ok) return menu;
      const entries = [...menu.data.items, ...menu.data.groups.flatMap((group) => group.items)];
      return { ok: true as const, data: entries.find((entry) => entry.key === entryKey) ?? null };
    },
    `menu-entry/${entryKey}`,
    enabled,
  );
}
