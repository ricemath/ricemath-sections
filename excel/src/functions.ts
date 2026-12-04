import { SectionsError, STATUS } from "../../wasm/js/sections.js";
import type { Moments } from "../../wasm/js/sections.js";
import { call, engine } from "./engine.ts";

/**
 * Torsion constant of a solid circular shaft.
 * @customfunction TORSION_CIRCLE
 * @param diameter Diameter in length units, finite and greater than zero.
 * @returns Torsion constant in length^4.
 */
export function torsion_circle(diameter: number): number {
  return call(() => engine().f64.torsionCircle(diameter));
}

/**
 * Torsion constant of a circular tube.
 * @customfunction TORSION_HOLLOW_CIRCLE
 * @param diameter Outer diameter in length units, finite and greater than zero.
 * @param thickness Wall thickness in length units, finite, positive, less than diameter/2.
 * @returns Torsion constant in length^4.
 */
export function torsion_hollow_circle(diameter: number, thickness: number): number {
  return call(() => engine().f64.torsionHollowCircle(diameter, thickness));
}

/**
 * Torsion constant of a solid elliptical shaft.
 * @customfunction TORSION_ELLIPSE
 * @param width Full axis width in length units, finite and greater than zero.
 * @param height Full axis height in length units, finite and greater than zero.
 * @returns Torsion constant in length^4.
 */
export function torsion_ellipse(width: number, height: number): number {
  return call(() => engine().f64.torsionEllipse(width, height));
}

/**
 * Torsion constant of a solid equilateral triangle.
 * @customfunction TORSION_EQUILATERAL_TRIANGLE
 * @param side Side length in length units, finite and greater than zero.
 * @returns Torsion constant in length^4.
 */
export function torsion_equilateral_triangle(side: number): number {
  return call(() => engine().f64.torsionEquilateralTriangle(side));
}

function pairs(range: number[][]): [number, number][] {
  return range.map((row: number[]): [number, number] => {
    if (row.length !== 2 || row[0] === undefined || row[1] === undefined)
      throw new SectionsError(STATUS.BAD_CALL, "bad_call", "range", "expected two columns");
    return [row[0], row[1]];
  });
}

function moments(range: number[][]): Moments {
  const row = range[0];
  if (
    range.length !== 1 ||
    row?.length !== 3 ||
    row[0] === undefined ||
    row[1] === undefined ||
    row[2] === undefined
  )
    throw new SectionsError(STATUS.BAD_CALL, "bad_call", "m", "expected one row: ixx, iyy, ixy");
  return { ixx: row[0], iyy: row[1], ixy: row[2] };
}

/**
 * Exact series torsion constant of a solid rectangle.
 * @customfunction TORSION_RECTANGLE
 * @param width Width in length units, finite and greater than zero.
 * @param height Height in length units, finite and greater than zero.
 * @returns Torsion constant in length^4.
 */
export function torsion_rectangle(width: number, height: number): number {
  return call(() => engine().f64.torsionRectangle(width, height));
}

/**
 * Thin-wall torsion constant of a closed tube; thinness and closure are assumed.
 * @customfunction TORSION_THIN_WALL_CLOSED
 * @param enclosed_area Wall mid-line enclosed area in length^2, finite and positive.
 * @param segments Nonempty rows of mid-line length and thickness, finite positive lengths.
 * @returns Torsion constant in length^4.
 */
export function torsion_thin_wall_closed(enclosed_area: number, segments: number[][]): number {
  return call(() => engine().f64.torsionThinWallClosed(enclosed_area, pairs(segments)));
}

/**
 * Thin-wall torsion approximation of an open section; thinness is assumed.
 * @customfunction TORSION_THIN_WALL_OPEN_APPROX
 * @param segments Nonempty rows of length and thickness, finite positive lengths.
 * @returns Approximate torsion constant in length^4.
 */
export function torsion_thin_wall_open_approx(segments: number[][]): number {
  return call(() => engine().f64.torsionThinWallOpenApprox(pairs(segments)));
}

/**
 * Shift centroidal moments to parallel axes using the parallel-axis rule.
 * @customfunction SHIFT
 * @param m One row of finite ixx, iyy, ixy in length^4; ranges are unchecked.
 * @param area Positive area in length^2; finite inputs are recommended, unchecked.
 * @param dx Signed centroid offset in length units, finite recommended, unchecked.
 * @param dy Signed centroid offset in length units, finite recommended, unchecked.
 * @returns One row of ixx, iyy, ixy in length^4.
 */
export function shift(m: number[][], area: number, dx: number, dy: number): number[][] {
  return call(() => {
    const result = engine().f64.shift(moments(m), area, dx, dy);
    return [[result.ixx, result.iyy, result.ixy]];
  });
}

/**
 * Compute moments about axes turned counterclockwise by an angle.
 * @customfunction ROTATE
 * @param m One row of finite ixx, iyy, ixy in length^4; ranges are unchecked.
 * @param angle Counterclockwise radians, finite recommended, no range check.
 * @returns One row of ixx, iyy, ixy in length^4.
 */
export function rotate(m: number[][], angle: number): number[][] {
  return call(() => {
    const result = engine().f64.rotate(moments(m), angle);
    return [[result.ixx, result.iyy, result.ixy]];
  });
}

/**
 * Compute principal moments and the direction of the larger moment.
 * @customfunction PRINCIPAL
 * @param m One row of finite ixx, iyy, ixy in length^4; ranges are unchecked.
 * @returns One row of i1, i2 in length^4 and theta in radians in (-pi/2, pi/2].
 */
export function principal(m: number[][]): number[][] {
  return call(() => {
    const result = engine().f64.principal(moments(m));
    return [[result.i1, result.i2, result.theta]];
  });
}

/**
 * Plastic moduli and equal-area axes of a simple polygon; either winding is accepted.
 * @customfunction POLYGON_PLASTIC
 * @param vertices At least three finite x,y rows in length units forming a nonzero simple boundary.
 * @returns One row of zpx, zpy in length^3 and x_pna, y_pna in length units.
 */
export function polygon_plastic(vertices: number[][]): number[][] {
  return call(() => {
    const result = engine().f64.polygonPlastic(pairs(vertices));
    return [[result.zpx, result.zpy, result.xPna, result.yPna]];
  });
}

/**
 * Elastic section properties of a simple polygon; either winding is accepted.
 * @customfunction POLYGON
 * @param vertices At least three finite x,y rows in length units forming a nonzero simple boundary.
 * @returns One row: area (length^2); cx,cy (length); ixx,iyy,ixy,polar,i1,i2 (length^4); theta (radians); rx,ry,r1,r2,c_left,c_right,c_bottom,c_top (length); zx_bottom,zx_top,zy_left,zy_right (length^3); zpx,zpy (blank, unavailable).
 */
export function polygon(vertices: number[][]): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.polygon(pairs(vertices))).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}
