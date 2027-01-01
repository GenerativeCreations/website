"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import PixelBar from "./PixelBar";
import {
  BOARD_ON,
  boardUrl,
  dollars,
  fetchBoard,
  fetchPledgesLive,
  itemUrl,
  refreshWords,
  submitRequest,
  vote,
  votedIds,
  warmProof,
  type Board,
  type BoardItem,
  type WriteError,
} from "@/lib/upfund";

// A project's request board, served by Upfund. Visitors read the ranked list, vote, and suggest
// features here; pledging opens the item's page on Upfund itself, so no money step runs on this site.
// Hidden entirely (and silent: no requests) unless the owner switched the board on for this build.
export default function FeatureBoard(props: { slug: string; projectName: string; accent: string }) {
  if (!BOARD_ON) return null;
  return <LiveBoard {...props} />;
}

type State =
  | { kind: "loading" }
  | { kind: "missing" }
  | { kind: "unreachable" }
  | { kind: "ok"; board: Board; pledgesLive: boolean };

const STATUS: Record<string, { label: string; color: string }> = {
  staged: { label: "Request", color: "#6b6b86" },
  roadmap: { label: "Planned", color: "#22d3ee" },
  accepted: { label: "Planned", color: "#22d3ee" },
};

const VOTE_ERROR: Record<WriteError, string> = {
  closed: "That one isn't taking votes any more.",
  too_long: "Something went wrong with that vote. Please try again.",
  busy: "Too many tries from your network. Please wait a minute and try again.",
  missing: "That request isn't on the board any more.",
  failed: "Your vote didn't go through. Please try again.",
};

const POST_ERROR: Record<WriteError, string> = {
  closed: "This board isn't taking new requests right now.",
  too_long: "That's a bit long. Please shorten the title or the detail.",
  busy: "Too many tries from your network. Please wait a minute and try again.",
  missing: "This board doesn't exist any more.",
  failed: "Your request didn't go through. Please try again.",
};

function LiveBoard({ slug, projectName, accent }: { slug: string; projectName: string; accent: string }) {
  const [state, setState] = useState<State>({ kind: "loading" });
  const [voted, setVoted] = useState<Set<string>>(() => votedIds());
  const [voting, setVoting] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);

  const load = useCallback(
    () =>
      Promise.all([fetchBoard(slug), fetchPledgesLive()]).then(([b, live]) =>
        setState(b.kind === "ok" ? { kind: "ok", board: b.board, pledgesLive: live } : b),
      ),
    [slug],
  );

  useEffect(() => {
    load();
  }, [load]);

  function retry() {
    setState({ kind: "loading" });
    load();
  }

  const board = state.kind === "ok" ? state.board : null;
  // Money shows only when the board takes pledges AND Upfund says its payments are set up.
  const pledging = state.kind === "ok" && state.board.takesPledges && state.pledgesLive && !state.board.archived;

  async function onVote(id: string) {
    if (!board || voting) return;
    if (voted.has(id)) {
      setNote("You've already voted for that one.");
      return;
    }
    setVoting(id);
    setNote(null);
    const r = await vote(slug, id);
    setVoting(null);
    if (r.ok) {
      setVoted((v) => new Set(v).add(id));
      setNote(`Vote saved, thank you. The count on the board updates ${refreshWords(board.refresh)}.`);
    } else {
      setNote(VOTE_ERROR[r.error]);
    }
  }

  /** True when it went up. */
  async function onPost(title: string, body: string): Promise<boolean> {
    setNote(null);
    const r = await submitRequest(slug, title, body);
    if (!r.ok) {
      setNote(POST_ERROR[r.error]);
      return false;
    }
    setState((s) => (s.kind === "ok" ? { ...s, board: { ...s.board, requests: [...s.board.requests, r.item] } } : s));
    setVoted((v) => new Set(v).add(r.item.id));
    setNote("Posted, thank you! Your request is on the board now, with your vote. The owner reviews requests before adding them to the plan.");
    return true;
  }

  const row = (f: BoardItem, i: number) => {
    const st = pledging && f.pledgesOpen ? { label: "Taking pledges", color: "#fbbf24" } : (STATUS[f.status] ?? STATUS.staged);
    const isVoted = voted.has(f.id);
    const showMoney = pledging && f.goalCents !== null && f.goalCents > 0;
    const pct = showMoney ? Math.min(100, Math.round((f.pledgedCents / f.goalCents!) * 100)) : 0;
    return (
      <li className="frow win" key={f.id} value={i + 1} tabIndex={-1}>
        <span className="frow-rank">{String(i + 1).padStart(2, "0")}</span>
        <div className="frow-main">
          <div className="frow-top">
            <h3 className="frow-title">{f.title}</h3>
            <span className="chip" style={{ "--cat": f.justPosted ? accent : st.color } as React.CSSProperties}>
              {f.justPosted ? "Just posted" : st.label}
            </span>
          </div>
          {f.body && <p className="frow-body">{f.body}</p>}
          {showMoney && (
            <div className="frow-barwrap">
              <PixelBar pct={pct} color={accent} segments={20} />
              <span className="frow-meta label">
                {dollars(f.pledgedCents)} of {dollars(f.goalCents!)} pledged
                {f.backers > 0 ? ` · ${f.backers} ${f.backers === 1 ? "backer" : "backers"}` : ""}
              </span>
            </div>
          )}
          <div className="frow-actions">
            <button
              type="button"
              className={`btn btn-vote ${isVoted ? "is-voted" : ""}`}
              onClick={() => onVote(f.id)}
              disabled={board?.archived || voting === f.id}
              aria-pressed={isVoted}
            >
              {voting === f.id ? "VOTING…" : isVoted ? "✓ VOTED" : "▲ VOTE"}
            </button>
            {f.count !== null && f.count > 0 && <span className="frow-fund-label label">{f.count} want this</span>}
            {showMoney && f.pledgesOpen && (
              <a className="btn btn-accent" href={itemUrl(f.id)} target="_blank" rel="noopener noreferrer">
                PLEDGE ↗
              </a>
            )}
          </div>
        </div>
      </li>
    );
  };

  return (
    <div
      className="board"
      style={{ "--cat": accent } as React.CSSProperties}
      onPointerEnter={() => board && !board.archived && warmProof(slug)}
      onFocusCapture={() => board && !board.archived && warmProof(slug)}
    >
      <div className="board-head">
        <h2 className="board-title">◆ QUEST LOG</h2>
        <span className="label">ranked by the community · powered by upfund</span>
      </div>

      {state.kind === "loading" && <div className="empty">Loading requests…</div>}

      {state.kind === "missing" && (
        <div className="empty">{projectName} doesn&apos;t have a request board yet. Check back soon.</div>
      )}

      {state.kind === "unreachable" && (
        <div className="empty">
          The request board can&apos;t be reached right now. Please try again in a little while.
          <div style={{ marginTop: 16 }}>
            <button type="button" className="btn" onClick={retry}>
              TRY AGAIN
            </button>
          </div>
        </div>
      )}

      {board && (
        <>
          <p className="frow-body" style={{ marginBottom: 14 }}>
            {board.archived
              ? "This board is closed. You can still read it, but it isn't taking new requests or votes."
              : pledging
                ? `Vote for what ${projectName} should get next, or suggest something new. You can also pledge toward a planned feature: your card is saved, and charged only if it ships.`
                : `Vote for what ${projectName} should get next, or suggest something new. Pledging isn't open here yet; votes and requests still count.`}
          </p>

          {note && (
            <p className="label board-note" role="status" style={{ marginBottom: 12 }}>
              {note}
            </p>
          )}

          {board.roadmap.length + board.requests.length === 0 ? (
            <div className="empty">No requests yet. Be the first to suggest one below.</div>
          ) : (
            <>
              <Section heading="▶ PLANNED" noun="PLANNED" items={board.roadmap} row={row} />
              <Section heading="▶ REQUESTS" noun="REQUESTS" items={board.requests} row={row} />
            </>
          )}

          <p className="label" style={{ marginTop: 14, display: "flex", gap: 16, flexWrap: "wrap" }}>
            <a href={boardUrl(slug)} target="_blank" rel="noopener noreferrer">
              See the full board on Upfund ↗
            </a>
            {board.supportUrl && (
              <a href={board.supportUrl} target="_blank" rel="noopener noreferrer">
                Support {projectName} ↗
              </a>
            )}
          </p>

          {!board.archived && <SuggestForm projectName={projectName} onPost={onPost} />}
        </>
      )}
    </div>
  );
}

const PAGE = 50;

/** One ranked list, a page at a time: a board can hold thousands, and drawing them all freezes the page. */
function Section({ heading, noun, items, row }: { heading: string; noun: string; items: BoardItem[]; row: (f: BoardItem, i: number) => React.ReactNode }) {
  const [shown, setShown] = useState(PAGE);
  const list = useRef<HTMLOListElement>(null);
  const first = useRef<number | null>(null);

  // Carry on from the first new one. Otherwise the keyboard would be left below everything just added,
  // or nowhere at all once the button has gone.
  useEffect(() => {
    if (first.current === null) return;
    (list.current?.children[first.current] as HTMLElement | undefined)?.focus();
    first.current = null;
  }, [shown]);

  if (items.length === 0) return null;
  // What this visitor just posted ranks last. Show it anyway, at its real rank.
  const hidden = items.slice(shown).filter((f) => !f.justPosted).length;
  return (
    <>
      <h3 className="board-form-title" style={{ marginTop: 8 }}>
        {heading}
      </h3>
      <ol className="board-list" ref={list}>
        {items.map((f, i) => (i < shown || f.justPosted ? row(f, i) : null))}
      </ol>
      {hidden > 0 && (
        <button
          type="button"
          className="btn"
          style={{ margin: "12px 0" }}
          onClick={() => {
            first.current = shown;
            setShown(shown + PAGE);
          }}
        >
          SHOW {Math.min(PAGE, hidden)} MORE {noun} ({hidden.toLocaleString("en-US")} LEFT)
        </button>
      )}
    </>
  );
}

/** Keeps its own words, so typing redraws the form and not the board above it. */
function SuggestForm({ projectName, onPost }: { projectName: string; onPost: (title: string, body: string) => Promise<boolean> }) {
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [posting, setPosting] = useState(false);

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (!title.trim() || posting) return;
    setPosting(true);
    const posted = await onPost(title.trim(), body.trim());
    setPosting(false);
    if (!posted) return;
    setTitle("");
    setBody("");
  }

  return (
    <form className="board-form win" onSubmit={onSubmit}>
      <h3 className="board-form-title">▶ SUGGEST A FEATURE FOR {projectName.toUpperCase()}</h3>
      <input
        className="input"
        placeholder="What should get built?"
        aria-label="What should get built?"
        value={title}
        maxLength={140}
        onChange={(e) => setTitle(e.target.value)}
      />
      <textarea
        className="input"
        rows={2}
        placeholder="Any detail (optional)"
        aria-label="Any detail (optional)"
        value={body}
        maxLength={4000}
        onChange={(e) => setBody(e.target.value)}
      />
      <div className="board-form-foot">
        <span className="label">Posts publicly on Upfund. No account needed.</span>
        <button className="btn btn-accent" disabled={!title.trim() || posting}>
          {posting ? "POSTING…" : "POST ▶"}
        </button>
      </div>
    </form>
  );
}
