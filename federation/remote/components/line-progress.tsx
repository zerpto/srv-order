import { ProgressBar } from "@zerpto/ui";
import type { ExtensionLocale } from "@zerpto/ui/extension";
import { formatQuantity, fromHundredths, toHundredths } from "../lib/money";
import { shareOf } from "../lib/progress";

export type ProgressTrack = { id: string; label: string; byLine: Map<string, bigint> };

/**
 * Where a line stands, as thin bars, one per track. The numbers show on hover, or on focus
 * (keyboard, or a tap on touch screens), to the left of the bars: the table scrolls sideways in its
 * own box, which would cut off a tip above the first row.
 */
export function LineProgress({
  lineId,
  quantity,
  unit,
  tracks,
  locale,
}: {
  lineId: string;
  quantity: string;
  unit: string | null | undefined;
  tracks: ProgressTrack[];
  locale: ExtensionLocale;
}) {
  const ordered = toHundredths(quantity) ?? 0n;
  const parts = tracks.map((track) => {
    const done = track.byLine.get(lineId) ?? 0n;
    const text = `${formatQuantity(fromHundredths(done), locale)}/${formatQuantity(quantity, locale)}${unit ? ` ${unit}` : ""}`;
    return { ...track, text, share: shareOf(done, ordered) };
  });

  return (
    <span
      tabIndex={0}
      className="group/progress relative flex w-20 flex-col gap-[3px] py-1 focus:outline-none"
    >
      {parts.map((part) => (
        <ProgressBar
          key={part.id}
          value={part.share}
          label={`${part.label}: ${part.text}`}
          className="h-1!"
        />
      ))}
      <span
        aria-hidden="true"
        className="pointer-events-none absolute right-full bottom-0 z-20 mr-2 hidden rounded-md bg-zinc-900 px-2.5 py-1.5 text-xs whitespace-nowrap text-white shadow-lg group-hover/progress:block group-focus-visible/progress:block dark:bg-zinc-700"
      >
        {parts.map((part) => (
          <span key={part.id} className="flex justify-between gap-4">
            <span className="text-zinc-300">{part.label}</span>
            <span className="tabular-nums">{part.text}</span>
          </span>
        ))}
      </span>
    </span>
  );
}
