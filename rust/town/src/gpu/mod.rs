//! The thinnest possible layer over the graphics card, with WebGPU and WebGL2 behind one face.
//! Everything is a number: textures and buffers are made once and bound to the slots in town.wgsl.
mod gl;
mod web;
use crate::shaders::Prog;
use web_sys::HtmlCanvasElement;

pub type Tex = usize;
pub type Buf = usize;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// Painted colours: sRGB, uploaded by us. Layers and mip levels.
    Art { layers: u32, mips: u32 },
    /// Filled from a canvas.
    Words,
    /// Something to draw into and read back.
    Picture,
    /// Smooth edges: drawn into, then resolved into a picture.
    Smooth,
    Depth,
    /// Depth that shaders can compare against.
    Shade,
}
/// Slots 0 to 9 of town.wgsl, in order.
#[derive(Clone, Copy)]
#[repr(usize)]
pub enum Slot { Globals, Parts, Post, Tiles, Sprites, Words, Shade, PicA, PicB, PicC }

pub struct Target { pub color: Option<Tex>, pub resolve: Option<Tex>, pub depth: Option<Tex> }

pub trait Card {
    fn texture(&mut self, id: Tex, kind: Kind, w: u32, h: u32);
    fn paint(&self, t: Tex, layer: u32, mip: u32, x: u32, y: u32, w: u32, h: u32, data: &[u8]);
    /// Copies a whole canvas to (x, y) on the texture.
    fn from_canvas(&self, t: Tex, c: &HtmlCanvasElement, x: u32, y: u32);
    fn buffer(&mut self, id: Buf, uniform: bool, data: &[u8]);
    fn bind(&mut self, s: Slot, id: usize);
    /// `None` draws to the screen.
    fn begin(&mut self, t: Option<Target>, w: u32, h: u32);
    fn draw(&mut self, p: Prog, vertices: Option<Buf>, count: u32);
    fn end(&mut self);
    fn show(&mut self);
    fn lost(&self) -> bool;
    /// Call after the first frame: makes sure the card really finishes it, or gives it up as lost.
    fn check(&self) {}
    fn webgpu(&self) -> bool;
}

/// Try WebGPU, then WebGL2. `None` if this browser can do neither.
/// `fresh` makes a new canvas: one that has been tried with WebGPU can't be reused for WebGL.
pub async fn open(fresh: impl Fn() -> HtmlCanvasElement, smooth: bool, force_gl: bool) -> Option<(HtmlCanvasElement, Box<dyn Card>)> {
    if !force_gl {
        let c = fresh();
        match crate::page::within(4.0, web::Web::open(&c, smooth)).await {
            Some(Ok(card)) => return Some((c, Box::new(card))),
            _ => c.remove(),
        }
    }
    let c = fresh();
    match gl::Gl::open(&c, smooth).await {
        Some(card) => Some((c, Box::new(card))),
        None => { c.remove(); None }
    }
}
