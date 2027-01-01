// A little JRPG "crystal" — a gold diamond gem with a pixel highlight.
export default function TokenMark({ size = 22 }: { size?: number }) {
  return (
    <span className="gem" style={{ width: size, height: size }} aria-hidden="true">
      <span className="gem-face" />
      <span className="gem-shine" />
    </span>
  );
}
