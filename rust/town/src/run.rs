//! Scenes are ordinary async code, moved along once a frame on the game's own clock.
use std::cell::{Cell, RefCell};
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

pub type Task = Pin<Box<dyn Future<Output = ()>>>;
thread_local! {
    /// The flag marks work that belongs to the place being visited, and stops when you leave.
    static TASKS: RefCell<Vec<(bool, Task)>> = const { RefCell::new(vec![]) };
    static LEFT: Cell<bool> = const { Cell::new(false) };
    static DT: Cell<f32> = const { Cell::new(0.0) };
}
/// Runs until it is done.
pub fn spawn(f: impl Future<Output = ()> + 'static) { TASKS.with_borrow_mut(|t| t.push((false, Box::pin(f)))) }
/// Runs until it is done or the visitor leaves this place.
pub fn spawn_here(f: impl Future<Output = ()> + 'static) { TASKS.with_borrow_mut(|t| t.push((true, Box::pin(f)))) }
pub fn end_visit() {
    LEFT.set(true);
    let gone = TASKS.with_borrow_mut(|t| { let (gone, keep) = std::mem::take(t).into_iter().partition(|t| t.0); *t = keep; gone });
    drop::<Vec<_>>(gone);
}
pub fn end_all() { LEFT.set(true); drop(TASKS.take()); }

pub fn step(dt: f32) {
    DT.set(dt);
    LEFT.set(false);
    let mut cx = Context::from_waker(Waker::noop());
    let mut list = TASKS.take();
    list.retain_mut(|(here, t)| !(*here && LEFT.get()) && t.as_mut().poll(&mut cx).is_pending());
    TASKS.with_borrow_mut(|t| { list.append(t); *t = list; });
}
/// Seconds since the last frame.
pub fn dt() -> f32 { DT.get() }
pub async fn next() {
    let mut waited = false;
    poll_fn(|_| if std::mem::replace(&mut waited, true) { Poll::Ready(()) } else { Poll::Pending }).await
}
pub async fn until(ready: impl Fn() -> bool) { while !ready() { next().await } }
/// Calls `step` every frame with how far along it is, 0 to 1.
pub async fn tween(secs: f32, mut step: impl FnMut(f32)) {
    let mut t = 0.0;
    while t < secs {
        next().await;
        t += DT.get();
        step((t / secs).min(1.0));
    }
}
pub async fn wait(secs: f32) { tween(secs, |_| ()).await }
pub async fn both(a: impl Future<Output = ()>, b: impl Future<Output = ()>) {
    let (mut a, mut b) = (pin!(a), pin!(b));
    let (mut x, mut y) = (false, false);
    poll_fn(|cx| {
        x = x || a.as_mut().poll(cx).is_ready();
        y = y || b.as_mut().poll(cx).is_ready();
        if x && y { Poll::Ready(()) } else { Poll::Pending }
    }).await
}
pub async fn all(mut list: Vec<Task>) {
    poll_fn(|cx| { list.retain_mut(|t| t.as_mut().poll(cx).is_pending()); if list.is_empty() { Poll::Ready(()) } else { Poll::Pending } }).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    #[test]
    fn leaving_a_place_stops_only_its_own_work() {
        let n = Rc::new(Cell::new((0, 0)));
        let (a, b) = (n.clone(), n.clone());
        spawn(async move { wait(1.0).await; a.set((1, a.get().1)) });
        spawn_here(async move { wait(1.0).await; b.set((b.get().0, 1)) });
        step(0.5); step(0.5);
        end_visit();
        step(0.5); step(0.5);
        assert_eq!(n.get(), (1, 0));
    }
}
