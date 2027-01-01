// Local content = the site's source of truth for what to display.
// Live numbers (votes/funded) come from upfund at runtime; see lib/upfund.ts.

import projects from "./projects.json";

export type Category = "tool" | "game" | "platform" | "infra";
export type ProjectStatus = "active" | "in_progress" | "prototype" | "concept";
export type Motif = "flow" | "swarm" | "net" | "lattice";

export interface Project {
  slug: string;
  name: string;
  glyph: string;
  status: ProjectStatus;
  category: Category;
  tagline: string;
  description: string;
  /** A few things worth knowing, for projects visitors can already use. */
  more?: string[];
  stack: string[];
  repo_url?: string | null;
  download_url?: string | null;
  site_url?: string | null;
}

export const CATEGORY_META: Record<Category, { key: Category; label: string; color: string; motif: Motif }> = {
  tool: { key: "tool", label: "Tools", color: "#22d3ee", motif: "flow" },
  game: { key: "game", label: "Games", color: "#f472b6", motif: "swarm" },
  infra: { key: "infra", label: "Infra & AI", color: "#fbbf24", motif: "net" },
  platform: { key: "platform", label: "Platforms", color: "#a78bfa", motif: "lattice" },
};
export const CATEGORY_ORDER: Category[] = ["tool", "game", "infra", "platform"];

export const STATUS_META: Record<ProjectStatus, { label: string; dot: string; rank: number }> = {
  active: { label: "Active", dot: "#34d399", rank: 0 },
  in_progress: { label: "In progress", dot: "#22d3ee", rank: 1 },
  prototype: { label: "Prototype", dot: "#fbbf24", rank: 2 },
  concept: { label: "Concept", dot: "#6b6b86", rank: 3 },
};

// The game reads the same file. Only link a repo that is public: everything else is private today,
// and a private link is a 404 for visitors.
export const PROJECTS = projects as Project[];

export const getAllProjects = () => PROJECTS;
export const getProjectBySlug = (slug: string) => PROJECTS.find((p) => p.slug === slug);
