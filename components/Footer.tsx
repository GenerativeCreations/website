import { BOARD_ON } from "@/lib/upfund";
import Link from "next/link";
import TokenMark from "./TokenMark";

export default function Footer() {
  return (
    <footer className="site-footer">
      <div className="shell footer-grid">
        <div className="footer-brand">
          <div className="footer-mark">
            <TokenMark size={26} />
            <span className="footer-name">GENERATIVE CREATIONS</span>
          </div>
          <p className="footer-blurb">
            Games, creative tools, and the platforms beneath them — all in motion at once. Built in the
            open by Grant.
          </p>
        </div>
        <div className="footer-links">
          <Link href="/roster" className="menu-link">
            ROSTER
          </Link>
          <Link href="/ships" className="menu-link">
            SHIP LIST
          </Link>
          <Link href="/quests" className="menu-link">
            QUESTS
          </Link>
          <Link href="/upfund" className="menu-link">
            UPFUND
          </Link>
          <Link href="/about" className="menu-link">
            STORY
          </Link>
          <a href="https://github.com/GenerativeCreations" className="menu-link" target="_blank" rel="noreferrer">
            GITHUB
          </a>
        </div>
      </div>
      <div className="shell footer-base">
        <span className="label">SAVE POINT{BOARD_ON && " · feature requests powered by upfund"}</span>
        <span className="label">© {new Date().getFullYear()} Generative Creations, LLC</span>
      </div>
      <div className="shell footer-base">
        <span className="label">
          Grant Harvey, Manager ·{" "}
          <a href="mailto:grant@generative-creations.com" className="menu-link">
            grant@generative-creations.com
          </a>
        </span>
      </div>
    </footer>
  );
}
