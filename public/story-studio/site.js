{
  const q = (s) => document.querySelector(s), all = (s) => [...document.querySelectorAll(s)];

  // Blocking above, finished frame below.
  q('#frames').innerHTML = [
    ['tavern', 'The tavern', 'a woman in a red scarf at a bar'],
    ['boat', 'Open water', 'the same woman rowing through fog with a lantern'],
    ['alley', 'The back door', 'the same woman in a wet alley at night'],
  ].map(([file, name, seen]) => `<figure class="frame">
    <img loading="lazy" src="media/${file}-blocking.jpg" width="960" height="540" alt="Blocking: plain grey 3D figures and shapes.">
    <img loading="lazy" src="media/${file}.jpg" width="960" height="540" alt="Finished frame: ${seen}.">
    <figcaption>${name}</figcaption></figure>`).join('');

  // One shot, three ways. a and b are the two edges, in percent from the left.
  const pic = q('.pic'), A = q('#cut-a'), B = q('#cut-b'), picks = all('.pick button'), clips = all('.pic video');
  let a = 42, b = 66;
  const show = () => {
    pic.style.setProperty('--a', a + '%'); pic.style.setProperty('--b', b + '%');
    A.setAttribute('aria-valuenow', Math.round(a)); B.setAttribute('aria-valuenow', Math.round(b));
    A.classList.toggle('out', a <= 0 || a >= 100); B.classList.toggle('out', b <= 0 || b >= 100);
    for (const p of picks) p.setAttribute('aria-pressed', +p.dataset.a === a && +p.dataset.b === b);
  };
  const move = (edge, to) => {
    to = Math.min(97, Math.max(3, to));
    if (edge === A) { a = to; if (b < 100) b = Math.max(b, a); } else { b = to; if (a > 0) a = Math.min(a, b); }
    show();
  };
  for (const edge of [A, B]) {
    edge.addEventListener('pointerdown', (e) => edge.setPointerCapture(e.pointerId));
    edge.addEventListener('pointermove', (e) => {
      if (!edge.hasPointerCapture(e.pointerId)) return;
      const box = pic.getBoundingClientRect();
      move(edge, (e.clientX - box.left) / box.width * 100);
    });
    edge.addEventListener('keydown', (e) => {
      const step = { ArrowLeft: -3, ArrowDown: -3, ArrowRight: 3, ArrowUp: 3 }[e.key];
      if (step) { e.preventDefault(); move(edge, (edge === A ? a : b) + step); }
    });
  }
  for (const p of picks) p.addEventListener('click', () => { a = +p.dataset.a; b = +p.dataset.b; show(); });

  // The three clips start together and stop on their last frame.
  const play = () => { for (const c of clips) { c.currentTime = 0; c.play().catch(() => {}); } };
  q('#again').addEventListener('click', play);
  clips[1].addEventListener('timeupdate', () => {
    for (const c of [clips[0], clips[2]]) if (!c.ended && Math.abs(c.currentTime - clips[1].currentTime) > .08) c.currentTime = clips[1].currentTime;
  });
  if (!matchMedia('(prefers-reduced-motion: reduce)').matches) {
    let ready = 0;
    for (const c of clips) {
      const go = () => { if (++ready === clips.length) play(); };
      c.readyState > 2 ? go() : c.addEventListener('canplay', go, { once: true });
    }
  }
}
