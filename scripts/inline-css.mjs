// Puts the stylesheet inside each ordinary page, so the first paint doesn't wait for a second trip to the server.
//   node scripts/inline-css.mjs   (after `next build`; changes the .html files in out/)
// Next has `experimental.inlineCss`, but it writes the styles into each page three times and adds them to in-site clicks.
// The link stays, switched off: a disabled stylesheet is never fetched, and React finds it there and doesn't add its own.
import { readdir, readFile, writeFile } from "node:fs/promises";
import { posix } from "node:path";

const LINK = /<link rel="stylesheet" href="(\/_next\/[^"?]+\.css)([^"]*)" data-precedence="next"\/>/g;
const sheets = new Map();
const sheet = async (href) => {
  if (!sheets.has(href)) {
    const css = await readFile(`out${href}`, "utf8");
    if (/<\/style|@import|@charset/i.test(css)) throw new Error(`${href} can't be put inside a page as it is`);
    // Addresses in the file are relative to the file; in the page they have to start from the root.
    sheets.set(href, css.replace(/url\((["']?)(?!["']|data:|https?:|\/|#)([^)"']+)\1\)/g, (_, q, u) => `url(${q}${posix.join(posix.dirname(href), u)}${q})`).trim());
  }
  return sheets.get(href);
};

let pages = 0;
for (const f of (await readdir("out", { recursive: true })).filter((f) => f.endsWith(".html"))) {
  const html = await readFile(`out/${f}`, "utf8");
  for (const [, href] of html.matchAll(LINK)) await sheet(href);
  const next = html.replace(LINK, (link, href) => `<style>${sheets.get(href)}</style>${link.replace("/>", " disabled/>")}`);
  if (next === html) continue;
  await writeFile(`out/${f}`, next);
  pages++;
}
// A new version of Next could write the link another way. Better to hear about it than to lose this quietly.
if (!pages) throw new Error("No page in out/ has a stylesheet link that scripts/inline-css.mjs recognises");
console.log(`Styles are inside ${pages} pages`);
