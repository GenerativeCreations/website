// Packs a small Open Tactics (the Renaissance campaign and The Drowned Bell) into public/games/open-tactics/ for the TV in town.
//   node scripts/open-tactics.mjs <path to the Open-Tactics-Renaissance repo>   (needs ffmpeg)
// One script with its data inside, so it also runs in a sandboxed frame, where fetch and saves are refused.
import { build } from "esbuild";
import { execFileSync } from "node:child_process";
import { cp, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const from = resolve(process.argv[2] ?? "");
const out = "public/games/open-tactics";
const shipped = ["renaissance", "drowned-bell"];
const dir = "js/data/campaigns";
const text = (f) => readFile(`${from}/${f}`, "utf8");

const listed = JSON.parse(await text(`${dir}/index.json`)).campaigns.filter((c) => shipped.includes(c.id));
const files = {
  "js/data/campaigns/index.json": { default: "renaissance", campaigns: listed },
  "boot.json": { defaultCampaign: "renaissance", landing: "campaign", chrome: { multiplayer: false, scenarioEditor: false, devEntries: false, getCampaign: false, installCampaigns: false }, app: { title: "Open Tactics" } },
  "bundles/index.json": JSON.parse(await text("bundles/index.json").catch(() => '{"format":"open-tactics-bundle-index","version":1,"bundles":[]}')),
};
for (const id of shipped) for (const f of await readdir(`${from}/${dir}/${id}`, { recursive: true })) if (f.endsWith(".json")) files[`${dir}/${id}/${f}`] = JSON.parse(await text(`${dir}/${id}/${f}`));
// The campaign names optional drawn portraits, sprites and tiles that nobody has made. Leave them out so the page asks for no missing files.
const art = files[`${dir}/renaissance/campaign.json`].content.assets;
for (const k of Object.keys(art)) art[k] = [];
const tracks = shipped.flatMap((id) => Object.values(files[`${dir}/${id}/audio.json`].tracks)).map((t) => t.file.split("/").pop());

const prelude = `(() => {
  const files = ${JSON.stringify(files)};
  const real = window.fetch.bind(window), base = new URL(".", location.href).pathname;
  window.fetch = async (url, init) => {
    const path = new URL(url, location.href).pathname.replace(base, "");
    return path in files ? new Response(JSON.stringify(files[path]), { headers: { "content-type": "application/json" } }) : real(url, init);
  };
  try { localStorage.length } catch {
    const kept = new Map();
    Object.defineProperty(window, "localStorage", { value: { getItem: (k) => kept.get(k) ?? null, setItem: (k, v) => void kept.set(k, String(v)), removeItem: (k) => void kept.delete(k), clear: () => kept.clear(), key: (i) => [...kept.keys()][i] ?? null, get length() { return kept.size } } });
  }
})();`;

await rm(out, { recursive: true, force: true });
await mkdir(`${out}/assets/music`, { recursive: true });
await mkdir(`${out}/assets/sfx`, { recursive: true });
const noEditor = { name: "no-editor", setup: (b) => b.onLoad({ filter: /\/js\/editor\/EditorApp\.js$/ }, () => ({ contents: "export class EditorApp {}" })) };
await build({ entryPoints: [`${from}/js/main.js`], outfile: `${out}/game.js`, bundle: true, minify: true, format: "iife", banner: { js: prelude }, plugins: [noEditor], logLevel: "error" });

const html = await text("index.html");
const css = [...html.matchAll(/href="((?:engine\/)?css\/[^"]+)"/g)].map((m) => m[1]).filter((f) => !/agent/.test(f));
// The game's two typefaces (SIL Open Font License) sit next to it, so the page asks no other site for them.
await mkdir(`${out}/assets/fonts`, { recursive: true });
const sheet = html.match(/https:\/\/fonts\.googleapis\.com\/css2[^"]+/)[0].replaceAll("&amp;", "&");
const faces = (await (await fetch(sheet, { headers: { "user-agent": "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/120.0.0.0 Safari/537.36" } })).text()).match(/\/\* latin \*\/\s*@font-face \{[^}]+\}/g);
const saved = new Map();
for (const url of faces.join().match(/https:[^)]+\.woff2/g)) {
  if (saved.has(url)) continue;
  saved.set(url, `assets/fonts/${url.match(/\/s\/([a-z]+)\//)[1]}-${saved.size + 1}.woff2`);
  await writeFile(`${out}/${saved.get(url)}`, Buffer.from(await (await fetch(url)).arrayBuffer()));
}
const fonts = faces.join("\n").replace(/https:[^)]+\.woff2/g, (url) => saved.get(url));
await writeFile(`${out}/game.css`, [fonts, ...(await Promise.all(css.map(text)))].join("\n"));
await writeFile(`${out}/index.html`, `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<title>Open Tactics</title>
<link rel="stylesheet" href="game.css">
</head>
<body>
<div id="game-container"><canvas id="game-canvas"></canvas><div id="ui-overlay"></div></div>
<script src="game.js"></script>
</body>
</html>
`);
const ff = (...a) => execFileSync("ffmpeg", ["-v", "error", "-y", ...a]);
for (const f of new Set(tracks)) ff("-i", `${from}/assets/music/${f}.mp3`, "-ac", "1", "-b:a", "56k", `${out}/assets/music/${f}.mp3`);
for (const f of ["ability", "heal", "hit", "levelup"]) ff("-i", `${from}/assets/sfx/${f}.wav`, "-ac", "1", "-ar", "22050", `${out}/assets/sfx/${f}.wav`);
await mkdir(`${out}/assets/overworld`, { recursive: true });
ff("-i", `${from}/assets/overworld/italy_map.png`, "-vf", "split[a][b];[a]palettegen=max_colors=128[p];[b][p]paletteuse=dither=none", `${out}/assets/overworld/italy_map.png`);
await cp(`${from}/LICENSE`, `${out}/LICENSE`);
console.log(`${out}/ ready`);
