import { Badge } from "@zerpto/ui";
import type { OrderStatus } from "../api/types";
import { useHost } from "../host";

const TONES: Record<OrderStatus, "neutral" | "brand" | "success" | "warning"> = {
  draft: "neutral",
  pending_approval: "brand",
  approved: "success",
  partially_received: "brand",
  received: "success",
  closed: "neutral",
  cancelled: "warning",
  confirmed: "success",
  partially_delivered: "brand",
  delivered: "success",
  invoiced: "success",
};

/** The status of an order, worded in the user's language. */
export function StatusBadge({ status }: { status: OrderStatus }) {
  const { t } = useHost();
  return (
    <Badge dot tone={TONES[status] ?? "neutral"}>
      {t.status[status] ?? status}
    </Badge>
  );
}
