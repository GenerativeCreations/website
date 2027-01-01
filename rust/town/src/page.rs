//! Talking to the browser page.
use js_sys::Promise;
use std::task::Poll;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Document, HtmlElement, Window};

pub fn window() -> Window { web_sys::window().unwrap() }
pub fn document() -> Document { window().document().unwrap() }
pub fn warn(s: &str) { web_sys::console::warn_1(&s.into()) }
/// Seconds since the page opened.
pub fn now() -> f64 { window().performance().map_or(0.0, |p| p.now() / 1000.0) }
pub async fn next_frame() {
    let _ = JsFuture::from(Promise::new(&mut |done, _| { let _ = window().request_animation_frame(&done); })).await;
}
/// `None` if it isn't done in time. Some browsers never answer.
pub async fn within<T>(secs: f32, work: impl Future<Output = T>) -> Option<T> {
    let mut work = std::pin::pin!(work);
    let mut late = std::pin::pin!(JsFuture::from(Promise::new(&mut |done, _| { let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&done, (secs * 1000.0) as i32); })));
    std::future::poll_fn(|cx| {
        if let Poll::Ready(v) = work.as_mut().poll(cx) { return Poll::Ready(Some(v)); }
        late.as_mut().poll(cx).map(|_| None)
    }).await
}
pub fn matches(query: &str) -> bool { window().match_media(query).ok().flatten().is_some_and(|m| m.matches()) }
pub fn make<T: JsCast>(tag: &str) -> T { document().create_element(tag).unwrap().unchecked_into() }
pub fn by_id(id: &str) -> Option<HtmlElement> { document().get_element_by_id(id)?.dyn_into().ok() }
pub fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }
/// One element from markup. Anything that isn't ours goes through `esc` first.
pub fn node(html: &str) -> HtmlElement {
    let t: HtmlElement = make("div");
    t.set_inner_html(html);
    let n = t.first_element_child().unwrap();
    n.remove();
    n.unchecked_into()
}
pub fn find(e: &web_sys::Element, css: &str) -> Option<HtmlElement> { e.query_selector(css).ok().flatten().map(|e| e.unchecked_into()) }
pub fn find_all(e: &web_sys::Element, css: &str) -> Vec<HtmlElement> {
    e.query_selector_all(css).map_or(vec![], |l| (0..l.length()).filter_map(|i| l.item(i)).map(|n| n.unchecked_into()).collect())
}
pub fn focus(e: &HtmlElement) {
    let o = web_sys::FocusOptions::new();
    o.set_prevent_scroll(true);
    let _ = e.focus_with_options(&o);
}
/// The element with keyboard focus, if it has `class`.
pub fn focused(class: &str) -> Option<HtmlElement> { document().active_element().filter(|e| e.class_list().contains(class)).map(|e| e.unchecked_into()) }
/// Listens for as long as the page is open.
pub fn on<E: JsCast + 'static>(target: &web_sys::EventTarget, name: &str, f: impl Fn(E) + 'static) {
    let c = Closure::<dyn Fn(web_sys::Event)>::new(move |e: web_sys::Event| f(e.unchecked_into()));
    let o = web_sys::AddEventListenerOptions::new();
    o.set_passive(false);
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(name, c.as_ref().unchecked_ref(), &o);
    c.forget();
}
pub fn saved(key: &str) -> Option<String> { window().local_storage().ok().flatten()?.get_item(key).ok().flatten() }
/// Private browsing may refuse; the town just forgets you.
pub fn save(key: &str, v: &str) { if let Ok(Some(s)) = window().local_storage() { let _ = s.set_item(key, v); } }

pub fn get(v: &JsValue, key: &str) -> JsValue { js_sys::Reflect::get(v, &key.into()).unwrap_or(JsValue::UNDEFINED) }
/// Calls a function the page gave us. None if it isn't there or fails.
pub fn call(of: &JsValue, name: &str, args: &[JsValue]) -> Option<JsValue> {
    let f: js_sys::Function = get(of, name).dyn_into().ok()?;
    f.apply(of, &args.iter().collect::<js_sys::Array>()).inspect_err(|e| web_sys::console::error_1(e)).ok()
}
/// Calls an async function the page gave us. None if it isn't there or fails.
pub async fn ask(of: &JsValue, name: &str, args: &[&str]) -> Option<JsValue> {
    let f: js_sys::Function = get(of, name).dyn_into().ok()?;
    let p = f.apply(of, &args.iter().map(|a| JsValue::from_str(a)).collect::<js_sys::Array>()).ok()?;
    JsFuture::from(js_sys::Promise::resolve(&p)).await.ok()
}
