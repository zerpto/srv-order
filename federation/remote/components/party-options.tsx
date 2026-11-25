import { Initials, type RichOption } from "@zerpto/ui";
import { useMemo } from "react";
import type { OrderKind, Party } from "../api/types";
import { usePartyChoices, useParty, useSummaries } from "../api/use-order";
import { useHost } from "../host";
import { formatMoney } from "../lib/money";

/**
 * The vendors or customers as options of the large picker: name, code, logo, contact and city,
 * payment terms, and what this service knows of them (open orders, value still to receive or
 * deliver; the credit limit for a customer). Their balances belong to invoicing and are left out
 * until that service answers (see `todo.md`). `selectedId` is added when it is beyond the first
 * hundred. `failed` is set when the partner list cannot be read.
 */
export function usePartyOptions(kind: OrderKind, selectedId: string, currency: string) {
  const { t, locale } = useHost();
  const tp = t.picker;
  const choices = usePartyChoices(kind);
  const extra = useParty(
    kind,
    selectedId && !choices.data?.some((p) => p.id === selectedId) ? selectedId : undefined,
  );
  const parties: Party[] = useMemo(
    () => [...(choices.data ?? []), ...(extra.data ? [extra.data] : [])],
    [choices.data, extra.data],
  );
  const summaries = useSummaries(
    kind,
    parties.map((party) => party.id),
  );
  const figures = summaries.data;

  const options: RichOption[] = useMemo(
    () =>
      parties.map((party) => {
        const contact = party.contacts?.find((c) => c.primary) ?? party.contacts?.[0];
        const city = party.address?.district ?? party.address?.province;
        const row = figures?.byParty[party.id];
        const base = figures?.currency ?? currency;
        const stats: { label: string; value: string }[] = [];
        if (kind === "sales") {
          stats.push({
            label: tp.creditLimit,
            value: party.credit_limit ? formatMoney(party.credit_limit, base, locale) : tp.noLimit,
          });
        }
        if (row) {
          stats.push({ label: tp.openOrders, value: String(row.open_orders_count) });
          stats.push({
            label: kind === "sales" ? tp.toDeliver : tp.toReceive,
            value: formatMoney(row.open_amount, base, locale),
          });
        }
        return {
          value: party.id,
          title: party.name,
          code: party.code,
          media: <Initials name={party.name} />,
          details: [
            [contact?.name, city].filter(Boolean).join(" · "),
            typeof party.payment_terms_days === "number" ? tp.terms(party.payment_terms_days) : "",
          ].filter(Boolean),
          stats,
        };
      }),
    [parties, figures, kind, currency, locale, tp],
  );

  return {
    options,
    parties,
    isPending: choices.isPending,
    failed: choices.isError,
    party: (id: string) => parties.find((party) => party.id === id),
    summary: (id: string) => figures?.byParty[id],
  };
}
