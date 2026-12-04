import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/sections.js";
import { setEngine } from "../src/engine.ts";
import {
  polygon_plastic,
  principal,
  shift,
  torsion_circle,
  torsion_rectangle,
} from "../src/functions.ts";

export function formatCell(value: number | number[][]): string {
  return typeof value === "number"
    ? value.toPrecision(12)
    : value
        .map((row: number[]): string =>
          row.map((n: number): string => n.toPrecision(12)).join(", "),
        )
        .join("; ");
}

function printCell(formula: string, calculate: () => number | number[][]): void {
  let cell: string;
  try {
    cell = formatCell(calculate());
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    cell = error.message;
  }
  console.log(`${formula} | ${cell}`);
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path)
    throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <wasm>");
  setEngine(await load(await readFile(path)));
  console.log("Formula | Result (12 significant digits)");
  printCell("=SECTIONS.TORSION_CIRCLE(2)", (): number => torsion_circle(2));
  printCell("=SECTIONS.TORSION_RECTANGLE(4,6)", (): number => torsion_rectangle(4, 6));
  printCell("=SECTIONS.SHIFT({72,32,0},24,2,3)", (): number[][] => shift([[72, 32, 0]], 24, 2, 3));
  printCell("=SECTIONS.PRINCIPAL({72,32,0})", (): number[][] => principal([[72, 32, 0]]));
  printCell("=SECTIONS.POLYGON_PLASTIC({0,0;4,0;4,6;0,6})", (): number[][] =>
    polygon_plastic([
      [0, 0],
      [4, 0],
      [4, 6],
      [0, 6],
    ]),
  );
  printCell("=SECTIONS.TORSION_CIRCLE(-1)", (): number => torsion_circle(-1));
  printCell("=SECTIONS.POLYGON_PLASTIC({0,0;1,0})", (): number[][] =>
    polygon_plastic([
      [0, 0],
      [1, 0],
    ]),
  );
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
