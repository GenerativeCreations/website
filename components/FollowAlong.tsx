"use client";

import { useEffect, useEffectEvent, useRef, useState, useSyncExternalStore } from "react";
import { usePathname } from "next/navigation";
import {
  AUTO_OPEN_DELAY_MS,
  countVisit,
  onFollowStateChange,
  readFollowState,
  shouldAutoOpen,
  subscribe,
  writeFollowState,
  type FollowSource,
} from "@/lib/follow";

// The top "sign up to follow along" bar + the signup popup it opens. Mounted once in the layout.
export default function FollowAlong() {
  const pathname = usePathname();
  const dialogRef = useRef<HTMLDialogElement>(null);
  // null during prerender + hydration, so the static HTML never flashes the bar at subscribers.
  const follow = useSyncExternalStore(onFollowStateChange, readFollowState, () => null);
  const showBar = follow !== null && !follow.subscribed && !follow.barDismissed;
  const [source, setSource] = useState<FollowSource>("bar");
  const [email, setEmail] = useState("");
  const [website, setWebsite] = useState(""); // honeypot
  const [status, setStatus] = useState<"idle" | "sending" | "done" | "invalid" | "error">("idle");

  useEffect(countVisit, []);

  // Consider the unprompted popup a while into each page view.
  const maybeAutoOpen = useEffectEvent(() => {
    const s = readFollowState();
    if (!s.subscribed && !dialogRef.current?.open && shouldAutoOpen(s, pathname ?? "/")) open("popup");
  });
  useEffect(() => {
    const t = window.setTimeout(maybeAutoOpen, AUTO_OPEN_DELAY_MS);
    return () => window.clearTimeout(t);
  }, [pathname]);

  function open(from: FollowSource) {
    setSource(from);
    if (status !== "done") setStatus("idle");
    dialogRef.current?.showModal();
  }

  // Fires for ×, Esc and the backdrop alike (all route through dialog.close()).
  function onClose() {
    if (!readFollowState().subscribed) writeFollowState({ popupDismissedAt: Date.now() });
  }

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    setStatus("sending");
    const result = await subscribe(email, source, website);
    if (result === "ok") {
      writeFollowState({ subscribed: true });
      setStatus("done");
    } else {
      setStatus(result);
    }
  }

  return (
    <>
      {showBar && (
        <div className="follow-bar">
          <div className="shell follow-bar-inner">
            <button type="button" className="follow-bar-cta btn-action" onClick={() => open("bar")}>
              <span className="menu-cursor">▶</span>SIGN UP TO FOLLOW ALONG
            </button>
            <button type="button" className="follow-bar-x" onClick={() => writeFollowState({ barDismissed: true })} aria-label="Hide the signup bar">
              ×
            </button>
          </div>
        </div>
      )}

      <dialog
        ref={dialogRef}
        className="follow-dialog win"
        aria-labelledby="follow-title"
        onClose={onClose}
        onClick={(e) => e.target === e.currentTarget && dialogRef.current?.close()} // backdrop click
      >
        <button type="button" className="follow-x" onClick={() => dialogRef.current?.close()} aria-label="Close">
          ×
        </button>
        <h2 id="follow-title" className="follow-title">
          ▶ FOLLOW ALONG
        </h2>

        {status === "done" ? (
          <p className="follow-copy">You&apos;re on the list. Thanks for following along.</p>
        ) : (
          <form onSubmit={submit}>
            <p className="follow-copy">Want to support me and learn what I build next? Sign up here.</p>
            <div className="follow-row">
              <input
                className="input"
                type="email"
                required
                autoComplete="email"
                placeholder="you@example.com"
                aria-label="Email address"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
              />
              <button className="btn btn-accent" disabled={status === "sending"}>
                {status === "sending" ? "SAVING…" : "SIGN UP ▶"}
              </button>
            </div>
            {/* Honeypot: hidden from people and screen readers, irresistible to bots. */}
            <input
              className="follow-hp"
              tabIndex={-1}
              autoComplete="off"
              aria-hidden="true"
              name="website"
              value={website}
              onChange={(e) => setWebsite(e.target.value)}
            />
            {status === "invalid" && <p className="label follow-err">That email doesn&apos;t look right.</p>}
            {status === "error" && <p className="label follow-err">Couldn&apos;t save that. Try again in a bit.</p>}
          </form>
        )}

        <p className="follow-fine">
          *I will never email you about anything other than my personal projects and the occasional blog.
        </p>
      </dialog>
    </>
  );
}
