import Image from "next/image";
import Link from "next/link";
import { BOARD_ON } from "@/lib/upfund";

export const metadata = { title: "STORY · Generative Creations" };

export default function AboutPage() {
  return (
    <div className="about">
      <div className="shell about-inner">
        <Link href="/roster" className="backlink">
          ◀ ROSTER
        </Link>
        <p className="label about-kicker">◆ STORY</p>
        <h1 className="about-title">One developer. A whole party of work in motion.</h1>
        <div className="about-body win">
          <p className="about-lede">
            Generative Creations is the home for everything I build — games, creative tools, and the
            platforms underneath them. It runs like an active save file: most creations are live and
            maintained, a few are prototypes you can already play with, and the back row holds concepts
            being drafted next.
          </p>
          <p>
            Where a project is public you&apos;ll find its source or a link to play it.
            {BOARD_ON && (
              <>
                {" "}
                Each one also carries a <strong>quest log</strong>, where you can vote on what you want next and
                pre-order it. That board is itself one of the projects, <Link href="/upfund"><em>upfund</em></Link>.
              </>
            )}
          </p>
        </div>
        <section className="bio-card win">
          <Image className="bio-portrait" src="/grant.webp" alt="Grant" width={150} height={150} />
          <div className="bio-text">
            <p className="label bio-kicker">◆ PLAYER 1</p>
            <p className="about-lede">
              Hi — I&apos;m Grant, the one developer in that party. I build across the whole stack of
              making things: the games themselves, the creative tools I wanted and couldn&apos;t find,
              and the platforms that hold them up. Design and engineering, front of house and plumbing —
              it&apos;s all me, which is why this runs less like a studio and more like a save file with
              a lot of active quests.
            </p>
            <p>
              I care most about original ideas and the human side of what software can do — things that
              feel worth someone&apos;s time, not just technically clever. Everything here is real and
              running: the roster is where you can play with it{BOARD_ON && ", and the quest log is where you tell me what to build next"}.
            </p>
            <p className="bio-sign">— Grant</p>
          </div>
        </section>
        <div className="hero-menu">
          <Link className="menu-item menu-item--primary" href="/roster">
            <span className="menu-cursor">▶</span>ENTER ROSTER
          </Link>
          <a className="menu-item" href="https://github.com/GenerativeCreations" target="_blank" rel="noreferrer">
            <span className="menu-cursor">▶</span>GITHUB
          </a>
        </div>
      </div>
    </div>
  );
}
