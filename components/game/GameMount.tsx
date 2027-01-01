"use client";

import { useEffect, useRef, useState } from "react";
import { ideas } from "@/lib/ideas";
import { panels } from "@/lib/panels";
import { startGame } from "@/lib/start-game";

export default function GameMount() {
  const host = useRef<HTMLDivElement>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    const root = document.documentElement;
    const left = new AbortController();
    root.classList.add("in-game"); // hides the page underneath, from the Tab key too
    // Built from rust/ by `pnpm build:game` and served as it is, so the bundler must leave it alone.
    startGame({ url: "/game/town.js", host: host.current!, base: "", files: "/", ideas, panels: panels({ files: "/", base: "" }) }, left.signal).catch(() => {
      if (left.signal.aborted) return;
      root.classList.remove("in-game");
      setFailed(true);
    });
    return () => {
      root.classList.remove("in-game");
      left.abort();
    };
  }, []);
  return (
    <>
      {!failed && <div className="game-cover" aria-hidden="true" />}
      <noscript>
        <style>{".game-cover{display:none}"}</style>
      </noscript>
      <div ref={host} />
    </>
  );
}
