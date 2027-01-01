export declare const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; TOO_FEW_VERTICES: 2; ZERO_AREA: 3; OUT_OF_RANGE: 4;
  NULL_POINTER: 5; PANIC: 6; UNKNOWN_ERROR: 7; BAD_CALL: 100;
}>;
export declare class SectionsError extends Error {
  name: "SectionsError";
  status: number;
  code: string;
  input: string;
  reason: string;
  count: number;
  constructor(status: number, code: string, input?: string, reason?: string, count?: number);
}
export interface Section {
  readonly area: number;
  readonly cx: number; readonly cy: number;
  readonly ixx: number; readonly iyy: number; readonly ixy: number;
  readonly polar: number;
  readonly i1: number; readonly i2: number; readonly theta: number;
  readonly rx: number; readonly ry: number; readonly r1: number; readonly r2: number;
  readonly c_left: number; readonly c_right: number;
  readonly c_bottom: number; readonly c_top: number;
  readonly zx_bottom: number; readonly zx_top: number;
  readonly zy_left: number; readonly zy_right: number;
  readonly zpx: number | null; readonly zpy: number | null;
}
export interface Plastic { zpx: number; zpy: number; xPna: number; yPna: number; }
/** A measured number: the value and its standard deviation (0 is exact). */
export interface Measured { value: number; stdDev: number }
/** An output of an uncertain call. value and stdDev are null when the output is unavailable. */
export interface UncertainOutput { value: number | null; stdDev: number | null; gradient: number[] }
export interface UncertainScalar extends UncertainOutput {
  warnings: string[];
  unavailable: Record<string, string>;
}
export interface UncertainMoments {
  ixx: UncertainOutput; iyy: UncertainOutput; ixy: UncertainOutput;
  warnings: string[];
  unavailable: Record<string, string>;
}
export interface UncertainPrincipal {
  i1: UncertainOutput; i2: UncertainOutput; theta: UncertainOutput;
  warnings: string[];
  unavailable: Record<string, string>;
}
export interface MeasuredMoments { ixx: number | Measured; iyy: number | Measured; ixy: number | Measured }
export interface Moments { ixx: number; iyy: number; ixy: number; }
export interface Principal { i1: number; i2: number; theta: number; }
export interface Part {
  shape: string;
  params: number[];
  dx: number; dy: number; angle: number; weight: number;
}
export interface ShearAreas { asy: number; asz: number; ky: number; kz: number }
export interface ShearCentre { x: number; y: number }
export interface Functions {
  call(name: string, args: ArrayLike<number>): Float64Array;
  rectangle(width: number, height: number): Section;
  circle(diameter: number): Section;
  hollowCircle(diameter: number, thickness: number): Section;
  hollowRectangle(width: number, height: number, thickness: number): Section;
  ellipse(width: number, height: number): Section;
  hollowEllipse(width: number, height: number, innerWidth: number, innerHeight: number): Section;
  triangle(base: number, height: number, apexOffset: number): Section;
  trapezoid(bottomWidth: number, topWidth: number, height: number): Section;
  regularPolygon(sides: number, circumradius: number): Section;
  circularSector(radius: number, halfAngle: number): Section;
  circularSegment(radius: number, halfAngle: number): Section;
  semicircle(diameter: number): Section;
  iShape(depth: number, topWidth: number, topThickness: number, bottomWidth: number, bottomThickness: number, webThickness: number): Section;
  iShapeSymmetric(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number): Section;
  iShapeSymmetricFilleted(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number, rootRadius: number): Section;
  hollowRectangleRounded(width: number, height: number, thickness: number, outerRadius: number): Section;
  channelFilleted(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number, rootRadius: number): Section;
  teeFilleted(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number, rootRadius: number): Section;
  iShapeSymmetricTapered(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number, slope: number): Section;
  channelTapered(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number, slope: number): Section;
  angleFilleted(legX: number, legY: number, thickness: number, rootRadius: number): Section;
  channel(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number): Section;
  tee(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number): Section;
  angle(legX: number, legY: number, thickness: number): Section;
  angleEqual(leg: number, thickness: number): Section;
  zShape(depth: number, flangeWidth: number, flangeThickness: number, webThickness: number): Section;
  polygon(vertices: [number, number][]): Section;
  composite(parts: Part[]): Section;
  torsionCircle(diameter: number): number;
  torsionCircle(diameter: number | Measured): UncertainScalar;
  torsionHollowCircle(diameter: number, thickness: number): number;
  torsionHollowCircle(diameter: number | Measured, thickness: number | Measured): UncertainScalar;
  torsionEllipse(width: number, height: number): number;
  torsionEllipse(width: number | Measured, height: number | Measured): UncertainScalar;
  torsionEquilateralTriangle(side: number): number;
  torsionEquilateralTriangle(side: number | Measured): UncertainScalar;
  torsionRectangle(width: number, height: number): number;
  torsionRectangle(width: number | Measured, height: number | Measured): UncertainScalar;
  torsionThinWallClosed(enclosedArea: number, segments: [number, number][]): number;
  torsionThinWallOpenApprox(segments: [number, number][]): number;
  femTorsionConstant(nodes: [number, number][], triangles: [number, number, number][]): number;
  femWarpingConstant(nodes: [number, number][], triangles: [number, number, number][]): number;
  femShearCentre(nodes: [number, number][], triangles: [number, number, number][]): ShearCentre;
  femShearAreasPilkey(nodes: [number, number][], triangles: [number, number, number][], poissonRatio: number): ShearAreas;
  femShearAreasCowper(nodes: [number, number][], triangles: [number, number, number][], poissonRatio: number): ShearAreas;
  polygonPlastic(vertices: [number, number][]): Plastic;
  shift(moments: Moments, area: number, dx: number, dy: number): Moments;
  shift(moments: MeasuredMoments, area: number | Measured, dx: number | Measured, dy: number | Measured): UncertainMoments;
  rotate(moments: Moments, angle: number): Moments;
  rotate(moments: MeasuredMoments, angle: number | Measured): UncertainMoments;
  principal(moments: Moments): Principal;
  principal(moments: MeasuredMoments): UncertainPrincipal;
}
export interface Sections {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** With no argument, loads the sections.wasm file packaged next to sections.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Sections>;
