// Starts the game and keeps an eye on it. Things can fail in ways that raise no error: a download that stops
// half way, a graphics driver that never answers, or a frame loop that dies quietly. So the test is whether
// bytes, and then frames, keep coming.

import type { Ideas } from "./ideas";
import type { Panels } from "./panels";

interface Town {
  default: (from: { module_or_path: Promise<Response> }) => Promise<unknown>;
  open: (host: HTMLElement, base: string, files: string, ideas: Ideas | undefined, panels: Panels, gl: boolean) => Promise<void>;
  close: () => void;
}
export interface GameOptions {
  /** Where town.js is served. */
  url: string;
  /** Another copy for the second go, in case the first address is missing or broken. */
  spare?: string;
  host: HTMLElement;
  /** Goes in front of links to the ordinary pages. */
  base: string;
  /** Where the site's own files are served, ending in a slash. */
  files: string;
  /** The ideas board, unless it is switched off. */
  ideas?: Ideas;
  panels: Panels;
}

/** Seconds before we call it stuck: with nothing downloaded, getting going, without a step from the game, and without any frame from the browser. */
const TO_ARRIVE = 10;
const TO_OPEN = 20;
const TO_MOVE = 4;
const TO_DRAW = 10;

/** The game's files couldn't be fetched, so it may work once the connection is back. */
export class NoDownload extends Error {}

/** Counts the goes that failed, on this page. Each needs its own copy: a crashed or stuck one can't be used again. */
let failures = 0;

const view = (host: HTMLElement) => host.querySelector<HTMLElement & { beat?: number }>(".vq");

/** Fetches the game. A slow line may take as long as it likes, as long as something keeps arriving. */
async function load(url: string): Promise<Town> {
  const stop = new AbortController();
  const wasm = fetch(new URL("town_bg.wasm" + new URL(url).search, url), { signal: stop.signal });
  let quiet = 0;
  let limit = TO_ARRIVE;
  // reading a copy shows the bytes arriving; the browser still compiles the original as it downloads
  const arrived = wasm.then(async (r) => {
    const copy = r.clone().body?.getReader();
    while (copy && !(await copy.read()).done) quiet = 0;
  });
  const script: Promise<Town> = import(/* webpackIgnore: true */ /* turbopackIgnore: true */ url);
  Promise.all([script, arrived]).then(
    () => {
      quiet = 0;
      limit = TO_OPEN; // only the compiling is left
    },
    () => {}, // reported below
  );
  let timer: ReturnType<typeof setInterval> | undefined;
  try {
    return await new Promise<Town>((done, fail) => {
      timer = setInterval(() => ++quiet >= limit && fail(new Error("the download stopped")), 1000);
      script.then(async (town) => {
        await town.default({ module_or_path: wasm });
        done(town);
      }).catch(fail);
    });
  } catch (e) {
    throw new NoDownload(e instanceof Error ? e.message : String(e));
  } finally {
    clearInterval(timer);
    stop.abort();
  }
}

/** Rejects if the game never starts or stops moving. Resolves when it is closed. */
function run(town: Town, url: string, o: GameOptions, gl: boolean, signal: AbortSignal) {
  return new Promise<void>((done, fail) => {
    const folder = new URL(".", url).href;
    let over = false;
    let inView = false;
    const eye = new IntersectionObserver((seen) => (inView = seen[seen.length - 1].isIntersecting));
    eye.observe(o.host);
    let beat: number | undefined;
    let quiet = 0;
    let frames = 0;
    let raf = requestAnimationFrame(function tick() {
      frames++;
      raf = requestAnimationFrame(tick);
    });
    let said = "";
    const heard = (e: ErrorEvent | PromiseRejectionEvent) => {
      // a browser extension's trouble, or another script's, says nothing about the game
      const from = "reason" in e ? e.reason?.stack : `${e.filename} ${e.error?.stack}`;
      if (String(from).includes(folder)) said ||= String("reason" in e ? e.reason : e.message);
    };
    const timer = setInterval(() => {
      // a hidden or offscreen page gets no frames, and that isn't the game's fault
      const drawing = frames > 0;
      frames = 0;
      if (document.hidden || !(drawing || inView)) return;
      const now = view(o.host)?.beat;
      quiet = now === beat ? quiet + 1 : 0;
      beat = now;
      if (quiet >= (!drawing ? TO_DRAW : beat === undefined && !said ? TO_OPEN : TO_MOVE)) end(new Error(said || (beat === undefined ? "it took too long to open" : "it stopped moving")));
    }, 1000);
    const end = (e?: unknown) => {
      over = true;
      eye.disconnect();
      clearInterval(timer);
      cancelAnimationFrame(raf);
      removeEventListener("error", heard);
      removeEventListener("unhandledrejection", heard);
      if (e) fail(e);
      else done();
    };
    addEventListener("error", heard);
    addEventListener("unhandledrejection", heard);
    signal.addEventListener("abort", () => end());
    // let the words on the page be painted before the town starts to build
    requestAnimationFrame(() => setTimeout(() => {
      if (!over) town.open(o.host, o.base, o.files, o.ideas, o.panels, gl).then(() => end(), end);
    }));
  });
}
function clear(town: Town | undefined, host: HTMLElement) {
  try {
    town?.close();
  } catch {
    // it had already crashed
  }
  view(host)?.remove();
}

/** Plays until `signal` aborts. Downloads once more if that fails, and tries once more in WebGL if the game does, then rejects with the reason. */
export async function startGame(o: GameOptions, signal: AbortSignal) {
  let gl = false;
  for (let first = true; ; first = false) {
    let town: Town | undefined;
    try {
      const url = new URL(failures ? `${o.spare ?? o.url}?again=${failures}` : o.url, location.href).href;
      town = await load(url);
      if (signal.aborted) return;
      signal.addEventListener("abort", () => clear(town, o.host));
      return await run(town, url, o, gl, signal);
    } catch (e) {
      failures++;
      console.error(e);
      clear(town, o.host);
      if (signal.aborted || (town ? gl : !first)) throw e;
      gl = !!town;
    }
  }
}
