// The game's way to a project's Upfund board. Undefined while the board is switched off, and then
// the game shows no board at all (see BOARD_ON in lib/upfund.ts).
import { BOARD_ON, fetchBoard, submitRequest, vote } from "./upfund";

export interface Ideas {
  board: (slug: string) => Promise<{ id: string; title: string }[] | "missing" | "unreachable">;
  vote: (slug: string, id: string) => Promise<boolean>;
  /** The new idea's id, or "" if it didn't go through. */
  suggest: (slug: string, title: string) => Promise<string>;
}

export const ideas: Ideas | undefined = BOARD_ON
  ? {
      board: async (slug) => {
        const r = await fetchBoard(slug);
        if (r.kind !== "ok") return r.kind;
        return r.board.archived ? "missing" : [...r.board.roadmap, ...r.board.requests];
      },
      vote: async (slug, id) => (await vote(slug, id)).ok,
      suggest: async (slug, title) => {
        const r = await submitRequest(slug, title, "");
        return r.ok ? r.item.id : "";
      },
    }
  : undefined;
