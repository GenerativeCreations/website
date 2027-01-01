export default function SectionHead({
  color,
  label,
  count,
  sub,
}: {
  color: string;
  label: string;
  count: number;
  sub?: string;
}) {
  return (
    <div className="sec-head">
      <span className="sec-marker" style={{ background: color }} />
      <h2 className="sec-title">{label}</h2>
      <span className="sec-count">×{String(count).padStart(2, "0")}</span>
      {sub && <span className="sec-sub label">{sub}</span>}
    </div>
  );
}
