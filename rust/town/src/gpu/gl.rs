use super::*;
use crate::mesh::STRIDE;
use crate::shaders::PROGRAMS;
use wasm_bindgen::JsCast;
use web_sys::{WebGl2RenderingContext as G, WebGlBuffer, WebGlFramebuffer, WebGlProgram, WebGlRenderbuffer, WebGlSampler, WebGlTexture, WebGlVertexArrayObject};

struct Image { tex: Option<WebGlTexture>, ms: Option<WebGlRenderbuffer>, target: u32, w: u32, h: u32 }
struct Data { buf: WebGlBuffer, vao: Option<WebGlVertexArrayObject>, room: usize }
struct Drawing { t: Option<Target>, smooth: Option<WebGlFramebuffer> }

pub struct Gl {
    g: G,
    programs: Vec<WebGlProgram>,
    samplers: [WebGlSampler; 4],
    images: Vec<Option<Image>>,
    data: Vec<Option<Data>>,
    frames: Vec<(Option<Tex>, Option<Tex>, WebGlFramebuffer)>,
    slots: [usize; 10],
    now: Option<Drawing>,
    samples: i32,
}

impl Gl {
    pub async fn open(c: &HtmlCanvasElement, smooth: bool) -> Option<Gl> {
        let o = js_sys::JSON::parse(r#"{"alpha":false,"antialias":false,"depth":false,"powerPreference":"high-performance"}"#).ok()?;
        let g: G = c.get_context_with_context_options("webgl2", &o).ok()??.dyn_into().ok()?;
        // Start every program first and check on them later, so the driver can work on all of them at once.
        let later = g.get_extension("KHR_parallel_shader_compile").ok().flatten().is_some();
        let mut programs = vec![];
        for p in &PROGRAMS {
            let prog = g.create_program()?;
            for (kind, src) in [(G::VERTEX_SHADER, p.vs_glsl), (G::FRAGMENT_SHADER, p.fs_glsl)] {
                let s = g.create_shader(kind)?;
                g.shader_source(&s, src);
                g.compile_shader(&s);
                g.attach_shader(&prog, &s);
            }
            g.link_program(&prog);
            programs.push(prog);
        }
        for (prog, p) in programs.iter().zip(&PROGRAMS) {
            if later { while !g.get_program_parameter(prog, 0x91B1).is_truthy() && !g.is_context_lost() { crate::page::next_frame().await; } }
            if !g.get_program_parameter(prog, G::LINK_STATUS).is_truthy() {
                crate::page::warn(&format!("{}: {}", p.fs, g.get_program_info_log(prog).unwrap_or_default()));
                return None;
            }
            g.use_program(Some(prog));
            for (slot, name) in p.blocks {
                let i = g.get_uniform_block_index(prog, name);
                if i != G::INVALID_INDEX { g.uniform_block_binding(prog, i, *slot); }
            }
            for (unit, (_, _, name)) in p.pics.iter().enumerate() { g.uniform1i(g.get_uniform_location(prog, name).as_ref(), unit as i32); }
        }
        let sampler = |wrap: u32, mag: u32, min: u32| {
            let s = g.create_sampler()?;
            for (k, v) in [(G::TEXTURE_WRAP_S, wrap), (G::TEXTURE_WRAP_T, wrap), (G::TEXTURE_MAG_FILTER, mag), (G::TEXTURE_MIN_FILTER, min)] { g.sampler_parameteri(&s, k, v as i32); }
            Some(s)
        };
        let samplers = [
            sampler(G::REPEAT, G::NEAREST, G::LINEAR_MIPMAP_LINEAR)?, sampler(G::CLAMP_TO_EDGE, G::NEAREST, G::NEAREST)?,
            sampler(G::CLAMP_TO_EDGE, G::LINEAR, G::LINEAR)?, sampler(G::CLAMP_TO_EDGE, G::LINEAR, G::LINEAR)?,
        ];
        g.sampler_parameteri(&samplers[3], G::TEXTURE_COMPARE_MODE, G::COMPARE_REF_TO_TEXTURE as i32);
        g.sampler_parameteri(&samplers[3], G::TEXTURE_COMPARE_FUNC, G::LEQUAL as i32);
        let samples = if smooth { 4 } else { 1 };
        Some(Gl { g, programs, samplers, images: vec![], data: vec![], frames: vec![], slots: [0; 10], now: None, samples })
    }
    fn image(&self, t: Tex) -> &Image { self.images[t].as_ref().unwrap() }
    fn frame(&mut self, color: Option<Tex>, depth: Option<Tex>) -> WebGlFramebuffer {
        if let Some(f) = self.frames.iter().find(|f| f.0 == color && f.1 == depth) { return f.2.clone(); }
        let f = self.g.create_framebuffer().unwrap();
        self.g.bind_framebuffer(G::FRAMEBUFFER, Some(&f));
        for (t, at) in [(color, G::COLOR_ATTACHMENT0), (depth, G::DEPTH_ATTACHMENT)] {
            let Some(t) = t else { continue };
            let i = self.image(t);
            if i.ms.is_some() { self.g.framebuffer_renderbuffer(G::FRAMEBUFFER, at, G::RENDERBUFFER, i.ms.as_ref()); }
            else { self.g.framebuffer_texture_2d(G::FRAMEBUFFER, at, G::TEXTURE_2D, i.tex.as_ref(), 0); }
        }
        self.frames.push((color, depth, f.clone()));
        f
    }
}
fn room<T>(v: &mut Vec<Option<T>>, id: usize) -> &mut Option<T> {
    while v.len() <= id { v.push(None); }
    &mut v[id]
}

impl Card for Gl {
    fn texture(&mut self, id: Tex, kind: Kind, w: u32, h: u32) {
        let g = &self.g;
        if let Some(old) = room(&mut self.images, id).take() {
            g.delete_texture(old.tex.as_ref());
            g.delete_renderbuffer(old.ms.as_ref());
            self.frames.retain(|f| {
                let stale = f.0 == Some(id) || f.1 == Some(id);
                if stale { g.delete_framebuffer(Some(&f.2)); }
                !stale
            });
        }
        let (iw, ih) = (w as i32, h as i32);
        let mut im = Image { tex: None, ms: None, target: G::TEXTURE_2D, w, h };
        if matches!(kind, Kind::Smooth | Kind::Depth) {
            im.ms = g.create_renderbuffer();
            g.bind_renderbuffer(G::RENDERBUFFER, im.ms.as_ref());
            let f = if kind == Kind::Depth { G::DEPTH_COMPONENT24 } else { G::RGBA8 };
            g.renderbuffer_storage_multisample(G::RENDERBUFFER, if self.samples > 1 { self.samples } else { 0 }, f, iw, ih);
        } else {
            im.tex = g.create_texture();
            if let Kind::Art { layers, .. } = kind && layers > 1 { im.target = G::TEXTURE_2D_ARRAY; }
            g.bind_texture(im.target, im.tex.as_ref());
            match kind {
                Kind::Art { layers, mips } if layers > 1 => g.tex_storage_3d(im.target, mips as i32, G::SRGB8_ALPHA8, iw, ih, layers as i32),
                Kind::Art { mips, .. } => g.tex_storage_2d(im.target, mips as i32, G::SRGB8_ALPHA8, iw, ih),
                Kind::Shade => g.tex_storage_2d(im.target, 1, G::DEPTH_COMPONENT24, iw, ih),
                _ => g.tex_storage_2d(im.target, 1, G::RGBA8, iw, ih),
            }
        }
        self.images[id] = Some(im);
    }
    fn paint(&self, t: Tex, layer: u32, mip: u32, x: u32, y: u32, w: u32, h: u32, data: &[u8]) {
        let (g, im) = (&self.g, self.image(t));
        let [mip, x, y, w, h, layer] = [mip, x, y, w, h, layer].map(|v| v as i32);
        g.pixel_storei(G::UNPACK_PREMULTIPLY_ALPHA_WEBGL, 0);
        g.bind_texture(im.target, im.tex.as_ref());
        let _ = if im.target == G::TEXTURE_2D { g.tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_u8_array(im.target, mip, x, y, w, h, G::RGBA, G::UNSIGNED_BYTE, Some(data)) }
            else { g.tex_sub_image_3d_with_opt_u8_array(im.target, mip, x, y, layer, w, h, 1, G::RGBA, G::UNSIGNED_BYTE, Some(data)) };
    }
    fn from_canvas(&self, t: Tex, c: &HtmlCanvasElement, x: u32, y: u32) {
        let g = &self.g;
        g.pixel_storei(G::UNPACK_PREMULTIPLY_ALPHA_WEBGL, 1);
        g.bind_texture(G::TEXTURE_2D, self.image(t).tex.as_ref());
        let _ = g.tex_sub_image_2d_with_u32_and_u32_and_html_canvas_element(G::TEXTURE_2D, 0, x as i32, y as i32, G::RGBA, G::UNSIGNED_BYTE, c);
    }
    fn buffer(&mut self, id: Buf, uniform: bool, bytes: &[u8]) {
        let g = &self.g;
        let kind = if uniform { G::UNIFORM_BUFFER } else { G::ARRAY_BUFFER };
        let d = room(&mut self.data, id);
        if d.is_none() {
            let buf = g.create_buffer().unwrap();
            let vao = if uniform { None } else { g.create_vertex_array() };
            if vao.is_some() {
                g.bind_vertex_array(vao.as_ref());
                g.bind_buffer(kind, Some(&buf));
                let s = STRIDE as i32;
                g.vertex_attrib_pointer_with_i32(0, 3, G::FLOAT, false, s, 0);
                g.vertex_attrib_pointer_with_i32(1, 4, G::BYTE, true, s, 12);
                g.vertex_attrib_pointer_with_i32(2, 2, G::FLOAT, false, s, 16);
                g.vertex_attrib_pointer_with_i32(3, 4, G::UNSIGNED_BYTE, true, s, 24);
                g.vertex_attrib_i_pointer_with_i32(4, 4, G::UNSIGNED_BYTE, s, 28);
                for i in 0..5 { g.enable_vertex_attrib_array(i); }
                g.bind_vertex_array(None);
            }
            *d = Some(Data { buf, vao, room: 0 });
        }
        let d = d.as_mut().unwrap();
        g.bind_buffer(kind, Some(&d.buf));
        if bytes.len() > d.room {
            g.buffer_data_with_u8_array(kind, bytes, G::DYNAMIC_DRAW);
            d.room = bytes.len();
        } else { g.buffer_sub_data_with_i32_and_u8_array(kind, 0, bytes); }
    }
    fn bind(&mut self, s: Slot, id: usize) { self.slots[s as usize] = id; }
    fn begin(&mut self, t: Option<Target>, w: u32, h: u32) {
        let (mut color, mut depth, mut smooth) = (true, false, None);
        if let Some(t) = &t {
            let f = self.frame(t.color, t.depth);
            self.g.bind_framebuffer(G::FRAMEBUFFER, Some(&f));
            (color, depth) = (t.color.is_some(), t.depth.is_some());
            smooth = Some(f);
        } else { self.g.bind_framebuffer(G::FRAMEBUFFER, None); }
        let g = &self.g;
        g.viewport(0, 0, w as i32, h as i32);
        if !color { g.draw_buffers(&js_sys::Array::of1(&G::NONE.into())); }
        if depth {
            g.depth_mask(true);
            g.clear_depth(1.0);
            g.clear(G::DEPTH_BUFFER_BIT);
        }
        self.now = Some(Drawing { t, smooth });
    }
    fn draw(&mut self, p: Prog, vertices: Option<Buf>, count: u32) {
        if count == 0 { return; }
        let g = &self.g;
        let info = &PROGRAMS[p as usize];
        g.use_program(Some(&self.programs[p as usize]));
        for slot in info.slots.iter().filter(|s| **s < 3) {
            g.bind_buffer_base(G::UNIFORM_BUFFER, *slot, self.data[self.slots[*slot as usize]].as_ref().map(|d| &d.buf));
        }
        for (unit, (slot, sampler, _)) in info.pics.iter().enumerate() {
            let im = self.image(self.slots[*slot as usize]);
            g.active_texture(G::TEXTURE0 + unit as u32);
            g.bind_texture(im.target, im.tex.as_ref());
            g.bind_sampler(unit as u32, Some(&self.samplers[(*sampler - 10) as usize]));
        }
        g.active_texture(G::TEXTURE0);
        if matches!(p, Prog::Blur | Prog::Final) { g.disable(G::DEPTH_TEST) } else { g.enable(G::DEPTH_TEST) }
        g.depth_func(G::LEQUAL);
        g.depth_mask(matches!(p, Prog::Shadow | Prog::World | Prog::Sea));
        if p == Prog::Soft {
            g.enable(G::BLEND);
            g.blend_func_separate(G::ONE, G::ONE_MINUS_SRC_ALPHA, G::ZERO, G::ONE_MINUS_SRC_ALPHA); // alpha says how much a pixel blooms
        } else { g.disable(G::BLEND) }
        g.bind_vertex_array(vertices.and_then(|b| self.data[b].as_ref()).and_then(|d| d.vao.as_ref()));
        g.draw_arrays(G::TRIANGLES, 0, count as i32);
        g.bind_vertex_array(None);
    }
    fn end(&mut self) {
        let Some(Drawing { t: Some(Target { color: Some(_), resolve: Some(to), .. }), smooth }) = self.now.take() else { return };
        let into = self.frame(Some(to), None);
        let (w, h) = { let i = self.image(to); (i.w as i32, i.h as i32) };
        self.g.bind_framebuffer(G::READ_FRAMEBUFFER, smooth.as_ref());
        self.g.bind_framebuffer(G::DRAW_FRAMEBUFFER, Some(&into));
        self.g.blit_framebuffer(0, 0, w, h, 0, 0, w, h, G::COLOR_BUFFER_BIT, G::NEAREST);
    }
    fn show(&mut self) {}
    fn lost(&self) -> bool { self.g.is_context_lost() }
    fn webgpu(&self) -> bool { false }
}
