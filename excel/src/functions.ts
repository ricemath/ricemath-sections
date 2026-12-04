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
