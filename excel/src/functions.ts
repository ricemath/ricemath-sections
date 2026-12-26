import { SectionsError, STATUS } from "../../wasm/js/sections.js";
import type {
  Measured,
  Moments,
  Part,
  Section,
  UncertainMoments,
  UncertainOutput,
  UncertainScalar,
} from "../../wasm/js/sections.js";
import { call, cellError, engine } from "./engine.ts";

type Triple = [number, number, number];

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
 * Equal-leg angle section of a given leg and thickness.
 * @customfunction ANGLE_EQUAL
 * @param leg Leg length in length units, finite and greater than zero.
 * @param thickness Thickness in length units, finite and greater than zero.
 * @returns Section properties of the angle, as a row of values.
 */
export function angle_equal(leg: number, thickness: number): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.angleEqual(leg, thickness)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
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

/**
 * Circular sector symmetric about its vertical axis.
 * @customfunction CIRCULAR_SECTOR
 * @param radius Radius in length units, finite and greater than zero.
 * @param half_angle Half the sector angle in radians, finite, greater than zero and at most pi.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function circular_sector(radius: number, half_angle: number): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.circularSector(radius, half_angle)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Circular segment bounded by a chord and an arc.
 * @customfunction CIRCULAR_SEGMENT
 * @param radius Radius in length units, finite and greater than zero.
 * @param half_angle Half the arc angle in radians, finite, greater than zero and at most pi.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function circular_segment(radius: number, half_angle: number): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.circularSegment(radius, half_angle)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Rectangular tube with sharp corners.
 * @customfunction HOLLOW_RECTANGLE
 * @param width Outer width in length units, finite and greater than zero.
 * @param height Outer height in length units, finite and greater than zero.
 * @param thickness Wall thickness in length units, finite, positive and less than half of width and height.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function hollow_rectangle(
  width: number,
  height: number,
  thickness: number,
): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.hollowRectangle(width, height, thickness)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * I beam with independently sized top and bottom flanges.
 * @customfunction I_SHAPE
 * @param depth Total depth in length units, finite and greater than zero.
 * @param top_width Top flange width in length units, finite and greater than zero.
 * @param top_thickness Top flange thickness in length units, finite and positive; top_thickness plus bottom_thickness must be less than depth.
 * @param bottom_width Bottom flange width in length units, finite and greater than zero.
 * @param bottom_thickness Bottom flange thickness in length units, finite and greater than zero.
 * @param web_thickness Web thickness in length units, finite, positive and less than both flange widths.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function i_shape(
  depth: number,
  top_width: number,
  top_thickness: number,
  bottom_width: number,
  bottom_thickness: number,
  web_thickness: number,
): (number | string)[][] {
  return call(() => [
    Object.values(
      engine().f64.iShape(
        depth,
        top_width,
        top_thickness,
        bottom_width,
        bottom_thickness,
        web_thickness,
      ),
    ).map((value: number | null): number | string => value ?? ""),
  ]);
}

/**
 * Solid semicircle with its diameter on the bottom edge.
 * @customfunction SEMICIRCLE
 * @param diameter Diameter in length units, finite and greater than zero.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function semicircle(diameter: number): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.semicircle(diameter)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Tee section with a top flange and a centred web.
 * @customfunction TEE
 * @param depth Total depth in length units, finite and greater than zero.
 * @param flange_width Flange width in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, positive and less than depth.
 * @param web_thickness Web thickness in length units, finite, positive and less than flange_width.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function tee(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.tee(depth, flange_width, flange_thickness, web_thickness)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Rectangular tube with round outer corners.
 * @customfunction HOLLOW_RECTANGLE_ROUNDED
 * @param width Outer size along x in length units, finite and greater than zero.
 * @param height Outer size along y in length units, finite and greater than zero.
 * @param thickness Wall thickness in length units, finite, greater than zero and less than outer_radius.
 * @param outer_radius Outer corner radius in length units, finite, greater than zero and at most half of width and of height.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function hollow_rectangle_rounded(
  width: number,
  height: number,
  thickness: number,
  outer_radius: number,
): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.hollowRectangleRounded(width, height, thickness, outer_radius)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * I beam with two equal flanges and root fillets.
 * @customfunction I_SHAPE_SYMMETRIC_FILLETED
 * @param depth Total height with both flanges, in length units, finite and greater than zero.
 * @param flange_width Flange width with the web, in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, greater than zero and less than half of depth.
 * @param web_thickness Web thickness in length units, finite, greater than zero and less than flange_width.
 * @param root_radius Root fillet radius in length units, finite and greater than zero; at most depth minus twice flange_thickness and at most flange_width minus web_thickness.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function i_shape_symmetric_filleted(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
  root_radius: number,
): (number | string)[][] {
  return call(() => [
    Object.values(
      engine().f64.iShapeSymmetricFilleted(
        depth,
        flange_width,
        flange_thickness,
        web_thickness,
        root_radius,
      ),
    ).map((value: number | null): number | string => value ?? ""),
  ]);
}

const f32 = Math.fround;

function f32pairs(range: number[][]): [number, number][] {
  return pairs(range).map(([a, b]): [number, number] => [f32(a), f32(b)]);
}

function f32moments(range: number[][]): Moments {
  const { ixx, iyy, ixy } = moments(range);
  return { ixx: f32(ixx), iyy: f32(iyy), ixy: f32(ixy) };
}

function cells(section: Section): (number | string)[] {
  return Object.values(section).map((value: number | null): number | string => value ?? "");
}

function mesh(nodes: number[][], triangles: number[][]): [[number, number][], Triple[]] {
  const corners = triangles.map((row: number[]): Triple => {
    const [a = 0, b = 0, c = 0] = row;
    if (row.length !== 3 || ![a, b, c].every((v: number) => Number.isInteger(v) && v >= 1))
      throw new SectionsError(
        STATUS.INVALID_INPUT,
        "invalid_input",
        "triangles",
        "expected three node row numbers, counted from 1",
      );
    return [a - 1, b - 1, c - 1];
  });
  return [pairs(nodes), corners];
}

/**
 * Finite-element torsion constant of a triangle mesh.
 * @customfunction FEM_TORSION_CONSTANT
 * @param nodes Rows of x, y in length units, one row for each mesh node.
 * @param triangles Rows of three node row numbers, counted from 1.
 * @returns Torsion constant in length^4.
 */
export function fem_torsion_constant(nodes: number[][], triangles: number[][]): number {
  return call(() => engine().f64.femTorsionConstant(...mesh(nodes, triangles)));
}

/**
 * Finite-element warping constant of a triangle mesh.
 * @customfunction FEM_WARPING_CONSTANT
 * @param nodes Rows of x, y in length units, one row for each mesh node.
 * @param triangles Rows of three node row numbers, counted from 1.
 * @returns Warping constant in length^6.
 */
export function fem_warping_constant(nodes: number[][], triangles: number[][]): number {
  return call(() => engine().f64.femWarpingConstant(...mesh(nodes, triangles)));
}

/**
 * Finite-element shear centre (Trefftz) of a triangle mesh.
 * @customfunction FEM_SHEAR_CENTRE
 * @param nodes Rows of x, y in length units, one row for each mesh node.
 * @param triangles Rows of three node row numbers, counted from 1.
 * @returns One row of x, y in length units.
 */
export function fem_shear_centre(nodes: number[][], triangles: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.femShearCentre(...mesh(nodes, triangles));
    return [[r.x, r.y]];
  });
}

/**
 * Finite-element shear areas by the energy method (Pilkey).
 * @customfunction FEM_SHEAR_AREAS_PILKEY
 * @param nodes Rows of x, y in length units, one row for each mesh node.
 * @param triangles Rows of three node row numbers, counted from 1.
 * @param poisson_ratio Poisson's ratio, greater than -1 and at most 0.5.
 * @returns One row of asy, asz in length^2 and ky, kz without a unit.
 */
export function fem_shear_areas_pilkey(
  nodes: number[][],
  triangles: number[][],
  poisson_ratio: number,
): number[][] {
  return call(() => {
    const r = engine().f64.femShearAreasPilkey(...mesh(nodes, triangles), poisson_ratio);
    return [[r.asy, r.asz, r.ky, r.kz]];
  });
}

/**
 * Finite-element shear areas by the method of Cowper (1966).
 * @customfunction FEM_SHEAR_AREAS_COWPER
 * @param nodes Rows of x, y in length units, one row for each mesh node.
 * @param triangles Rows of three node row numbers, counted from 1.
 * @param poisson_ratio Poisson's ratio, greater than -1 and at most 0.5.
 * @returns One row of asy, asz in length^2 and ky, kz without a unit.
 */
export function fem_shear_areas_cowper(
  nodes: number[][],
  triangles: number[][],
  poisson_ratio: number,
): number[][] {
  return call(() => {
    const r = engine().f64.femShearAreasCowper(...mesh(nodes, triangles), poisson_ratio);
    return [[r.asy, r.asz, r.ky, r.kz]];
  });
}

// f32 forms: each input is rounded to f32 once, the f32 function of the library runs, and the result is not rounded again.

/**
 * Circular sector symmetric about its vertical axis, in single precision (f32).
 * @customfunction CIRCULAR_SECTOR_F32
 * @param radius Radius in length units, finite and greater than zero.
 * @param half_angle Half the sector angle in radians, finite, greater than zero and at most pi.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function circular_sector_f32(radius: number, half_angle: number): (number | string)[][] {
  return call(() => [cells(engine().f32.circularSector(f32(radius), f32(half_angle)))]);
}

/**
 * Circular segment bounded by a chord and an arc, in single precision (f32).
 * @customfunction CIRCULAR_SEGMENT_F32
 * @param radius Radius in length units, finite and greater than zero.
 * @param half_angle Half the arc angle in radians, finite, greater than zero and at most pi.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function circular_segment_f32(radius: number, half_angle: number): (number | string)[][] {
  return call(() => [cells(engine().f32.circularSegment(f32(radius), f32(half_angle)))]);
}

/**
 * Rectangular tube with sharp corners, in single precision (f32).
 * @customfunction HOLLOW_RECTANGLE_F32
 * @param width Outer width in length units, finite and greater than zero.
 * @param height Outer height in length units, finite and greater than zero.
 * @param thickness Wall thickness in length units, finite, positive and less than half of width and height.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function hollow_rectangle_f32(
  width: number,
  height: number,
  thickness: number,
): (number | string)[][] {
  return call(() => [cells(engine().f32.hollowRectangle(f32(width), f32(height), f32(thickness)))]);
}

/**
 * I beam with independently sized top and bottom flanges, in single precision (f32).
 * @customfunction I_SHAPE_F32
 * @param depth Total depth in length units, finite and greater than zero.
 * @param top_width Top flange width in length units, finite and greater than zero.
 * @param top_thickness Top flange thickness in length units, finite and positive; top_thickness plus bottom_thickness must be less than depth.
 * @param bottom_width Bottom flange width in length units, finite and greater than zero.
 * @param bottom_thickness Bottom flange thickness in length units, finite and greater than zero.
 * @param web_thickness Web thickness in length units, finite, positive and less than both flange widths.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function i_shape_f32(
  depth: number,
  top_width: number,
  top_thickness: number,
  bottom_width: number,
  bottom_thickness: number,
  web_thickness: number,
): (number | string)[][] {
  return call(() => [
    cells(
      engine().f32.iShape(
        f32(depth),
        f32(top_width),
        f32(top_thickness),
        f32(bottom_width),
        f32(bottom_thickness),
        f32(web_thickness),
      ),
    ),
  ]);
}

/**
 * Solid semicircle with its diameter on the bottom edge, in single precision (f32).
 * @customfunction SEMICIRCLE_F32
 * @param diameter Diameter in length units, finite and greater than zero.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function semicircle_f32(diameter: number): (number | string)[][] {
  return call(() => [cells(engine().f32.semicircle(f32(diameter)))]);
}

/**
 * Tee section with a top flange and a centred web, in single precision (f32).
 * @customfunction TEE_F32
 * @param depth Total depth in length units, finite and greater than zero.
 * @param flange_width Flange width in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, positive and less than depth.
 * @param web_thickness Web thickness in length units, finite, positive and less than flange_width.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function tee_f32(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
): (number | string)[][] {
  return call(() => [
    cells(
      engine().f32.tee(f32(depth), f32(flange_width), f32(flange_thickness), f32(web_thickness)),
    ),
  ]);
}

/**
 * Plastic moduli and equal-area axes of a simple polygon; either winding is accepted, in single precision (f32).
 * @customfunction POLYGON_PLASTIC_F32
 * @param vertices At least three finite x,y rows in length units forming a nonzero simple boundary.
 * @returns One row of zpx, zpy in length^3 and x_pna, y_pna in length units.
 */
export function polygon_plastic_f32(vertices: number[][]): number[][] {
  return call(() => {
    const result = engine().f32.polygonPlastic(f32pairs(vertices));
    return [[result.zpx, result.zpy, result.xPna, result.yPna]];
  });
}

/**
 * Principal moments and direction with standard deviations (one row: i1, i2, theta, each with std_dev and note).
 * @customfunction PRINCIPAL_U
 * @param ixx Second moment in length^4; finite.
 * @param iyy Second moment in length^4; finite.
 * @param ixy Product moment in length^4; finite.
 * @param ixx_sd Standard deviation of ixx; empty counts as 0.
 * @param iyy_sd Standard deviation of iyy; empty counts as 0.
 * @param ixy_sd Standard deviation of ixy; empty counts as 0.
 * @returns One row: i1 value, std_dev, note; i2 value, std_dev, note; theta value, std_dev, note. An unavailable output has #N/A.
 */
export function principal_u(
  ixx: number,
  iyy: number,
  ixy: number,
  ixx_sd: number,
  iyy_sd: number,
  ixy_sd: number,
): UCell[][] {
  return call(() => {
    const r = engine().f64.principal({
      ixx: mv(ixx, ixx_sd),
      iyy: mv(iyy, iyy_sd),
      ixy: mv(ixy, ixy_sd),
    });
    return [["i1", "i2", "theta"].flatMap((o) => uRow(o, r[o as "i1"], r))];
  });
}

/**
 * Compute principal moments and the direction of the larger moment, in single precision (f32).
 * @customfunction PRINCIPAL_F32
 * @param m One row of finite ixx, iyy, ixy in length^4; ranges are unchecked.
 * @returns One row of i1, i2 in length^4 and theta in radians in (-pi/2, pi/2].
 */
export function principal_f32(m: number[][]): number[][] {
  return call(() => {
    const result = engine().f32.principal(f32moments(m));
    return [[result.i1, result.i2, result.theta]];
  });
}

/**
 * Compute moments about axes turned counterclockwise by an angle, in single precision (f32).
 * @customfunction ROTATE_F32
 * @param m One row of finite ixx, iyy, ixy in length^4; ranges are unchecked.
 * @param angle Counterclockwise radians, finite recommended, no range check.
 * @returns One row of ixx, iyy, ixy in length^4.
 */
export function rotate_f32(m: number[][], angle: number): number[][] {
  return call(() => {
    const result = engine().f32.rotate(f32moments(m), f32(angle));
    return [[result.ixx, result.iyy, result.ixy]];
  });
}

/**
 * Shift centroidal moments to parallel axes using the parallel-axis rule, in single precision (f32).
 * @customfunction SHIFT_F32
 * @param m One row of finite ixx, iyy, ixy in length^4; ranges are unchecked.
 * @param area Positive area in length^2; finite inputs are recommended, unchecked.
 * @param dx Signed centroid offset in length units, finite recommended, unchecked.
 * @param dy Signed centroid offset in length units, finite recommended, unchecked.
 * @returns One row of ixx, iyy, ixy in length^4.
 */
export function shift_f32(m: number[][], area: number, dx: number, dy: number): number[][] {
  return call(() => {
    const result = engine().f32.shift(f32moments(m), f32(area), f32(dx), f32(dy));
    return [[result.ixx, result.iyy, result.ixy]];
  });
}

/**
 * Torsion constant of a solid circular shaft, in single precision (f32).
 * @customfunction TORSION_CIRCLE_F32
 * @param diameter Diameter in length units, finite and greater than zero.
 * @returns Torsion constant in length^4.
 */
export function torsion_circle_f32(diameter: number): number {
  return call(() => engine().f32.torsionCircle(f32(diameter)));
}

/**
 * Torsion constant of a solid elliptical shaft, in single precision (f32).
 * @customfunction TORSION_ELLIPSE_F32
 * @param width Full axis width in length units, finite and greater than zero.
 * @param height Full axis height in length units, finite and greater than zero.
 * @returns Torsion constant in length^4.
 */
export function torsion_ellipse_f32(width: number, height: number): number {
  return call(() => engine().f32.torsionEllipse(f32(width), f32(height)));
}

/**
 * Torsion constant of a solid equilateral triangle, in single precision (f32).
 * @customfunction TORSION_EQUILATERAL_TRIANGLE_F32
 * @param side Side length in length units, finite and greater than zero.
 * @returns Torsion constant in length^4.
 */
export function torsion_equilateral_triangle_f32(side: number): number {
  return call(() => engine().f32.torsionEquilateralTriangle(f32(side)));
}

/**
 * Torsion constant of a circular tube, in single precision (f32).
 * @customfunction TORSION_HOLLOW_CIRCLE_F32
 * @param diameter Outer diameter in length units, finite and greater than zero.
 * @param thickness Wall thickness in length units, finite, positive, less than diameter/2.
 * @returns Torsion constant in length^4.
 */
export function torsion_hollow_circle_f32(diameter: number, thickness: number): number {
  return call(() => engine().f32.torsionHollowCircle(f32(diameter), f32(thickness)));
}

/**
 * Exact series torsion constant of a solid rectangle, in single precision (f32).
 * @customfunction TORSION_RECTANGLE_F32
 * @param width Width in length units, finite and greater than zero.
 * @param height Height in length units, finite and greater than zero.
 * @returns Torsion constant in length^4.
 */
export function torsion_rectangle_f32(width: number, height: number): number {
  return call(() => engine().f32.torsionRectangle(f32(width), f32(height)));
}

/**
 * Thin-wall torsion constant of a closed tube; thinness and closure are assumed, in single precision (f32).
 * @customfunction TORSION_THIN_WALL_CLOSED_F32
 * @param enclosed_area Wall mid-line enclosed area in length^2, finite and positive.
 * @param segments Nonempty rows of mid-line length and thickness, finite positive lengths.
 * @returns Torsion constant in length^4.
 */
export function torsion_thin_wall_closed_f32(enclosed_area: number, segments: number[][]): number {
  return call(() => engine().f32.torsionThinWallClosed(f32(enclosed_area), f32pairs(segments)));
}

/**
 * Thin-wall torsion approximation of an open section; thinness is assumed, in single precision (f32).
 * @customfunction TORSION_THIN_WALL_OPEN_APPROX_F32
 * @param segments Nonempty rows of length and thickness, finite positive lengths.
 * @returns Approximate torsion constant in length^4.
 */
export function torsion_thin_wall_open_approx_f32(segments: number[][]): number {
  return call(() => engine().f32.torsionThinWallOpenApprox(f32pairs(segments)));
}

/**
 * Channel with two root fillets on the web.
 * @customfunction CHANNEL_FILLETED
 * @param depth Total height with both flanges, in length units, finite and greater than zero.
 * @param flange_width Flange width with the web, in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, greater than zero and less than half of depth.
 * @param web_thickness Web thickness in length units, finite, greater than zero and less than flange_width.
 * @param root_radius Root radius in length units, finite and not negative; less than the clear run on each side of the root.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function channel_filleted(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
  root_radius: number,
): (number | string)[][] {
  return call(() => [
    Object.values(
      engine().f64.channelFilleted(
        depth,
        flange_width,
        flange_thickness,
        web_thickness,
        root_radius,
      ),
    ).map((value: number | null): number | string => value ?? ""),
  ]);
}

/**
 * Tee with two root fillets under the flange.
 * @customfunction TEE_FILLETED
 * @param depth Total height with both flanges, in length units, finite and greater than zero.
 * @param flange_width Flange width with the web, in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, greater than zero and less than half of depth.
 * @param web_thickness Web thickness in length units, finite, greater than zero and less than flange_width.
 * @param root_radius Root radius in length units, finite and not negative; less than the clear run on each side of the root.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function tee_filleted(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
  root_radius: number,
): (number | string)[][] {
  return call(() => [
    Object.values(
      engine().f64.teeFilleted(depth, flange_width, flange_thickness, web_thickness, root_radius),
    ).map((value: number | null): number | string => value ?? ""),
  ]);
}

/**
 * Angle with one root fillet.
 * @customfunction ANGLE_FILLETED
 * @param leg_x Leg length along x in length units, finite and greater than zero.
 * @param leg_y Leg length along y in length units, finite and greater than zero.
 * @param thickness Leg thickness in length units, finite, greater than zero and less than both legs.
 * @param root_radius Root radius in length units, finite and not negative; less than the clear run on each side of the root.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function angle_filleted(
  leg_x: number,
  leg_y: number,
  thickness: number,
  root_radius: number,
): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.angleFilleted(leg_x, leg_y, thickness, root_radius)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * I beam with two equal flanges that thicken toward the web.
 * @customfunction I_SHAPE_SYMMETRIC_TAPERED
 * @param depth Total height with both flanges, in length units, finite and greater than zero.
 * @param flange_width Flange width with the web, in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, greater than zero and less than half of depth.
 * @param web_thickness Web thickness in length units, finite, greater than zero and less than flange_width.
 * @param slope Flange taper slope, a number without unit, finite and not negative; the flange thickness at the web is flange_thickness plus slope times the flange run, and twice it must be less than depth.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function i_shape_symmetric_tapered(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
  slope: number,
): (number | string)[][] {
  return call(() => [
    Object.values(
      engine().f64.iShapeSymmetricTapered(
        depth,
        flange_width,
        flange_thickness,
        web_thickness,
        slope,
      ),
    ).map((value: number | null): number | string => value ?? ""),
  ]);
}

/**
 * Channel with flanges that thicken toward the web.
 * @customfunction CHANNEL_TAPERED
 * @param depth Total height with both flanges, in length units, finite and greater than zero.
 * @param flange_width Flange width with the web, in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, greater than zero and less than half of depth.
 * @param web_thickness Web thickness in length units, finite, greater than zero and less than flange_width.
 * @param slope Flange taper slope, a number without unit, finite and not negative; the flange thickness at the web is flange_thickness plus slope times the flange run, and twice it must be less than depth.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function channel_tapered(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
  slope: number,
): (number | string)[][] {
  return call(() => [
    Object.values(
      engine().f64.channelTapered(depth, flange_width, flange_thickness, web_thickness, slope),
    ).map((value: number | null): number | string => value ?? ""),
  ]);
}

/** One result cell: a number, a note text, or an Excel error value. */
type UResult = Pick<UncertainScalar, "warnings" | "unavailable">;
type UCell = number | string | Error;

/** An empty standard deviation cell counts as 0. */
function mv(value: number, sd: unknown): Measured {
  const stdDev = sd === null || sd === undefined || sd === "" ? 0 : Number(sd);
  return { value, stdDev };
}

/** Row: value, std_dev, note. An unavailable output has #N/A in two cells and the reason. */
function uRow(output: string, record: UncertainOutput, result: UResult): UCell[] {
  const reason = result.unavailable[output];
  if (reason !== undefined || record.value === null || record.stdDev === null) {
    const text = reason ?? "unavailable";
    return [cellError("#N/A", text), cellError("#N/A", text), text];
  }
  const warning = result.warnings.find((w: string): boolean => w.endsWith(`(${output})`));
  return [record.value, record.stdDev, warning ?? ""];
}

function scalarRow(r: UncertainScalar): UCell[][] {
  return [uRow("j", r, r)];
}

/**
 * Torsion constant of a solid circular shaft with a standard deviation. The name of the plain function cannot take it: a cell holds one number.
 * @customfunction TORSION_CIRCLE_U
 * @param diameter Diameter in length units, finite and greater than zero.
 * @param diameter_sd Standard deviation of the diameter in length units; empty counts as 0.
 * @returns One row: value in length^4, std_dev in length^4, note (empty, or a near_limit warning).
 */
export function torsion_circle_u(diameter: number, diameter_sd: number): UCell[][] {
  return call(() => scalarRow(engine().f64.torsionCircle(mv(diameter, diameter_sd))));
}

/**
 * Torsion constant of a circular tube with standard deviations.
 * @customfunction TORSION_HOLLOW_CIRCLE_U
 * @param diameter Outer diameter in length units, finite and greater than zero.
 * @param thickness Wall thickness in length units, finite, positive, less than diameter/2.
 * @param diameter_sd Standard deviation of the diameter; empty counts as 0.
 * @param thickness_sd Standard deviation of the thickness; empty counts as 0.
 * @returns One row: value in length^4, std_dev in length^4, note (empty, or a near_limit warning).
 */
export function torsion_hollow_circle_u(
  diameter: number,
  thickness: number,
  diameter_sd: number,
  thickness_sd: number,
): UCell[][] {
  return call(() =>
    scalarRow(
      engine().f64.torsionHollowCircle(mv(diameter, diameter_sd), mv(thickness, thickness_sd)),
    ),
  );
}

/**
 * Torsion constant of a solid elliptical shaft with standard deviations.
 * @customfunction TORSION_ELLIPSE_U
 * @param width Full axis width in length units, finite and greater than zero.
 * @param height Full axis height in length units, finite and greater than zero.
 * @param width_sd Standard deviation of the width; empty counts as 0.
 * @param height_sd Standard deviation of the height; empty counts as 0.
 * @returns One row: value in length^4, std_dev in length^4, note (empty, or a near_limit warning).
 */
export function torsion_ellipse_u(
  width: number,
  height: number,
  width_sd: number,
  height_sd: number,
): UCell[][] {
  return call(() =>
    scalarRow(engine().f64.torsionEllipse(mv(width, width_sd), mv(height, height_sd))),
  );
}

/**
 * Torsion constant of a solid equilateral triangle with a standard deviation.
 * @customfunction TORSION_EQUILATERAL_TRIANGLE_U
 * @param side Side length in length units, finite and greater than zero.
 * @param side_sd Standard deviation of the side; empty counts as 0.
 * @returns One row: value in length^4, std_dev in length^4, note (empty, or a near_limit warning).
 */
export function torsion_equilateral_triangle_u(side: number, side_sd: number): UCell[][] {
  return call(() => scalarRow(engine().f64.torsionEquilateralTriangle(mv(side, side_sd))));
}

/**
 * Exact series torsion constant of a solid rectangle with standard deviations.
 * @customfunction TORSION_RECTANGLE_U
 * @param width Width in length units, finite and greater than zero.
 * @param height Height in length units, finite and greater than zero.
 * @param width_sd Standard deviation of the width; empty counts as 0.
 * @param height_sd Standard deviation of the height; empty counts as 0.
 * @returns One row: value in length^4, std_dev in length^4, note (empty, or a near_limit warning).
 */
export function torsion_rectangle_u(
  width: number,
  height: number,
  width_sd: number,
  height_sd: number,
): UCell[][] {
  return call(() =>
    scalarRow(engine().f64.torsionRectangle(mv(width, width_sd), mv(height, height_sd))),
  );
}

type MomentsU = UncertainMoments;

function momentRows(r: MomentsU): UCell[][] {
  return (["ixx", "iyy", "ixy"] as const).map((k): UCell[] => uRow(k, r[k], r));
}

function momentDevs(range: number[][]): unknown[] {
  const row = range[0];
  if (range.length !== 1 || row?.length !== 3)
    throw new SectionsError(
      STATUS.BAD_CALL,
      "bad_call",
      "m_sd",
      "expected one row of 3 deviations",
    );
  return row;
}

/**
 * Shift centroidal moments to parallel axes, with standard deviations.
 * @customfunction SHIFT_U
 * @param m One row of finite ixx, iyy, ixy in length^4.
 * @param area Positive area in length^2.
 * @param dx Signed centroid offset in length units.
 * @param dy Signed centroid offset in length units.
 * @param m_sd One row of 3 standard deviations of ixx, iyy, ixy; empty counts as 0.
 * @param area_sd Standard deviation of the area; empty counts as 0.
 * @param dx_sd Standard deviation of dx; empty counts as 0.
 * @param dy_sd Standard deviation of dy; empty counts as 0.
 * @returns Three rows (ixx, iyy, ixy), each: value in length^4, std_dev in length^4, note.
 */
export function shift_u(
  m: number[][],
  area: number,
  dx: number,
  dy: number,
  m_sd: number[][],
  area_sd: number,
  dx_sd: number,
  dy_sd: number,
): UCell[][] {
  return call(() => {
    const v = moments(m);
    const d = momentDevs(m_sd);
    const r = engine().f64.shift(
      { ixx: mv(v.ixx, d[0]), iyy: mv(v.iyy, d[1]), ixy: mv(v.ixy, d[2]) },
      mv(area, area_sd),
      mv(dx, dx_sd),
      mv(dy, dy_sd),
    );
    return momentRows(r);
  });
}

/**
 * Compute moments about axes turned counterclockwise by an angle, with standard deviations.
 * @customfunction ROTATE_U
 * @param m One row of finite ixx, iyy, ixy in length^4.
 * @param angle Counterclockwise radians.
 * @param m_sd One row of 3 standard deviations of ixx, iyy, ixy; empty counts as 0.
 * @param angle_sd Standard deviation of the angle in radians; empty counts as 0.
 * @returns Three rows (ixx, iyy, ixy), each: value in length^4, std_dev in length^4, note.
 */
export function rotate_u(
  m: number[][],
  angle: number,
  m_sd: number[][],
  angle_sd: number,
): UCell[][] {
  return call(() => {
    const v = moments(m);
    const d = momentDevs(m_sd);
    const r = engine().f64.rotate(
      { ixx: mv(v.ixx, d[0]), iyy: mv(v.iyy, d[1]), ixy: mv(v.ixy, d[2]) },
      mv(angle, angle_sd),
    );
    return momentRows(r);
  });
}

/**
 * Rectangle with its corner at the origin.
 * @customfunction RECTANGLE
 * @param width Width in length units, finite and greater than zero.
 * @param height Height in length units, finite and greater than zero.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function rectangle(width: number, height: number): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.rectangle(width, height)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Solid circle.
 * @customfunction CIRCLE
 * @param diameter Diameter in length units, finite and greater than zero.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function circle(diameter: number): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.circle(diameter)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Circular tube.
 * @customfunction HOLLOW_CIRCLE
 * @param diameter Outer diameter in length units, finite and greater than zero.
 * @param thickness Wall thickness in length units, finite, positive and less than diameter/2.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function hollow_circle(diameter: number, thickness: number): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.hollowCircle(diameter, thickness)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Solid ellipse.
 * @customfunction ELLIPSE
 * @param width Full width in length units, finite and greater than zero.
 * @param height Full height in length units, finite and greater than zero.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function ellipse(width: number, height: number): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.ellipse(width, height)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Hollow ellipse.
 * @customfunction HOLLOW_ELLIPSE
 * @param width Outer width in length units, finite and greater than zero.
 * @param height Outer height in length units, finite and greater than zero.
 * @param inner_width Inner width in length units, finite, positive and less than width.
 * @param inner_height Inner height in length units, finite, positive and less than height.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function hollow_ellipse(
  width: number,
  height: number,
  inner_width: number,
  inner_height: number,
): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.hollowEllipse(width, height, inner_width, inner_height)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Triangle on a horizontal base.
 * @customfunction TRIANGLE
 * @param base Base length in length units, finite and greater than zero.
 * @param height Height in length units, finite and greater than zero.
 * @param apex_offset Horizontal offset of the apex from the base start, in length units, finite.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function triangle(base: number, height: number, apex_offset: number): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.triangle(base, height, apex_offset)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Trapezoid with horizontal parallel sides.
 * @customfunction TRAPEZOID
 * @param bottom_width Bottom width in length units, finite and greater than zero.
 * @param top_width Top width in length units, finite and greater than zero.
 * @param height Height in length units, finite and greater than zero.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function trapezoid(
  bottom_width: number,
  top_width: number,
  height: number,
): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.trapezoid(bottom_width, top_width, height)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Regular polygon.
 * @customfunction REGULAR_POLYGON
 * @param sides Number of sides, a whole number of 3 or more.
 * @param circumradius Circumradius in length units, finite and greater than zero.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function regular_polygon(sides: number, circumradius: number): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.regularPolygon(sides, circumradius)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * I beam with equal flanges and sharp corners.
 * @customfunction I_SHAPE_SYMMETRIC
 * @param depth Total depth in length units, finite and greater than zero.
 * @param flange_width Flange width in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, positive and less than depth/2.
 * @param web_thickness Web thickness in length units, finite, positive and less than flange_width.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function i_shape_symmetric(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
): (number | string)[][] {
  return call(() => [
    Object.values(
      engine().f64.iShapeSymmetric(depth, flange_width, flange_thickness, web_thickness),
    ).map((value: number | null): number | string => value ?? ""),
  ]);
}

/**
 * Channel section with sharp corners.
 * @customfunction CHANNEL
 * @param depth Total depth in length units, finite and greater than zero.
 * @param flange_width Flange width in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, positive and less than depth/2.
 * @param web_thickness Web thickness in length units, finite, positive and less than flange_width.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function channel(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.channel(depth, flange_width, flange_thickness, web_thickness)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Angle section with unequal legs.
 * @customfunction ANGLE
 * @param leg_x Leg length along x in length units, finite and greater than zero.
 * @param leg_y Leg length along y in length units, finite and greater than zero.
 * @param thickness Leg thickness in length units, finite, positive and less than both legs.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function angle(leg_x: number, leg_y: number, thickness: number): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.angle(leg_x, leg_y, thickness)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Z section with sharp corners.
 * @customfunction Z_SHAPE
 * @param depth Total depth in length units, finite and greater than zero.
 * @param flange_width Flange width in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, positive and less than depth/2.
 * @param web_thickness Web thickness in length units, finite, positive and less than flange_width.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function z_shape(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.zShape(depth, flange_width, flange_thickness, web_thickness)).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

const SHAPE_NAMES = [
  "rectangle",
  "circle",
  "hollow_circle",
  "hollow_rectangle",
  "ellipse",
  "hollow_ellipse",
  "triangle",
  "trapezoid",
  "regular_polygon",
  "circular_sector",
  "circular_segment",
  "semicircle",
  "i_shape",
  "i_shape_symmetric",
  "channel",
  "tee",
  "angle",
  "angle_equal",
  "z_shape",
];

function parts(range: number[][], round: (x: number) => number): Part[] {
  return range.map((row: number[]): Part => {
    const [shape, ...rest] = row;
    const name = SHAPE_NAMES[shape ?? -1];
    if (row.length !== 11 || name === undefined)
      throw new SectionsError(
        STATUS.BAD_CALL,
        "bad_call",
        "range",
        "expected 11 columns and a shape number from 0 to 18",
      );
    return {
      shape: name,
      params: rest.slice(0, 6).map(round),
      dx: round(rest[6] ?? 0),
      dy: round(rest[7] ?? 0),
      angle: round(rest[8] ?? 0),
      weight: round(rest[9] ?? 0),
    };
  });
}

/**
 * Composite of shape parts.
 * @customfunction COMPOSITE
 * @param range One row for each part: shape number (0 rectangle, 1 circle, 2 hollow_circle, 3 hollow_rectangle, 4 ellipse, 5 hollow_ellipse, 6 triangle, 7 trapezoid, 8 regular_polygon, 9 circular_sector, 10 circular_segment, 11 semicircle, 12 i_shape, 13 i_shape_symmetric, 14 channel, 15 tee, 16 angle, 17 angle_equal, 18 z_shape), six shape parameters (unused ones 0), dx, dy, angle in radians, weight (1 solid, -1 hole).
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function composite(range: number[][]): (number | string)[][] {
  return call(() => [
    Object.values(engine().f64.composite(parts(range, (x: number): number => x))).map(
      (value: number | null): number | string => value ?? "",
    ),
  ]);
}

/**
 * Rectangle with its corner at the origin, in single precision (f32).
 * @customfunction RECTANGLE_F32
 * @param width Width in length units, finite and greater than zero.
 * @param height Height in length units, finite and greater than zero.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function rectangle_f32(width: number, height: number): (number | string)[][] {
  return call(() => [cells(engine().f32.rectangle(f32(width), f32(height)))]);
}

/**
 * Solid circle, in single precision (f32).
 * @customfunction CIRCLE_F32
 * @param diameter Diameter in length units, finite and greater than zero.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function circle_f32(diameter: number): (number | string)[][] {
  return call(() => [cells(engine().f32.circle(f32(diameter)))]);
}

/**
 * Circular tube, in single precision (f32).
 * @customfunction HOLLOW_CIRCLE_F32
 * @param diameter Outer diameter in length units, finite and greater than zero.
 * @param thickness Wall thickness in length units, finite, positive and less than diameter/2.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function hollow_circle_f32(diameter: number, thickness: number): (number | string)[][] {
  return call(() => [cells(engine().f32.hollowCircle(f32(diameter), f32(thickness)))]);
}

/**
 * Solid ellipse, in single precision (f32).
 * @customfunction ELLIPSE_F32
 * @param width Full width in length units, finite and greater than zero.
 * @param height Full height in length units, finite and greater than zero.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function ellipse_f32(width: number, height: number): (number | string)[][] {
  return call(() => [cells(engine().f32.ellipse(f32(width), f32(height)))]);
}

/**
 * Hollow ellipse, in single precision (f32).
 * @customfunction HOLLOW_ELLIPSE_F32
 * @param width Outer width in length units, finite and greater than zero.
 * @param height Outer height in length units, finite and greater than zero.
 * @param inner_width Inner width in length units, finite, positive and less than width.
 * @param inner_height Inner height in length units, finite, positive and less than height.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function hollow_ellipse_f32(
  width: number,
  height: number,
  inner_width: number,
  inner_height: number,
): (number | string)[][] {
  return call(() => [
    cells(engine().f32.hollowEllipse(f32(width), f32(height), f32(inner_width), f32(inner_height))),
  ]);
}

/**
 * Triangle on a horizontal base, in single precision (f32).
 * @customfunction TRIANGLE_F32
 * @param base Base length in length units, finite and greater than zero.
 * @param height Height in length units, finite and greater than zero.
 * @param apex_offset Horizontal offset of the apex from the base start, in length units, finite.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function triangle_f32(
  base: number,
  height: number,
  apex_offset: number,
): (number | string)[][] {
  return call(() => [cells(engine().f32.triangle(f32(base), f32(height), f32(apex_offset)))]);
}

/**
 * Trapezoid with horizontal parallel sides, in single precision (f32).
 * @customfunction TRAPEZOID_F32
 * @param bottom_width Bottom width in length units, finite and greater than zero.
 * @param top_width Top width in length units, finite and greater than zero.
 * @param height Height in length units, finite and greater than zero.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function trapezoid_f32(
  bottom_width: number,
  top_width: number,
  height: number,
): (number | string)[][] {
  return call(() => [
    cells(engine().f32.trapezoid(f32(bottom_width), f32(top_width), f32(height))),
  ]);
}

/**
 * Regular polygon, in single precision (f32).
 * @customfunction REGULAR_POLYGON_F32
 * @param sides Number of sides, a whole number of 3 or more.
 * @param circumradius Circumradius in length units, finite and greater than zero.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function regular_polygon_f32(sides: number, circumradius: number): (number | string)[][] {
  return call(() => [cells(engine().f32.regularPolygon(f32(sides), f32(circumradius)))]);
}

/**
 * I beam with equal flanges and sharp corners, in single precision (f32).
 * @customfunction I_SHAPE_SYMMETRIC_F32
 * @param depth Total depth in length units, finite and greater than zero.
 * @param flange_width Flange width in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, positive and less than depth/2.
 * @param web_thickness Web thickness in length units, finite, positive and less than flange_width.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function i_shape_symmetric_f32(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
): (number | string)[][] {
  return call(() => [
    cells(
      engine().f32.iShapeSymmetric(
        f32(depth),
        f32(flange_width),
        f32(flange_thickness),
        f32(web_thickness),
      ),
    ),
  ]);
}

/**
 * Channel section with sharp corners, in single precision (f32).
 * @customfunction CHANNEL_F32
 * @param depth Total depth in length units, finite and greater than zero.
 * @param flange_width Flange width in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, positive and less than depth/2.
 * @param web_thickness Web thickness in length units, finite, positive and less than flange_width.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function channel_f32(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
): (number | string)[][] {
  return call(() => [
    cells(
      engine().f32.channel(
        f32(depth),
        f32(flange_width),
        f32(flange_thickness),
        f32(web_thickness),
      ),
    ),
  ]);
}

/**
 * Angle section with unequal legs, in single precision (f32).
 * @customfunction ANGLE_F32
 * @param leg_x Leg length along x in length units, finite and greater than zero.
 * @param leg_y Leg length along y in length units, finite and greater than zero.
 * @param thickness Leg thickness in length units, finite, positive and less than both legs.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function angle_f32(leg_x: number, leg_y: number, thickness: number): (number | string)[][] {
  return call(() => [cells(engine().f32.angle(f32(leg_x), f32(leg_y), f32(thickness)))]);
}

/**
 * Z section with sharp corners, in single precision (f32).
 * @customfunction Z_SHAPE_F32
 * @param depth Total depth in length units, finite and greater than zero.
 * @param flange_width Flange width in length units, finite and greater than zero.
 * @param flange_thickness Flange thickness in length units, finite, positive and less than depth/2.
 * @param web_thickness Web thickness in length units, finite, positive and less than flange_width.
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function z_shape_f32(
  depth: number,
  flange_width: number,
  flange_thickness: number,
  web_thickness: number,
): (number | string)[][] {
  return call(() => [
    cells(
      engine().f32.zShape(f32(depth), f32(flange_width), f32(flange_thickness), f32(web_thickness)),
    ),
  ]);
}

/**
 * Composite of shape parts, in single precision (f32).
 * @customfunction COMPOSITE_F32
 * @param range One row for each part: shape number (0 rectangle, 1 circle, 2 hollow_circle, 3 hollow_rectangle, 4 ellipse, 5 hollow_ellipse, 6 triangle, 7 trapezoid, 8 regular_polygon, 9 circular_sector, 10 circular_segment, 11 semicircle, 12 i_shape, 13 i_shape_symmetric, 14 channel, 15 tee, 16 angle, 17 angle_equal, 18 z_shape), six shape parameters (unused ones 0), dx, dy, angle in radians, weight (1 solid, -1 hole).
 * @returns One row of 24 cells in the order of POLYGON; the cells that are not computed are blank.
 */
export function composite_f32(range: number[][]): (number | string)[][] {
  return call(() => [cells(engine().f32.composite(parts(range, f32)))]);
}
