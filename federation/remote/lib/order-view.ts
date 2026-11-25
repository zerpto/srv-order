import type { Order, OrderAction, OrderKind, OrderStatus } from "../api/types";

/** The vendor or customer id of an order. */
export function partyIdOf(order: Order): string {
  return "vendor_id" in order ? order.vendor_id : order.customer_id;
}

/** The expected (purchase) or delivery (sales) date. */
export function dueDateOf(order: Order): string | null {
  return "vendor_id" in order ? order.expected_date : order.delivery_date;
}

/** The moves the API allows from `status`, in the order the buttons are shown. */
export function actionsFor(kind: OrderKind, status: OrderStatus): OrderAction[] {
  if (kind === "purchasing") {
    switch (status) {
      case "draft":
        return ["submit", "cancel"];
      case "pending_approval":
        return ["cancel"];
      case "approved":
        return ["close", "cancel"];
      case "partially_received":
        return ["close"];
      default:
        return [];
    }
  }
  switch (status) {
    case "draft":
      return ["confirm", "cancel"];
    case "confirmed":
      return ["cancel"];
    default:
      return [];
  }
}

/** Only a draft can be edited. */
export function isEditable(status: OrderStatus): boolean {
  return status === "draft";
}
