//! Starts the game behind the front page and keeps it running.
use crate::game;
use crate::page::{self, make, next_frame, now};
use crate::run::both;
use crate::scene::Sprites;
use crate::stage::Stage;
use crate::town::Town;
use crate::ui::{Site, Ui};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlCanvasElement, HtmlElement};

fn canvas(ui: &HtmlElement) -> HtmlCanvasElement {
    let c: HtmlCanvasElement = make("canvas");
    let _ = c.set_attribute("aria-hidden", "true");
    let _ = ui.append_child(&c);
    c
}

/// Opens the game inside `host`. `base` goes in front of links to the ordinary pages, `files`
/// in front of the site's own pictures and films, `ideas` is lib/ideas.ts, or undefined to go without the
/// board, and `panels` is lib/panels. `gl` skips WebGPU.
/// Fails if this browser can't draw it.
#[wasm_bindgen]
pub async fn open(host: HtmlElement, base: String, files: String, ideas: JsValue, panels: JsValue, gl: bool) -> Result<(), JsValue> {
    close();
    let phone = page::matches("(pointer: coarse)");
    let asked = |what: &str| page::window().location().search().is_ok_and(|s| s.contains(what));
    // Safari's WebGPU hasn't been seen working on a real device yet, and its WebGL has.
    let safari = page::get(&page::window().navigator(), "vendor").as_string().is_some_and(|v| v.contains("Apple"));
    let force_gl = gl || asked("gl=1") || (safari && !asked("gpu=1"));
    let ui = Ui::new(&host, Site { base, files, ideas, panels });
    let holder = ui.stage.clone();
    // Paint and build while the graphics driver works through the shaders.
    let (mut card, mut art) = (None, None);
    both(async { card = crate::gpu::open(|| canvas(&holder), !phone, force_gl).await }, async {
        let mut sprites = Sprites::default();
        let mut town = Town::build(&mut sprites, !phone);
        town.scene.near_first();
        art = Some((crate::tiles::paint_all(), sprites, town));
    }).await;
    let (Some((c, card)), Some((tiles, sprites, town))) = (card, art) else { return Err(js_sys::Error::new("this browser can't draw it").into()) };
    if !ui.root.is_connected() { return Ok(()); } // given up on while the graphics card was thinking
    let g = game::start(ui, Stage::new(card, c, !phone, &tiles, sprites), town, phone);
    wasm_bindgen_futures::spawn_local(async {
        // the signs wait for their lettering; nothing else does
        if let Ok(f) = js_sys::Reflect::get(&page::document(), &"fonts".into()) {
            let f: web_sys::FontFaceSet = f.unchecked_into();
            let _ = JsFuture::from(f.load("44px \"Jersey 15\"")).await;
        }
        next_frame().await; next_frame().await; // and the first picture of the town doesn't wait for them: it fades in
        if game::running().is_some() { game::hang_signs(); }
    });
    let (mut last, mut first) = (now(), true);
    loop {
        next_frame().await;
        if g.closed.get() { return Ok(()); }
        let t = now();
        if phone && t - last < 0.01 { continue; } // no phone needs 120 frames a second of dusk
        let raw = (t - last) as f32;
        last = t;
        if raw < 0.25 { g.stage.borrow_mut().pace(raw); }
        game::frame(raw);
        // whoever opened the game watches this to know it's alive
        let _ = js_sys::Reflect::set(&g.ui.root, &"beat".into(), &t.into());
        if first {
            first = false;
            g.stage.borrow().card.check();
            let d = g.ui.root.dataset();
            let _ = d.set("ready", "1");
            let _ = d.set("renderer", if g.stage.borrow().card.webgpu() { "WebGPU" } else { "WebGL" });
        }
        if g.stage.borrow().card.lost() {
            // the graphics driver gave up: carry on with WebGL
            if let Some(old) = page::find(&holder, "canvas") { old.remove(); }
            let Some((c, card)) = crate::gpu::open(|| canvas(&holder), !phone, true).await else { return Err(js_sys::Error::new("the graphics card gave up").into()) };
            g.stage.borrow_mut().restart(card, c);
            game::regroup();
            game::hang_signs();
            let _ = g.ui.root.dataset().set("renderer", "WebGL");
            last = now();
        }
    }
}
/// Take the game off the page.
#[wasm_bindgen]
pub fn close() {
    let Some(g) = game::running() else { return };
    g.closed.set(true);
    g.sound.close();
    g.ui.root.remove();
    crate::run::end_all();
}
