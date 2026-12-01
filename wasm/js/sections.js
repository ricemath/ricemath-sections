/** Numeric statuses returned by the module. @type {Readonly<Record<string, number>>} */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, TOO_FEW_VERTICES: 2, ZERO_AREA: 3, OUT_OF_RANGE: 4,
  NULL_POINTER: 5, PANIC: 6, UNKNOWN_ERROR: 7, BAD_CALL: 100,
});

/** Error details copied from the module's error record. */
export class SectionsError extends Error {
  name = "SectionsError";
  /** @param {number} status @param {string} code @param {string} input
   * @param {string} reason @param {number} count */
  constructor(status, code, input = "", reason = "", count = 0) {
    const detail = [input, reason].filter(Boolean).join(" ");
    super(`${code} (status ${status})${detail ? `: ${detail}` : ""}`);
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
    this.count = count;
  }
}

const shapes = [
  ["rectangle", "rectangle", 2], ["circle", "circle", 1],
  ["hollowCircle", "hollow_circle", 2], ["hollowRectangle", "hollow_rectangle", 3],
  ["ellipse", "ellipse", 2], ["hollowEllipse", "hollow_ellipse", 4],
  ["triangle", "triangle", 3], ["trapezoid", "trapezoid", 3],
  ["regularPolygon", "regular_polygon", 2], ["circularSector", "circular_sector", 2],
  ["circularSegment", "circular_segment", 2], ["semicircle", "semicircle", 1],
  ["iShape", "i_shape", 6], ["iShapeSymmetric", "i_shape_symmetric", 4],
  ["channel", "channel", 4], ["tee", "tee", 4],
  ["angle", "angle", 3], ["angleEqual", "angle_equal", 2], ["zShape", "z_shape", 4],
];
const sectionFields = [
  "area", "cx", "cy", "ixx", "iyy", "ixy", "polar", "i1", "i2", "theta",
  "rx", "ry", "r1", "r2", "c_left", "c_right", "c_bottom", "c_top",
  "zx_bottom", "zx_top", "zy_left", "zy_right", "zpx", "zpy",
];
const objectOf = (fields, values) => Object.fromEntries(fields.map((key, i) => [key, values[i]]));
const sectionOf = (values) => Object.freeze(objectOf(sectionFields, Array.from(values,
  (value, i) => i >= 22 && Number.isNaN(value) ? null : value,
)));
const momentsOf = (values) => objectOf(["ixx", "iyy", "ixy"], values);
const momentArgs = (m) => [m.ixx, m.iyy, m.ixy];

/** Instantiate bytes or a compiled module without imports.
 * @param {BufferSource | WebAssembly.Module} source
 * @returns {Promise<import('./sections.js').Sections>} See sections.d.ts for result types.
 */
export async function load(source) {
  const made = await WebAssembly.instantiate(source, {});
  const instance = made instanceof WebAssembly.Instance ? made : made.instance;
  const exports = instance.exports;
  const decoder = new TextDecoder();
  const text = (address, length) => {
    const bytes = new Uint8Array(exports.memory.buffer, address, length);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  const version = text(exports.rm_sections_wasm_version());
  const functionNames = Object.freeze(Array.from(
    { length: exports.rm_sections_wasm_function_count() },
    (_, i) => text(exports.rm_sections_wasm_function_name(i)),
  ));
  const badCall = (reason) => {
    throw new SectionsError(STATUS.BAD_CALL, text(exports.rm_sections_wasm_status_name(STATUS.BAD_CALL)), "", reason);
  };
  const functions = (invoke) => {
    const call = (name, args) => {
      const number = functionNames.indexOf(name);
      if (number < 0) badCall("unknown function");
      const address = exports.rm_sections_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      const status = invoke(number);
      if (status !== STATUS.OK) {
        const pointer = exports.rm_sections_wasm_error_ptr();
        const record = new DataView(exports.memory.buffer, pointer, 120);
        const count = Number(record.getBigUint64(0, true));
        const errorStatus = record.getInt32(8, true);
        const input = text(pointer + 12, 28);
        const reason = text(pointer + 40, 80);
        const code = text(exports.rm_sections_wasm_status_name(errorStatus));
        throw new SectionsError(errorStatus, code, input, reason, count);
      }
      const length = exports.rm_sections_wasm_result_len();
      const pointer = exports.rm_sections_wasm_result_ptr();
      return new Float64Array(new Float64Array(exports.memory.buffer, pointer, length));
    };
    const api = { call };
    for (const [member, name, count] of shapes) {
      api[member] = (...args) => {
        if (args.length !== count) badCall("wrong argument count");
        return sectionOf(call(name, args));
      };
    }
    Object.assign(api, {
      polygon: (vertices) => sectionOf(call("polygon", vertices.flat())),
      composite: (parts) => sectionOf(call("composite", parts.flatMap((part) => {
        const shape = shapes.find(([member, name]) => member === part.shape || name === part.shape);
        if (!shape) badCall("bad shape");
        if (part.params.length > 6) badCall("too many shape parameters");
        return [functionNames.indexOf(shape[1]), ...Array.from({ length: 6 },
          (_, i) => part.params[i] ?? 0), part.dx, part.dy, part.angle, part.weight];
      }))),
      torsionCircle: (diameter) => call("torsion_circle", [diameter])[0],
      torsionHollowCircle: (diameter, thickness) => call("torsion_hollow_circle", [diameter, thickness])[0],
      torsionEllipse: (width, height) => call("torsion_ellipse", [width, height])[0],
      torsionEquilateralTriangle: (side) => call("torsion_equilateral_triangle", [side])[0],
      torsionRectangle: (width, height) => call("torsion_rectangle", [width, height])[0],
      torsionThinWallClosed: (area, segments) => call("torsion_thin_wall_closed", [area, ...segments.flat()])[0],
      torsionThinWallOpenApprox: (segments) => call("torsion_thin_wall_open_approx", segments.flat())[0],
      polygonPlastic: (vertices) => objectOf(["zpx", "zpy", "xPna", "yPna"], call("polygon_plastic", vertices.flat())),
      shift: (m, area, dx, dy) => momentsOf(call("shift", [...momentArgs(m), area, dx, dy])),
      rotate: (m, angle) => momentsOf(call("rotate", [...momentArgs(m), angle])),
      principal: (m) => objectOf(["i1", "i2", "theta"], call("principal", momentArgs(m))),
    });
    return api;
  };
  return { version, exports, functionNames,
    f64: functions(exports.rm_sections_wasm_call), f32: functions(exports.rm_sections_wasm_call_f32) };
}
