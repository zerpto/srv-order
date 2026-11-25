import { DocumentPlusIcon, TruckIcon } from "@heroicons/react/16/solid";
import { Button } from "@zerpto/ui";
import { OTHER_MENU, useMenuEntry } from "../api/use-menu-entry";
import { useHost } from "../host";
import { otherAccess } from "../permissions";

const ICONS = {
  receipts: TruckIcon,
  deliveries: TruckIcon,
  bills: DocumentPlusIcon,
  invoices: DocumentPlusIcon,
};

/**
 * The button that starts another service's new document for an order: a goods receipt or delivery
 * (fulfillment), a bill or invoice (invoicing). Its page is read from IAM's menu, never written
 * here.
 *
 * It is left out when it could not be used: `ready` is false (the order's status, or nothing left
 * to move), the user may not create the document, or their menu offers no way to. It is disabled
 * while the menu loads, and when the menu could not be read, with the reason on hover.
 */
export function CreateDocumentButton({
  target,
  orderId,
  ready,
  children,
}: {
  target: keyof typeof OTHER_MENU;
  orderId: string;
  ready: boolean;
  children: React.ReactNode;
}) {
  const { t, permissions, navigate } = useHost();
  const allowed = ready && otherAccess(permissions, target).manage;
  const entry = useMenuEntry(OTHER_MENU[target], allowed);
  const href = entry.data?.create_route;
  if (!allowed || (entry.isSuccess && !href)) return null;

  const Icon = ICONS[target];
  const hint = entry.isError ? t.doc.createCheckFailed : undefined;
  return (
    // A disabled button shows no tooltip in some browsers: the span carries it.
    <span title={hint} className="inline-flex">
      <Button
        disabled={!href}
        aria-busy={entry.isPending}
        aria-description={hint}
        onClick={
          href
            ? () => {
                const query = new URLSearchParams({ order: orderId });
                navigate(`${href}${href.includes("?") ? "&" : "?"}${query}`);
              }
            : undefined
        }
      >
        <Icon aria-hidden="true" className="size-4" />
        {children}
      </Button>
    </span>
  );
}
