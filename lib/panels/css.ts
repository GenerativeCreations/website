// The look of the panels, wherever they are shown. They bring their own colours, so they sit in the
// game's menu and on the ordinary pages alike.
export const CSS = `
.pn{--ink:#0b1d28;--deep:#0f2b38;--sea:#174556;--brass:#d8a659;--lamp:#ffcb6b;--paper:#f6ead2;--mist:#a9c4c6;--coral:#f0785a;--tide:#6fe0cf;color:var(--paper);container-type:inline-size;text-align:left}
.pn *{box-sizing:border-box}
.pn :is(p,h3,h4,ul,ol){margin:0;padding:0;list-style:none}
.pn :is(h3,h4){font-weight:400;font-family:inherit;color:var(--lamp);line-height:1.1;letter-spacing:inherit;text-transform:none}
.pn h3{font-size:1.35em}.pn h4{font-size:1.12em}
.pn button,.pn .go{font:inherit;color:var(--ink);background:var(--lamp);border:0;min-height:44px;padding:6px 18px;cursor:pointer;display:inline-flex;align-items:center;justify-content:center;gap:9px;text-decoration:none;text-align:center;box-shadow:inset 0 -4px #0003}
.pn button:hover,.pn .go:hover{background:#ffe0a0}
.pn button[disabled]{opacity:.4;cursor:default}
.pn .plain{color:var(--paper);background:var(--sea)}.pn .plain:hover{background:#22607a}
.pn :focus-visible{outline:3px solid var(--tide);outline-offset:2px}
.pn .note{color:var(--mist);font-size:.88em}

.map .sum{display:flex;flex-wrap:wrap;align-items:center;gap:8px 18px;margin:8px 0 4px}
.map .sum i{flex:1 1 180px;max-width:320px;height:14px;background:#06131b;box-shadow:0 0 0 3px var(--brass)}
.map .sum i::before{content:"";display:block;height:100%;width:var(--k);background:var(--lamp)}
.map .world{position:relative;margin-top:14px;background:radial-gradient(#2b7486 12%,#0000 13%) 0 0/34px 26px,radial-gradient(#2b7486 12%,#0000 13%) 17px 13px/34px 26px,linear-gradient(#256a7c,#143f55);box-shadow:inset 0 0 0 3px var(--brass),inset 0 0 0 7px var(--ink);overflow:hidden}
.map .w2{display:block}.map .w4{display:none}
@container(min-width:620px){.map .w2{display:none}.map .w4{display:block}}
.map svg{position:absolute;inset:0;width:100%;height:100%}
.map path{fill:none;stroke-linecap:butt}
.map ol{position:absolute;inset:0}
.map li{position:absolute;width:var(--w);transform:translateX(-50%);text-align:center;font-size:.86em;line-height:1.12}
.map li>:is(a,div){display:block;color:inherit;text-decoration:none;padding:0 4px}
.map .isle{position:relative;display:grid;place-items:end center;height:74px;margin-bottom:7px}
.map .isle::before{content:"";position:absolute;left:50%;bottom:-6px;width:124px;height:42px;transform:translateX(-50%);background:linear-gradient(#5f9a4c 0 58%,#c9a878 58% 78%,#7a5a44 78%);clip-path:polygon(12% 14%,24% 14%,24% 0,78% 0,78% 14%,90% 14%,90% 32%,100% 32%,100% 64%,92% 64%,92% 84%,76% 84%,76% 100%,22% 100%,22% 84%,8% 84%,8% 64%,0 64%,0 32%,12% 32%)}
.map .face{position:relative;width:86px;height:50px;background:var(--deep);box-shadow:0 0 0 3px var(--b,#6d8a94);display:grid;place-items:center;font-size:28px;margin-bottom:10px;overflow:hidden}
.map .face canvas{display:none;position:absolute;inset:0;margin:auto;height:100%;max-width:100%;image-rendering:pixelated}.map .face canvas[data-on]{display:block}.map .face:has(canvas[data-on]) span{display:none}
.map .won{--b:var(--lamp)}
.map .won .isle::after{content:"";position:absolute;left:calc(50% + 40px);bottom:12px;width:26px;height:54px;background:linear-gradient(var(--coral),var(--coral)) 4px 2px/22px 17px no-repeat,linear-gradient(var(--paper),var(--paper)) 0 0/4px 100% no-repeat}
.map a:is(:hover,:focus-visible){outline:0}.map a:is(:hover,:focus-visible) .face{box-shadow:0 0 0 3px var(--paper)}.map a:is(:hover,:focus-visible) b{color:var(--lamp)}
.map b{display:block;font-weight:400;font-size:1.14em}
.map li :is(b,small,em){text-shadow:0 2px 0 var(--ink),0 0 8px var(--ink)}
.map small,.map em{display:block;font-size:1em;font-style:normal}.map em{color:#d5e6e4}.map .won em{color:var(--lamp)}
.map .note{margin-top:10px}

.uf .lead{max-width:62ch;margin:8px 0 16px}
.uf b{font-weight:400}
.uf .steps{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:10px;counter-reset:s}
.uf .steps li{background:#ffffff0f;padding:12px 14px;counter-increment:s}
.uf .steps li::before{content:counter(s);display:inline-grid;place-items:center;width:28px;height:28px;background:var(--lamp);color:var(--ink);margin-bottom:6px}
.uf .toy{margin:22px 0 16px;padding:16px;background:var(--deep);box-shadow:inset 0 0 0 3px var(--brass)}
.uf .toy:empty{display:none}
.uf .toy>p{max-width:62ch}
.uf .ideas{display:grid;gap:8px;margin:12px 0}
.uf .ideas li{display:grid;grid-template-columns:1fr auto;gap:4px 14px;align-items:center;padding:8px 8px 8px 14px;background:#ffffff0d}
.uf .ideas .top{box-shadow:inset 4px 0 var(--lamp)}
.uf .ideas small{display:block;color:var(--mist);font-size:.86em}
.uf .bar{height:18px;background:#06131b;margin:10px 0 6px}.uf .bar i{display:block;height:100%;width:var(--k);background:var(--tide);transition:width .5s steps(10)}
.uf .acts{display:flex;flex-wrap:wrap;gap:8px;margin-top:12px}
.uf .bill{display:flex;flex-wrap:wrap;gap:4px 26px;margin-top:14px;padding-top:12px;border-top:3px solid var(--sea)}.uf .bill b{font-weight:400;color:var(--lamp)}

.log .lead{max-width:62ch;margin:8px 0 18px}
.log section{margin-bottom:20px}
.log h4{display:flex;align-items:center;gap:12px;padding-bottom:7px;margin-bottom:8px;border-bottom:3px solid var(--brass)}
.log h4 canvas{display:none;width:70px;height:40px;image-rendering:pixelated;box-shadow:0 0 0 3px var(--brass)}.log h4 canvas[data-on]{display:block}
.log h4 small{margin-left:auto;color:var(--mist);font-size:.8em}
.log section>ul{display:grid;gap:8px}
@container(min-width:620px){.log section>ul{grid-template-columns:1fr 1fr;align-items:start}}
.log details{background:#ffffff0d}.log details[open]{background:var(--deep);box-shadow:inset 0 0 0 3px var(--brass)}
.log summary{display:flex;align-items:center;gap:12px;min-height:48px;padding:8px 14px;cursor:pointer;list-style:none;line-height:1.15}.log summary::-webkit-details-marker{display:none}
.log summary:hover{color:var(--lamp)}.log [open] summary{color:var(--lamp)}
.log summary i{flex:none;width:12px;height:12px;background:var(--brass);transform:rotate(45deg)}.log [open] summary i{background:var(--tide)}
.log .scroll{padding:2px 16px 16px 38px}.log dl{display:flex;flex-wrap:wrap;gap:4px 24px;margin:10px 0 0}
.log dl div{display:flex;gap:8px}.log dt{flex:none;color:var(--mist)}.log dd{margin:0;color:var(--lamp)}.log .go{margin-top:12px}

.tv{display:grid;grid-template-rows:auto minmax(0,1fr) auto;gap:12px;width:min(1000px,100%);height:min(760px,100%);margin:auto}
.tv header{display:flex;align-items:center;gap:6px 16px}.tv header h3{font-size:1.6em}.tv header span{color:var(--mist);margin-right:auto}
.tv .set{container-type:size;display:grid;place-items:center;min-height:0;min-width:0}
.tv .box{position:relative;width:min(100cqw,(100cqh - 34px)*1.6);aspect-ratio:1.6;padding:2.6% 2.6% 5.4%;background:linear-gradient(#8a5c3c,#5c3d2a 82%,#432b1e);box-shadow:inset 0 0 0 4px #2c1b12,inset 0 8px 0 4px #b07c50;margin-bottom:34px}
.tv .box::before,.tv .box::after{content:"";position:absolute;bottom:-26px;width:9%;height:26px;background:#432b1e}.tv .box::before{left:12%}.tv .box::after{right:12%}
.tv .glass{position:relative;width:100%;height:100%;background:#05090c;box-shadow:0 0 0 6px #1c120c;overflow:hidden}
.tv .glass>*{position:absolute;inset:0;width:100%;height:100%;border:0;display:block;object-fit:contain;background:#05090c}
.tv .glass .say{display:grid;place-content:center;justify-items:center;gap:14px;text-align:center;padding:16px;background:#05090cd9}
.tv .knobs{position:absolute;right:3.4%;bottom:1.3%;height:2.8%;display:flex;gap:7px}.tv .knobs i{height:100%;aspect-ratio:1;background:var(--brass);border-radius:50%}.tv .knobs i:first-child{background:var(--coral);aspect-ratio:2.4;border-radius:0}
.tv footer{display:grid;grid-template-columns:1fr auto;gap:10px 18px;align-items:center;padding:12px 16px;background:linear-gradient(#e4d9c0,#b9ab90);color:var(--ink);box-shadow:inset 0 -8px #8c7f68,inset 0 4px #fff6}
.tv footer p{line-height:1.2;max-width:60ch}
.tv footer div{display:flex;flex-wrap:wrap;gap:8px;padding-bottom:5px}
.tv .start{color:var(--paper);background:#b8443f}.tv .start:hover{background:#d8584e}
.tv.on footer,.tv.on header span{display:none}.tv.on header{flex-wrap:nowrap;gap:8px}.tv.on header h3{margin-right:auto}.tv.on{gap:8px;width:100%;height:100%;grid-template-rows:auto minmax(0,1fr)}
.tv.on .box{width:100%;height:100%;aspect-ratio:auto;padding:8px;margin:0}.tv.on .box::before,.tv.on .box::after,.tv.on .knobs{display:none}
@media(max-width:720px){.tv footer{grid-template-columns:1fr}.tv header h3{font-size:1.35em}.tv.on .box{padding:4px}.tv.on header h3{display:none}.tv.on header [data-do]{margin-left:auto}.tv.on header :is(button,a){padding:6px 13px}}
@media(max-height:520px){.tv{gap:6px}.tv footer p,.tv header span{display:none}.tv header span{display:block;visibility:hidden}.tv footer{padding:5px 10px 9px;grid-template-columns:auto;justify-content:end}}
.pn .shelf{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(210px,100%),1fr));gap:20px 16px;margin-top:18px}
.shelf .note{line-height:1.25}
.shelf li>a{display:block;color:inherit;text-decoration:none}
.shelf .tube{display:block;padding:9px 9px 18px;background:linear-gradient(#8a5c3c,#4c3223);box-shadow:inset 0 0 0 3px #2c1b12;margin-bottom:8px}
.shelf img{display:block;width:100%;height:auto;aspect-ratio:16/9;object-fit:cover;box-shadow:0 0 0 4px #1c120c}
.shelf a:is(:hover,:focus-visible) .tube{box-shadow:inset 0 0 0 3px var(--lamp)}
.shelf b{font-weight:400;font-size:1.15em;color:var(--lamp)}
.pn-over{position:fixed;inset:0;z-index:120;background:#081721ee;padding:14px;display:grid;font-size:22px}
@media(prefers-reduced-motion:reduce){.pn *{transition:none!important}}
`;
