import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

export function numbers(field: string): number[] {
  if (field === "-") return [];
  return field.split(",").map((hex: string): number => {
    assert.match(hex, /^[\da-f]{16}$/i);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

export async function fixtureRows(file: string): Promise<string[][]> {
  const content = await readFile(file, "utf8");
  return content
    .trim()
    .split(/\r?\n/)
    .filter((line: string): boolean => !line.startsWith("#"))
    .map((line: string): string[] => line.split("\t"));
}

export interface ResultRow {
  item: string;
  caseName: string;
  args: number[];
  status: number;
  expected: number[];
}

export async function results(precision = "f64"): Promise<ResultRow[]> {
  const path = process.env.RICEMATH_SECTIONS_RESULTS;
  assert.ok(path, "RICEMATH_SECTIONS_RESULTS must be set");
  const rows = await fixtureRows(path);
  const records = rows.filter((f: string[]): boolean => f[0] === "R");
  const end = rows.at(-1)?.[0];
  assert.equal(end, `END ${String(records.length)}`, "complete native results stream");
  return records
    .filter((f: string[]): boolean => f[1] === precision)
    .map((f: string[]): ResultRow => {
      assert.equal(f.length, 8);
      const [, , item, caseName, args, status, expected] = f;
      assert.ok(item && caseName && args && status && expected);
      return {
        item,
        caseName,
        args: numbers(args),
        status: Number(status),
        expected: numbers(expected),
      };
    });
}
