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
  TORSION_THIN_WALL_CLOSED: functions.torsion_thin_wall_closed,
  TORSION_THIN_WALL_OPEN_APPROX: functions.torsion_thin_wall_open_approx,
  SHIFT: functions.shift,
  ROTATE: functions.rotate,
  PRINCIPAL: functions.principal,
  POLYGON_PLASTIC: functions.polygon_plastic,
  POLYGON: functions.polygon,
  CIRCULAR_SECTOR: functions.circular_sector,
  CIRCULAR_SEGMENT: functions.circular_segment,
  HOLLOW_RECTANGLE: functions.hollow_rectangle,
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
