import type { MaterialId } from "../core/types";
import { randomFor } from "./canvas";

interface SheetDesign {
  ink: string;
  pigment: string;
  edge: "stitch" | "ruling" | "torn" | "carved";
  motif: string;
}

const designs: Record<MaterialId, SheetDesign> = {
  ToiletPaper: { ink: "#735746", pigment: "#bf9565", edge: "stitch",
    motif: "M4 28Q1 22 9 19Q5 11 16 11Q17 2 27 6Q33 6 35 14Q44 12 46 20Q49 29 38 30Z M9 24q9 1 11-5m5 6 4-4m4 3 6-2" },
  WhitePaper: { ink: "#7a705a", pigment: "#fff9e6", edge: "torn",
    motif: "M10 43Q18 23 38 7M22 23Q10 23 11 10Q22 11 22 23ZM27 18Q27 5 37 4Q38 13 27 18ZM18 31Q27 20 39 24Q34 33 18 31Z" },
  RuledPaper: { ink: "#4f759b", pigment: "#caddf0", edge: "ruling",
    motif: "M5 41Q21 25 36 10M10 34Q11 7 44 5Q40 28 18 29L13 35ZM20 23l-2-9m8 3 10-1M4 44q11-4 23-2" },
  DoubleRuled: { ink: "#a45560", pigment: "#f4b8b4", edge: "ruling",
    motif: "M7 14Q12 3 22 15Q31 25 41 14Q46 8 38 7Q32 6 22 17Q12 28 6 24Q2 21 7 14ZM10 34h33M13 40h24" },
  GridPaper: { ink: "#447866", pigment: "#c5dfbe", edge: "ruling",
    motif: "M5 37L14 12L35 8L43 32L30 43Z M14 12l16 31m5-35L5 37m1-12h37m-21-14v30M3 17v-6h8m27 27h7v-8" },
  GraphPaper: { ink: "#326c61", pigment: "#bbe0cb", edge: "ruling",
    motif: "M3 39h42M11 46V5M9 37L21 14L31 26L44 5M19 14h4m-2-2v4m8 10h4m-2-2v4M15 34q12 10 25-1" },
  Kraft: { ink: "#775133", pigment: "#f5ca82", edge: "torn",
    motif: "M5 13L30 7L44 16L39 38L15 43L5 33Z M6 15l17 8 19-6m-19 6-2 18m-5-30 18 9-2 19m-26-10 8 5" },
  Corrugated: { ink: "#744729", pigment: "#f3bf85", edge: "torn",
    motif: "M3 13l7-4 7 4 7-4 7 4 7-4 8 4M3 25l7-4 7 4 7-4 7 4 7-4 8 4M3 37l7-4 7 4 7-4 7 4 7-4 8 4M10 9v24m14-24v24m14-24v24" },
  Cardstock: { ink: "#894b79", pigment: "#f5bfdc", edge: "torn",
    motif: "M4 10Q14 1 22 11L30 5L43 16L40 39L19 44L7 36Z M23 14l5 9 10 1-8 6 3 10-10-5-8 5 2-10-7-6 10-1Z" },
  Watercolor: { ink: "#845c83", pigment: "#c470a1", edge: "torn",
    motif: "M6 25Q0 10 16 10Q17 1 28 6Q38 6 35 16Q46 18 43 32Q37 41 28 36Q18 44 12 35Q5 34 6 25Z M13 23Q22 11 32 23Q40 32 28 34Q8 35 13 23ZM45 9l-2 3m-39 28-1 3m36-1 4 2" },
  Cork: { ink: "#68462e", pigment: "#e4b481", edge: "torn",
    motif: "M8 13l4-7 10 2 3 8-7 6-9-3ZM28 7l12 2 4 9-8 8-9-8ZM7 25l12-1 6 10-6 8-12-4ZM29 29l12 2 2 8-10 5-7-6Z" },
  Canvas: { ink: "#53674d", pigment: "#c1c49a", edge: "stitch",
    motif: "M10 10l31 29M41 10L9 39M7 21l13-15m-11 22 18-18m-12 24 19-19m-13 25 18-16m-10 20 13-12M5 14l29 29m9-24L28 6" },
  Wood: { ink: "#70442b", pigment: "#e9b46d", edge: "carved",
    motif: "M8 36Q-3 19 15 10Q38-2 43 20Q47 38 24 42Q15 44 8 36ZM14 32Q6 20 18 15Q33 7 36 21Q39 31 25 36Q18 39 14 32ZM20 28Q15 22 22 18Q29 16 30 22Q32 27 26 30Z" },
};

interface SheetArt {
  wash: Path2D;
  edge: Path2D;
  markings: Path2D;
  fibres: Path2D;
}

function makeArt(width: number, height: number, design: SheetDesign, band: number): SheetArt {
  const wash = new Path2D();
  const edge = new Path2D();
  const markings = new Path2D();
  const fibres = new Path2D();
  const motif = new Path2D(design.motif);
  const random = randomFor(4102 + band * 281);
  const scale = Math.max(.56, Math.min(width / 480, 1.18));
  for (const side of [-1, 1]) {
    const fromEdge = (n: number) => side < 0 ? n : width - n;
    const fold = fromEdge(20 * scale);
    edge.moveTo(fold, 0);
    wash.moveTo(fromEdge(0), 0);
    for (let y = 0; y <= height + 36; y += 36) {
      edge.lineTo(fold + (random() - .5) * 4 * scale, y);
      wash.lineTo(fromEdge((23 + random() * 24) * scale), y);
    }
    wash.lineTo(fromEdge(0), height + 36);
    wash.closePath();
    for (let y = 34; y < height; y += 17) {
      const x = fromEdge((15 + random() * 6) * scale);
      switch (design.edge) {
        case "stitch":
          edge.moveTo(x, y - 3); edge.lineTo(x - side * 6, y + 3);
          break;
        case "ruling":
          edge.moveTo(fold + side * 6, y); edge.lineTo(fold - side * (y % 5 ? 5 : 12), y + .8);
          break;
        case "torn":
          edge.moveTo(x, y); edge.lineTo(x - side * 5, y - 3); edge.lineTo(x - side * 8, y - 1);
          break;
        case "carved":
          edge.moveTo(x, y); edge.quadraticCurveTo(x - side * 10, y - 7, x, y - 10);
          break;
      }
    }
    for (let y = 4; y < height; y += 3 + random() * 8) {
      const x = fromEdge((7 + random() * 15) * scale);
      fibres.moveTo(x, y);
      fibres.lineTo(x - side * (2 + random() * 6), y - (3 + random() * 11));
    }
    for (let y = 132 + random() * 66; y < height - 48; y += 152 + random() * 52) {
      const x = fromEdge((20 + random() * 14) * scale);
      const size = scale * (.85 + random() * .46);
      const matrix = new DOMMatrix().translate(x, y)
        .rotate((random() - .5) * 32).scale(side < 0 ? size : -size, size).translate(-17, -24);
      markings.addPath(motif, matrix);
    }
  }
  return { wash, edge, markings, fibres };
}

export function createSheetPainter(ctx: CanvasRenderingContext2D) {
  const art = new Map<string, SheetArt>();
  return {
    clear: () => art.clear(),
    draw(material: MaterialId, band: number, width: number, height: number) {
      const design = designs[material];
      const key = `${material}:${band}`;
      let sheet = art.get(key);
      if (!sheet) {
        if (art.size >= 4) art.clear();
        sheet = makeArt(width, height, design, band);
        art.set(key, sheet);
      }
      ctx.save();
      ctx.globalAlpha = .32;
      ctx.fillStyle = design.pigment;
      ctx.fill(sheet.wash);
      ctx.globalAlpha = .31;
      ctx.strokeStyle = design.ink;
      ctx.lineWidth = .69;
      ctx.stroke(sheet.fibres);
      ctx.globalAlpha = .70;
      ctx.lineWidth = 1.33;
      ctx.lineJoin = "round";
      ctx.lineCap = "round";
      ctx.stroke(sheet.edge);
      ctx.globalAlpha = .49;
      ctx.lineWidth = 1.35;
      ctx.stroke(sheet.markings);
      ctx.restore();
    },
  };
}
