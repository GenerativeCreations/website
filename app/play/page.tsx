import type { Metadata } from "next";
import GamePage from "@/components/game/GamePage";

// The game's first address, kept so shared links still work. It lives at / now.
export const metadata: Metadata = { alternates: { canonical: "https://generative-creations.com/" } };

export default function PlayPage() {
  return <GamePage />;
}
