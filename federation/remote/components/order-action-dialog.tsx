import { ExclamationTriangleIcon, CheckCircleIcon } from "@heroicons/react/24/outline";
import { Alert, Button, Dialog, DialogActions } from "@zerpto/ui";
import { useState } from "react";
import type { Order, OrderAction, OrderKind } from "../api/types";
import { useClient } from "../api/use-client";
import { useErrorMessage } from "../api/use-error-message";
import { useHost } from "../host";
import { canOverrideCredit } from "../permissions";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../lib/forms";

const DANGEROUS: readonly OrderAction[] = ["cancel", "close"];

/**
 * Confirms one move of an order (submit, confirm, cancel, close). A refusal (`409`, `422`) is
 * explained in the dialog, which stays open; `onDone` runs with the updated order after a success.
 * The same `Idempotency-Key` is kept for a retry after an unknown outcome and replaced after a
 * final answer.
 */
export function OrderActionDialog({
  kind,
  order,
  action,
  onClose,
  onDone,
}: {
  kind: OrderKind;
  order: Order;
  /** `null` while the dialog is closed. */
  action: OrderAction | null;
  onClose: () => void;
  onDone: (order: Order, action: OrderAction) => void;
}) {
  const { t, permissions } = useHost();
  const [creditRefused, setCreditRefused] = useState(false);
  const client = useClient();
  const errorMessage = useErrorMessage();
  const [problem, setProblem] = useState<string | null>(null);
  const [pending, setPending] = useState(false);
  const [key, setKey] = useState(newIdempotencyKey);
  const texts = action ? t.actions[action] : null;
  const danger = action !== null && DANGEROUS.includes(action);

  function close() {
    setProblem(null);
    setCreditRefused(false);
    onClose();
  }

  async function run(override = false) {
    if (!action || pending) return;
    setPending(true);
    setProblem(null);
    const result = await client.act(kind, order.id, action, key, override);
    setPending(false);
    if (!result.ok) {
      if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
      // `credit_limit_exceeded` is a 409 of a sales confirm; the API names it in its message.
      if (action === "confirm" && result.status === 409 && /credit/i.test(result.message)) {
        setCreditRefused(true);
        setProblem(
          canOverrideCredit(permissions) ? t.actions.creditOver : t.actions.creditOverNoRight,
        );
      } else if (result.status === 409 || result.status === 422) {
        // The API says why, in English; the generic line says what it means for this move.
        setProblem(
          result.message ? `${texts?.conflict} (${result.message})` : (texts?.conflict ?? ""),
        );
      } else {
        setProblem(errorMessage(result));
      }
      return;
    }
    setKey(newIdempotencyKey());
    onDone(result.data, action);
    close();
  }

  return (
    <Dialog
      open={action !== null}
      onClose={pending ? () => {} : close}
      title={texts ? texts.title(order.number) : ""}
      description={
        <>
          {texts?.body}
          {problem && (
            <Alert className="mt-3" tone="error">
              {problem}
            </Alert>
          )}
        </>
      }
      icon={danger ? ExclamationTriangleIcon : CheckCircleIcon}
      tone={danger ? "danger" : "brand"}
      size="sm"
    >
      <DialogActions>
        <Button variant="secondary" onClick={close} disabled={pending}>
          {danger ? t.actions.keep : t.common.cancel}
        </Button>
        {creditRefused && canOverrideCredit(permissions) ? (
          <Button onClick={() => run(true)} loading={pending}>
            {t.actions.confirmAnyway}
          </Button>
        ) : (
          <Button variant={danger ? "danger" : "primary"} onClick={() => run()} loading={pending}>
            {texts?.confirm}
          </Button>
        )}
      </DialogActions>
    </Dialog>
  );
}
