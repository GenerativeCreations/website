// The script of the front page. With scripts on, the box shows the name and how to walk; the rest opens
// with the first step. If the game is slow or can't start, the whole box opens and says so.
import { ideas } from "../lib/ideas";
import { attachUpfund, panels, wireTv } from "../lib/panels";
import { NoDownload, startGame } from "../lib/start-game";

declare const OPTIONS: { url: string; spare?: string; base: string; files: string; boxed: boolean };

const root = document.documentElement;
const host = document.getElementById("game")!;
const box = document.getElementById("front")!;
const hint = box.querySelector<HTMLElement>(".hint")!;

wireTv(document.querySelector("main")!, OPTIONS);
attachUpfund(document.getElementById("upfund")!);

function begin() {
  root.classList.remove("failed");
  root.classList.add("loading");
  hint.textContent = "Opening the town...";
  const slow = setTimeout(() => {
    root.classList.replace("loading", "slow");
    hint.textContent = "Still opening the town. You can look around here meanwhile.";
  }, 6000);

  const ready = new MutationObserver(() => {
    if (!host.querySelector("[data-ready]")) return;
    ready.disconnect(); // the hint is inside what we're watching
    clearTimeout(slow);
    root.classList.remove("slow");
    root.classList.add("loading");
    howToWalk();
  });
  ready.observe(host, { subtree: true, childList: true, attributes: true });

  startGame({ ...OPTIONS, host, ideas, panels: panels(OPTIONS) }, new AbortController().signal).catch((e) => {
    ready.disconnect();
    clearTimeout(slow);
    root.classList.remove("loading", "slow", "playing");
    root.classList.add("failed");
    box.classList.remove("open");
    host.append(box);
    hint.textContent = `The game couldn't run here, so here is everything in plain view. (${String(e?.message ?? e).slice(0, 120)})`;
    if (e instanceof NoDownload) addEventListener("online", begin, { once: true });
  });
}

/** In a frame, or with the address bar in use, the arrow keys go elsewhere until the town is clicked. */
function howToWalk() {
  if (!host.querySelector("[data-ready]")) return;
  hint.textContent = matchMedia("(pointer:coarse)").matches ? "Drag anywhere to walk." : document.hasFocus() ? "Walk with the arrow keys." : "Click the town, then walk with the arrow keys.";
}
addEventListener("focus", howToWalk);
addEventListener("blur", howToWalk);
begin();
