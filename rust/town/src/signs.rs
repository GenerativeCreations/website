//! Lettering for the world, drawn with the browser's own text and copied to the words sheet.
use crate::game;
use crate::math::*;
use crate::page::make;
use crate::scene::{Scene, Word};
use crate::stage::{Stage, WORDS_H, WORDS_W};
use crate::town::{PEOPLE, SETS, VENDORS};
use std::cell::Cell;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

const FONT: &str = "\"Jersey 15\",ui-rounded,system-ui,sans-serif";
const INK: &str = "#1b2a3a";

struct Pen { c: HtmlCanvasElement, p: CanvasRenderingContext2d }
thread_local! { static PEN: Pen = {
    let c: HtmlCanvasElement = make("canvas");
    let p = c.get_context("2d").ok().flatten().unwrap().unchecked_into();
    Pen { c, p }
} }
impl Pen {
    fn font(&self, size: f32) { self.p.set_font(&format!("{size}px {FONT}")); }
    fn wide(&self, t: &str) -> f32 { self.p.measure_text(t).map_or(100.0, |m| m.width() as f32) }
    fn rect(&self, color: &str, x: f32, y: f32, w: f32, h: f32) { self.p.set_fill_style_str(color); self.p.fill_rect(x as f64, y as f64, w as f64, h as f64); }
    fn size(&self, w: f32, h: f32) -> (f32, f32) { self.c.set_width(w.ceil() as u32); self.c.set_height(h.ceil() as u32); (w.ceil(), h.ceil()) }
    fn text(&self, t: &str, x: f32, y: f32) { let _ = self.p.fill_text(t, x as f64, y as f64); }
    /// Copy what's drawn to the sheet.
    fn place(&self, s: &mut Stage) -> [f32; 4] {
        let (w, h) = (self.c.width(), self.c.height());
        let (x, y) = s.room(w, h);
        s.letter(&self.c, x, y);
        uv(x, y, w, h)
    }
}
fn uv(x: u32, y: u32, w: u32, h: u32) -> [f32; 4] {
    let (sw, sh) = (WORDS_W as f32, WORDS_H as f32);
    [x as f32 / sw, y as f32 / sh, (x + w) as f32 / sw, (y + h) as f32 / sh]
}
fn word(at: V3, size: (f32, f32), uv: [f32; 4]) -> Word { Word { at, size, uv, shown: true, scale: 1.0, turn: 0.0, sign: false } }

/// A name over a stall, edged in its category's colour.
pub fn name(s: &mut Stage, text: &str, edge: &str, at: V3) -> Word {
    PEN.with(|p| {
        p.font(44.0);
        let (w, h) = p.size(p.wide(text) + 40.0, 70.0);
        p.rect(edge, 0.0, 6.0, w, h - 12.0);
        p.rect(edge, 6.0, 0.0, w - 12.0, h);
        p.rect("#0f2b38", 6.0, 6.0, w - 12.0, h - 12.0);
        p.font(44.0);
        p.p.set_text_align("center");
        p.p.set_text_baseline("middle");
        p.p.set_fill_style_str("#f6ead2");
        p.text(text, w / 2.0, h / 2.0 + 2.0);
        Word { sign: true, ..word(at, (w / 118.0, h / 118.0), p.place(s)) }
    })
}
/// Where a sign can go instead, best first. The second is the foot of a television.
const ASIDE: [V3; 6] = [v3(0.0, 0.0, 0.0), v3(0.0, -1.87, 0.5), v3(0.0, 0.64, 0.0), v3(1.0, 0.1, 0.0), v3(-1.0, 0.1, 0.0), v3(0.0, -0.5, 0.0)];
// Which of those each sign has taken.
thread_local! { static TOOK: Cell<[usize; VENDORS.len() + SETS.len()]> = const { Cell::new([0; VENDORS.len() + SETS.len()]) }; }
/// The town's signs stand aside for faces, for the prompt over whoever is `near` and for each other, the
/// stalls' names first. One with nowhere clear to go folds away. They all do unless `show`.
pub fn part(s: &mut Scene, show: bool, near: Option<(f32, f32)>, dt: f32) {
    let hero = game::hero(|h| h.at);
    let spread = |at: V3, half: V3| { let (a, b) = (game::project_point(at - half), game::project_point(at + half)); [a.0, a.1, b.0, b.1] };
    let mut taken = vec![];
    if let Some((x, z)) = near { taken.push(spread(v3(x, 2.57, z), v3(1.9, 0.38, 0.0))); }
    for a in s.actors.iter().chain(&s.guest) { taken.push(spread(a.at + v3(0.0, 1.57, 0.0), v3(0.45, 0.58, 0.0))); }
    let mut took = TOOK.get();
    for (i, w) in s.words.iter_mut().enumerate() {
        let home = if let Some(v) = VENDORS.get(i) { v3(v.x, s.actors[PEOPLE.len() + i].at.y + 3.26, v.z) } else { let (x, z, _) = SETS[i - VENDORS.len()]; v3(x, if z < 0.0 { 3.26 } else { 2.15 }, z) };
        let half = v3(w.size.0, w.size.1, 0.0) * 0.5;
        let mut size = 0.0;
        for (n, aside) in ASIDE.into_iter().enumerate() {
            if !show || n == 1 && home.y > 3.0 { continue; }
            let (r, air) = (spread(home + aside, half), if n == took[i] { 0.0 } else { 0.02 }); // staying put is easiest
            if taken.iter().any(|o| r[0] - air < o[2] && r[2] + air > o[0] && r[1] - air < o[3] && r[3] + air > o[1]) { continue; }
            taken.push(r);
            took[i] = n;
            size = if (home - hero).len() < 4.0 { 1.18 } else { 1.0 };
            break;
        }
        w.at = w.at.lerp(home + ASIDE[took[i]], (dt * 9.0).min(1.0));
        w.scale = lerp(w.scale, size, (dt * 14.0).min(1.0));
        w.shown = w.scale > 0.03;
    }
    TOOK.set(took);
}
/// Words you can read in the world: on paper, or bare with an outline in `ink`.
pub fn label(s: &mut Stage, text: &str, at: V3, size: f32, bare: Option<&str>) -> Word {
    PEN.with(|p| {
        let lines: Vec<&str> = text.split('\n').collect();
        p.font(size);
        let pad = if bare.is_some() { 9.0 } else { 20.0 };
        let (w, h) = p.size(lines.iter().map(|l| p.wide(l)).fold(0.0, f32::max) + pad * 2.0, lines.len() as f32 * size * 1.05 + pad * 1.4);
        if bare.is_none() { p.rect("#5b3b2a", 0.0, 0.0, w, h); p.rect("#f6ead2", 6.0, 6.0, w - 12.0, h - 12.0); }
        p.font(size);
        p.p.set_text_align("center");
        p.p.set_text_baseline("middle");
        let y = |i: usize| pad * 0.7 + size * 1.05 * (i as f32 + 0.5);
        if bare.is_some() { // bare words need an outline to read against anything
            p.p.set_stroke_style_str("#1b2233");
            p.p.set_line_width(size as f64 / 6.0);
            p.p.set_line_join("round");
            for (i, l) in lines.iter().enumerate() { let _ = p.p.stroke_text(l, w as f64 / 2.0, y(i) as f64); }
        }
        p.p.set_fill_style_str(bare.unwrap_or(INK));
        for (i, l) in lines.iter().enumerate() { p.text(l, w / 2.0, y(i)); }
        word(at, (w / 62.0, h / 62.0), p.place(s))
    })
}

/// One line on a screen.
#[derive(Clone)]
pub struct Line { pub t: String, pub ink: &'static str, pub size: f32, pub mark: Option<&'static str> }
pub fn line(t: impl Into<String>, ink: &'static str, size: f32) -> Line { Line { t: t.into(), ink, size, mark: None } }
/// A surface you can keep redrawing, 64 pixels to a unit. `spot` is where it already sits on the sheet.
pub fn screen(s: &mut Stage, size: (f32, f32), spot: Option<[f32; 4]>, paper: &str, lines: &[Line], bar: Option<(f32, &str)>) -> [f32; 4] {
    PEN.with(|p| {
        let (w, h) = p.size(size.0 * 64.0, size.1 * 64.0);
        p.rect(paper, 0.0, 0.0, w, h);
        p.p.set_text_baseline("top");
        // Fit: shrink everything if it's too tall, or one line if it's too wide.
        let tall: f32 = lines.iter().map(|l| l.size * 1.14).sum::<f32>() + if bar.is_some() { 46.0 } else { 20.0 };
        let fit = (h / tall).min(1.25);
        let mut y = 10.0;
        for l in lines {
            let mut size = l.size * fit;
            p.font(size);
            size *= ((w - 28.0) / p.wide(&l.t)).min(1.0);
            p.font(size);
            if let Some(m) = l.mark { p.rect(m, 6.0, y - 2.0, w - 12.0, size + 3.0); }
            p.p.set_fill_style_str(l.ink);
            p.text(&l.t, 14.0, y);
            y += size * 1.14;
        }
        if let Some((v, color)) = bar { p.rect("#0b1822", 12.0, h - 24.0, w - 24.0, 14.0); p.rect(color, 14.0, h - 22.0, (w - 28.0) * v, 10.0); }
        match spot {
            Some(at) => { s.letter(&p.c, (at[0] * WORDS_W as f32).round() as u32, (at[1] * WORDS_H as f32).round() as u32); at }
            None => p.place(s),
        }
    })
}
pub fn screen_word(at: V3, size: (f32, f32), uv: [f32; 4]) -> Word { word(at, size, uv) }
