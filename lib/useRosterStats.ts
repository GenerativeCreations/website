"use client";

import { useEffect, useState } from "react";
import { BOARD_ON, fetchRoster } from "./upfund";

// Module-level cache so every card shares ONE request to Upfund. With the board switched off,
// nothing is requested at all.
let cache: Map<string, number> | null = null;
let inflight: Promise<Map<string, number>> | null = null;

function load(): Promise<Map<string, number>> {
  if (cache) return Promise.resolve(cache);
  if (!inflight) {
    inflight = fetchRoster()
      .then((m) => (cache = m))
      .catch(() => new Map<string, number>()); // Upfund offline → no numbers, no error
  }
  return inflight;
}

/** The public count (votes or interest) for one project; null while loading, offline or switched off. */
export function useRosterStat(slug: string): number | null {
  const [stat, setStat] = useState<number | null>(cache?.get(slug) ?? null);
  useEffect(() => {
    if (!BOARD_ON) return;
    let alive = true;
    load().then((m) => alive && setStat(m.get(slug) ?? null));
    return () => {
      alive = false;
    };
  }, [slug]);
  return stat;
}
