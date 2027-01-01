// The television: a game's trailer first, then the game itself in the same place. Nothing is fetched
// until someone switches a set on.
import list from "../games.json";
import waiting from "../trailers.json";

declare const TRAILERS: boolean | undefined;

export interface Game { slug: string; name: string; clip: string; blurb: string; play: string; full: string; /** Says so instead of playing, until the film may be shown. */ soon?: string; /** Where to get it or see more, for something you don't play. */ get?: string; /** Has English captions beside the film. */ cc?: boolean }
export const GAMES: Game[] = typeof TRAILERS !== "undefined" && TRAILERS ? [...list, ...waiting] : list;
/** False for a set that only shows a trailer. */
export const playable = (g: Game) => !!(g.play || g.full);

export interface Where { files: string; base: string; /** In a sandboxed preview our own games need a sandbox too. */ boxed?: boolean }

const out = (g: Game, label: string, cls = "go plain") => `<a class="${cls}" href="${g.full}" target="_blank" rel="noreferrer">${label}</a>`;

/** Fills `host` with the set for `slug`. The Close button carries data-do="close" for whoever opened it. */
export function tv(host: HTMLElement, slug: string, w: Where) {
  const g = GAMES.find((x) => x.slug === slug) ?? GAMES[0];
  const own = !g.play.startsWith("http");
  host.innerHTML = `<div class="pn tv"><header><h3>${g.name}</h3><span>${g.clip}</span><button type="button" class="plain" data-do="close">Close</button></header>
<div class="set"><div class="box"><div class="glass"></div><div class="knobs"><i></i><i></i><i></i></div></div></div>
<footer><p>${g.blurb}</p><div></div></footer></div>`;
  const root = host.firstElementChild as HTMLElement;
  const glass = root.querySelector<HTMLElement>(".glass")!;
  const deck = root.querySelector<HTMLElement>("footer div")!;
  const bar = root.querySelector<HTMLElement>("header")!;
  const start = g.play ? `<button type="button" class="start" data-tv="play">Press start</button>`
    : g.get ? `<a class="go start" href="${g.get.replace(/^\/(.*)/, `${w.files}$1index.html`)}" target="_blank" rel="noreferrer">${g.get.startsWith("/") ? "See" : "Get"} ${g.name}</a>` : g.full ? out(g, `Play ${g.name}`, "go start") : `<a class="go start" href="${w.base}/projects/${g.slug}/" data-do="sheet:${g.slug}">Read about it</a>`;
  const say = (words: string, extra: string) => glass.insertAdjacentHTML("beforeend", `<div class="say"><p>${words}</p>${extra}</div>`);

  const trailer = () => {
    root.classList.remove("on");
    if (g.soon) {
      glass.innerHTML = `<img src="${w.files}tv/${g.slug}.webp" alt="">`;
      deck.innerHTML = start;
      return say(g.soon, "");
    }
    bar.querySelectorAll(".now").forEach((b) => b.remove());
    glass.innerHTML = `<video src="${w.files}tv/${g.slug}.mp4" poster="${w.files}tv/${g.slug}.webp" playsinline controls>${g.cc ? `<track kind="captions" srclang="en" label="English" src="${w.files}tv/${g.slug}.vtt">` : ""}</video>`;
    deck.innerHTML = start + (g.play && g.full ? out(g, "Open the full game") : "");
    const v = glass.querySelector("video")!;
    v.addEventListener("ended", () => say(playable(g) ? "Your turn." : "That's the trailer.", start));
    v.play().catch(() => {
      // some browsers want it quiet first
      v.muted = true;
      v.play().catch(() => {});
    });
  };
  const play = () => {
    root.classList.add("on");
    glass.innerHTML = "";
    const f = document.createElement("iframe");
    f.title = g.name;
    f.allow = "autoplay; fullscreen; gamepad; clipboard-write; screen-wake-lock";
    if (own && w.boxed) f.setAttribute("sandbox", "allow-scripts allow-pointer-lock");
    f.src = own ? w.files + g.play : g.play;
    // A page that isn't allowed to frame the game says so here, and nowhere else.
    const barred = (e: SecurityPolicyViolationEvent) => {
      if (!/frame-src|child-src|default-src/.test(e.effectiveDirective) || !f.isConnected) return;
      f.remove();
      bar.querySelectorAll(".now").forEach((b) => b.remove());
      root.classList.remove("on");
      say("This page isn't allowed to run it inside, so it opens in its own tab.", out(g, `Play ${g.name}`, "go start"));
    };
    document.addEventListener("securitypolicyviolation", barred, { once: true });
    f.addEventListener("load", () => f.focus());
    glass.append(f);
    bar.lastElementChild!.insertAdjacentHTML("beforebegin", `<button type="button" class="plain now" data-tv="trailer">${g.clip === "Trailer" ? "Trailer" : "Clip"}</button>${g.full ? out(g, "Full game", "go plain now") : ""}`);
  };
  root.addEventListener("click", (e) => {
    const act = (e.target as Element).closest<HTMLElement>("[data-tv]")?.dataset.tv;
    if (act === "play") play();
    if (act === "trailer") trailer();
  });
  trailer();
  root.querySelector<HTMLElement>(".start")?.focus({ preventScroll: true });
}

export const shelf = (w: Where) =>
  `<div class="pn"><h3>Watch and play</h3><p>Pick a set. You'll see a short film, and if it's a game you can play it straight after.</p><ul class="shelf">${GAMES.map((g) => `<li id="${g.slug}"><a href="${g.full || `${w.base}/arcade/#${g.slug}`}" data-do="tv:${g.slug}"><span class="tube"><img src="${w.files}tv/${g.slug}.webp" alt="" width="640" height="360" loading="lazy"></span><b>${g.name}</b><p class="note">${g.blurb}</p></a></li>`).join("")}</ul></div>`;
