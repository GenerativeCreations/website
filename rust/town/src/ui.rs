//! Everything drawn over the town: talking, the menu, the battle's panels. Buttons carry what they
//! do in `data-do`, and one listener on the root reads it.
use crate::battle::*;
use crate::cast::{Pose, Who};
use crate::content::*;
use crate::game::{self, Spot, g};
use crate::math::*;
use crate::page::*;
use crate::pics::{self, CARD, ICON};
use crate::pixels::Grid;
use crate::run::{next, until};
use crate::sound::Sfx;
use std::cell::{Cell, RefCell};
use std::fmt::Write;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, Element, Event, HtmlCanvasElement, HtmlElement, HtmlInputElement, HtmlSelectElement, ImageData, KeyboardEvent, PointerEvent};

/// The pages of the menu: what each is called, and the line at the foot of the screen about it.
const TABS: [(&str, &str, &str); 9] = [
    ("roster", "Projects", "Every project in town. Pick one to read about it."),
    ("play", "Play", "Short films, and games you can play right here."),
    ("ships", "Ship list", "What got started this year, and what got finished."),
    ("quests", "Quest log", "Things that could get built next."),
    ("fund", "Upfund", "How pre-ordering a feature works, with a board to try."),
    ("ideas", "Ideas", "Vote on what gets built next."),
    ("story", "Story", "Who Grant is, and why there's a town here."),
    ("contact", "Contact", "Write to Grant, or look at the code."),
    ("settings", "Settings", "Sound, motion and controls."),
];

/// Where the game is running. `base` goes in front of links to the ordinary pages. Without `ideas`
/// (lib/ideas.ts) the board is switched off and nothing mentions it.
pub struct Site { pub base: String, pub files: String, pub ideas: JsValue, /** lib/panels: the ship list, the Upfund board and the televisions. */ pub panels: JsValue }

pub struct Ui {
    pub root: HtmlElement, pub stage: HtmlElement, pub layer: HtmlElement,
    live: HtmlElement, goal: HtmlElement, act: HtmlElement, top: HtmlElement, music: HtmlElement,
    site: Site,
    /// The corner box of the page the game opens behind: the name first, the rest once the visitor walks.
    front: Option<HtmlElement>,
    /// No shaking, flashing or fireworks.
    pub still: Cell<bool>,
    /// Where the last words were said.
    said: Cell<(f32, f32)>,
    /// Pitch of the typewriter blip, so each speaker has a voice.
    pub voice: Cell<f32>,
    skip: Cell<bool>,
    /// Which button of the list on show was pressed.
    pick: Cell<Option<usize>>,
    menu: RefCell<Option<HtmlElement>>,
    before: RefCell<Option<Element>>,
    /// When the menu pictures last moved.
    drawn: Cell<f64>,
    /// The project the ideas on show are about.
    about: RefCell<String>,
}
const BACK: usize = 99;
/// Where `board` puts a project's ideas.
const BOARD: &str = "<p role=\"status\"></p><ol></ol><form><input aria-label=\"Your idea\" placeholder=\"Your idea\" maxlength=\"120\" required><button class=\"vq-switch\" type=\"submit\">Suggest it</button></form>";

fn data(e: &Element, k: &str) -> String { e.get_attribute(k).unwrap_or_default() }
/// The nearest thing around `e`, or `e` itself, that fits `css`.
fn up(e: &Element, css: &str) -> Option<HtmlElement> { e.closest(css).ok().flatten().map(|e| e.unchecked_into()) }
fn hit(e: &Event, css: &str) -> Option<HtmlElement> { up(e.target()?.unchecked_ref(), css) }
/// Something to pick: a link if `to` is an address, or else a button that does it.
fn choice(to: &str, label: &str) -> String { if to.contains('/') { format!("<a class=\"vq-choice\" href=\"{}\" target=\"_blank\" rel=\"noreferrer\">{}</a>", esc(to), esc(label)) } else { button("vq-choice", to, label) } }
fn button(class: &str, act: &str, label: &str) -> String { format!("<button class=\"{class}\" data-do=\"{act}\">{}</button>", esc(label)) }
fn list(tag: &str, of: &[&str]) -> String { let mut s = String::new(); for t in of { let _ = write!(s, "<{tag}>{}</{tag}>", esc(t)); } s }
fn stop(e: &Event) { e.prevent_default(); e.stop_propagation(); }

impl Ui {
    pub fn new(host: &HtmlElement, site: Site) -> Ui {
        let front = by_id("front");
        let root = node(&format!("<div class=\"vq{}\" role=\"application\" aria-label=\"Generative Creations, a playable portfolio\" tabindex=\"-1\"><style>{}</style><div class=\"vq-stage\"></div><div class=\"vq-ui\">\
            <p class=\"vq-goal\" hidden></p><button class=\"vq-act vq-btn\" data-do=\"act\" hidden></button>\
            <div class=\"vq-top\" hidden>{}<button class=\"vq-btn\" data-do=\"menu\"><kbd>Esc</kbd>Menu</button></div>\
            <div class=\"vq-sr\" aria-live=\"polite\"></div></div>{}</div>",
            if front.is_some() { " vq-behind" } else { "" }, include_str!("ui.css"), button("vq-btn vq-music", "sound", "Sound on"), if front.is_some() { "" } else { "<div class=\"vq-load\"><i></i><p>Opening the town</p></div>" }));
        let of = |c: &str| find(&root, c).unwrap();
        let ui = Ui {
            stage: of(".vq-stage"), layer: of(".vq-ui"), live: of(".vq-sr"), goal: of(".vq-goal"), act: of(".vq-act"), top: of(".vq-top"), music: of(".vq-music"),
            site, front, still: Cell::new(matches("(prefers-reduced-motion: reduce)")), said: Cell::default(), voice: Cell::new(780.0), skip: Cell::new(false), pick: Cell::new(None),
            menu: RefCell::default(), before: RefCell::default(), drawn: Cell::new(0.0), about: RefCell::default(), root,
        };
        let _ = host.append_child(&ui.root);
        on(&ui.root, "click", |e: Event| {
            let ui = &g().ui;
            if let Some(b) = hit(&e, "[data-do]") {
                if !b.has_attribute("disabled") { e.prevent_default(); ui.press(&data(&b, "data-do"), &b); }
            } else if hit(&e, ".vq-talk").is_some() { ui.advance(); } else if hit(&e, ".vq-tv").is_some() && hit(&e, ".vq-tv>*").is_none() { ui.close_menu(); }
        });
        // One highlight at a time: the mouse moves the same cursor the keyboard does.
        on(&ui.root, "pointermove", |e: PointerEvent| if let Some(c) = hit(&e, ".vq-choice:not([disabled])") {
            if e.pointer_type() == "mouse" && document().active_element().as_ref() != Some(&c) { focus(&c); }
        });
        on(&ui.root, "focusin", |e: Event| if let (Some(b), Some(p)) = (hit(&e, "[data-note]"), find(&g().ui.root, ".vq-note")) { p.set_text_content(Some(&data(&b, "data-note"))); });
        on(&ui.root, "change", |e: Event| if let Some(s) = hit(&e, "select") { g().ui.board(s.unchecked_into::<HtmlSelectElement>().value()); });
        on(&ui.root, "submit", |e: Event| { e.prevent_default(); g().ui.suggest(); });
        ui
    }

    fn press(&self, what: &str, b: &HtmlElement) {
        let (verb, rest) = what.split_once(':').unwrap_or((what, ""));
        let sfx = |s| g().sound.sfx(s);
        match verb {
            "menu" => self.open_menu("roster", ""),
            "sound" => self.toggle_sound(),
            "act" => game::interact(None),
            "close" => self.close_menu(),
            "pick" => self.pick.set(rest.parse().ok()),
            "tab" => { sfx(Sfx::Tick); let again = b.get_attribute("aria-current").as_deref() == Some("true"); self.tab(rest, true); if again { self.enter(); } }
            "sheet" => { sfx(Sfx::Ok); self.sheet(rest); }
            "tv" => self.tv(rest),
            "visit" => { self.close_menu(); game::go_to(project(rest).slug); }
            "still" => { self.still.set(!self.still.get()); sfx(Sfx::Ok); self.tab("settings", false); }
            "mute" => { self.toggle_sound(); sfx(Sfx::Ok); self.tab("settings", false); }
            "vote" => self.vote(rest.into(), b.clone()),
            _ => {}
        }
    }

    /// Arrow keys go to the nearest thing that way, and round again at the end of a list. True if the key was used.
    pub fn arrows(&self, e: &KeyboardEvent) -> bool {
        let (x, y) = match e.key().as_str() { "ArrowDown" | "s" => (0.0, 1.0), "ArrowUp" | "w" => (0.0, -1.0), "ArrowRight" | "d" => (1.0, 0.0), "ArrowLeft" | "a" => (-1.0, 0.0), _ => return false };
        if !self.go(x, y) { return false; }
        stop(e);
        g().sound.sfx(Sfx::Tick);
        true
    }
    fn go(&self, x: f64, y: f64) -> bool {
        let Some(here) = document().active_element().filter(|a| a.matches("button,a,summary,.vq-page").unwrap_or(false)) else { return false };
        let Some(area) = up(&here, if x == 0.0 { "nav,.vq-page,.vq-talk,.vq-cmd" } else { ".vq-menu,.vq-talk,.vq-cmd" }) else { return false };
        let middle = |b: &Element| { let r = b.get_bounding_client_rect(); (r.left() + r.width() / 2.0, r.top() + r.height() / 2.0) };
        let (from, stray) = if *area == here { ((0.0, 0.0), 0.0) } else { (middle(&here), 2.0) }; // from the page itself: its first thing in sight
        let round = x == 0.0 && !area.class_list().contains("vq-page");
        let (all, mut best, mut to) = (shown(&area), f64::MAX, None);
        for b in &all {
            let at = middle(b);
            let (right, down) = (at.0 - from.0, at.1 - from.1);
            let (gap, off) = (right * x + down * y, (right * y + down * x).abs());
            let far = if gap > 4.0 { gap + off * stray } else if round { 9e5 + gap * 9.0 + off } else { continue };
            if far < best { (best, to) = (far, Some(b)); }
        }
        let Some(b) = to else { return false };
        match up(b, "nav") {
            Some(_) if y != 0.0 => self.press(&data(b, "data-do"), b), // the page turns as you go down the list
            Some(nav) => if let Some(b) = find(&nav, "[aria-current=true]") { focus(&b); },
            None => { let _ = b.focus(); }
        }
        true
    }
    /// From the list of pages into the page.
    fn enter(&self) { if let Some(p) = self.page() { focus(&p); self.go(0.0, 1.0); } }
    pub fn menu_keys(&self, e: &KeyboardEvent) {
        match e.key().as_str() {
            "Escape" => { stop(e); self.close_menu(); }
            "Tab" => {
                let Some(m) = self.menu.borrow().clone() else { return };
                let all = shown(&m);
                let (Some(first), Some(last)) = (all.first(), all.last()) else { return };
                let (edge, to) = if e.shift_key() { (first, last) } else { (last, first) };
                if document().active_element().as_ref() == Some(edge) { stop(e); let _ = to.focus(); }
            }
            _ => {}
        }
    }

    /// Eight pictures a second for whatever is on show. With motion off, each is drawn once.
    pub fn animate(&self) {
        let t = now();
        if t - self.drawn.get() < 0.125 { return; }
        self.drawn.set(t);
        let tall = self.stage.client_height() as f64;
        let mut spare = true;
        let mut due = find_all(&document().document_element().unwrap(), "canvas[data-pic]");
        // Ask where they all are before drawing any, so the page is laid out once.
        due.retain(|c| {
            let on = c.has_attribute("data-on");
            if on && self.still.get() { return false; }
            // one not drawn yet may take no room, so ask its frame
            let r = if on { c.get_bounding_client_rect() } else { c.parent_element().map_or_else(|| c.get_bounding_client_rect(), |p| p.get_bounding_client_rect()) };
            let seen = r.height() > 0.0 && r.bottom() >= 0.0 && r.top() <= tall;
            // those out of sight are made ready one at a time
            seen || (!on && std::mem::take(&mut spare))
        });
        for c in due {
            paint(c.unchecked_ref(), &pics::draw(&data(&c, "data-pic"), if self.still.get() { 1.6 } else { t as f32 }));
            let _ = c.set_attribute("data-on", "");
        }
    }
    pub fn announce(&self, t: &str) { self.live.set_text_content(Some(t)); }
    /// The visitor has taken a first step: open the corner box and say what this place is.
    pub fn welcome(&self) {
        if let Some(how) = find(&self.layer, ".vq-how") { how.remove(); }
        let Some(b) = self.front.as_ref().filter(|b| b.is_connected() && !b.class_list().contains("open")) else { return };
        let _ = b.class_list().add_1("open");
        self.walking(true);
    }
    fn welcoming(&self) -> bool { self.front.as_ref().is_some_and(|b| b.is_connected()) }
    /// Show or hide what belongs to walking around.
    pub fn walking(&self, on: bool) {
        // once they're talking or fighting, the box has done its job
        if !on && let Some(b) = &self.front && b.class_list().contains("open") { b.remove(); }
        self.top.set_hidden(!on);
        self.goal.set_hidden(!on || self.welcoming());
        if !on { self.act.set_hidden(true); }
    }
    pub fn set_goal(&self, t: &str) {
        self.goal.set_text_content(Some(t));
        self.goal.set_hidden(self.top.hidden() || self.welcoming());
    }
    /// What a press would do, over the head of whoever it would be done to. On a phone it stays by the thumbs.
    pub fn prompt(&self, near: Option<&Spot>) {
        self.act.set_hidden(near.is_none());
        let Some(s) = near else { return };
        if !self.act.text_content().is_some_and(|t| t.ends_with(&s.label)) { self.act.set_inner_html(&format!("<kbd>E</kbd>{}", esc(&s.label))); }
        if !g().touch { let ((x, y), (w, h)) = (self.over(s), span(&self.act)); put(&self.act, fit(x - w / 2.0, w, self.size().0), (y - h - 2.0).max(14.0)); }
    }
    /// Film bars, for when a scene is being shown.
    pub fn bars(&self, on: bool) { let _ = self.root.class_list().toggle_with_force("vq-film", on); }
    pub fn place_card(&self, name: &str, sub: &str, small: bool) {
        if let Some(old) = find(&self.layer, ".vq-place") { old.remove(); } // it faded out by itself
        let _ = self.layer.append_child(&node(&format!("<div class=\"vq-place{}\"><b>{}</b><span>{}</span></div>", if small { " vq-small" } else { "" }, esc(name), esc(sub))));
    }
    /// In the layer's own pixels: on very big screens it is drawn at twice the size.
    fn size(&self) -> (f32, f32) { span(&self.layer) }
    /// Where `at` comes to on the page.
    fn on_page(&self, at: V3) -> (f32, f32) {
        let ((x, y), (w, h)) = (game::project_point(at), self.size());
        ((x + 1.0) / 2.0 * w, (1.0 - y) / 2.0 * h)
    }
    /// Just over the head of whatever there is at `s`.
    fn over(&self, s: &Spot) -> (f32, f32) {
        let (x, z) = s.at();
        self.on_page(v3(x, game::ground(|g| g.height(x, z)) + if s.id == "creep" { 3.9 } else { 2.2 }, z))
    }
    /// Just over the head of `who`, or of whatever the visitor has walked up to. With `bob`, they bob as they talk.
    fn above(&self, who: Option<Who>, bob: bool) -> Option<(f32, f32)> {
        let Some(who) = who else { return g().near.borrow().as_ref().map(|s| self.over(s)) };
        let h = game::hero(|h| h.at);
        let (mut best, mut at) = (f32::MAX, None);
        game::scene(|s| for a in &mut s.actors {
            let far = (a.at - h).len();
            if a.who != who || !a.shown || far > best { continue; }
            if bob { a.nudge(1.1); }
            (best, at) = (far, Some(a.at + v3(0.0, a.lift + 2.15 * a.scale, 0.0)));
        });
        at.map(|at| self.on_page(at))
    }

    // ---------------------------------------------------------------- opening
    /// Take over from the still picture. Done when the visitor can play.
    pub async fn open(&self) {
        let Some(front) = &self.front else {
            if let Some(l) = find(&self.root, ".vq-load") { l.remove(); }
            return;
        };
        // Someone already reading further down the page is left in peace until they come back up.
        until(|| window().scroll_y().unwrap_or(0.0) <= self.stage.client_height() as f64 / 2.0).await;
        window().scroll_to_with_x_and_y(0.0, 0.0);
        let _ = document().document_element().unwrap().class_list().add_1("playing");
        let c = self.root.class_list();
        let _ = (c.add_1("vq-up"), c.remove_1("vq-behind"));
        let _ = self.layer.append_child(&node(if g().touch { "<p class=\"vq-how\" aria-hidden=\"true\"><i></i>Drag to walk</p>" } else { "<p class=\"vq-how\" aria-hidden=\"true\"><b>Walk</b><kbd></kbd><kbd></kbd><kbd></kbd><kbd></kbd></p>" }));
        on(front, "click", |e: Event| {
            let Some(b) = hit(&e, "a,button") else { return };
            e.prevent_default();
            let ui = &g().ui;
            if let Some(f) = &ui.front { f.remove(); }
            ui.walking(true);
            focus(&ui.root);
            if let Some(tab) = match b.get_attribute("href").as_deref() { Some("#projects") => Some("roster"), Some("#arcade") => Some("play"), Some("#ships") => Some("ships"), Some("#grant") => Some("story"), _ => None } { ui.open_menu(tab, ""); }
        });
    }
    /// Running, but still hidden behind the front page.
    pub fn unseen(&self) -> bool { self.root.class_list().contains("vq-behind") }
    fn toggle_sound(&self) {
        let s = &g().sound;
        s.unlock();
        s.mute(!s.muted.get());
        self.music.set_text_content(Some(if s.muted.get() { "Sound off" } else { "Sound on" }));
    }

    // ---------------------------------------------------------------- talk
    pub fn talking(&self) -> bool { find(&self.layer, ".vq-talk").is_some() }
    /// Enter, space or a tap: finish the line, then move on.
    pub fn advance(&self) { self.skip.set(true); }

    pub async fn say(&self, who: Option<Who>, name: &str, text: &str, choices: &[String]) -> usize {
        if let Some(old) = find(&self.layer, ".vq-talk") { old.remove(); }
        self.walking(false);
        let talk = node(&format!("<section class=\"vq-talk\" aria-label=\"{0}\"><div class=\"vq-panel\"><i></i><h2>{0}</h2><p><span></span><span style=\"opacity:0\">{1}</span></p></div></section>", esc(name), esc(text)));
        let _ = self.layer.append_child(&talk);
        let bubble = find(&talk, "div").unwrap();
        let place = || self.place(&talk, &bubble, who);
        place();
        self.announce(&format!("{name}: {text}"));
        // type it out; the whole line holds its height from the start so the bubble doesn't jump
        let spans = find_all(&talk, "span");
        let (start, mut seen) = (now(), 0);
        let total = text.len();
        self.skip.set(self.still.get());
        while seen < total {
            next().await;
            place();
            let n = if self.skip.get() { total } else { (((now() - start) * 50.0) as usize).min(total) };
            if n == seen { continue; }
            if n / 3 != seen / 3 && !self.skip.get() { g().sound.blip(self.voice.get()); }
            if n / 9 != seen / 9 && !self.still.get() { self.above(who, true); }
            seen = n;
            let at = text.ceil_char_boundary(n);
            spans[0].set_text_content(Some(&text[..at]));
            spans[1].set_text_content(Some(&text[at..]));
        }
        self.skip.set(false);
        let answer = if choices.is_empty() {
            let _ = bubble.append_child(&node("<i class=\"vq-more\"></i>"));
            until(|| { place(); self.skip.get() }).await;
            0
        } else {
            let mut list = String::new();
            for (i, c) in choices.iter().enumerate() {
                let pic = PROJECTS.iter().find(|p| p.name == c).map_or(String::new(), |p| pic(p.slug)); // a project's name comes with its picture
                let _ = write!(list, "<li><button class=\"vq-choice\" data-do=\"pick:{i}\">{pic}{}</button></li>", esc(c));
            }
            let _ = talk.append_child(&node(&format!("<ul class=\"vq-panel{}\">{list}</ul>", if choices.iter().any(|c| c.len() > 24) { " long" } else { "" })));
            self.drawn.set(0.0);
            place();
            focus(&find(&talk, "button").unwrap());
            self.picked(&place).await
        };
        self.skip.set(false);
        g().sound.sfx(Sfx::Ok);
        talk.remove();
        answer
    }
    /// Keeps a speech bubble over its speaker and the replies beside them both. The camera never quite
    /// rests, so the words hold still until it has moved a few pixels.
    fn place(&self, talk: &HtmlElement, bubble: &HtmlElement, who: Option<Who>) {
        let ((w, h), at, was) = (self.size(), self.above(who, false), self.said.get());
        let (x, y) = at.unwrap_or((w / 2.0, h * 0.46));
        let (x, y) = (was.0.max(x - 6.0).min(x + 6.0), was.1.max(y - 6.0).min(y + 6.0));
        self.said.set((x, y));
        let (bw, bh) = span(bubble);
        let (left, top) = (fit(x - bw / 2.0, bw, w), (y - bh - h * 0.03).max(40.0));
        put(bubble, left, top);
        let _ = bubble.style().set_property("--t", &format!("{}px", if at.is_some() { (x - left).max(30.0).min(bw - 30.0) } else { -99.0 }));
        let Some(list) = find(talk, "ul") else { return };
        let ((lw, lh), hero, side) = (span(&list), self.on_page(game::hero(|h| h.at)).0, h * 0.075);
        let right = x.max(hero) + side;
        put(&list, fit(if right + lw < w - 14.0 { right } else { x.min(hero) - side - lw }, lw, w), fit((top + bh + 14.0).max(y - 4.0), lh, h));
    }
    /// Which button gets pressed. `each` is called every frame until then.
    async fn picked(&self, each: &dyn Fn()) -> usize {
        self.pick.set(None);
        until(|| { each(); self.pick.get().is_some() }).await;
        self.pick.take().unwrap_or(0)
    }

    // ---------------------------------------------------------------- menu
    pub fn menu_open(&self) -> bool { self.menu.borrow().is_some() }
    pub fn close_menu(&self) {
        let Some(m) = self.menu.take() else { return };
        m.remove();
        g().sound.hush(false);
        g().sound.sfx(Sfx::Back);
        if let Some(b) = self.before.take().filter(|b| b.is_connected()) { focus(b.unchecked_ref()); }
    }
    /// Open the menu and wait for it to close.
    pub async fn menu(&self, tab: &str, project: &str) { self.open_menu(tab, project); until(|| !self.menu_open()).await }
    pub fn open_menu(&self, tab: &str, project: &str) {
        if self.menu_open() { return; }
        *self.before.borrow_mut() = document().active_element();
        *self.about.borrow_mut() = project.into();
        g().sound.sfx(Sfx::Ok);
        let mut nav = String::new();
        for (t, l, note) in TABS { if t != "ideas" || self.has_board() { let _ = write!(nav, "<button class=\"vq-choice\" data-do=\"tab:{t}\" data-note=\"{note}\">{}{l}</button>", pic(t)); } }
        let m = node(&format!("<section class=\"vq-menu\" role=\"dialog\" aria-modal=\"true\" aria-label=\"Menu\"><header><h2>Generative Creations</h2>{}</header><nav aria-label=\"Sections\">{nav}</nav><div class=\"vq-page\" tabindex=\"-1\"></div>\
            <footer><p class=\"vq-note\"></p><span aria-hidden=\"true\"><kbd>Arrows</kbd>Choose<kbd>Enter</kbd>Open<kbd>Esc</kbd>Close</span></footer></section>", button("vq-btn", "close", "Close")));
        let _ = self.root.append_child(&m);
        *self.menu.borrow_mut() = Some(m);
        self.tab(tab, true);
        if tab == "roster" && !project.is_empty() { self.sheet(project); }
    }
    /// Switch on the television showing `slug`. It takes the menu's place, so the town waits behind it.
    pub fn tv(&self, slug: &str) {
        let name = project(slug).name;
        let first = self.menu.take().map(|m| m.remove()).is_none();
        if first { *self.before.borrow_mut() = document().active_element(); }
        let m = node(&format!("<section class=\"vq-menu vq-tv\" role=\"dialog\" aria-modal=\"true\" aria-label=\"{} on the television\"></section>", esc(name)));
        let _ = self.root.append_child(&m);
        g().sound.hush(true);
        let _ = call(&self.site.panels, "tv", &[slug.into(), m.clone().into()]);
        *self.menu.borrow_mut() = Some(m);
    }
    pub async fn watch(&self, slug: &str) { self.tv(slug); until(|| !self.menu_open()).await }
    /// Fill the page of the menu.
    fn show(&self, html: &str) {
        let Some(p) = self.page() else { return };
        p.set_inner_html(html);
        p.set_scroll_top(0);
        self.drawn.set(0.0);
    }
    fn page(&self) -> Option<HtmlElement> { self.menu.borrow().as_ref().and_then(|m| find(m, ".vq-page")) }
    fn tab(&self, tab: &str, hold: bool) {
        let Some(m) = self.menu.borrow().clone() else { return };
        for b in find_all(&m, "nav button") {
            let on = data(&b, "data-do") == format!("tab:{tab}");
            let _ = b.set_attribute("aria-current", if on { "true" } else { "false" });
            if on && hold { focus(&b); }
        }
        let name = match tab { "play" => "shelf", "ships" => "roadmap", "quests" => "quests", "fund" => "upfund", _ => "" };
        if !name.is_empty() {
            self.show("<article></article>");
            if let Some(a) = self.page().and_then(|p| find(&p, "article")) { let _ = call(&self.site.panels, "show", &[name.into(), a.into()]); }
            return;
        }
        self.show(&match tab {
            "ideas" => self.ideas(),
            "story" => format!("<article><h3>{STORY_TITLE}</h3><img class=\"vq-face\" src=\"{}\" alt=\"Grant Harvey\" width=\"150\" height=\"150\">{}</article>", esc(&format!("{}grant.jpg", self.site.files)), list("p", STORY)),
            "contact" => format!("<article><h3>Write to Grant</h3><p>Say hello, ask about a project, or tell me what to build next.</p><div class=\"vq-links\"><a class=\"vq-choice\" href=\"mailto:{EMAIL}\">{EMAIL}</a>{}{}</div></article>", choice(GITHUB, "GitHub"), choice(&format!("{}/roster/", self.site.base), "The site without the game")),
            "settings" => {
                let row = |label: &str, on: bool, act: &str| format!("<div class=\"vq-row\">{label}<button class=\"vq-switch\" data-do=\"{act}\" aria-label=\"{label}\" aria-pressed=\"{on}\">{}</button></div>", if on { "On" } else { "Off" });
                format!("<article><h3>Settings</h3>{}{}<h3>Controls</h3><dl><dt><kbd>Arrows</kbd><kbd>W A S D</kbd></dt><dd>Walk</dd><dt><kbd>Space</kbd></dt><dd>Jump</dd><dt><kbd>E</kbd><kbd>Enter</kbd></dt><dd>Talk</dd><dt><kbd>Esc</kbd></dt><dd>This menu</dd></dl><p>On a phone, drag anywhere to walk and tap a person to go and talk to them. Clicking works the same way with a mouse.</p></article>",
                    row("Music and sound", !g().sound.muted.get(), "mute"), row("Screen shake and flashes", !self.still.get(), "still"))
            }
            _ => {
                let mut all = "<p>This is the Generative Creations website, home to everything Grant Harvey is building. Pick a project to read about it, or close this and meet each one at its stall in town.</p>".to_string();
                for l in Lane::ALL { all += &group(l.label(), l, ""); }
                all
            }
        });
        if tab == "ideas" { let a = self.about.borrow().clone(); self.board(project(&a).slug.into()); }
        if !hold && tab == "settings" && let Some(p) = self.page() { focus(&p); }
    }
    fn sheet(&self, slug: &str) {
        let p = project(slug);
        *self.about.borrow_mut() = p.slug.into();
        let mut links = String::new();
        let mut add = |on: bool, to: &str, label: &str| if on { links += &choice(to, label); };
        let (film, upfund) = (GAMES.iter().find(|g| g.0 == p.slug), p.slug == "upfund");
        add(game::can_visit(p.slug), &format!("visit:{slug}"), if game::has_been(p.slug) { "Visit its place again" } else { "Visit its place" });
        add(film.is_some(), &format!("tv:{slug}"), if film.is_some_and(|t| t.2) { "Watch and play" } else { "Watch the trailer" });
        add(upfund, "tab:fund", "See how it works");
        add(upfund, "tab:quests", "The quest log");
        let site = match p.site.strip_prefix('/') { Some(own) => format!("{}{own}index.html", self.site.files), None => p.site.into() };
        add(!site.is_empty(), &site, if p.lane == Lane::Game { "Play it" } else { "Visit its website" });
        add(true, &format!("{}/projects/{slug}/", self.site.base), "Project page");
        add(!p.download.is_empty(), p.download, "Download");
        add(!p.repo.is_empty(), p.repo, "Source code");
        add(true, "tab:roster", "All projects");
        let list = |class: &str, of: &[&str]| if of.is_empty() { String::new() } else { format!("<ul class=\"{class}\">{}</ul>", list("li", of)) };
        let ideas = if self.has_board() { format!("<div class=\"vq-ideas\"><h3>What should {} get next?</h3>{BOARD}</div>", esc(p.name)) } else { String::new() };
        let quiet = if p.site.is_empty() && p.repo.is_empty() && p.download.is_empty() { "<p class=\"vq-quiet\">Not public yet.</p>" } else { "" };
        self.show(&format!("<article class=\"vq-sheet\"><div class=\"vq-hero\">{}<div><h3>{}</h3><p class=\"lead\">{}</p><p class=\"vq-tags\"><span style=\"--c:{}\">{}</span><span style=\"--c:{}\">{}</span></p></div></div><div class=\"vq-links\" role=\"group\" aria-label=\"{}\">{links}</div><div><p>{}</p>{}{}{quiet}</div></article>{ideas}{}",
            pic(p.slug), esc(p.name), esc(p.tagline), p.status.color(), p.status.label(), p.lane.color(), esc(p.lane.label()), esc(p.name), esc(p.description), list("vq-more-list", p.more), list("vq-stack", p.stack), group(&format!("More {}", p.lane.label()), p.lane, p.slug)));
        if self.has_board() { self.board(p.slug.into()); }
        if let Some(n) = find(&self.root, ".vq-note") { n.set_text_content(None); }
        self.enter();
    }

    // ---------------------------------------------------------------- ideas
    /// What should get built next, for any project. This is upfund, doing its job on its own maker's site.
    pub fn has_board(&self) -> bool { self.site.ideas.is_object() }
    fn ideas(&self) -> String {
        let about = project(&self.about.borrow()).slug;
        let mut options = String::new();
        for p in PROJECTS { let _ = write!(options, "<option value=\"{}\"{}>{}</option>", p.slug, if p.slug == about { " selected" } else { "" }, esc(p.name)); }
        format!("<article class=\"vq-ideas\"><h3>What should get built next?</h3><p>Pick a project, vote for the ideas you like, or add your own. This board is upfund, one of the projects in town. Any website can have one.</p><p><select aria-label=\"Project\">{options}</select></p>{BOARD}</article>")
    }
    fn note(&self, t: &str) { if let Some(n) = self.page().and_then(|p| find(&p, "[role=status]")) { n.set_text_content(Some(t)); } }
    fn add_idea(&self, id: &str, title: &str) {
        let Some(list) = self.page().and_then(|p| find(&p, "ol")) else { return };
        let _ = list.append_child(&node(&format!("<li><span>{0}</span><button class=\"vq-switch\" data-do=\"vote:{1}\" aria-label=\"Vote for {0}\">Vote</button></li>", esc(title), esc(id))));
    }
    fn board(&self, slug: String) {
        *self.about.borrow_mut() = slug.clone();
        self.note("Fetching the board...");
        if let Some(l) = self.page().and_then(|p| find(&p, "ol")) { l.set_inner_html(""); }
        wasm_bindgen_futures::spawn_local(async move {
            let ui = &g().ui;
            let found = ask(&ui.site.ideas, "board", &[&slug]).await.unwrap_or_default();
            if *ui.about.borrow() != slug { return; }
            if !js_sys::Array::is_array(&found) { return ui.note(if found == "missing" { "This project hasn't got a board yet." } else { "The board can't be reached right now." }); }
            let ideas = js_sys::Array::from(&found);
            for f in ideas.iter() { let of = |k| get(&f, k).as_string().unwrap_or_default(); ui.add_idea(&of("id"), &of("title")); }
            ui.note(if ideas.length() == 0 { "No ideas here yet. Yours could be the first." } else { "" });
        });
    }
    fn vote(&self, id: String, b: HtmlElement) {
        if b.has_attribute("aria-pressed") { return; }
        let _ = b.set_attribute("aria-pressed", "false");
        wasm_bindgen_futures::spawn_local(async move {
            let ui = &g().ui;
            let slug = ui.about.borrow().clone();
            let ok = ask(&ui.site.ideas, "vote", &[&slug, &id]).await.is_some_and(|v| v.is_truthy());
            if !ok { let _ = b.remove_attribute("aria-pressed"); return ui.note("That vote didn't go through. Try again in a moment."); }
            let _ = b.set_attribute("aria-pressed", "true");
            b.set_text_content(Some("Voted"));
            g().sound.sfx(Sfx::Heal);
        });
    }
    fn suggest(&self) {
        let Some(words) = self.page().and_then(|p| find(&p, "form input")).map(|i| i.unchecked_into::<HtmlInputElement>()) else { return };
        let title = words.value().trim().to_string();
        if title.is_empty() { return; }
        let slug = self.about.borrow().clone();
        self.note("Sending...");
        wasm_bindgen_futures::spawn_local(async move {
            let ui = &g().ui;
            let id = ask(&ui.site.ideas, "suggest", &[&slug, &title]).await.and_then(|v| v.as_string()).unwrap_or_default();
            if id.is_empty() { return ui.note("That didn't go through. Try again in a moment."); }
            if *ui.about.borrow() != slug { return; }
            ui.add_idea(&id, &title);
            words.set_value("");
            ui.note("Added. Thank you!");
            g().sound.sfx(Sfx::Heal);
        });
    }
}

/// Everything in `e` that can be pressed and seen.
fn shown(e: &Element) -> Vec<HtmlElement> { find_all(e, "button:not([disabled]),a[href],summary").into_iter().filter(|b| b.offset_width() > 0).collect() }
fn span(e: &HtmlElement) -> (f32, f32) { (e.offset_width() as f32, e.offset_height() as f32) }
fn put(e: &HtmlElement, x: f32, y: f32) { let _ = e.style().set_property("translate", &format!("{x:.0}px {y:.0}px")); }
/// Keeps something `size` long inside `room`.
fn fit(at: f32, size: f32, room: f32) -> f32 { at.min(room - size - 14.0).max(14.0) }
/// A row of projects to pick from: all those in `lane` but one.
fn group(title: &str, lane: Lane, but: &str) -> String {
    let mut all = String::new();
    for p in PROJECTS { if p.lane == lane && p.slug != but { let _ = write!(all, "<li><button class=\"vq-choice\" data-do=\"sheet:{0}\" data-note=\"{1}\">{2}<b>{3}</b><span>{1}</span></button></li>", p.slug, esc(p.tagline), pic(p.slug), esc(p.name)); } }
    format!("<section class=\"vq-group\" style=\"--c:{}\"><h3>{}</h3><ul>{all}</ul></section>", lane.color(), esc(title))
}
fn paint(c: &HtmlCanvasElement, pic: &Grid) {
    if let (Ok(im), Ok(Some(p))) = (ImageData::new_with_u8_clamped_array(wasm_bindgen::Clamped(&pic.data), pic.w as u32), c.get_context("2d")) { let _ = p.unchecked_into::<CanvasRenderingContext2d>().put_image_data(&im, 0.0, 0.0); }
}
/// A moving picture from pics.rs, kept going by `animate`.
fn pic(name: &str) -> String {
    let (w, h) = if PROJECTS.iter().any(|p| p.slug == name) { CARD } else { ICON };
    format!("<canvas data-pic=\"{name}\" width=\"{w}\" height=\"{h}\" aria-hidden=\"true\"></canvas>")
}

// ---------------------------------------------------------------- battle
/// The battle's panels.
pub struct Hud { root: HtmlElement, line: HtmlElement, cmd: HtmlElement, boss: HtmlElement, pips: Vec<HtmlElement>, rows: Vec<HtmlElement>, shown: RefCell<[(String, &'static str); 4]>, numbers: RefCell<Vec<Number>> }
/// A number on its way up from a place in the world, a little `off` it so that two don't land on each other.
struct Number { e: HtmlElement, at: V3, off: (f32, f32), t: f32 }
struct Entry { label: String, side: String, note: &'static str, off: bool }
fn entry(label: &str, side: String, note: &'static str) -> Entry { Entry { label: label.into(), side, note, off: false } }

impl Hud {
    pub fn new(b: &Battle) -> Hud {
        let mut rows = String::new();
        for u in &b.units { if u.id.party() { let _ = write!(rows, "<div><canvas aria-hidden=\"true\" width=\"26\" height=\"26\"></canvas><span>{}</span><em></em><small></small><small>Turn</small>{}</div>", u.name, "<div class=\"vq-bar\"><i></i></div>".repeat(3)); } }
        let root = node(&format!("<div class=\"vq-battle\"><div class=\"vq-boss vq-panel\"><div>Scope Creep<span aria-hidden=\"true\">Scope{}</span></div><div class=\"vq-bar\"><i></i><i></i></div></div><p class=\"vq-say vq-panel\" hidden></p><div class=\"vq-hud\"><section class=\"vq-cmd vq-panel\" hidden aria-label=\"Commands\"></section><section class=\"vq-party\" aria-label=\"Party\">{rows}</section></div></div>", "<b></b>".repeat(MAX_SCOPE as usize)));
        let _ = g().ui.layer.append_child(&root);
        let rows = find_all(&root, ".vq-party>div");
        for (row, who) in rows.iter().zip([Who::Wayfarer, Who::Grant, Who::Pip]) { paint(find(row, "canvas").unwrap().unchecked_ref(), &pics::bust(who, Pose::Stand, 26, 26)); }
        Hud { line: find(&root, ".vq-say").unwrap(), cmd: find(&root, ".vq-cmd").unwrap(), boss: find(&root, ".vq-boss").unwrap(), pips: find_all(&root, ".vq-boss b"), rows, shown: RefCell::default(), numbers: RefCell::default(), root }
    }
    pub fn paint(&self, b: &Battle, scope: u32, active: Option<Id>) {
        let mut shown = self.shown.borrow_mut();
        // dress `e`, if it isn't already
        let mut fresh = |i: usize, e: &HtmlElement, style: String, class| { let new = (style, class); if shown[i] == new { return false; } let _ = e.set_attribute("style", &new.0); shown[i] = new; true };
        let part = |v: i32, of: i32| v as f32 / of as f32;
        let c = b.get(Id::Creep);
        if fresh(3, &self.boss, format!("--hp:{:.3};--scope:{scope}", part(c.hp, c.max_hp)), "") {
            for (i, p) in self.pips.iter().enumerate() { let _ = p.class_list().toggle_with_force("on", (i as u32) < scope); }
        }
        for (i, row) in self.rows.iter().enumerate() {
            let u = &b.units[i];
            let (hp, class) = (part(u.hp, u.max_hp), if u.hp <= 0 { "out" } else if active == Some(u.id) { "now" } else { "" });
            if !fresh(i, row, format!("--hp:{hp:.3};--mp:{:.3};--turn:{:.3};--c:{}", part(u.mp, u.max_mp), u.gauge, if hp < 0.3 { "var(--coral)" } else { "#7fd08a" }), class) { continue; }
            for (tag, t) in [("em", format!("{} HP", u.hp)), ("small", format!("{} MP", u.mp))] { if let Some(e) = find(row, tag) { e.set_text_content(Some(&t)); } }
            row.set_class_name(class);
        }
    }
    pub fn say(&self, t: &str) {
        self.line.set_hidden(t.is_empty());
        if !t.is_empty() { self.line.set_text_content(Some(t)); g().ui.announce(t); }
    }
    pub fn number(&self, at: V3, n: i32, class: &str) {
        let mut digits = String::new();
        for c in n.to_string().chars() { let _ = write!(digits, "<i>{c}</i>"); }
        let e = node(&format!("<div class=\"vq-num {class}\" hidden>{}{digits}</div>", if class == "heal" { "<i>+</i>" } else { "" }));
        let _ = self.root.append_child(&e);
        let mut all = self.numbers.borrow_mut();
        let off = [(0.0, 0.0), (0.17, -0.07), (-0.16, 0.05), (0.06, 0.15), (0.0, -0.16)][all.len() % 5];
        all.push(Number { e, at, off, t: 0.0 });
    }
    /// Numbers keep the fight's own time: they drop in big, bounce, and drift off.
    pub fn fly(&self, dt: f32) {
        let mut all = self.numbers.borrow_mut();
        if all.is_empty() { return; }
        let (w, h) = g().ui.size();
        all.retain_mut(|n| {
            n.t += dt;
            if n.t > 1.15 { n.e.remove(); return false; }
            let (x, y) = g().ui.on_page(n.at);
            let (x, y) = (x + n.off.0 * h.min(w), y + n.off.1 * h.min(w) - (n.t - 0.7).max(0.0) * 90.0);
            n.e.set_hidden(false);
            let _ = n.e.set_attribute("style", &format!("transform:translate({:.0}px,{:.0}px) translate(-50%,-100%);opacity:{:.2}", x.clamp(60.0, w - 60.0), y, ((1.15 - n.t) * 5.0).min(1.0)));
            for (i, d) in find_all(&n.e, "i").iter().enumerate() {
                let t = (n.t - i as f32 * 0.04).max(0.0) * 7.0;
                let _ = d.set_attribute("style", &format!("transform:translateY({:.0}px) scale({:.2});opacity:{}", -((t * 1.6).sin().abs() * (1.0 - t * 0.4).max(0.0) * 34.0), 1.0 + (1.0 - t).max(0.0) * 1.5, (t > 0.0) as u8));
            }
            true
        });
    }
    /// Show a list and wait for a choice. `None` means back.
    async fn list(&self, title: &str, items: &[Entry], back: bool) -> Option<usize> {
        let mut all = String::new();
        let mut row = |i: usize, e: &Entry| { let _ = write!(all, "<button class=\"vq-choice\" data-do=\"pick:{i}\" data-note=\"{}\"{}>{}<small>{}</small></button>", esc(e.note), if e.off { " disabled" } else { "" }, esc(&e.label), e.side); };
        for (i, e) in items.iter().enumerate() { row(i, e); }
        if back { row(BACK, &entry("Back", String::new(), "")); }
        self.cmd.set_inner_html(&format!("<h2>{}</h2><div>{all}</div><p class=\"vq-note\"></p>", esc(title)));
        self.cmd.set_hidden(false);
        if let Some(b) = find(&self.cmd, "button:not([disabled])") { focus(&b); }
        let i = g().ui.picked(&|| ()).await;
        g().sound.sfx(Sfx::Ok);
        (i != BACK).then_some(i)
    }
    /// Escape goes back a step, where there is one.
    pub fn back(&self) { if find(&self.cmd, &format!("[data-do=\"pick:{BACK}\"]")).is_some() { g().ui.pick.set(Some(BACK)); } }

    /// What will they do? `None` to run away.
    pub async fn choose(&self, id: Id) -> Option<Command> {
        // Everything the lists need is read up front: time stands still while you decide.
        let (name, mp, items, foes, friends) = game::fight(|f| {
            let b = &f.battle;
            let who = |ids: Vec<Id>| ids.into_iter().map(|i| { let u = b.get(i); (i, u.name, u.hp) }).collect::<Vec<_>>();
            (b.get(id).name, b.get(id).mp, b.items, who(b.alive(false)), who(vec![Id::Wayfarer, Id::Grant, Id::Pip]))
        });
        let done = loop {
            let skills: Vec<&Skill> = SKILLS.iter().filter(|s| s.who == id).collect();
            let mut menu = vec![entry("Attack", String::new(), "A plain, honest hit.")];
            for s in &skills { menu.push(Entry { off: mp < s.cost, ..entry(s.name, format!("{} MP", s.cost), s.note) }); }
            menu.push(Entry { off: items == [0, 0], ..entry("Items", String::new(), "Coffee and rubber ducks.") });
            menu.push(entry("Guard", String::new(), "Take less than half damage until your next turn, and recover 4 MP."));
            menu.push(entry("Run", String::new(), "Back to the square. No hard feelings."));
            // Pick a target, unless there's only one.
            let aim = async |at: Aim, title: &str| -> Option<Id> {
                let list = if at == Aim::Ally { &friends } else { &foes };
                if let [only] = list.as_slice() { return Some(only.0); }
                let mut rows = vec![];
                for (i, n, hp) in list { rows.push(entry(&format!("{n}{}", match i { Id::Bug1 => " (near)", Id::Bug2 => " (far)", _ => "" }), if at == Aim::Ally { format!("{hp} HP") } else { String::new() }, "")); }
                self.list(title, &rows, true).await.map(|i| list[i].0)
            };
            match self.list(&format!("{name}'s turn"), &menu, false).await.unwrap_or(0) {
                0 => if let Some(t) = aim(Aim::Foe, "Attack whom?").await { break Some(Command::Attack(t)); },
                i if i <= skills.len() => {
                    let s = skills[i - 1];
                    if s.aim != Aim::Foe { break Some(Command::Skill(s.id, Id::Creep)); }
                    if let Some(t) = aim(Aim::Foe, &format!("{} on whom?", s.name)).await { break Some(Command::Skill(s.id, t)); }
                }
                i if i == skills.len() + 1 => loop {
                    let mut rows = vec![];
                    for (k, n) in ITEMS.iter().zip(items) { rows.push(Entry { off: n == 0, ..entry(k.1, format!("{n} left"), k.3) }); }
                    let Some(k) = self.list("Use what?", &rows, true).await else { break };
                    if let Some(t) = aim(ITEMS[k].2, &format!("{} for whom?", ITEMS[k].1)).await { self.cmd.set_hidden(true); return Some(Command::Item(ITEMS[k].0, t)); }
                },
                i if i == skills.len() + 2 => break Some(Command::Guard),
                _ => break None,
            }
        };
        self.cmd.set_hidden(true);
        done
    }
    /// How it ended. `tally` is markup, and can be empty.
    pub async fn spoils(&self, title: &str, lines: &[&str], tally: &str, label: &str) {
        self.cmd.set_hidden(true);
        let n = node(&format!("<section class=\"vq-spoils vq-panel\"><h2>{title}</h2>{}{}{}</section>", list("p", lines), if tally.is_empty() { String::new() } else { format!("<div>{tally}</div>") }, button("vq-choice", "pick:0", label)));
        let _ = self.root.append_child(&n);
        focus(&find(&n, "button").unwrap());
        g().ui.announce(&format!("{title}. {}", lines.join(" ")));
        g().ui.picked(&|| ()).await;
        g().sound.sfx(Sfx::Ok);
    }
}
impl Drop for Hud { fn drop(&mut self) { self.root.remove(); } }
