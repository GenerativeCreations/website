import type { NextConfig } from "next";
import { boardSwitch } from "./scripts/board-switch.mjs";

// Static export — the site is fully static (content is local; the live feature board
// calls upfund from the browser). Deploys to Cloudflare Pages (or any static host).
const nextConfig: NextConfig = {
  output: "export",
  images: { unoptimized: true },
  trailingSlash: true,
  env: boardSwitch(),
};

export default nextConfig;
