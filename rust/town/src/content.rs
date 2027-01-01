#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lane { Tool, Game, Infra, Platform }
impl Lane {
    pub const ALL: [Lane; 4] = [Lane::Tool, Lane::Game, Lane::Infra, Lane::Platform];
    pub fn label(self) -> &'static str { ["Tools", "Games", "Infra & AI", "Platforms"][self as usize] }
    pub fn color(self) -> &'static str { ["#22d3ee", "#f472b6", "#fbbf24", "#a78bfa"][self as usize] }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Status { Active, InProgress, Prototype, Concept }
impl Status {
    pub fn label(self) -> &'static str { ["Active", "In progress", "Prototype", "Concept"][self as usize] }
    pub fn color(self) -> &'static str { ["#34d399", "#22d3ee", "#fbbf24", "#8f8fb0"][self as usize] }
}
/// Links are empty when there is nothing public to link to.
pub struct Project { pub slug: &'static str, pub name: &'static str, pub status: Status, pub lane: Lane, pub tagline: &'static str, pub description: &'static str, pub stack: &'static [&'static str], pub more: &'static [&'static str], pub site: &'static str, pub download: &'static str, pub repo: &'static str }
// GAMES (the ones with a television in town: slug, name, and whether it can be played), PROJECTS, STORY, STORY_TITLE, EMAIL and GITHUB, from lib/projects.json and lib/story.json
include!(concat!(env!("OUT_DIR"), "/words.rs"));
pub fn project(slug: &str) -> &'static Project { PROJECTS.iter().find(|p| p.slug == slug).unwrap_or(&PROJECTS[0]) }
