import type { PartyAddress } from "../api/types";

/** The address as lines, leaving out the parts it does not have. */
export function addressLines(address: PartyAddress | null | undefined): string[] {
  if (!address) return [];
  const join = (...parts: (string | null | undefined)[]) =>
    parts
      .map((part) => part?.trim())
      .filter(Boolean)
      .join(", ");
  return [
    join(address.line1, address.line2),
    join(address.village, address.sub_district),
    join(address.district, address.province, address.postal_code),
    join(address.country),
  ].filter(Boolean);
}
