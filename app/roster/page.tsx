import Hero from "@/components/Hero";
import NowBuilding from "@/components/NowBuilding";
import ProjectGrid from "@/components/ProjectGrid";
import { PROJECTS } from "@/lib/content";

export const metadata = { title: "ROSTER · Generative Creations" };

export default function RosterPage() {
  const live = PROJECTS.filter((p) => p.status === "active" || p.status === "in_progress");
  return (
    <>
      <Hero />
      <NowBuilding items={live} />
      <section id="work" className="shell work">
        <div className="work-head">
          <p className="label">▶ The roster</p>
          <h2 className="work-h2">Choose your creation</h2>
          <p className="work-sub">
            Inspect each one, play what&apos;s ready, and have your say on what gets made next.
          </p>
        </div>
        <ProjectGrid />
      </section>
    </>
  );
}
