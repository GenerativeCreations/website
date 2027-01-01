"use client";

import GenerativeViz from "./GenerativeViz";
import TokenMark from "./TokenMark";
import { VIZ } from "@/lib/viz";

const ACCENT = "#ffd24a";

function HeroCopy() {
  const onBrowse = () =>
    document.querySelector("#work")?.scrollIntoView({ behavior: "smooth" });
  return (
    <div className="hero-copy">
      <div className="hero-emblem">
        <TokenMark size={40} />
      </div>
      <p className="hero-kicker blink">★ BUILDING IN PUBLIC</p>
      <h1 className="hero-title">
        <span className="hero-title-line">GENERATIVE</span>
        <span className="hero-title-line hero-title-accent">CREATIONS</span>
      </h1>
      <p className="hero-sub">
        Choose your creation. Games, tools, and platforms — all in motion at once. Inspect the
        roster, play what&apos;s ready, see what shipped.
      </p>
      <div className="hero-menu">
        <button className="menu-item menu-item--primary" onClick={onBrowse}>
          <span className="menu-cursor">▶</span>NEW GAME — ENTER ROSTER
        </button>
        <a className="menu-item" href="https://github.com/GenerativeCreations" target="_blank" rel="noreferrer">
          <span className="menu-cursor">▶</span>VIEW SOURCE
        </a>
      </div>
    </div>
  );
}

export default function Hero() {
  return (
    <section className="hero hero--title">
      <div className="shell">
        <div className="titlecard win">
          <div className="titlecard-screen">
            <GenerativeViz
              motif="net"
              color={ACCENT}
              motion={VIZ.motion}
              density={VIZ.density}
              fade
              light={VIZ.light}
              bg={VIZ.bg}
              alpha={0.95}
              pixel={VIZ.pixel}
              className="hero-canvas"
            />
          </div>
          <div className="titlecard-inner">
            <HeroCopy />
          </div>
        </div>
      </div>
    </section>
  );
}
