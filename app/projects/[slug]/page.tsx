import Link from "next/link";
import { notFound } from "next/navigation";
import GenerativeViz from "@/components/GenerativeViz";
import FeatureBoard from "@/components/FeatureBoard";
import SectionHead from "@/components/SectionHead";
import LiveStat from "@/components/LiveStat";
import { getProjectBySlug, getAllProjects, PROJECTS, CATEGORY_META, STATUS_META } from "@/lib/content";
import { GAMES, playable } from "@/lib/panels/tv";
import { VIZ } from "@/lib/viz";
import { BOARD_ON } from "@/lib/upfund";

export function generateStaticParams() {
  return getAllProjects().map((p) => ({ slug: p.slug }));
}

export async function generateMetadata({ params }: { params: Promise<{ slug: string }> }) {
  const { slug } = await params;
  const p = getProjectBySlug(slug);
  if (!p) return { title: "Project not found · Generative Creations" };
  return { title: `${p.name} · Generative Creations`, description: p.tagline };
}

export default async function ProjectPage({ params }: { params: Promise<{ slug: string }> }) {
  const { slug } = await params;
  const p = getProjectBySlug(slug);
  if (!p) notFound();

  const cat = CATEGORY_META[p.category];
  const st = STATUS_META[p.status];
  const related = PROJECTS.filter((x) => x.category === p.category && x.slug !== p.slug).slice(0, 3);

  return (
    <div className="detail" style={{ "--cat": cat.color } as React.CSSProperties}>
      <div className="detail-banner">
        <GenerativeViz
          motif={cat.motif}
          color={cat.color}
          motion={VIZ.motion}
          density={VIZ.density}
          fade
          light={VIZ.light}
          bg={VIZ.bg}
          alpha={0.85}
          pixel={VIZ.pixel}
          className="detail-canvas"
        />
        <div className="shell detail-banner-inner">
          <Link href="/roster" className="backlink">
            ◀ ROSTER
          </Link>
          <div className="detail-id">
            <span className="sprite sprite-lg detail-sprite">{p.glyph}</span>
            <div>
              <div className="detail-name-row">
                <h1 className="detail-name">{p.name}</h1>
                <span className="chip" style={{ "--cat": cat.color } as React.CSSProperties}>
                  {cat.label}
                </span>
              </div>
              <p className="detail-tagline">{p.tagline}</p>
              <div className="detail-statusline">
                <span className="dot" style={{ background: st.dot }} /> {st.label}
                <LiveStat slug={p.slug} variant="detail" />
              </div>
            </div>
          </div>
        </div>
      </div>

      <div className="shell detail-body">
        <div className="detail-main">
          <div className="detail-desc win">
            <p>{p.description}</p>
            {p.more && (
              <ul className="detail-more">
                {p.more.map((m) => (
                  <li key={m}>{m}</li>
                ))}
              </ul>
            )}
            <div className="detail-stack">
              {p.stack.map((s) => (
                <span key={s} className="tag tag-lg">
                  {s}
                </span>
              ))}
            </div>
          </div>

          <div className="detail-actions">
            {GAMES.some((g) => g.slug === p.slug) && (
              <Link className="btn btn-lg btn-action btn-accent" href={`/arcade#${p.slug}`}>
                <span className="menu-cursor">▶</span>{GAMES.some((g) => g.slug === p.slug && playable(g)) ? "WATCH AND PLAY" : "WATCH THE TRAILER"}
              </Link>
            )}
            {p.slug === "upfund" && (
              <Link className="btn btn-lg btn-action btn-accent" href="/upfund">
                <span className="menu-cursor">▶</span>SEE HOW IT WORKS
              </Link>
            )}
            {p.repo_url && (
              <a className="btn btn-lg btn-action" href={p.repo_url} target="_blank" rel="noreferrer">
                <span className="menu-cursor">▶</span>VIEW SOURCE
              </a>
            )}
            {p.site_url && (
              <a className="btn btn-lg btn-action" href={p.site_url} target="_blank" rel="noreferrer">
                <span className="menu-cursor">▶</span>LIVE SITE
              </a>
            )}
            {p.download_url && (
              <a className="btn btn-lg btn-action btn-accent" href={p.download_url} target="_blank" rel="noreferrer">
                <span className="menu-cursor">▶</span>DOWNLOAD
              </a>
            )}
            {!p.repo_url && !p.site_url && !p.download_url && (
              <span className="detail-soon">
                {BOARD_ON ? "Not public yet. Say what you want from it in the quest log below." : "Not public yet."}
              </span>
            )}
          </div>

          <FeatureBoard slug={p.slug} projectName={p.name} accent={cat.color} />
        </div>

        {related.length > 0 && (
          <aside className="detail-aside">
            <SectionHead color={cat.color} label={`MORE ${cat.label.toUpperCase()}`} count={related.length} />
            <div className="related-list">
              {related.map((r) => (
                <Link
                  key={r.slug}
                  href={`/projects/${r.slug}`}
                  className="related-item win"
                  style={{ "--cat": CATEGORY_META[r.category].color } as React.CSSProperties}
                >
                  <span className="sprite related-sprite">{r.glyph}</span>
                  <span className="related-text">
                    <span className="related-name">{r.name}</span>
                    <span className="related-tag label">{r.tagline}</span>
                  </span>
                  <span className="related-go">▶</span>
                </Link>
              ))}
            </div>
          </aside>
        )}
      </div>
    </div>
  );
}
