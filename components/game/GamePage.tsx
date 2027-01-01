import Link from "next/link";
import { CATEGORY_META, CATEGORY_ORDER, PROJECTS } from "@/lib/content";
import GameMount from "./GameMount";

/** The game, over a plain list of the projects for search engines, no JavaScript, or a failed download. */
export default function GamePage() {
  return (
    <div>
      <GameMount />
      <section className="shell about-inner game-plain">
        <h1 className="about-title">Games, tools and platforms by Grant Harvey</h1>
        <p>
          This page is a small role-playing game. <Link href="/roster">See the regular site</Link>.
        </p>
        {CATEGORY_ORDER.map((c) => (
          <div key={c}>
            <h2>{CATEGORY_META[c].label}</h2>
            <ul>
              {PROJECTS.filter((p) => p.category === c).map((p) => (
                <li key={p.slug}>
                  <Link href={`/projects/${p.slug}`}>{p.name}</Link>: {p.tagline}
                </li>
              ))}
            </ul>
          </div>
        ))}
      </section>
    </div>
  );
}
