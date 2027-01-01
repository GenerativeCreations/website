use super::*;
use crate::mesh::STRIDE;
use crate::shaders::{PROGRAMS, WGSL};
use js_sys::{Array, Object, Promise, Reflect};
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

// The handful of WebGPU calls the game makes. All of them take plain objects.
#[wasm_bindgen]
extern "C" {
    #[derive(Clone)]
    type Obj;
    #[wasm_bindgen(method, js_name = requestAdapter)] fn request_adapter(this: &Obj, o: &JsValue) -> Promise;
    #[wasm_bindgen(method, js_name = requestDevice)] fn request_device(this: &Obj) -> Promise;
    #[wasm_bindgen(method, js_name = getPreferredCanvasFormat)] fn screen_format(this: &Obj) -> JsValue;
    #[wasm_bindgen(method, getter)] fn queue(this: &Obj) -> Obj;
    #[wasm_bindgen(method, getter)] fn lost(this: &Obj) -> Promise;
    #[wasm_bindgen(method, catch)] fn configure(this: &Obj, o: &JsValue) -> Result<(), JsValue>;
    #[wasm_bindgen(method, js_name = createShaderModule)] fn shader_module(this: &Obj, o: &JsValue) -> JsValue;
    #[wasm_bindgen(method, js_name = createRenderPipelineAsync)] fn pipeline(this: &Obj, o: &JsValue) -> Promise;
    #[wasm_bindgen(method, js_name = getBindGroupLayout)] fn layout(this: &Obj, i: u32) -> JsValue;
    #[wasm_bindgen(method, js_name = createBindGroup)] fn bind_group(this: &Obj, o: &JsValue) -> JsValue;
    #[wasm_bindgen(method, js_name = createSampler)] fn sampler(this: &Obj, o: &JsValue) -> JsValue;
    #[wasm_bindgen(method, js_name = createTexture)] fn texture(this: &Obj, o: &JsValue) -> Obj;
    #[wasm_bindgen(method, js_name = createView)] fn view(this: &Obj, o: &JsValue) -> JsValue;
    #[wasm_bindgen(method, js_name = createBuffer)] fn buffer(this: &Obj, o: &JsValue) -> Obj;
    #[wasm_bindgen(method)] fn destroy(this: &Obj);
    #[wasm_bindgen(method, js_name = writeBuffer)] fn write_buffer(this: &Obj, b: &Obj, at: u32, data: &[u8]);
    #[wasm_bindgen(method, js_name = writeTexture)] fn write_texture(this: &Obj, to: &JsValue, data: &[u8], how: &JsValue, size: &JsValue);
    #[wasm_bindgen(method, js_name = copyExternalImageToTexture)] fn copy_image(this: &Obj, from: &JsValue, to: &JsValue, size: &JsValue);
    #[wasm_bindgen(method, js_name = createCommandEncoder)] fn encoder(this: &Obj) -> Obj;
    #[wasm_bindgen(method, js_name = beginRenderPass)] fn begin_pass(this: &Obj, o: &JsValue) -> Obj;
    #[wasm_bindgen(method, js_name = setPipeline)] fn set_pipeline(this: &Obj, p: &Obj);
    #[wasm_bindgen(method, js_name = setBindGroup)] fn set_bind_group(this: &Obj, i: u32, g: &JsValue);
    #[wasm_bindgen(method, js_name = setVertexBuffer)] fn set_vertices(this: &Obj, i: u32, b: &Obj);
    #[wasm_bindgen(method, js_name = draw)] fn draw_vertices(this: &Obj, n: u32);
    #[wasm_bindgen(method, js_name = end)] fn end_pass(this: &Obj);
    #[wasm_bindgen(method)] fn finish(this: &Obj) -> JsValue;
    #[wasm_bindgen(method, js_name = onSubmittedWorkDone)] fn work_done(this: &Obj) -> Promise;
    #[wasm_bindgen(method)] fn submit(this: &Obj, list: &Array);
    #[wasm_bindgen(method, js_name = getCurrentTexture)] fn current(this: &Obj) -> Obj;
}
fn obj(pairs: &[(&str, JsValue)]) -> JsValue {
    let o = Object::new();
    for (k, v) in pairs { let _ = Reflect::set(&o, &JsValue::from_str(k), v); }
    o.into()
}
fn json(s: &str) -> JsValue { js_sys::JSON::parse(s).unwrap_or_default() }
fn list(v: impl IntoIterator<Item = JsValue>) -> JsValue { v.into_iter().collect::<Array>().into() }

struct Image { tex: Obj, view: JsValue }
struct Data { buf: Obj, room: usize }

pub struct Web {
    device: Obj, queue: Obj, screen: Obj,
    pipelines: Vec<(Obj, JsValue)>,
    samplers: Vec<JsValue>,
    images: Vec<Option<Image>>,
    data: Vec<Option<Data>>,
    slots: [usize; 10],
    /// Bind groups already made, by program and what was in its slots.
    groups: Vec<(usize, [usize; 10], JsValue)>,
    encoder: Option<Obj>, pass: Option<Obj>,
    gone: Rc<Cell<bool>>,
    samples: u32,
}

impl Web {
    pub async fn open(c: &HtmlCanvasElement, smooth: bool) -> Result<Web, JsValue> {
        let nav: JsValue = web_sys::window().unwrap().navigator().into();
        let gpu = Reflect::get(&nav, &"gpu".into())?;
        if gpu.is_falsy() { return Err(gpu); }
        let gpu: Obj = gpu.unchecked_into();
        let adapter = JsFuture::from(gpu.request_adapter(&json(r#"{"powerPreference":"high-performance"}"#))).await?;
        if adapter.is_falsy() { return Err(adapter); }
        let device: Obj = JsFuture::from(adapter.unchecked_into::<Obj>().request_device()).await?.unchecked_into();
        let screen: Obj = c.get_context("webgpu")?.ok_or(JsValue::NULL)?.unchecked_into();
        let format = gpu.screen_format();
        screen.configure(&obj(&[("device", device.clone().into()), ("format", format.clone()), ("alphaMode", "opaque".into())]))?;
        let samples = if smooth { 4 } else { 1 };
        let module = device.shader_module(&obj(&[("code", WGSL.into())]));
        let making: Vec<Promise> = PROGRAMS.iter().enumerate().map(|(i, p)| {
            let is = |q: Prog| i == q as usize;
            let mut o = vec![("layout", "auto".into())];
            let solid = is(Prog::Shadow) || is(Prog::World) || is(Prog::Soft);
            let corners = json(&format!(r#"[{{"arrayStride":{STRIDE},"attributes":[{{"shaderLocation":0,"offset":0,"format":"float32x3"}},{{"shaderLocation":1,"offset":12,"format":"snorm8x4"}},{{"shaderLocation":2,"offset":16,"format":"float32x2"}},{{"shaderLocation":3,"offset":24,"format":"unorm8x4"}},{{"shaderLocation":4,"offset":28,"format":"uint8x4"}}]}}]"#));
            o.push(("vertex", obj(&[("module", module.clone()), ("entryPoint", p.vs.into()), ("buffers", if solid { corners } else { list([]) })])));
            let out = if is(Prog::Shadow) { vec![] } else {
                let mut t = vec![("format", if is(Prog::Final) { format.clone() } else { "rgba8unorm".into() })];
                if is(Prog::Soft) { t.push(("blend", json(r#"{"color":{"srcFactor":"one","dstFactor":"one-minus-src-alpha"},"alpha":{"srcFactor":"zero","dstFactor":"one-minus-src-alpha"}}"#))); }
                vec![obj(&t)]
            };
            o.push(("fragment", obj(&[("module", module.clone()), ("entryPoint", p.fs.into()), ("targets", list(out))])));
            if !is(Prog::Blur) && !is(Prog::Final) {
                let write = !is(Prog::Sky) && !is(Prog::Soft);
                let f = if is(Prog::Shadow) { "depth32float" } else { "depth24plus" };
                o.push(("depthStencil", json(&format!(r#"{{"format":"{f}","depthWriteEnabled":{write},"depthCompare":"less-equal"}}"#))));
                if !is(Prog::Shadow) { o.push(("multisample", json(&format!(r#"{{"count":{samples}}}"#)))); }
            }
            device.pipeline(&obj(&o))
        }).collect();
        let mut pipelines = vec![];
        for p in making {
            let p: Obj = JsFuture::from(p).await?.unchecked_into();
            let l = p.layout(0);
            pipelines.push((p, l));
        }
        let samplers = [
            r#"{"addressModeU":"repeat","addressModeV":"repeat","minFilter":"linear","mipmapFilter":"linear"}"#, "{}",
            r#"{"magFilter":"linear","minFilter":"linear"}"#, r#"{"magFilter":"linear","minFilter":"linear","compare":"less-equal"}"#,
        ].map(|s| device.sampler(&json(s))).into();
        let gone = Rc::new(Cell::new(false));
        let (flag, lost) = (gone.clone(), device.lost());
        wasm_bindgen_futures::spawn_local(async move { let _ = JsFuture::from(lost).await; flag.set(true); });
        // A call the browser turns down draws nothing and says nothing, so treat that as losing the card too.
        let flag = gone.clone();
        crate::page::on(device.unchecked_ref(), "uncapturederror", move |e: web_sys::Event| { crate::page::warn(&crate::page::get(&crate::page::get(&e, "error"), "message").as_string().unwrap_or_default()); flag.set(true); });
        Ok(Web { queue: device.queue(), device, screen, pipelines, samplers, images: vec![], data: vec![], slots: [0; 10], groups: vec![], encoder: None, pass: None, gone, samples })
    }
    fn image(&self, t: Tex) -> &Image { self.images[t].as_ref().unwrap() }
    fn encoder(&mut self) -> Obj {
        let d = &self.device;
        self.encoder.get_or_insert_with(|| d.encoder()).clone()
    }
}
fn room<T>(v: &mut Vec<Option<T>>, id: usize) -> &mut Option<T> {
    while v.len() <= id { v.push(None); }
    &mut v[id]
}

impl Card for Web {
    fn texture(&mut self, id: Tex, kind: Kind, w: u32, h: u32) {
        if let Some(old) = room(&mut self.images, id).take() {
            old.tex.destroy();
            self.groups.clear();
        }
        // usage: 2 copy to, 4 read in shaders, 16 draw into
        let (format, usage, layers, mips, samples) = match kind {
            Kind::Art { layers, mips } => ("rgba8unorm-srgb", 6, layers, mips, 1),
            Kind::Words => ("rgba8unorm", 22, 1, 1, 1),
            Kind::Picture => ("rgba8unorm", 20, 1, 1, 1),
            Kind::Smooth => ("rgba8unorm", 16, 1, 1, self.samples),
            Kind::Depth => ("depth24plus", 16, 1, 1, self.samples),
            Kind::Shade => ("depth32float", 20, 1, 1, 1),
        };
        let tex = self.device.texture(&json(&format!(r#"{{"size":[{w},{h},{layers}],"format":"{format}","usage":{usage},"mipLevelCount":{mips},"sampleCount":{samples}}}"#)));
        let view = tex.view(&json(if layers > 1 { r#"{"dimension":"2d-array"}"# } else { "{}" }));
        self.images[id] = Some(Image { tex, view });
    }
    fn paint(&self, t: Tex, layer: u32, mip: u32, x: u32, y: u32, w: u32, h: u32, data: &[u8]) {
        let to = obj(&[("texture", self.image(t).tex.clone().into()), ("mipLevel", mip.into()), ("origin", list([x.into(), y.into(), layer.into()]))]);
        self.queue.write_texture(&to, data, &obj(&[("bytesPerRow", (w * 4).into())]), &list([w.into(), h.into()]));
    }
    fn from_canvas(&self, t: Tex, c: &HtmlCanvasElement, x: u32, y: u32) {
        let to = obj(&[("texture", self.image(t).tex.clone().into()), ("premultipliedAlpha", true.into()), ("origin", list([x.into(), y.into()]).into())]);
        self.queue.copy_image(&obj(&[("source", c.clone().into())]), &to, &list([c.width().into(), c.height().into()]));
    }
    fn buffer(&mut self, id: Buf, uniform: bool, bytes: &[u8]) {
        if bytes.is_empty() { return; }
        let d = room(&mut self.data, id);
        if d.as_ref().is_none_or(|d| d.room < bytes.len()) {
            if let Some(old) = d.take() { old.buf.destroy(); self.groups.clear(); }
            let usage = if uniform { 72 } else { 40 };
            *d = Some(Data { buf: self.device.buffer(&obj(&[("size", bytes.len().into()), ("usage", usage.into())])), room: bytes.len() });
        }
        self.queue.write_buffer(&d.as_ref().unwrap().buf, 0, bytes);
    }
    fn bind(&mut self, s: Slot, id: usize) { self.slots[s as usize] = id; }
    fn begin(&mut self, t: Option<Target>, _w: u32, _h: u32) {
        let enc = self.encoder();
        let color = |view: JsValue, into: Option<JsValue>, keep: bool| {
            let mut o = vec![("view", view), ("loadOp", "clear".into()), ("storeOp", if keep { "store" } else { "discard" }.into())];
            if let Some(v) = into { o.push(("resolveTarget", v)); }
            obj(&o)
        };
        let mut o = vec![];
        match t {
            None => o.push(("colorAttachments", list([color(self.screen.current().view(&JsValue::UNDEFINED), None, true)]))),
            Some(t) => {
                let into = t.resolve.map(|r| self.image(r).view.clone());
                let keep = into.is_none();
                o.push(("colorAttachments", list(t.color.map(|c| color(self.image(c).view.clone(), into, keep)))));
                if let Some(d) = t.depth {
                    let keep = if t.color.is_none() { "store" } else { "discard" };
                    o.push(("depthStencilAttachment", obj(&[("view", self.image(d).view.clone()), ("depthClearValue", 1.0.into()), ("depthLoadOp", "clear".into()), ("depthStoreOp", keep.into())])));
                }
            }
        }
        self.pass = Some(enc.begin_pass(&obj(&o)));
    }
    fn draw(&mut self, p: Prog, vertices: Option<Buf>, count: u32) {
        let Some(pass) = self.pass.clone().filter(|_| count > 0) else { return };
        let (n, slots) = (p as usize, PROGRAMS[p as usize].slots);
        let same = |have: &[usize; 10]| slots.iter().filter(|s| **s < 10).all(|s| have[*s as usize] == self.slots[*s as usize]);
        let found = self.groups.iter().position(|g| g.0 == n && same(&g.1));
        let at = found.unwrap_or_else(|| {
            let entries = list(slots.iter().map(|&s| {
                let what = match s {
                    0..3 => obj(&[("buffer", self.data[self.slots[s as usize]].as_ref().unwrap().buf.clone().into())]),
                    3..10 => self.image(self.slots[s as usize]).view.clone(),
                    _ => self.samplers[s as usize - 10].clone(),
                };
                obj(&[("binding", s.into()), ("resource", what)])
            }));
            let g = self.device.bind_group(&obj(&[("layout", self.pipelines[n].1.clone()), ("entries", entries)]));
            self.groups.push((n, self.slots, g));
            self.groups.len() - 1
        });
        pass.set_pipeline(&self.pipelines[n].0);
        pass.set_bind_group(0, &self.groups[at].2);
        if let Some(b) = vertices { pass.set_vertices(0, &self.data[b].as_ref().unwrap().buf); }
        pass.draw_vertices(count);
    }
    fn end(&mut self) { if let Some(p) = self.pass.take() { p.end_pass(); } }
    fn show(&mut self) { if let Some(e) = self.encoder.take() { self.queue.submit(&Array::of1(&e.finish())); } }
    fn lost(&self) -> bool { self.gone.get() }
    fn check(&self) {
        let (flag, done) = (self.gone.clone(), self.queue.work_done());
        wasm_bindgen_futures::spawn_local(async move { if crate::page::within(4.0, JsFuture::from(done)).await.is_none() { flag.set(true); } });
    }
    fn webgpu(&self) -> bool { true }
}
