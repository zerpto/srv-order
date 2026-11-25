import { ArrowRightIcon } from "@heroicons/react/16/solid";
import { PartyLine, TextLink } from "@zerpto/ui";
import type { ApiError } from "../api/result";
import type { OrderKind, Party } from "../api/types";
import { useHost } from "../host";
import { formatMoney } from "../lib/money";
import { addressLines } from "../lib/party";
import { otherAccess } from "../permissions";

/**
 * The vendor or customer on one line: name (opens a card with tax id, terms, address and, for a
 * customer, the credit limit), code, contact, phone and email. Read from the partner service when
 * the page opens and never kept here. When it cannot be read, a quiet note says so and the page
 * carries on.
 */
export function OrderPartyLine({
  kind,
  party,
  failure,
  currency,
}: {
  kind: OrderKind;
  party: Party | undefined;
  failure: ApiError | null;
  /** The base currency, which credit limits are in. */
  currency: string;
}) {
  const { t, locale, permissions } = useHost();
  const td = t.detail;
  const segment = kind === "purchasing" ? "vendors" : "customers";

  if (!party) {
    return (
      <p className="text-sm text-zinc-500 dark:text-zinc-400">
        {t[kind].party}:{" "}
        {failure
          ? failure.status === 403
            ? td.partyNoAccess
            : td.partyUnavailable
          : t.common.loading}
      </p>
    );
  }

  const address = addressLines(party.address).join(", ");
  const days = party.payment_terms_days;
  const facts = [
    party.tax_id ? { label: td.taxId, value: party.tax_id, mono: true } : null,
    typeof days === "number" ? { label: td.paymentTerms, value: td.days(days) } : null,
    address ? { label: td.address, value: address } : null,
  ].filter((fact) => fact !== null);
  const stats =
    kind === "sales" && party.credit_limit
      ? [{ label: td.creditLimit, value: formatMoney(party.credit_limit, currency, locale) }]
      : [];

  return (
    <PartyLine
      name={party.name}
      code={party.code}
      subtitle={[party.code, party.category_name].filter(Boolean).join(" · ")}
      contact={party.contacts?.find((contact) => contact.primary)?.name}
      phone={party.phone ?? undefined}
      email={party.email ?? undefined}
      facts={facts}
      stats={stats}
      link={
        otherAccess(permissions, segment).read ? (
          <TextLink
            href={`/partner/${segment}/${encodeURIComponent(party.id)}`}
            className="inline-flex items-center gap-1"
          >
            {kind === "purchasing" ? td.openVendor : td.openCustomer}
            <ArrowRightIcon aria-hidden="true" className="size-4" />
          </TextLink>
        ) : undefined
      }
    />
  );
}
