// Follow-along email signup: the client half. The server half is worker/index.ts, served
// same-origin at /api/subscribe (so it only exists under `pnpm preview` or in production,
// not under `next dev`).

export type FollowSource = "bar" | "popup";
export type SubscribeResult = "ok" | "invalid" | "error";

export async function subscribe(email: string, source: FollowSource, website: string): Promise<SubscribeResult> {
  try {
    const res = await fetch("/api/subscribe", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ email, source, website }),
    });
    if (res.ok) return "ok";
    return res.status === 400 ? "invalid" : "error";
  } catch {
    return "error";
  }
}

// ---- per-browser memory (a convenience only: losing it just means the bar shows again) ----

export interface FollowState {
  subscribed: boolean; // signed up from this browser
  barDismissed: boolean; // closed the top bar with ×
  popupDismissedAt: number | null; // ms timestamp the popup was last closed without signing up
  visits: number; // page loads counted in this browser, including the current one
}

const KEY = "gc.follow";
const EMPTY: FollowState = { subscribed: false, barDismissed: false, popupDismissedAt: null, visits: 0 };

// In-memory copy is the source of truth once read, so blocked storage still behaves for the
// rest of the page load. Exposed as an external store for useSyncExternalStore.
let memory: FollowState | null = null;
const listeners = new Set<() => void>();

export function readFollowState(): FollowState {
  if (memory === null) {
    try {
      memory = { ...EMPTY, ...JSON.parse(localStorage.getItem(KEY) ?? "{}") };
    } catch {
      memory = EMPTY;
    }
  }
  return memory!;
}

export function writeFollowState(patch: Partial<FollowState>): FollowState {
  memory = { ...readFollowState(), ...patch };
  try {
    localStorage.setItem(KEY, JSON.stringify(memory));
  } catch {
    /* private mode / blocked storage: fine, we just forget next time */
  }
  listeners.forEach((l) => l());
  return memory;
}

export function onFollowStateChange(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

let visitCounted = false;
/** Count this page load once (idempotent, so React dev's double-run effects don't double count). */
export function countVisit(): void {
  if (visitCounted) return;
  visitCounted = true;
  writeFollowState({ visits: readFollowState().visits + 1 });
}

/** How long a visitor has been on the page before the popup is even considered. */
export const AUTO_OPEN_DELAY_MS = 20_000;

/**
 * Decide whether the signup popup opens on its own, AUTO_OPEN_DELAY_MS into a page view.
 * (The top bar can always open it by hand. This only governs the unprompted popup.)
 *
 * `state.visits` already includes the current page load; `pathname` is e.g. "/", "/about/",
 * "/projects/open-cinescript/".
 */
export function shouldAutoOpen(state: FollowState, pathname: string): boolean {
  void state;
  void pathname;
  return false;
}
