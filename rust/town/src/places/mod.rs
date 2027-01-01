//! The places, one for each project.
mod games;
mod infra;
mod platforms;
mod play;
pub mod rules;
mod stars;
mod tools;
use crate::kit::{Feel, Kit};

/// One project's place: how it feels and how to build it.
pub struct Place { pub slug: &'static str, pub sub: &'static str, pub feel: Feel, pub build: fn(&mut Kit) }
pub const PLACES: &[Place] = &[
    tools::FLOWSTATE, tools::ORCHESTRATOR, tools::TABLEREAD, tools::CINESCRIPT, games::SQWIRLD, games::TACTICS, games::FLUFFA, stars::FATEBLADE, stars::STARFORGE,
    infra::DESKTOP, infra::FUND, infra::VEIN, platforms::NEXUS, platforms::TRUBUVY, platforms::STUDIO,
];
