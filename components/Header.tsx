"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import TokenMark from "./TokenMark";

export default function Header() {
  const [scrolled, setScrolled] = useState(false);
  const pathname = usePathname();

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 12);
    window.addEventListener("scroll", onScroll, { passive: true });
    onScroll();
    return () => window.removeEventListener("scroll", onScroll);
  }, []);

  const links = [["/roster", "ROSTER"], ["/arcade", "GAMES"], ["/ships", "SHIP LIST"], ["/quests", "QUESTS"], ["/upfund", "UPFUND"], ["/about", "STORY"]];

  return (
    <header className={`site-header ${scrolled ? "is-scrolled" : ""}`}>
      <div className="shell site-header-inner">
        <Link className="brand" href="/" aria-label="Generative Creations">
          <TokenMark size={22} />
          <span className="brand-word">
            GENERATIVE<span className="brand-amp">·</span>CREATIONS
          </span>
        </Link>
        <nav className="site-nav">
          <Link href="/" className="menu-link">
            PLAY
          </Link>
          {links.map(([to, label]) => (
            <Link key={to} href={to} className={`menu-link ${pathname?.startsWith(to) ? "is-active" : ""}`}>
              {label}
            </Link>
          ))}
          <a href="https://github.com/GenerativeCreations" target="_blank" rel="noreferrer" className="menu-link">
            GITHUB
          </a>
        </nav>
      </div>
    </header>
  );
}
