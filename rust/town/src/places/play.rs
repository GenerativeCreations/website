//! What the places' scripts call. These do what the ones in `kit` and `run` do, but every script shares one
//! compiled copy of each, which keeps the game small.
use crate::kit::{self, Look, Voice};
use crate::run::{self, Task};
pub use crate::run::wait;
use crate::scene::{Actor, Part, Word};
use std::pin::Pin;
use std::rc::Rc;

pub type Told<'a, R> = Pin<Box<dyn Future<Output = R> + 'a>>;
pub fn say<'a>(v: &'a Voice, text: &'a str, choices: &'a [&'a str]) -> Told<'a, usize> { Box::pin(kit::say(*v, text, choices)) }
/// Several things said in a row, with nothing to answer.
pub fn tell(v: &'static Voice, lines: &'static [&'static str]) -> Task { Box::pin(async move { for t in lines { say(v, t, &[]).await; } }) }
pub fn wrap(v: &'static Voice, line: &'static str) -> Task { Box::pin(kit::wrap(*v, line)) }
pub fn act(scene: Task) { crate::game::act(scene) }
pub fn frame(l: Look) -> Task { Box::pin(kit::frame(l)) }
pub fn go(i: usize, x: f32, z: f32, speed: f32) -> Task { Box::pin(kit::go(i, x, z, speed)) }
pub fn travel(i: usize, x: f32, z: f32, speed: f32) -> Task { Box::pin(kit::travel(i, x, z, speed)) }
pub fn tween<'a>(secs: f32, step: &'a mut dyn FnMut(f32)) -> Told<'a, ()> { Box::pin(run::tween(secs, step)) }
pub fn who(i: usize, f: &mut dyn FnMut(&mut Actor)) { kit::who(i, f) }
pub fn part(i: usize, f: &mut dyn FnMut(&mut Part)) { kit::part(i, f) }
pub fn word(i: usize, f: &mut dyn FnMut(&mut Word)) { kit::word(i, f) }

/// A scene that can be played any number of times, with its own handle on what it shares, and a number if it needs one.
pub fn scene<T: 'static>(s: &Rc<T>, i: usize, f: fn(Rc<T>, usize) -> Task) -> Box<dyn Fn() -> Task> { let s = s.clone(); Box::new(move || f(s.clone(), i)) }
macro_rules! script {
    ($s:ident, $body:block) => { script!($s, _ = 0, $body) };
    ($s:ident, $i:pat = $n:expr, $body:block) => { $crate::places::play::scene(&$s, $n, |$s, $i| $crate::kit::task(async move $body)) };
}
/// When a spot has nothing to offer.
pub fn spare<T: 'static>(s: &Rc<T>, i: usize, f: fn(&T, usize) -> bool) -> Option<Box<dyn Fn() -> bool>> { let s = s.clone(); Some(Box::new(move || f(&s, i))) }
macro_rules! unless {
    ($s:ident, $e:expr) => { unless!($s, _ = 0, $e) };
    ($s:ident, $i:pat = $n:expr, $e:expr) => { $crate::places::play::spare(&$s, $n, |$s, $i| $e) };
}
pub(crate) use {script, unless};
