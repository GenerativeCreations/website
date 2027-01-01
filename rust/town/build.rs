//! Checks the shaders and writes them out twice: WGSL for WebGPU, GLSL for WebGL.
//! All of it happens here, so the download carries no shader compiler.
use naga::{AddressSpace, ShaderStage, back::glsl, proc::BoundsCheckPolicies, valid};
use std::{collections::BTreeSet, env, fmt::Write, fs, path::Path};

const PROGRAMS: [(&str, &str, &str); 7] = [
    ("Shadow", "shadow_vs", "shadow_fs"), ("World", "world_vs", "world_fs"), ("Sky", "sky_vs", "sky_fs"), ("Sea", "sea_vs", "sea_fs"),
    ("Soft", "soft_vs", "soft_fs"), ("Blur", "pic_vs", "blur_fs"), ("Final", "pic_vs", "final_fs"),
];

/// `#rrggbb` becomes a linear-light vec3f.
fn colours(src: &str) -> String {
    let mut out = String::new();
    let mut rest = src;
    while let Some(i) = rest.find('#') {
        out.push_str(&rest[..i]);
        let hex = rest.get(i + 1..i + 7).and_then(|h| u32::from_str_radix(h, 16).ok());
        match hex {
            Some(h) => {
                let c = |s: u32| { let v = (h >> s & 255) as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
                write!(out, "vec3f({:.4}, {:.4}, {:.4})", c(16), c(8), c(0)).unwrap();
                rest = &rest[i + 7..];
            }
            None => { out.push('#'); rest = &rest[i + 1..]; }
        }
    }
    out + rest
}
fn squeeze(src: &str) -> String {
    src.lines().map(|l| l.split("//").next().unwrap().trim()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

fn read(file: &str) -> serde_json::Value {
    println!("cargo:rerun-if-changed={file}");
    serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap()
}
/// The project list and the story the whole site shares, as Rust.
fn words(out: &Path) {
    let list = read("../../lib/projects.json");
    let mut src = String::from("pub const PROJECTS: &[Project] = &[\n");
    for p in list.as_array().unwrap() {
        let s = |k: &str| p[k].as_str().unwrap_or("").to_string();
        let title = |k: &str| s(k).split('_').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<String>();
        let stack = p["stack"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect::<Vec<_>>();
        let more: Vec<_> = p["more"].as_array().into_iter().flatten().map(|v| v.as_str().unwrap()).collect();
        writeln!(src, "Project {{ slug: {:?}, name: {:?}, status: Status::{}, lane: Lane::{}, tagline: {:?}, description: {:?}, stack: &{stack:?}, more: &{more:?}, site: {:?}, download: {:?}, repo: {:?} }},",
            s("slug"), s("name"), title("status"), title("category"), s("tagline"), s("description"), s("site_url"), s("download_url"), s("repo_url")).unwrap();
    }
    src.push_str("];\n");
    let story = read("../../lib/story.json");
    let told: Vec<_> = story["paragraphs"].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
    writeln!(src, "pub const STORY: &[&str] = &{told:?};").unwrap();
    for (name, key) in [("STORY_TITLE", "title"), ("EMAIL", "email"), ("GITHUB", "github")] { writeln!(src, "pub const {name}: &str = {:?};", story[key].as_str().unwrap()).unwrap(); }
    src.push_str("pub const GAMES: &[(&str, &str, bool)] = &[\n");
    for g in read("../../lib/games.json").as_array().unwrap() { writeln!(src, "({:?}, {:?}, {}),", g["slug"].as_str().unwrap(), g["name"].as_str().unwrap(), g["play"] != "" || g["full"] != "").unwrap(); }
    src.push_str("];\n");
    fs::write(out.join("words.rs"), src).unwrap();
}

fn main() {
    words(Path::new(&env::var("OUT_DIR").unwrap()));
    println!("cargo:rerun-if-changed=shaders/town.wgsl");
    println!("cargo:rerun-if-changed=build.rs");
    let src = squeeze(&colours(&fs::read_to_string("shaders/town.wgsl").unwrap()));
    let module = naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
    let info = valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::empty()).validate(&module).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
    let slot = |h: naga::Handle<naga::GlobalVariable>| module.global_variables[h].binding.unwrap().binding;

    let mut out = format!("pub const WGSL: &str = {src:?};\n#[derive(Clone, Copy, PartialEq, Eq)]\npub enum Prog {{ {} }}\npub const PROGRAMS: [Program; {}] = [\n", PROGRAMS.map(|p| p.0).join(", "), PROGRAMS.len());
    for (_, vs, fs) in PROGRAMS {
        let (mut glsl_of, mut blocks, mut pics, mut slots) = (vec![], vec![], BTreeSet::new(), BTreeSet::new());
        for (stage, entry) in [(ShaderStage::Vertex, vs), (ShaderStage::Fragment, fs)] {
            let at = module.entry_points.iter().position(|e| e.name == entry).unwrap();
            for (h, _) in module.global_variables.iter() {
                if !info.get_entry_point(at)[h].is_empty() { slots.insert(slot(h)); }
            }
            let options = glsl::Options { version: glsl::Version::Embedded { version: 300, is_webgl: true }, writer_flags: glsl::WriterFlags::ADJUST_COORDINATE_SPACE, ..Default::default() };
            let pipeline = glsl::PipelineOptions { shader_stage: stage, entry_point: entry.into(), multiview: None };
            let mut text = String::new();
            let seen = glsl::Writer::new(&mut text, &module, &info, &options, &pipeline, BoundsCheckPolicies::default()).unwrap().write().unwrap();
            for (h, name) in &seen.uniforms {
                if module.global_variables[*h].space == AddressSpace::Uniform { blocks.push((slot(*h), name.clone())); }
            }
            for (name, m) in &seen.texture_mapping { pics.insert((slot(m.texture), m.sampler.map_or(99, slot), name.clone())); }
            glsl_of.push(squeeze(&text));
        }
        blocks.sort();
        writeln!(out, "Program {{ vs: {vs:?}, fs: {fs:?}, vs_glsl: {:?}, fs_glsl: {:?}, blocks: &{blocks:?}, pics: &{:?}, slots: &{:?} }},", glsl_of[0], glsl_of[1], pics.iter().collect::<Vec<_>>(), slots.iter().collect::<Vec<_>>()).unwrap();
    }
    out.push_str("];\n");
    // `String` debug prints as "..." so these are all plain literals.
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("shaders.rs"), out).unwrap();
}
