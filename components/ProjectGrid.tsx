import ProjectCard from "./ProjectCard";
import SectionHead from "./SectionHead";
import { PROJECTS, CATEGORY_META, CATEGORY_ORDER } from "@/lib/content";

// Baked grouping = "category" (the design's default). Static + SEO-friendly.
export default function ProjectGrid() {
  const groups = CATEGORY_ORDER.map((c) => ({
    c,
    items: PROJECTS.filter((p) => p.category === c),
  })).filter((g) => g.items.length);

  return (
    <div className="grid-sections">
      {groups.map((g) => (
        <div className="grid-section" key={g.c}>
          <SectionHead color={CATEGORY_META[g.c].color} label={CATEGORY_META[g.c].label} count={g.items.length} />
          <div className="pgrid">
            {g.items.map((p) => (
              <ProjectCard key={p.slug} project={p} />
            ))}
          </div>
        </div>
      ))}
    </div>
  );
}
