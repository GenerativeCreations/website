import { STATUS_META, type Project } from "@/lib/content";

export default function NowBuilding({ items }: { items: Project[] }) {
  const row = [...items, ...items, ...items];
  return (
    <section className="ticker" aria-label="Now questing">
      <div className="ticker-tag">★ NOW&nbsp;QUESTING</div>
      <div className="ticker-mask">
        <div className="ticker-track">
          {row.map((p, i) => (
            <span key={i} className="ticker-item">
              <span className="ticker-glyph">{p.glyph}</span>
              {p.name}
              <span className="ticker-dot" style={{ background: STATUS_META[p.status].dot }} />
            </span>
          ))}
        </div>
      </div>
    </section>
  );
}
