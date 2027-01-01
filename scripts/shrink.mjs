// Two things wasm-opt can't do that make the game a smaller download. Both change only how the program is stored.

/** The parts of a wasm file these need: where its code is, each function's body, and what each function was called. */
function read(wasm) {
  let p = 8;
  const number = () => { let n = 0, k = 1, x; do { x = wasm[p++]; n += (x & 127) * k; k *= 128; } while (x & 128); return n; };
  const text = () => { const n = number(); return wasm.toString("utf8", p, (p += n)); };
  const limits = () => { const most = wasm[p++] & 1; number(); if (most) number(); };
  const out = { imports: 0, bodies: [], names: [] };
  while (p < wasm.length) {
    const start = p, id = wasm[p++], size = number(), end = p + size;
    if (id === 2) for (let n = number(); n > 0; n--) {
      text(); text();
      const kind = wasm[p++];
      if (kind === 0) { number(); out.imports++; } else if (kind === 1) { p++; limits(); } else if (kind === 2) limits(); else p += 2;
    }
    if (id === 10) {
      Object.assign(out, { codeStart: start, codeEnd: end });
      for (let n = number(); n > 0; n--) { const size = number(); out.bodies.push(wasm.subarray(p, (p += size))); }
    }
    if (id === 0 && text() === "name") while (p < end) {
      const kind = wasm[p++], size = number(), next = p + size;
      if (kind === 1) for (let n = number(); n > 0; n--) { const i = number(); out.names[i] = text(); }
      p = next;
    }
    p = end;
  }
  return out;
}
const number = (n) => { const out = []; do { out.push((n & 127) | (n > 127 ? 128 : 0)); n >>>= 7; } while (n); return Buffer.from(out); };
const sized = (...parts) => { const all = Buffer.concat(parts); return Buffer.concat([number(all.length), all]); };

// What Rust runs only once something has already gone wrong: it works out a message that nothing here would print.
const PANIC = /^(core|std)(\[\w+\])?::panicking::|^<?(core|std|alloc).*(unwrap_failed|expect_failed|slice_error_fail|slice_index_fail|handle_error|handle_alloc_error|capacity_overflow|len_mismatch_fail|panic_)|rust_panic|^<?std(\[\w+\])?::panic|core(\[\w+\])?::fmt::Debug>::fmt$|(BorrowError|BorrowMutError|FormatStringPayload|Arguments) as core/;
/** Panics stop the game just the same, but without a message. */
export function quietPanics(wasm) {
  const { imports, bodies, names, codeStart, codeEnd } = read(wasm);
  const stop = Buffer.from([0, 0, 11]); // no variables, `unreachable`, end
  const code = bodies.map((b, i) => sized(PANIC.test(names[i + imports] ?? "") ? stop : b));
  return Buffer.concat([wasm.subarray(0, codeStart), Buffer.from([10]), sized(number(code.length), ...code), wasm.subarray(codeEnd)]);
}

/** Renames every function so that in order of name each one follows those it has most in common with, which compresses better. */
export function nameByLikeness(wasm) {
  const { imports, bodies, names } = read(wasm);
  // 256 samples of the five-byte runs in each function; the more samples two share, the more alike they are
  const samples = bodies.map((b) => {
    const least = new Uint32Array(256).fill(-1);
    for (let i = 0; i + 5 <= b.length; i++) {
      let h = b.readInt32LE(i) ^ Math.imul(b[i + 4], 0x9e3779b1);
      h = Math.imul(h ^ (h >>> 15), 0x85ebca6b);
      h ^= h >>> 13;
      least[h & 255] = Math.min(least[h & 255], Math.imul(h, 0xc2b2ae35) >>> 0);
    }
    return least;
  });
  const alike = (a, b) => samples[a].reduce((n, v, i) => n + (v === samples[b][i] && v !== 0xffffffff), 0);
  const left = bodies.map((_, i) => i).sort((a, b) => (names[a + imports] < names[b + imports] ? -1 : 1));
  const order = [left.shift()];
  while (left.length) {
    const last = order.slice(-3).reverse();
    const scores = left.map((f) => last.reduce((sum, l, i) => sum + alike(l, f) / (i + 1), 0));
    order.push(...left.splice(scores.indexOf(Math.max(...scores)), 1));
  }
  const list = order.map((f, rank) => [f + imports, String(rank).padStart(5, "0")]).sort((a, b) => a[0] - b[0]);
  const section = Buffer.concat([number(list.length), ...list.flatMap(([i, name]) => [number(i), sized(Buffer.from(name))])]);
  // a second `name` section, after the one that is there: the last one counts
  return Buffer.concat([wasm, Buffer.from([0]), sized(sized(Buffer.from("name")), Buffer.from([1]), sized(section))]);
}
