// The ship list as a map to walk along: every project in the order it was started, with a flag on
// each one that has shipped. The dates are in lib/ships.json, and the year is one number there.
import { PROJECTS } from "../content";
import ships from "../ships.json";

interface Stop { slug: string; name: string; start: string; startGuess?: boolean; done: string | null; doneGuess?: boolean; now: string }
const STOPS = ships.stops as Stop[];
const EXTRA: Record<string, string> = { site: "🏠" };
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const day = (d: string, guess?: boolean) => `${guess ? "about " : ""}${MONTHS[+d.slice(0, 2) - 1]} ${+d.slice(3)}`;
const ROW = 196;

export const YEAR = ships.year;
export const shipped = STOPS.filter((s) => s.done).length;

function world(cols: number, base: string) {
  const rows = Math.ceil(STOPS.length / cols);
  const spot = (i: number) => {
    const r = Math.floor(i / cols);
    const c = r % 2 ? cols - 1 - (i % cols) : i % cols; // there and back again
    return { x: ((c + 0.5) * 100) / cols, y: r * ROW + 22 + (c % 2) * 22 };
  };
  const road = STOPS.map((_, i) => spot(i)).map((p, i) => {
    const to = `${p.x} ${p.y + 62}`;
    if (!i) return `M${to}`;
    if (i % cols) return `L${to}`;
    const edge = p.x > 50 ? 98.6 : 1.4; // round the side, clear of the words
    return `H${edge}V${p.y + 62}H${p.x}`;
  }).join("");
  const height = rows * ROW + 34;
  const line = (color: string, width: number, dash: string) => `<path d="${road}" vector-effect="non-scaling-stroke" stroke="${color}" stroke-width="${width}" stroke-dasharray="${dash}"/>`;
  const items = STOPS.map((s, i) => {
    const p = PROJECTS.find((q) => q.slug === s.slug);
    const glyph = p?.glyph ?? EXTRA[s.slug] ?? "";
    const inner = `<span class="isle"><span class="face"><span aria-hidden="true">${glyph}</span><canvas data-pic="${s.slug}" width="${s.slug === "site" ? 24 : 56}" height="${s.slug === "site" ? 24 : 32}" aria-hidden="true"></canvas></span></span><b>${s.name}</b><small>Started ${day(s.start, s.startGuess)}</small><em>${s.done ? `Shipped ${day(s.done, s.doneGuess)}` : s.now}</em>`;
    const at = spot(i);
    const link = p ? `<a href="${base}/projects/${s.slug}/" data-do="sheet:${s.slug}">` : "";
    return `<li${s.done ? ' class="won"' : ""} style="left:${at.x}%;top:${at.y}px;--w:${100 / cols - 4}%">${link || "<div>"}${inner}${link ? "</a>" : "</div>"}</li>`;
  }).join("");
  return `<div class="world w${cols}" style="height:${height}px"><svg viewBox="0 0 100 ${height}" preserveAspectRatio="none" aria-hidden="true">${line("#0b1d2866", 14, "none")}${line("#e8d2a0", 6, "8 10")}</svg><ol>${items}</ol></div>`;
}

export const roadmap = (base: string) =>
  `<div class="pn map"><h3>The ${YEAR} ship list</h3><div class="sum"><span>${shipped} of ${STOPS.length} shipped</span><i style="--k:${(shipped / STOPS.length) * 100}%"></i></div><p>Everything Grant worked on this year, in the order it was started. A flag means it's out in the world.</p>${world(4, base)}${world(2, base)}<p class="note">Start dates come from each project's first commit. "About" marks the ones nobody wrote down.</p></div>`;
