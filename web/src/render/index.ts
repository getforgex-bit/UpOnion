import { screenMap } from "../app/camera";
import type { CreateRenderer } from "../app/contracts";
import { createEventsPainter, preciseInk } from "./effects";
import { createPaperPainter } from "./paper";
import { createOnionPainter, createWallPainter, drawAim, drawCannon, drawPortal, loadStickers } from "./sprites";

export const createRenderer: CreateRenderer = (canvas) => {
  const ctx = canvas.getContext("2d", { alpha: false })!;
  const paper = createPaperPainter(ctx);
  const walls = createWallPainter();
  const onions = createOnionPainter();
  const feedback = createEventsPainter();
  const stickers = loadStickers();
  const motionPreference = matchMedia("(prefers-reduced-motion: reduce)");
  const identities = new Map<number, number>();
  let width = 0, height = 0, ratio = 1, seam = 0;

  return {
    resize(w, h, dpr) {
      width = w; height = h;
      if (dpr !== ratio) onions.clear();
      ratio = dpr;
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
      paper.resize(w, h, dpr);
    },

    render(snap, events, dtMs) {
      if (width <= 0 || height <= 0) return;
      const run = snap.run;
      const reduced = motionPreference.matches;
      ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
      if (!run || events.some((event) => event.type === "RunStarted")) {
        feedback.clear();
        identities.clear();
        seam = 0;
      }
      if (!run) {
        paper.draw(undefined, 0, 0, 0);
        return;
      }

      const map = screenMap(run.camera, width, height);
      if (events.some((event) => event.type === "MaterialChanged")) seam = 1;
      seam = Math.max(0, seam - dtMs / 380);
      const scrollX = reduced ? 0 : -run.camera.x * map.scale * .18;
      const scrollY = reduced ? 0 : run.camera.y * map.scale * .20;
      paper.draw(run.material, scrollX, scrollY, reduced ? 0 : seam);
      for (const wall of run.walls) walls(ctx, wall, map, width, height);
      for (const portal of run.portals) drawPortal(ctx, portal, map, stickers);
      if (run.aim?.valid) {
        for (const onion of run.onions) {
          if (onion.state === "Stuck") drawAim(ctx, onion, map, run.aim, preciseInk[run.aim.grade]);
        }
      }

      // Un identificador conserva su tinta y marca durante toda su vida activa.
      const active = new Set(run.onions.map((onion) => onion.id));
      for (const id of identities.keys()) if (!active.has(id)) identities.delete(id);
      const used = new Set(identities.values());
      let nextIdentity = 0;
      const muzzleY = run.status === "StartCannon" ? drawCannon(ctx, map, run.worldWidth, stickers.cannon) : height;
      for (const onion of run.onions) {
        let identity = identities.get(onion.id);
        if (identity === undefined) {
          while (used.has(nextIdentity)) nextIdentity++;
          identity = nextIdentity;
          identities.set(onion.id, identity);
          used.add(identity);
        }
        if (onion.state === "Starting") {
          ctx.save();
          ctx.beginPath();
          ctx.rect(0, 0, width, Math.max(0, muzzleY + 4));
          ctx.clip();
          onions.draw(ctx, onion, identity, map, ratio, reduced);
          ctx.restore();
        } else {
          onions.draw(ctx, onion, identity, map, ratio, reduced);
        }
      }
      feedback.draw(ctx, events, dtMs, map, reduced, stickers.peel);
    },
  };
};
