// Checks the static export (./out) for the board's two promises:
//   1. No build ever ships a call to an endpoint Upfund v1 removed (old checkout and confirm).
//   2. With the board switched off, the Upfund address is nowhere in the bundle, so the live site
//      has nothing to contact. (Path strings like /api/projects may survive minification; without
//      the address they could only ever point at this site, and lib/upfund.ts refuses to fetch.)
// Usage, after `pnpm build`: node scripts/check-board-bundle.mjs off|on
// The Upfund address is read from NEXT_PUBLIC_UPFUND_URL or .env.production; it is never printed.
import { readdirSync, readFileSync, statSync, existsSync } from 'node:fs';
import { join } from 'node:path';

const mode = process.argv[2];
if (mode !== 'off' && mode !== 'on') {
  console.error('usage: node scripts/check-board-bundle.mjs off|on');
  process.exit(2);
}
if (!existsSync('out')) {
  console.error('no ./out: run pnpm build first');
  process.exit(2);
}

function upfundUrl() {
  if (process.env.NEXT_PUBLIC_UPFUND_URL) return process.env.NEXT_PUBLIC_UPFUND_URL.trim().replace(/\/+$/, '');
  if (!existsSync('.env.production')) return '';
  const line = readFileSync('.env.production', 'utf8').split('\n').find((l) => l.startsWith('NEXT_PUBLIC_UPFUND_URL='));
  return line ? line.slice(line.indexOf('=') + 1).trim().replace(/^["']|["']$/g, '').replace(/\/+$/, '') : '';
}

const files = [];
(function walk(dir) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) walk(p);
    else if (/\.(js|html|txt|json)$/.test(name)) files.push(p);
  }
})('out');
const bundle = files.map((f) => [f, readFileSync(f, 'utf8')]);
const has = (needle) => bundle.filter(([, s]) => s.includes(needle)).map(([f]) => f);

const failures = [];
// Endpoints Upfund v1 removed: the old checkout, its confirm call, and the old payment probe.
for (const dead of ['/donate"', '/donate`', '/api/donations/', '/confirm`', '/api/payment-providers', 'localhost:4000']) {
  const hits = has(dead);
  if (hits.length) failures.push(`old Upfund endpoint "${dead}" in ${hits.slice(0, 3).join(', ')}`);
}

const url = upfundUrl();
if (mode === 'off') {
  if (!url) failures.push('no Upfund address to look for: set NEXT_PUBLIC_UPFUND_URL or .env.production');
  else if (has(url).length) failures.push(`board is off but the Upfund address is in ${has(url).slice(0, 3).join(', ')}`);
} else {
  if (!has('vote-challenge').length) failures.push('board is on but the board code is missing from the bundle');
  if (!url) failures.push('board is on but no NEXT_PUBLIC_UPFUND_URL is set');
  else if (!has(url).length) failures.push('board is on but the bundle does not point at the configured Upfund address');
}

console.log(`checked ${files.length} files in ./out (board ${mode})`);
if (failures.length) {
  for (const f of failures) console.error('FAIL: ' + f);
  process.exit(1);
}
console.log('OK');
