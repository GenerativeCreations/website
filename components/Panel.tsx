"use client";

import { useEffect, useRef } from "react";
import { attachUpfund, openTv, panelHtml, PANEL_CSS, wireTv, type PanelName } from "@/lib/panels";

const where = { files: "/", base: "" };

/** One of the panels the game shows, on an ordinary page. Readable without scripts. */
export default function Panel({ name }: { name: PanelName }) {
  const host = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (name === "upfund") return attachUpfund(host.current!);
    // /arcade#fluffa switches that set on
    const asked = location.hash.slice(1);
    if (name === "shelf" && asked && document.getElementById(asked)) openTv(asked, where);
    return wireTv(host.current!, where);
  }, [name]);
  return (
    <div className="shell panel-page">
      <style id="pn-css" dangerouslySetInnerHTML={{ __html: PANEL_CSS }} />
      <div ref={host} dangerouslySetInnerHTML={{ __html: panelHtml(name, where) }} />
    </div>
  );
}
