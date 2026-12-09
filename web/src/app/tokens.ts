// Tokens de diseño SEMILLA, tomados de la paleta del GDD v0.1. Codex (CX-01) es dueño
// de este fichero y de tokens.css: puede refinarlos; la UI (CX-02) solo los consume.
import type { Grade, MaterialId } from "../core/types";

export const palette = {
  paper: "#f8f4ea",
  paperShade: "#efe6da",
  ink: "#2f2a26",
  inkSoft: "#6e5f52",
  onionDeep: "#7a4b78",
  onion: "#9b5a97",
  onionLight: "#c48bbf",
  onionCore: "#e7c6e4",
  olive: "#6b7a4b",
  sand: "#e0cfa0",
  rose: "#c99a96",
} as const;

export const gradeColor: Record<Grade, string> = {
  Perfect: "#6b7a4b",
  Excellent: "#a3a85a",
  Good: "#e0cfa0",
  Poor: "#c99a96",
};

/** Nombres visibles (es) y color base de cada material, en el orden fijo del GDD. */
export const materials: Record<MaterialId, { name: string; base: string }> = {
  ToiletPaper: { name: "Papel higiénico", base: "#efe7dc" },
  WhitePaper: { name: "Papel blanco", base: "#fffdf7" },
  RuledPaper: { name: "Papel rayado", base: "#f6efe3" },
  DoubleRuled: { name: "Doble raya", base: "#f3e6dc" },
  GridPaper: { name: "Cuadriculado", base: "#ecebe3" },
  GraphPaper: { name: "Milimetrado", base: "#e3e6dc" },
  Kraft: { name: "Papel kraft", base: "#cfa57a" },
  Corrugated: { name: "Cartón corrugado", base: "#b88c62" },
  Cardstock: { name: "Cartulina", base: "#d9b3c8" },
  Watercolor: { name: "Papel de acuarela", base: "#e8d8c4" },
  Cork: { name: "Corcho", base: "#c4a080" },
  Canvas: { name: "Lienzo", base: "#e0d8c4" },
  Wood: { name: "Madera", base: "#a97b56" },
};
