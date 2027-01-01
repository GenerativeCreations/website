// Segmented pixel bar (EXP/HP style).
export default function PixelBar({ pct, color, segments = 16 }: { pct: number; color: string; segments?: number }) {
  const filled = Math.round((pct / 100) * segments);
  return (
    <span className="pbar" aria-hidden="true">
      {Array.from({ length: segments }).map((_, i) => (
        <span
          key={i}
          className={`pbar-seg ${i < filled ? "is-on" : ""}`}
          style={{ background: i < filled ? color : undefined }}
        />
      ))}
    </span>
  );
}
