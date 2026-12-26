import { load } from "../../wasm/js/sections.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): Promise<void> };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

const registrations = {
  TORSION_CIRCLE: functions.torsion_circle,
  TORSION_HOLLOW_CIRCLE: functions.torsion_hollow_circle,
  TORSION_ELLIPSE: functions.torsion_ellipse,
  TORSION_EQUILATERAL_TRIANGLE: functions.torsion_equilateral_triangle,
  TORSION_RECTANGLE: functions.torsion_rectangle,
  TORSION_CIRCLE_U: functions.torsion_circle_u,
  TORSION_HOLLOW_CIRCLE_U: functions.torsion_hollow_circle_u,
  TORSION_ELLIPSE_U: functions.torsion_ellipse_u,
  TORSION_EQUILATERAL_TRIANGLE_U: functions.torsion_equilateral_triangle_u,
  TORSION_RECTANGLE_U: functions.torsion_rectangle_u,
  SHIFT_U: functions.shift_u,
  ROTATE_U: functions.rotate_u,
  TORSION_THIN_WALL_CLOSED: functions.torsion_thin_wall_closed,
  TORSION_THIN_WALL_OPEN_APPROX: functions.torsion_thin_wall_open_approx,
  SHIFT: functions.shift,
  ROTATE: functions.rotate,
  PRINCIPAL: functions.principal,
  ANGLE_EQUAL: functions.angle_equal,
  PRINCIPAL_U: functions.principal_u,
  POLYGON_PLASTIC: functions.polygon_plastic,
  POLYGON: functions.polygon,
  CIRCULAR_SECTOR: functions.circular_sector,
  CIRCULAR_SEGMENT: functions.circular_segment,
  HOLLOW_RECTANGLE: functions.hollow_rectangle,
  RECTANGLE: functions.rectangle,
  CIRCLE: functions.circle,
  HOLLOW_CIRCLE: functions.hollow_circle,
  ELLIPSE: functions.ellipse,
  HOLLOW_ELLIPSE: functions.hollow_ellipse,
  TRIANGLE: functions.triangle,
  TRAPEZOID: functions.trapezoid,
  REGULAR_POLYGON: functions.regular_polygon,
  I_SHAPE_SYMMETRIC: functions.i_shape_symmetric,
  CHANNEL: functions.channel,
  ANGLE: functions.angle,
  Z_SHAPE: functions.z_shape,
  COMPOSITE: functions.composite,
  RECTANGLE_F32: functions.rectangle_f32,
  CIRCLE_F32: functions.circle_f32,
  HOLLOW_CIRCLE_F32: functions.hollow_circle_f32,
  ELLIPSE_F32: functions.ellipse_f32,
  HOLLOW_ELLIPSE_F32: functions.hollow_ellipse_f32,
  TRIANGLE_F32: functions.triangle_f32,
  TRAPEZOID_F32: functions.trapezoid_f32,
  REGULAR_POLYGON_F32: functions.regular_polygon_f32,
  I_SHAPE_SYMMETRIC_F32: functions.i_shape_symmetric_f32,
  CHANNEL_F32: functions.channel_f32,
  ANGLE_F32: functions.angle_f32,
  Z_SHAPE_F32: functions.z_shape_f32,
  COMPOSITE_F32: functions.composite_f32,
  I_SHAPE: functions.i_shape,
  SEMICIRCLE: functions.semicircle,
  TEE: functions.tee,
  HOLLOW_RECTANGLE_ROUNDED: functions.hollow_rectangle_rounded,
  I_SHAPE_SYMMETRIC_FILLETED: functions.i_shape_symmetric_filleted,
  CHANNEL_FILLETED: functions.channel_filleted,
  TEE_FILLETED: functions.tee_filleted,
  ANGLE_FILLETED: functions.angle_filleted,
  I_SHAPE_SYMMETRIC_TAPERED: functions.i_shape_symmetric_tapered,
  CHANNEL_TAPERED: functions.channel_tapered,
  FEM_TORSION_CONSTANT: functions.fem_torsion_constant,
  FEM_WARPING_CONSTANT: functions.fem_warping_constant,
  FEM_SHEAR_CENTRE: functions.fem_shear_centre,
  FEM_SHEAR_AREAS_PILKEY: functions.fem_shear_areas_pilkey,
  FEM_SHEAR_AREAS_COWPER: functions.fem_shear_areas_cowper,
  CIRCULAR_SECTOR_F32: functions.circular_sector_f32,
  CIRCULAR_SEGMENT_F32: functions.circular_segment_f32,
  HOLLOW_RECTANGLE_F32: functions.hollow_rectangle_f32,
  I_SHAPE_F32: functions.i_shape_f32,
  SEMICIRCLE_F32: functions.semicircle_f32,
  TEE_F32: functions.tee_f32,
  POLYGON_PLASTIC_F32: functions.polygon_plastic_f32,
  PRINCIPAL_F32: functions.principal_f32,
  ROTATE_F32: functions.rotate_f32,
  SHIFT_F32: functions.shift_f32,
  TORSION_CIRCLE_F32: functions.torsion_circle_f32,
  TORSION_ELLIPSE_F32: functions.torsion_ellipse_f32,
  TORSION_EQUILATERAL_TRIANGLE_F32: functions.torsion_equilateral_triangle_f32,
  TORSION_HOLLOW_CIRCLE_F32: functions.torsion_hollow_circle_f32,
  TORSION_RECTANGLE_F32: functions.torsion_rectangle_f32,
  TORSION_THIN_WALL_CLOSED_F32: functions.torsion_thin_wall_closed_f32,
  TORSION_THIN_WALL_OPEN_APPROX_F32: functions.torsion_thin_wall_open_approx_f32,
};

void Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ricemath_sections_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Cannot load sections module: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
}).catch(console.error);
