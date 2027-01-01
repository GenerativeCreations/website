// The quest log: features people could fund through Upfund, project by project. The list is
// lib/quests.json. Give a project a `board` address there once its Upfund board is live.
import { PROJECTS } from "../content";
import log from "../quests.json";

interface Quest { title: string; sentence: string; size: "S" | "M" | "L" }
interface Entry { slug: string; board?: string; quests: Quest[] }
const LOG = (log.projects as Entry[]).flatMap((e) => {
  const p = PROJECTS.find((q) => q.slug === e.slug);
  return p && e.quests.length ? [{ ...e, p }] : [];
});
export const questCount = LOG.reduce((n, e) => n + e.quests.length, 0);
export const questsFor = (slug: string) => LOG.find((e) => e.slug === slug)?.quests ?? [];
const SIZE = { S: "Small quest", M: "Medium quest", L: "Epic quest" };

const quest = (e: (typeof LOG)[number], q: Quest) =>
  `<li><details name="quest"><summary><i aria-hidden="true"></i><span>${q.title}</span></summary><div class="scroll"><p>${q.sentence}</p><dl><div><dt>Size</dt><dd>${SIZE[q.size]}</dd></div><div><dt>Status</dt><dd>${e.board ? "Open for votes" : "Waiting for its board to open"}</dd></div><div><dt>Reward</dt><dd>It gets built</dd></div></dl>${e.board ? `<a class="go" href="${e.board}">Vote for it on Upfund</a>` : ""}</div></details></li>`;

export const quests = () =>
  `<div class="pn log"><h3>The Upfund quest log</h3><p class="lead">${questCount} things Grant could build next, across ${LOG.length} projects. Soon you'll be able to back the ones you want, and you'd only pay once they ship. Pledges aren't open yet, so for now this is the list.</p>${LOG.map((e) =>
    `<section id="quests-${e.slug}"><h4><canvas data-pic="${e.slug}" width="56" height="32" aria-hidden="true"></canvas><span>${e.p.name}</span><small>${e.quests.length} quests</small></h4><ul>${e.quests.map((q) => quest(e, q)).join("")}</ul></section>`).join("")}</div>`;
