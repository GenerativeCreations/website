import type { Metadata } from "next";
import { Press_Start_2P, VT323 } from "next/font/google";
import "./globals.css";
import Header from "@/components/Header";
import Footer from "@/components/Footer";
import FollowAlong from "@/components/FollowAlong";

const pixel = Press_Start_2P({ weight: "400", subsets: ["latin"], variable: "--font-press-2p", display: "swap" });
const term = VT323({ weight: "400", subsets: ["latin"], variable: "--font-vt323", display: "swap" });

export const metadata: Metadata = {
  title: "GENERATIVE CREATIONS — Grant Harvey's roster of work",
  description:
    "Choose your creation. Games, creative tools, and the platforms beneath them — all in motion at once. Inspect the roster, play what's ready, see what shipped.",
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en" data-theme="dark" className={`${pixel.variable} ${term.variable}`}>
      <body>
        <div className="root density-regular screen-title">
          <div className="site-scroll">
            <FollowAlong />
            <Header />
            <main className="site-main">{children}</main>
            <Footer />
          </div>
          <div className="scanlines" aria-hidden="true" />
        </div>
      </body>
    </html>
  );
}
