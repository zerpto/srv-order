import { CheckIcon } from "@heroicons/react/20/solid";
import { ClipboardDocumentListIcon, ShoppingCartIcon } from "@heroicons/react/24/outline";
import {
  Alert,
  Button,
  DocAside,
  DocAsideSection,
  DocCard,
  DocFigure,
  DocumentPage,
  RichPicker,
  TextAreaField,
  TextField,
} from "@zerpto/ui";
import { useState } from "react";
import type { Order, OrderKind } from "../api/types";
import { useClient } from "../api/use-client";
import { useErrorMessage } from "../api/use-error-message";
import { useParty } from "../api/use-order";
import { useHost } from "../host";
import { formatDate, relativeDay } from "../lib/dates";
import { announce } from "../lib/flash";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../lib/forms";
import { formatDecimal, formatMoney, fromHundredths, toHundredths } from "../lib/money";
import {
  duplicateValues,
  emptyOrder,
  linesTotal,
  type OrderErrors,
  type OrderValues,
  orderToBody,
  orderToUpdate,
  orderToValues,
  placeDetails,
  validateOrder,
} from "../lib/order-form";
import { paths } from "../router";
import { LinesEditor } from "./lines-editor";
import { OrderFlow } from "./order-flow";
import { usePartyOptions } from "./party-options";
import { OrderPartyLine } from "./party-line";
import { SoonBadge, SoonCard, SoonFigure } from "./soon";
import { StatusBadge } from "./status-badge";
import { TABLE_BODY } from "./table-card";

/** Which button was pressed: keep the draft, or also send it on (submit or confirm). */
type Saving = "draft" | "send";

/**
 * Create (no `order`) or edit a draft purchase or sales order, laid out as the document it becomes.
 * The primary button saves and then submits (purchase) or confirms (sales). A refused edit (`409`,
 * the order is no longer a draft) and the API's other refusals show above the lines; field problems
 * of a `422` are placed on their fields when the API names them.
 */
export function OrderForm({
  kind,
  order,
  source,
  partyId,
}: {
  kind: OrderKind;
  order?: Order;
  /** An order to copy into a new draft (duplicate); ignored when editing. */
  source?: Order;
  /** The vendor or customer a new order starts with; ignored when editing or duplicating. */
  partyId?: string;
}) {
  const { t, locale, navigate, notify } = useHost();
  const tk = t[kind];
  const tf = t.form;
  const tx = t.doc;
  const client = useClient();
  const errorMessage = useErrorMessage();
  const [values, setValues] = useState<OrderValues>(() =>
    order
      ? orderToValues(order)
      : source
        ? duplicateValues(source)
        : { ...emptyOrder(), partyId: partyId ?? "" },
  );
  const [errors, setErrors] = useState<OrderErrors>({});
  const [formError, setFormError] = useState<string | null>(null);
  const [key, setKey] = useState(newIdempotencyKey);
  const [saving, setSaving] = useState<Saving | null>(null);
  const picker = usePartyOptions(kind, values.partyId, values.currency);
  const party = useParty(kind, values.partyId || undefined);

  const set = (patch: Partial<OrderValues>) => setValues((current) => ({ ...current, ...patch }));
  const back = () => navigate(order ? paths.order(kind, order.id) : paths.list(kind));

  async function save(then: Saving) {
    if (saving) return;
    setFormError(null);
    const problems = validateOrder(values, t.validation);
    setErrors(problems);
    if (Object.keys(problems).length > 0) return;

    setSaving(then);
    const result = order
      ? await client.update(kind, order.id, orderToUpdate(kind, values))
      : await client.create(kind, orderToBody(kind, values), key);

    if (!result.ok) {
      setSaving(null);
      if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
      if (result.status === 409) {
        setFormError(t.errors.notEditable);
        return;
      }
      const placed = placeDetails(result.details ?? []);
      if (Object.keys(placed).length > 0) setErrors(placed);
      else setFormError(errorMessage(result));
      return;
    }

    const saved = result.data;
    if (then === "send") {
      // The draft is saved either way, so a refusal is told on the order's own page.
      const action = kind === "purchasing" ? "submit" : "confirm";
      const sent = await client.act(kind, saved.id, action, newIdempotencyKey());
      if (sent.ok) announce(notify, t.actions[action].done(saved.number));
      else {
        announce(
          notify,
          tx.sendFailed[kind](saved.number, sent.message || errorMessage(sent)),
          "error",
        );
      }
    } else {
      announce(notify, (order ? tk.saved : tk.created)(saved.number));
    }
    navigate(paths.order(kind, saved.id));
  }

  const money = formatDecimal(fromHundredths(linesTotal(values.lines)), locale);
  const validCurrency = /^[A-Z]{3}$/.test(values.currency);
  const total = validCurrency
    ? formatMoney(fromHundredths(linesTotal(values.lines)), values.currency, locale)
    : money;
  const due = values.dueDate;
  // Orders only: what is already confirmed and not invoiced, plus this one. Unpaid invoices are
  // invoicing's, so the server's check at confirmation stays the last word.
  const limit = party.data?.credit_limit ? toHundredths(party.data.credit_limit) : null;
  const summary = values.partyId ? picker.summary(values.partyId) : undefined;
  const exposure =
    kind === "sales" && limit !== null && summary && summary.uninvoiced_amount
      ? (toHundredths(summary.uninvoiced_amount.replace(/^-/, "")) ?? 0n) + linesTotal(values.lines)
      : null;
  const overLimit = limit !== null && exposure !== null && limit > 0n && exposure > limit;
  const ts = t.soon;

  return (
    // Both buttons say what they do, so Enter in a field does nothing.
    <form noValidate onSubmit={(event) => event.preventDefault()}>
      <DocumentPage
        icon={kind === "purchasing" ? ShoppingCartIcon : ClipboardDocumentListIcon}
        kind={tx.kinds[kind]}
        title={order?.number ?? tk.createTitle}
        pills={<StatusBadge status="draft" />}
        action={
          <Button
            onClick={() => save("send")}
            loading={saving === "send"}
            disabled={saving !== null}
          >
            <CheckIcon aria-hidden="true" className="size-4" />
            {tx.send[kind]}
          </Button>
        }
        tools={
          <>
            <Button
              variant="secondary"
              onClick={() => save("draft")}
              loading={saving === "draft"}
              disabled={saving !== null}
            >
              {order ? t.common.save : tx.saveDraft}
            </Button>
            <Button variant="ghost" onClick={back} disabled={saving !== null}>
              {t.common.cancel}
            </Button>
          </>
        }
        flow={order ? <OrderFlow kind={kind} order={order} /> : undefined}
        party={
          <div className="flex flex-col gap-3">
            {!order && (
              <>
                <RichPicker
                  label={tk.party}
                  value={values.partyId}
                  autoFocus
                  onChange={(partyId) => set({ partyId })}
                  options={picker.options}
                  placeholder={tk.partyPlaceholder}
                  emptyText={picker.failed ? tf.partiesFailed : tf.noParties}
                  error={errors.partyId}
                />
                <span title={ts.quotationHint}>
                  <RichPicker
                    size="md"
                    label={tx.quotation}
                    value=""
                    onChange={() => {}}
                    options={[]}
                    disabled
                    placeholder={tf.quotationNone}
                    emptyText={tf.quotationNone}
                    hint={
                      <span className="inline-flex items-center gap-1.5">
                        <SoonBadge />
                        {ts.quotationHint}
                      </span>
                    }
                  />
                </span>
              </>
            )}
            {values.partyId && (
              <OrderPartyLine
                kind={kind}
                party={party.data}
                failure={party.error}
                currency={values.currency}
              />
            )}
          </div>
        }
        figures={
          <>
            <DocFigure
              label={tx.orderTotal}
              value={total}
              note={tx.lineCount(values.lines.length)}
            />
            <DocFigure
              label={tx.expectedDelivery}
              value={due ? formatDate(due, locale) : "—"}
              note={due ? (relativeDay(due, locale) ?? undefined) : undefined}
            />
            {kind === "purchasing" ? (
              <SoonFigure label={tx.approval} hint={ts.approvalHint} />
            ) : (
              <DocFigure
                label={t.detail.creditLimit}
                value={
                  party.data?.credit_limit
                    ? formatMoney(party.data.credit_limit, values.currency, locale)
                    : values.partyId && party.data
                      ? tf.noLimit
                      : "—"
                }
                note={overLimit ? tf.creditOver : undefined}
              />
            )}
          </>
        }
        main={
          <>
            {formError && <Alert>{formError}</Alert>}
            {overLimit && <Alert tone="info">{tf.creditWarning}</Alert>}
            <DocCard
              title={tx.items}
              subtitle={tx.lineCount(values.lines.length)}
              bodyClassName={TABLE_BODY}
            >
              <LinesEditor
                kind={kind}
                partyId={values.partyId}
                lines={values.lines}
                onChange={(lines) => set({ lines })}
                currency={values.currency}
                disabled={saving !== null}
                error={errors.lines}
                cellErrors={errors.lineCells}
              />
            </DocCard>
            <DocCard title={t.detail.notes} subtitle={tf.notesHint}>
              <TextAreaField
                label={tf.notes}
                rows={3}
                value={values.notes}
                onChange={(event) => set({ notes: event.target.value })}
              />
            </DocCard>
            <SoonCard title={tx.files} note={ts.filesNote[kind]} />
          </>
        }
        aside={
          <DocAside title={tf.details}>
            <DocAsideSection title={tx.dates}>
              <div className="flex flex-col gap-3">
                <TextField
                  label={tf.orderDate}
                  type="date"
                  error={errors.orderDate}
                  value={values.orderDate}
                  onChange={(event) => set({ orderDate: event.target.value })}
                />
                <TextField
                  label={tk.dueDate}
                  type="date"
                  error={errors.dueDate}
                  value={values.dueDate}
                  onChange={(event) => set({ dueDate: event.target.value })}
                />
              </div>
            </DocAsideSection>
            <DocAsideSection title={tx.commercial}>
              <TextField
                label={tf.currency}
                hint={tf.currencyHint}
                maxLength={3}
                error={errors.currency}
                value={values.currency}
                onChange={(event) => set({ currency: event.target.value.toUpperCase() })}
              />
            </DocAsideSection>
          </DocAside>
        }
      />
    </form>
  );
}
