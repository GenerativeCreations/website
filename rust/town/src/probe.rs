//! Handles for the browser tests. Not part of the game that ships.
use crate::game::*;
use wasm_bindgen::prelude::*;

/// What is going on: place, mode and hero, as JSON.
#[wasm_bindgen]
pub fn probe_state() -> String {
    let h = hero(|h| h.at);
    let place = here().map_or("null".into(), |k| format!("\"{}\"", k.project.slug));
    let goal = here().map_or(String::new(), |k| k.goal.borrow().clone());
    format!("{{\"place\":{place},\"walk\":{},\"hero\":[{},{},{}],\"goal\":{:?}}}", g().mode.get() == Mode::Walk, h.x, h.z, h.y, goal)
}
/// Every spot in reach of nothing yet: name, label, where it is, and how close you can walk to it.
#[wasm_bindgen]
pub fn probe_spots() -> String {
    let h = hero(|h| h.at);
    let crowd = solids();
    let all: Vec<_> = spots().iter().map(|s| {
        let (x, z) = s.at();
        let to = z + if s.who.is_some() { 0.9 } else { 0.0 };
        let end = ground(|g| g.route(h.x, h.z, x, to, &crowd)).last().copied().unwrap_or((h.x, h.z));
        format!("{{\"id\":\"{}\",\"label\":{:?},\"x\":{x},\"z\":{z},\"gap\":{},\"reach\":{}}}", s.id, s.label, (end.0 - x).hypot(end.1 - z), s.reach)
    }).collect();
    format!("[{}]", all.join(","))
}
#[wasm_bindgen]
pub fn probe_put(x: f32, z: f32) { place_hero(x, z); g().lead.set(hero(|h| h.at)); }
#[wasm_bindgen]
pub fn probe_go(x: f32, z: f32) { head_for((x, z), None); }
#[wasm_bindgen]
pub fn probe_visit(slug: &str) { go_to(crate::content::project(slug).slug); }
/// Where a spot lands on the screen, in page pixels.
#[wasm_bindgen]
pub fn probe_where(id: &str) -> Vec<f32> {
    let Some(s) = spots().into_iter().find(|s| s.id == id || s.label.to_lowercase().contains(&format!("talk to {id}"))) else { return vec![] };
    let (x, z) = s.at();
    let (px, py) = project_point(crate::math::v3(x, ground(|g| g.height(x, z)) + 1.0, z));
    let r = g().ui.stage.get_bounding_client_rect();
    let (w, h) = (r.width() as f32, r.height() as f32);
    vec![((px + 1.0) / 2.0 * w).clamp(4.0, w - 4.0), ((1.0 - py) / 2.0 * h).clamp(80.0, h - 60.0)]
}
/// Stop drawing while the clock runs ahead.
#[wasm_bindgen]
pub fn probe_blind(on: bool) { g().stage.borrow_mut().blind = on; }
