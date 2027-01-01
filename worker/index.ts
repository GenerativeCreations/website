// Cloudflare Worker in front of the static export. Only /api/* and the films (.mp4) reach this code
// (see run_worker_first in wrangler.jsonc); every other request is served straight from ./out.

// Minimal shapes of the bindings we use, so the site doesn't need @cloudflare/workers-types.
interface D1Statement {
  bind(...values: unknown[]): D1Statement;
  run(): Promise<unknown>;
}
interface Env {
  DB: { prepare(sql: string): D1Statement };
  ASSETS: { fetch(req: Request): Promise<Response> };
}
interface Ctx {
  waitUntil(work: Promise<unknown>): void;
}
const edge = () => (caches as unknown as { default: Cache }).default;

const SOURCES = new Set(["bar", "popup"]);
// Deliberately loose: the browser's type="email" does the friendly check; this just rejects junk.
const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

function json(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json", "cache-control": "no-store" },
  });
}

async function subscribe(req: Request, env: Env): Promise<Response> {
  let data: { email?: unknown; source?: unknown; website?: unknown };
  try {
    data = await req.json();
  } catch {
    return json(400, { error: "bad_json" });
  }

  // Honeypot: the hidden "website" field is only ever filled by bots. Pretend it worked.
  if (typeof data.website === "string" && data.website !== "") return json(200, { ok: true });

  const email = typeof data.email === "string" ? data.email.trim().toLowerCase() : "";
  if (email.length > 254 || !EMAIL_RE.test(email)) return json(400, { error: "invalid_email" });
  const source = typeof data.source === "string" && SOURCES.has(data.source) ? data.source : "bar";

  // ON CONFLICT DO NOTHING: re-signups are a no-op, and the response is identical either way so
  // the endpoint can't be used to check whether an address is on the list.
  await env.DB.prepare(
    "INSERT INTO subscribers (email, source, created_at) VALUES (?, ?, ?) ON CONFLICT (email) DO NOTHING",
  )
    .bind(email, source, new Date().toISOString())
    .run();

  return json(200, { ok: true });
}

/** The copies being made right now, so visitors who arrive together share one. */
const copying = new Map<string, Promise<void>>();

/** Put a whole film in Cloudflare's cache. It streams across, so it never sits in this worker's memory. */
function copy(url: string, key: string, env: Env, ctx: Ctx): Promise<void> {
  let job = copying.get(key);
  if (!job) {
    job = (async () => {
      try {
        const whole = await env.ASSETS.fetch(new Request(url));
        if (whole.status !== 200) return;
        const headers = new Headers(whole.headers);
        // Safe to keep: the key names the contents. Visitors get the asset's own cache-control instead.
        headers.set("cache-control", "public, max-age=2592000");
        await edge().put(key, new Response(whole.body, { headers }));
      } catch (err) {
        console.error("film not cached", err);
      } finally {
        copying.delete(key);
      }
    })();
    copying.set(key, job);
    ctx.waitUntil(job); // others may be waiting on it, so it carries on if this visitor leaves
  }
  // If the runtime drops the visit that was copying, its promise never settles. Don't wait on it for ever.
  const giveUp = new Promise<void>((done) => setTimeout(done, 10_000)).then(() => {
    if (copying.get(key) === job) copying.delete(key);
  });
  return Promise.race([job, giveUp]);
}

/**
 * Static assets ignore Range, and Safari won't play a video without it. Cloudflare's cache does honour
 * it, so each film is copied there once and the cache cuts out the pieces.
 */
async function film(req: Request, env: Env, ctx: Ctx): Promise<Response> {
  const range = req.method === "GET" && /^bytes=(\d*)-(\d*)$/.exec(req.headers.get("range") ?? "");
  const ask = new Headers();
  const known = req.headers.get("if-none-match");
  if (known) ask.set("if-none-match", known);
  const head = range && (await env.ASSETS.fetch(new Request(req.url, { method: "HEAD", headers: ask })));
  if (head && head.status === 304) return head;

  const etag = head && head.status === 200 && head.headers.get("etag");
  const ifRange = req.headers.get("if-range");
  const backwards = range && range[1] && range[2] && +range[1] > +range[2];
  if (!range || !etag || (!range[1] && !range[2]) || backwards || (ifRange && ifRange !== etag)) {
    const whole = await env.ASSETS.fetch(req);
    if (whole.status !== 200) return whole;
    const headers = new Headers(whole.headers);
    headers.set("accept-ranges", "bytes");
    return new Response(whole.body, { headers });
  }

  // Keyed by contents, so a new version of a film is never answered with the old one.
  const url = new URL(req.url);
  const key = `${url.origin}${url.pathname}?etag=${encodeURIComponent(etag)}`;
  const piece = () => edge().match(new Request(key, { headers: { range: range[0] } })).catch(() => undefined);
  let hit = await piece();
  if (!hit) {
    await copy(req.url, key, env, ctx);
    hit = await piece();
  }

  const headers = new Headers(head.headers);
  headers.set("accept-ranges", "bytes");
  headers.delete("content-length");
  if (hit && (hit.status === 206 || hit.status === 416)) {
    for (const name of ["content-range", "content-length"]) {
      const value = hit.headers.get(name);
      if (value) headers.set(name, value);
    }
    return new Response(hit.status === 206 ? hit.body : null, { status: hit.status, headers });
  }

  // No cache here (it does nothing on workers.dev addresses), so cut the piece out by hand.
  await hit?.body?.cancel();
  const all = await (await env.ASSETS.fetch(new Request(req.url))).arrayBuffer();
  const size = all.byteLength;
  const from = range[1] ? +range[1] : Math.max(0, size - +range[2]);
  const to = range[1] && range[2] ? Math.min(+range[2], size - 1) : size - 1;
  if (from > to) {
    headers.set("content-range", `bytes */${size}`);
    return new Response(null, { status: 416, headers });
  }
  headers.set("content-range", `bytes ${from}-${to}/${size}`);
  return new Response(all.slice(from, to + 1), { status: 206, headers });
}

const worker = {
  async fetch(req: Request, env: Env, ctx: Ctx): Promise<Response> {
    const { pathname } = new URL(req.url);
    if (pathname === "/api/subscribe") {
      if (req.method !== "POST") return json(405, { error: "method_not_allowed" });
      try {
        return await subscribe(req, env);
      } catch (err) {
        console.error("subscribe failed", err);
        return json(500, { error: "server_error" });
      }
    }
    if (pathname.startsWith("/api/")) return json(404, { error: "not_found" });
    if (pathname.endsWith(".mp4")) return film(req, env, ctx);
    return env.ASSETS.fetch(req);
  },
};

export default worker;
