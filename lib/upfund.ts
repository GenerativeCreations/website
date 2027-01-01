// Client for Upfund v1 (feature requests + pledge-on-ship). Runs in the browser only.
//
// Upfund knows nothing about this site: everything here is keyed by the project slug and uses
// Upfund's public, token-free API. Money never happens on this site. A pledge opens the item's own
// page on Upfund, where the visitor saves a card that is charged only if the feature ships.
//
// THE SWITCH. The board is off unless the build sets NEXT_PUBLIC_UPFUND_BOARD=on AND gives an
// http(s) NEXT_PUBLIC_UPFUND_URL. next.config.ts turns those into two build-time literals, so
// with the switch off every call below is dead code, the Upfund address is not in the bundle,
// and the site makes no request to Upfund at all.

/** True only when the owner turned the board on for this build. */
export const BOARD_ON = process.env.UPFUND_BOARD === "on";

/** The public Upfund address, or "" while the board is off. */
export const UPFUND_URL = BOARD_ON ? (process.env.UPFUND_BOARD_URL ?? "") : "";

// A server that takes the call and never answers would leave the boards loading for good. So: a time
// limit on the first sign of an answer, longer for a vote or a post because giving up on one that did
// arrive invites a second, and a far longer one on the whole, for a big board on a slow connection.
const ANSWER_MS = 10_000;
const WRITE_ANSWER_MS = 30_000;
const WHOLE_MS = 60_000;

async function api(path: string, init?: RequestInit): Promise<Response> {
  if (!BOARD_ON) throw new Error("board_off");
  const stop = new AbortController();
  const noAnswer = setTimeout(() => stop.abort(), init?.method === "POST" ? WRITE_ANSWER_MS : ANSWER_MS);
  setTimeout(() => stop.abort(), WHOLE_MS); // does nothing once the reply has been read
  try {
    return await fetch(`${UPFUND_URL}${path}`, { cache: "no-store", credentials: "omit", signal: stop.signal, ...init });
  } finally {
    clearTimeout(noAnswer);
  }
}

const slugPath = (slug: string) => encodeURIComponent(slug);

// ─── Links out to Upfund's own pages ──────────────────────────────────────────────────────────

/** The item's page on Upfund: where pledging (saving a card) happens. */
export const itemUrl = (id: string) => `${UPFUND_URL}/r/${encodeURIComponent(id)}`;
/** The project's full board on Upfund. */
export const boardUrl = (slug: string) => `${UPFUND_URL}/p/${slugPath(slug)}`;

// ─── Reading ──────────────────────────────────────────────────────────────────────────────────

export type ItemStatus = "staged" | "roadmap" | "accepted" | "shipped" | "declined" | "expired";

export interface BoardItem {
  id: string;
  number: number | null;
  title: string;
  body: string | null;
  status: ItemStatus;
  list: "roadmap" | "community";
  /** The public count for this board (interest or counted votes, whichever the owner shows). */
  count: number | null;
  goalCents: number | null;
  pledgedCents: number;
  backers: number;
  pledgesOpen: boolean;
  /** Set on items this browser just posted, before the next reload. */
  justPosted?: boolean;
}

export interface Board {
  name: string;
  archived: boolean;
  /** The board's funding mode takes pledges. Pledges are only offered if Upfund's payments are on too. */
  takesPledges: boolean;
  /** An outside "support the project" page (GitHub Sponsors, Open Collective…), if the owner set one. */
  supportUrl: string | null;
  /** How often Upfund refreshes public counts ("1h"): counts are batched on purpose. */
  refresh: string;
  roadmap: BoardItem[];
  requests: BoardItem[];
}

export type BoardResult = { kind: "ok"; board: Board } | { kind: "missing" } | { kind: "unreachable" };

const OPEN: ItemStatus[] = ["staged", "roadmap", "accepted"];

interface RawItem {
  id: string;
  number?: number | null;
  title: string;
  body?: string | null;
  status: ItemStatus;
  list?: "roadmap" | "community";
  interest?: number;
  votes?: number;
  goal_cents?: number | null;
  pledged_cents?: number;
  backers?: number;
  pledges_open?: boolean;
  archived?: boolean;
}

function toItem(f: RawItem, show: string[]): BoardItem {
  const count = show.includes("votes") && typeof f.votes === "number" ? f.votes : typeof f.interest === "number" ? f.interest : null;
  return {
    id: f.id,
    number: f.number ?? null,
    title: f.title,
    body: f.body ?? null,
    status: f.status,
    list: f.list === "roadmap" ? "roadmap" : "community",
    count,
    goalCents: f.goal_cents ?? null,
    pledgedCents: f.pledged_cents ?? 0,
    backers: f.backers ?? 0,
    pledgesOpen: f.pledges_open === true,
  };
}

/** One project's board, in Upfund's own ranking. */
export async function fetchBoard(slug: string): Promise<BoardResult> {
  let res: Response;
  try {
    res = await api(`/api/projects/${slugPath(slug)}`);
  } catch {
    return { kind: "unreachable" };
  }
  if (res.status === 404) return { kind: "missing" };
  if (!res.ok) return { kind: "unreachable" };
  try {
    const d = await res.json();
    const show: string[] = Array.isArray(d.counts?.show) ? d.counts.show : [];
    const items: BoardItem[] = (Array.isArray(d.features) ? (d.features as RawItem[]) : [])
      .filter((f) => OPEN.includes(f.status) && !f.archived)
      .map((f) => toItem(f, show));
    return {
      kind: "ok",
      board: {
        name: String(d.project?.name ?? slug),
        archived: Boolean(d.project?.archived_at),
        takesPledges: d.funding?.pledges === true,
        supportUrl: typeof d.funding?.support?.url === "string" && /^https:\/\//.test(d.funding.support.url) ? d.funding.support.url : null,
        refresh: typeof d.counts?.refresh === "string" ? d.counts.refresh : "",
        roadmap: items.filter((i) => i.list === "roadmap"),
        requests: items.filter((i) => i.list === "community"),
      },
    };
  } catch {
    return { kind: "unreachable" };
  }
}

/**
 * Whether this Upfund can take pledges at all (a payment provider is set up). Fails closed: if
 * Upfund doesn't say yes, the site offers no Pledge button and shows no money.
 */
export async function fetchPledgesLive(): Promise<boolean> {
  try {
    const res = await api("/api/health");
    if (!res.ok) return false;
    const d = await res.json();
    return d?.pledges?.enabled === true;
  } catch {
    return false;
  }
}

/** Public counts per project slug, for the cards and the project header. */
export async function fetchRoster(): Promise<Map<string, number>> {
  const res = await api("/api/projects");
  if (!res.ok) throw new Error("roster_unavailable");
  const d = await res.json();
  const out = new Map<string, number>();
  for (const p of (d.projects ?? []) as { slug: string; votes?: number; interest?: number }[]) {
    const n = typeof p.votes === "number" ? p.votes : typeof p.interest === "number" ? p.interest : null;
    if (n !== null) out.set(p.slug, n);
  }
  return out;
}

// ─── Writing: votes and requests ──────────────────────────────────────────────────────────────
// Upfund asks every browser vote and request for a small proof-of-work (ALTCHA v1: find the number
// whose SHA-256 with the salt matches). Solved here, on the page, exactly as Upfund's own embed does.

/** A random id kept in this browser: one vote per item per browser. Not a fingerprint. */
function browserToken(): string | null {
  try {
    let t = localStorage.getItem("upfund_token");
    if (!t) localStorage.setItem("upfund_token", (t = crypto.randomUUID()));
    return t;
  } catch {
    return null;
  }
}

export function votedIds(): Set<string> {
  try {
    return new Set(JSON.parse(localStorage.getItem("upfund_voted") || "[]"));
  } catch {
    return new Set();
  }
}

function rememberVote(id: string) {
  const s = votedIds();
  s.add(id);
  try {
    localStorage.setItem("upfund_voted", JSON.stringify([...s].slice(-500)));
  } catch {
    /* private mode: the server still keeps one vote per token */
  }
}

interface PowChallenge {
  algorithm: string;
  challenge: string;
  salt: string;
  signature: string;
  maxnumber?: number;
  maxNumber?: number;
}

const hex = (buf: ArrayBuffer) => [...new Uint8Array(buf)].map((x) => x.toString(16).padStart(2, "0")).join("");

async function solvePow(c: PowChallenge): Promise<string | null> {
  const enc = new TextEncoder();
  const max = c.maxnumber ?? c.maxNumber ?? 1e6;
  const started = Date.now();
  for (let n = 0; n <= max; n += 64) {
    const batch: Promise<[number, string]>[] = [];
    for (let i = n; i < Math.min(n + 64, max + 1); i++) {
      batch.push(crypto.subtle.digest("SHA-256", enc.encode(c.salt + i)).then((h) => [i, hex(h)]));
    }
    for (const [i, h] of await Promise.all(batch)) {
      if (h === c.challenge) {
        return btoa(JSON.stringify({ algorithm: c.algorithm, challenge: c.challenge, number: i, salt: c.salt, signature: c.signature, took: Date.now() - started }));
      }
    }
  }
  return null;
}

type Proofs = Record<string, string>;
const warm = new Map<string, Promise<{ proofs: Proofs; at: number }>>();

/** Start solving the next proof for this board early (on hover or focus), so a click is quick. */
export function warmProof(slug: string) {
  if (!BOARD_ON || warm.has(slug)) return;
  const p = (async () => {
    const res = await api(`/api/projects/${slugPath(slug)}/vote-challenge`);
    if (!res.ok) throw new Error("challenge_failed");
    const { proofs } = await res.json();
    const out: Proofs = {};
    if (proofs?.pow) {
      const solved = await solvePow(proofs.pow as PowChallenge);
      if (solved) out.pow = solved;
    }
    return { proofs: out, at: Date.now() };
  })();
  p.catch(() => warm.delete(slug));
  warm.set(slug, p);
}

/** A proof for one write. Each proof is single-use and expires, so a stale one is replaced. */
async function takeProof(slug: string): Promise<Proofs> {
  warmProof(slug);
  let r = await warm.get(slug)!;
  warm.delete(slug);
  if (Date.now() - r.at > 10 * 60_000) {
    warmProof(slug);
    r = await warm.get(slug)!;
    warm.delete(slug);
  }
  return r.proofs;
}

/** Why a write didn't go through, in terms the board can explain. */
export type WriteError = "closed" | "too_long" | "busy" | "missing" | "failed";

async function errorOf(res: Response): Promise<WriteError> {
  if (res.status === 429) return "busy";
  if (res.status === 404) return "missing";
  let code = "";
  try {
    code = String((await res.json())?.error ?? "");
  } catch {
    /* not JSON */
  }
  if (code.endsWith("too_long")) return "too_long";
  if (res.status === 409) return "closed";
  return "failed";
}

/**
 * Vote for an item. Upfund always answers "voted", even when it quietly holds a vote for review,
 * and only updates public counts on its refresh schedule, so the number doesn't move at once.
 */
export async function vote(slug: string, id: string): Promise<{ ok: true } | { ok: false; error: WriteError }> {
  try {
    const proofs = await takeProof(slug);
    const res = await api(`/api/features/${encodeURIComponent(id)}/vote`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ token: browserToken(), proofs }),
    });
    if (!res.ok) return { ok: false, error: await errorOf(res) };
    rememberVote(id);
    return { ok: true };
  } catch {
    return { ok: false, error: "failed" };
  }
}

/** Post a feature request. It goes up at once as a community request, with the poster's own vote. */
export async function submitRequest(
  slug: string,
  title: string,
  body: string,
): Promise<{ ok: true; item: BoardItem } | { ok: false; error: WriteError }> {
  try {
    const proofs = await takeProof(slug);
    const res = await api(`/api/projects/${slugPath(slug)}/features`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ title, body, token: browserToken(), proofs }),
    });
    if (!res.ok) return { ok: false, error: await errorOf(res) };
    const f = (await res.json()).feature as RawItem;
    rememberVote(f.id);
    return { ok: true, item: { ...toItem({ ...f, list: "community" }, []), count: null, justPosted: true } };
  } catch {
    return { ok: false, error: "failed" };
  }
}

/** "1h" → "within the hour"; counts on Upfund refresh in batches, not on every vote. */
export function refreshWords(refresh: string): string {
  const m = /^(\d+)\s*(m|h|d)$/.exec(refresh.trim());
  if (!m) return "soon";
  const n = Number(m[1]);
  const unit = { m: "minute", h: "hour", d: "day" }[m[2] as "m" | "h" | "d"];
  return n === 1 ? `within the ${unit}` : `within ${n} ${unit}s`;
}

export const dollars = (cents: number) => `$${Math.round(cents / 100).toLocaleString("en-US")}`;
