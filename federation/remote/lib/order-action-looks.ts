import {
  CheckCircleIcon,
  LockClosedIcon,
  NoSymbolIcon,
  PaperAirplaneIcon,
} from "@heroicons/react/16/solid";
import type { OrderAction } from "../api/types";

/** Moves that end or stop an order: kept out of the way in the "…" menu, not beside the main one. */
export const MENU_ACTIONS: readonly OrderAction[] = ["cancel", "close"];

export const ACTION_ICONS: Record<OrderAction, typeof CheckCircleIcon> = {
  submit: PaperAirplaneIcon,
  confirm: CheckCircleIcon,
  close: LockClosedIcon,
  cancel: NoSymbolIcon,
};
