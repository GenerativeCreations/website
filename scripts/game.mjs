// Builds the game, rust/ into public/game/. The result is committed, so deploying needs no Rust.
//   node scripts/game.mjs           → build (needs Rust, wasm-bindgen and wasm-opt)
//   node scripts/game.mjs --check   → fail if the source has changed since the last build
import { build } from "esbuild";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { brotliCompressSync } from "node:zlib";
import { nameByLikeness, quietPanics } from "./shrink.mjs";

const out = "public/game";
const triple = "wasm32-unknown-unknown";

/** One number for everything the game is built from. */
async function source() {
  const files = (await readdir("rust/town", { recursive: true, withFileTypes: true })).filter((f) => f.isFile()).map((f) => `${f.parentPath}/${f.name}`);
  const hash = createHash("sha256");
  for (const f of [...files, "rust/Cargo.toml", "rust/Cargo.lock", "lib/projects.json", "lib/story.json", "lib/games.json"].sort()) hash.update(f).update(await readFile(f));
  return hash.digest("hex").slice(0, 16);
}
export const stale = async () => (await readFile(`${out}/source.txt`, "utf8").catch(() => "")).trim() !== (await source());

async function main() {
  if (process.argv.includes("--check")) {
    if (await stale()) throw new Error("public/game/ is older than rust/. Run `pnpm build:game`.");
    return console.log("public/game/ matches its source");
  }
  const wasm = `${out}/town_bg.wasm`, glue = `${out}/town.js`;
  const run = (cmd, args, options) => execFileSync(cmd, args, { stdio: ["ignore", "pipe", "inherit"], encoding: "utf8", ...options });
  // No file names or debug text, no inlining that isn't smaller, and no loop rewrites that cost bytes. The -Z flags are
  // for nightly Rust unless RUSTC_BOOTSTRAP is set; they only leave things out.
  const flags = "-Zlocation-detail=none -Zfmt-debug=none -Cllvm-args=-inline-threshold=0 -Cllvm-args=-disable-lsr";
  run("cargo", ["build", "--release", "--locked", "--target", triple, "--manifest-path", "rust/Cargo.toml"], { env: { ...process.env, RUSTC_BOOTSTRAP: "1", RUSTFLAGS: flags } });
  await mkdir(out, { recursive: true });
  run("wasm-bindgen", [`rust/target/${triple}/release/town.wasm`, "--out-dir", out, "--target", "web", "--no-typescript"]);
  const features = ["bulk-memory", "nontrapping-float-to-int", "sign-ext", "mutable-globals", "reference-types", "multivalue"].map((f) => `--enable-${f}`);
  const optimise = (...passes) => run("wasm-opt", [...features, ...passes, "--skip-pass=memory-packing", "--low-memory-unused", wasm, "-o", wasm]);
  await writeFile(wasm, quietPanics(await readFile(wasm)));
  const names = JSON.parse(optimise("-g", "-Oz", "--flatten", "--rereloop", "-Oz", "-Oz", "--minify-imports-and-exports-and-modules"));
  await writeFile(wasm, nameByLikeness(await readFile(wasm)));
  optimise("-Oz", "--reorder-functions-by-name", "--dealign", "--strip-debug", "--strip-producers", "--strip-target-features");
  // wasm-opt gave everything the two files call each other by a very short name, and calls the script itself `a`
  const short = new Map([...names.imports.map(([, from, to]) => [from, to]), ...names.exports]);
  const text = (await readFile(glue, "utf8")).replace(/(?<=wasm\.)\w+|\w+(?=: function)/g, (n) => short.get(n) ?? n).replace('"./town_bg.js"', "a");
  await writeFile(glue, text);
  await build({ entryPoints: [glue], outfile: glue, allowOverwrite: true, minify: true, format: "esm", target: "es2022", logLevel: "error" });
  await writeFile(`${out}/source.txt`, (await source()) + "\n");
  for (const f of ["town.js", "town_bg.wasm"]) console.log(f, Math.round(brotliCompressSync(await readFile(`${out}/${f}`)).length / 1024), "KB compressed");
}
if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
