"use client";

import { useRosterStat } from "@/lib/useRosterStats";
import { BOARD_ON } from "@/lib/upfund";

// The project's public count from Upfund (how many people want things built). Shows nothing while
// the board is switched off, loading, or Upfund is unreachable. Money is shown only on the board,
// where Upfund says per project whether it takes pledges.
export default function LiveStat({ slug, variant }: { slug: string; variant: "card" | "detail" }) {
  const count = useRosterStat(slug);
  if (!BOARD_ON || count === null) return null;

  if (variant === "detail") {
    return (
      <>
        <span className="detail-statusdiv" />
        <span title="people who want features built">★ {count}</span>
      </>
    );
  }
  return (
    <span className="metric" title="people who want features built">
      ★{count}
    </span>
  );
}
