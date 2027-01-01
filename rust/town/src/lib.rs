pub mod content;
pub mod run;
pub mod sound;
pub mod app;
pub mod battle;
pub mod fight;
pub mod game;
pub mod kit;
pub mod places;
#[cfg(feature = "probe")]
pub mod probe;
pub mod signs;
pub mod ui;
pub mod cast;
pub mod gpu;
pub mod harbour;
pub mod map;
pub mod math;
pub mod mesh;
pub mod moves;
pub mod page;
pub mod pics;
mod pixels;
pub mod scene;
pub mod stage;
pub mod tiles;
pub mod town;
pub mod shaders {
    pub struct Program {
        pub vs: &'static str, pub fs: &'static str, pub vs_glsl: &'static str, pub fs_glsl: &'static str,
        /// Uniform blocks: slot and name. Pictures: slot, sampler slot and name. Then every slot in use.
        pub blocks: &'static [(u32, &'static str)], pub pics: &'static [(u32, u32, &'static str)], pub slots: &'static [u32],
    }
    include!(concat!(env!("OUT_DIR"), "/shaders.rs"));
}
