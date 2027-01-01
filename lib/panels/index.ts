// Panels shown in the game's menu and on the ordinary pages. Each fills an element it is given.
import { CSS } from "./css";
import { quests } from "./quests";
import { roadmap } from "./roadmap";
import { shelf, tv, type Where } from "./tv";
import { attachUpfund, upfund } from "./upfund";

export type PanelName = "roadmap" | "upfund" | "shelf" | "quests";
export const panelHtml = (name: PanelName, w: Where) => (name === "roadmap" ? roadmap(w.base) : name === "upfund" ? upfund() : name === "quests" ? quests() : shelf(w));

const dress = () => {
  if (document.getElementById("pn-css")) return;
  const s = document.createElement("style");
  s.id = "pn-css";
  s.textContent = CSS;
  document.head.append(s);
};

/** What the game calls. */
export const panels = (w: Where) => ({
  show(name: PanelName, host: HTMLElement) {
    dress();
    host.innerHTML = panelHtml(name, w);
    if (name === "upfund") attachUpfund(host);
  },
  tv(slug: string, host: HTMLElement) {
    dress();
    tv(host, slug, w);
  },
});
export type Panels = ReturnType<typeof panels>;

/** On an ordinary page: turn the set on over the page. */
export function openTv(slug: string, w: Where) {
  const before = document.activeElement as HTMLElement | null;
  const over = document.createElement("div");
  over.className = "pn-over";
  over.setAttribute("role", "dialog");
  over.setAttribute("aria-modal", "true");
  over.setAttribute("aria-label", "Television");
  const away = () => {
    over.remove();
    removeEventListener("keydown", key);
    before?.focus();
  };
  const key = (e: KeyboardEvent) => e.key === "Escape" && away();
  over.addEventListener("click", (e) => {
    if (e.target === over || (e.target as Element).closest('[data-do="close"]')) away();
  });
  addEventListener("keydown", key);
  document.body.append(over);
  panels(w).tv(slug, over);
}
/** Links that carry data-do="tv:..." switch a set on instead of leaving the page. */
export function wireTv(host: HTMLElement, w: Where) {
  const click = (e: MouseEvent) => {
    const what = (e.target as Element).closest<HTMLElement>('[data-do^="tv:"]')?.dataset.do;
    if (!what || e.metaKey || e.ctrlKey) return;
    e.preventDefault();
    openTv(what.slice(3), w);
  };
  host.addEventListener("click", click);
  return () => host.removeEventListener("click", click);
}
export { attachUpfund, CSS as PANEL_CSS };
