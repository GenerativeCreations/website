// The Upfund board switch, decided once per build for the ordinary pages (next.config.ts) and the
// game (scripts/front.mjs). On needs NEXT_PUBLIC_UPFUND_BOARD=on and an http(s) NEXT_PUBLIC_UPFUND_URL.
// Off, the bundles receive "off" and "", so every Upfund call and its address drop out.
export function boardSwitch() {
  const url = (process.env.NEXT_PUBLIC_UPFUND_URL ?? "").trim().replace(/\/+$/, "");
  const on = process.env.NEXT_PUBLIC_UPFUND_BOARD?.trim() === "on" && /^https?:\/\/[^/]/.test(url);
  return { UPFUND_BOARD: on ? "on" : "off", UPFUND_BOARD_URL: on ? url : "" };
}
