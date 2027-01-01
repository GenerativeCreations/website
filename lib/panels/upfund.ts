// What Upfund is, and a pretend board to try it on. Nothing here talks to Upfund or takes money.
const STEPS = [
  ["People vote", "Visitors say what they want next. The best idea rises to the top."],
  ["You name a price", "Pick one, say what it costs to build, and set a deadline."],
  ["People pre-order it", "They pledge toward it. A card is saved, and nothing is charged."],
  ["You ship it", "Only then is each card charged, once. Miss the deadline and nobody pays."],
];
const IDEAS = [["Dark mode for the lighthouse", 11], ["A boat you can steer", 12], ["Hats for the seagulls", 9]] as const;
const GOAL = 200;
const START = 150;

export const upfund = () =>
  `<div class="pn uf"><h3>Upfund: pre-orders for features</h3><p class="lead">People tell you what they'd pay for before you build it, and they only pay once you've shipped it. It's a small board you add to your own website.</p>
<ol class="steps">${STEPS.map(([h, p]) => `<li><h4>${h}</h4><p>${p}</p></li>`).join("")}</ol>
<div class="toy" aria-live="polite"></div>
<p class="note">Upfund is one of Grant's own projects. It isn't open for real pledges yet, so this board is the one to play with.</p></div>`;

export function attachUpfund(host: HTMLElement) {
  const toy = host.querySelector<HTMLElement>(".toy")!;
  let voted = -1;
  let pledge = 0;
  let end: "" | "shipped" | "missed" = "";
  const draw = (hold = true) => {
    const list = IDEAS.map(([name, n], i) => ({ name, i, n: n + (i === voted ? 3 : 0) })).sort((a, b) => b.n - a.n);
    const top = list[0];
    const sum = START + pledge;
    const bill = (saved: string, paid: number) => `<div class="bill"><span>Your card: <b>${saved}</b></span><span>You've paid: <b>$${paid}</b></span></div>`;
    let html = `<h4>Try it: a pretend board for a pretend lighthouse</h4>`;
    if (voted < 0) {
      html += `<p>You're a visitor. Which one would you want? No real money anywhere on this board.</p><ul class="ideas">${list.map((d) => `<li><span>${d.name}<small>${d.n} votes</small></span><button type="button" data-toy="vote:${d.i}">Vote</button></li>`).join("")}</ul>`;
    } else if (!end) {
      html += `<p>${voted === top.i ? "Your vote put it on top." : "Close, but another idea is ahead."} The lighthouse keeper has priced <b>${top.name.toLowerCase()}</b> at $${GOAL}, to be finished in 90 days.</p>
<div class="bar"><i style="--k:${Math.min(100, (sum / GOAL) * 100)}%"></i></div><p>$${sum} of $${GOAL} pledged${sum >= GOAL ? ". That's enough to start building!" : ""}</p>
<div class="acts">${pledge ? `<button type="button" data-toy="ship">The keeper ships it</button><button type="button" class="plain" data-toy="miss">The deadline passes</button>` : [10, 25, 50].map((n) => `<button type="button" data-toy="pledge:${n}">Pledge $${n}</button>`).join("")}</div>${bill(pledge ? "saved, not charged" : "not needed yet", 0)}`;
    } else {
      html += end === "shipped"
        ? `<p>It's live! After a short while in which you could still have backed out, your card is charged the $${pledge} you pledged. Once, and never again.</p>${bill("charged once", pledge)}`
        : `<p>Ninety days are up and it isn't finished, so every pledge is let go. Nobody pays for something that never came.</p>${bill("released", 0)}`;
      html += `<div class="acts"><button type="button" data-toy="again">Start over</button></div>`;
    }
    toy.innerHTML = html;
    if (hold) toy.querySelector<HTMLElement>("button")?.focus({ preventScroll: true });
  };
  toy.addEventListener("click", (e) => {
    const [verb, n] = ((e.target as Element).closest<HTMLElement>("[data-toy]")?.dataset.toy ?? "").split(":");
    if (!verb) return;
    if (verb === "vote") voted = +n;
    if (verb === "pledge") pledge = +n;
    if (verb === "ship") end = "shipped";
    if (verb === "miss") end = "missed";
    if (verb === "again") [voted, pledge, end] = [-1, 0, ""];
    draw();
  });
  draw(false);
}
