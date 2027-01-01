// The front page: plain HTML with the name, the work and the links, readable before any script runs.
// The game loads in behind the title and takes over the screen on Begin.
//   node scripts/front.mjs          → preview/ (a standalone playable build)
//     with TRAILERS=<folder>        → the films in it too, listed in lib/trailers.json; never in the site
//   node scripts/front.mjs --site   → out/ (after `next build`; / and /play/)
import { build } from "esbuild";
import { createHash } from "node:crypto";
import { copyFile, cp, mkdir, readFile, writeFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { boardSwitch } from "./board-switch.mjs";
import { stale } from "./game.mjs";

const site = process.argv.includes("--site");
const films = !site && process.env.TRAILERS;
const TRAILERS = JSON.stringify(!!films);
const out = site ? "out" : "preview";
const base = site ? "" : "https://generative-creations.com";
// What the front page loads goes in a folder named after its contents, so a returning visitor can keep it (public/_headers).
const LOADS = ["front-title.woff2", "front-ui.woff2", "front-wide.webp", "front-tall.webp", "game/town.js", "game/town_bg.wasm"];
const mark = createHash("sha256");
for (const f of LOADS) mark.update(await readFile(`public/${f}`));
const files = site ? "/" : "";
const assets = site ? `/kept/${mark.digest("hex").slice(0, 12)}/` : "";
if (existsSync(".env.production")) process.loadEnvFile(".env.production"); // as `next build` does
const board = boardSwitch();

const data = await build({ stdin: { contents: `export * from "./lib/content"; export { default as STORY } from "./lib/story.json"; export { panelHtml, PANEL_CSS } from "./lib/panels"; export { YEAR } from "./lib/panels/roadmap";`, resolveDir: ".", loader: "ts" }, bundle: true, format: "esm", write: false, define: { TRAILERS } });
const { PROJECTS, CATEGORY_ORDER, CATEGORY_META, STATUS_META, STORY, panelHtml, PANEL_CSS, YEAR } = await import("data:text/javascript;base64," + Buffer.from(data.outputFiles[0].text).toString("base64"));
const esc = (s) => s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const detail = (p) => {
  const links = [["Open it", p.site_url?.replace(/^\/(.*)/, `${assets}$1index.html`)], ["See the code", p.repo_url], ["Download", p.download_url]].filter(([, u]) => u).map(([l, u]) => `<a href="${esc(u)}">${l}</a>`);
  return `<p>${esc(p.description)}</p>${p.more ? `<ul class="more">${p.more.map((m) => `<li>${esc(m)}</li>`).join("")}</ul>` : ""}<p class="facts">${[STATUS_META[p.status].label, ...p.stack].map(esc).join(" · ")}</p>${links.length ? `<p class="out">${links.join(" ")}</p>` : ""}`;
};
const projects = CATEGORY_ORDER.map((c) => `<h2>${esc(CATEGORY_META[c].label)}</h2>\n<ul>\n${PROJECTS.filter((p) => p.category === c)
  .map((p) => `<li><a href="${base}/projects/${p.slug}/">${esc(p.name)}</a><p class="tag">${esc(p.tagline)}</p>${detail(p)}</li>`).join("\n")}\n</ul>`).join("\n");

const options = { url: `${assets || "./"}game/town.js`, spare: site ? "/game/town.js" : undefined, base, files, boxed: !site };
const started = await build({ entryPoints: ["front/start.ts"], bundle: true, format: "esm", minify: true, write: false, define: { TRAILERS, OPTIONS: JSON.stringify(options), ...Object.fromEntries(Object.entries(board).map(([k, v]) => [`process.env.${k}`, JSON.stringify(v)])) } });
const script = started.outputFiles[0].text.replaceAll("</", "<\\/").trim();

const fill = {
  count: ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen"][PROJECTS.length] ?? String(PROJECTS.length),
  assets, base, projects, script, year: YEAR, panelcss: PANEL_CSS.trim(),
  ...Object.fromEntries(["roadmap", "upfund", "shelf", "quests"].map((n) => [n, panelHtml(n, options)])),
  description: esc("Games, creative tools, and the platforms beneath them, by Grant Harvey. Read about the projects, or walk around a small role-playing game built out of them."),
  head: site ? `<link rel="canonical" href="https://generative-creations.com/">\n<link rel="icon" href="/favicon.ico">\n`
    : `<meta name="claude:search" content="Preview of the Generative Creations website by Grant Harvey: a pixel-art role-playing game town, drawn with WebGPU or WebGL from Rust. Walk between the project stalls, talk to people, fight Scope Creep, and read about each project.">\n`,
  story: esc(STORY.paragraphs[0]), email: STORY.email,
};
const html = (await readFile("front/index.html", "utf8")).replace(/{{(\w+)}}/g, (_, k) => fill[k]);

if (await stale()) console.warn("The game in public/game/ is older than its source. Run `pnpm build:game` and commit the result.");
await mkdir(`${out}/${assets}game`, { recursive: true });
for (const f of site ? LOADS : ["grant.jpg", ...LOADS]) await copyFile(`public/${f}`, `${out}/${assets}${f}`);
if (!site) for (const d of ["tv", "games", "story-studio"]) if (existsSync(`public/${d}`)) await cp(`public/${d}`, `${out}/${d}`, { recursive: true });
if (films) await cp(films, `${out}/tv`, { recursive: true });
for (const p of site ? ["index.html", "play/index.html"] : ["index.html"]) await writeFile(`${out}/${p}`, html);
console.log(`${out}/ ready`);
