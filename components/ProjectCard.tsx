import Link from "next/link";
import GenerativeViz from "./GenerativeViz";
import LiveStat from "./LiveStat";
import { CATEGORY_META, STATUS_META, type Project } from "@/lib/content";
import { VIZ } from "@/lib/viz";

export default function ProjectCard({ project: p }: { project: Project }) {
  const cat = CATEGORY_META[p.category];
  const st = STATUS_META[p.status];
  const hasDl = !!p.download_url;
  return (
    <Link href={`/projects/${p.slug}`} className="pcard win pcard--window" style={{ "--cat": cat.color } as React.CSSProperties}>
      <div className="pcard-viz">
        <GenerativeViz
          motif={cat.motif}
          color={cat.color}
          motion={VIZ.motion}
          density={VIZ.density * 0.6}
          fade
          light={VIZ.light}
          bg={VIZ.bg}
          alpha={0.6}
          pixel={VIZ.pixel}
        />
        <span className="sprite pcard-sprite">{p.glyph}</span>
        <span className="chip pcard-chip">{cat.label}</span>
        {hasDl && <span className="pcard-dl">↓APP</span>}
      </div>

      <div className="pcard-body">
        <div className="pcard-head">
          <h3 className="pcard-name">
            <span className="pcard-cursor">▶</span>
            {p.name}
          </h3>
          <span className="pcard-status">
            <span className="dot" style={{ background: st.dot }} /> {st.label}
          </span>
        </div>
        <p className="pcard-tagline">{p.tagline}</p>

        <div className="pcard-stack">
          {p.stack.slice(0, 3).map((s) => (
            <span key={s} className="tag">
              {s}
            </span>
          ))}
        </div>

        <div className="pcard-foot">
          <div className="pcard-metrics">
            <LiveStat slug={p.slug} variant="card" />
          </div>
          <span className="pcard-go">SELECT ▶</span>
        </div>
      </div>
    </Link>
  );
}
