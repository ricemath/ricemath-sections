/** Numeric statuses returned by the module. @type {Readonly<Record<string, number>>} */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, TOO_FEW_VERTICES: 2, ZERO_AREA: 3, OUT_OF_RANGE: 4,
  NULL_POINTER: 5, PANIC: 6, UNKNOWN_ERROR: 7, BAD_CALL: 100,
});

/** Error details copied from the module's error record. */
export class SectionsError extends Error {
  /** @override */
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

/** @type {readonly [string, string, number][]} */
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
  ["iShapeSymmetricFilleted", "i_shape_symmetric_filleted", 5],
  ["hollowRectangleRounded", "hollow_rectangle_rounded", 4],
  ["channelFilleted", "channel_filleted", 5], ["teeFilleted", "tee_filleted", 5],
  ["angleFilleted", "angle_filleted", 4], ["iShapeSymmetricTapered", "i_shape_symmetric_tapered", 5],
  ["channelTapered", "channel_tapered", 5],
];
const sectionFields = [
  "area", "cx", "cy", "ixx", "iyy", "ixy", "polar", "i1", "i2", "theta",
  "rx", "ry", "r1", "r2", "c_left", "c_right", "c_bottom", "c_top",
  "zx_bottom", "zx_top", "zy_left", "zy_right", "zpx", "zpy",
];
/** @typedef {{ixx: number, iyy: number, ixy: number}} MomentsArg */
/** @typedef {{shape: string, params: number[], dx: number, dy: number, angle: number, weight: number}} PartArg */
/** @typedef {[number, number][]} Vertices */
/** @typedef {[number, number, number][]} Triangles */
/**
 * @typedef {object} RawExports Exports of the module that this file calls.
 * @property {WebAssembly.Memory} memory
 * @property {() => number} rm_sections_wasm_version
 * @property {() => number} rm_sections_wasm_function_count
 * @property {(index: number) => number} rm_sections_wasm_function_name
 * @property {(status: number) => number} rm_sections_wasm_status_name
 * @property {(count: number) => number} rm_sections_wasm_args
 * @property {() => number} rm_sections_wasm_error_ptr
 * @property {() => number} rm_sections_wasm_result_len
 * @property {() => number} rm_sections_wasm_result_ptr
 * @property {(number: number) => number} rm_sections_wasm_call
 * @property {(number: number) => number} rm_sections_wasm_call_f32
 * @property {(number: number) => number} rm_sections_wasm_call_u
 * @property {(number: number) => number} rm_sections_wasm_call_f32_u
 */

/**
 * @param {readonly string[]} fields
 * @param {ArrayLike<number | null>} values
 * @returns {Record<string, number | null>}
 */
const objectOf = (fields, values) => Object.fromEntries(fields.map((key, i) => [key, values[i]]));
/** @param {ArrayLike<number>} values */
const sectionOf = (values) => Object.freeze(objectOf(sectionFields, Array.from(values,
  (/** @type {number} */ value, /** @type {number} */ i) => i >= 22 && Number.isNaN(value) ? null : value,
)));
/** @param {ArrayLike<number>} values */
const momentsOf = (values) => objectOf(["ixx", "iyy", "ixy"], values);
/** @param {MomentsArg} m */
const momentArgs = (m) => [m.ixx, m.iyy, m.ixy];

/** File name of the module packaged next to this file. */
const packagedModule = "sections.wasm";

/** Read the packaged module: node:fs in Node (file: URL), fetch in a browser.
 * @returns {Promise<BufferSource>}
 */
async function packagedBytes() {
  const url = new URL(packagedModule, import.meta.url);
  if (url.protocol === "file:") {
    // Names in variables keep browser bundlers and the DOM-only type check away from the Node modules.
    const fsName = "node:fs/promises";
    const urlName = "node:url";
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot load ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate bytes or a compiled module without imports. With no argument, load the packaged
 * sections.wasm next to this file.
 * @param {BufferSource | WebAssembly.Module} [source]
 * @returns {Promise<import('./sections.js').Sections>} See sections.d.ts for result types.
 */
export async function load(source) {
  /** @type {WebAssembly.Instance | WebAssembly.WebAssemblyInstantiatedSource} */
  const made = await WebAssembly.instantiate(/** @type {any} */ (source ?? await packagedBytes()), {});
  const instance = made instanceof WebAssembly.Instance ? made : made.instance;
  const exports = /** @type {RawExports} */ (/** @type {unknown} */ (instance.exports));
  const decoder = new TextDecoder();
  /** @param {number} address @param {number} [length] */
  const text = (address, length) => {
    const bytes = new Uint8Array(exports.memory.buffer, address, length);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  const version = text(exports.rm_sections_wasm_version());
  const functionNames = Object.freeze(Array.from(
    { length: exports.rm_sections_wasm_function_count() },
    (_, /** @type {number} */ i) => text(exports.rm_sections_wasm_function_name(i)),
  ));
  /** @param {string} reason @returns {never} */
  const badCall = (reason) => {
    throw new SectionsError(STATUS.BAD_CALL, text(exports.rm_sections_wasm_status_name(STATUS.BAD_CALL)), "", reason);
  };
  /** @param {(number: number) => number} invoke @param {(number: number) => number} invokeU */
  const functions = (invoke, invokeU) => {
    /** @param {string} name @param {ArrayLike<number>} args @param {(number: number) => number} [run] */
    const call = (name, args, run = invoke) => {
      const number = functionNames.indexOf(name);
      if (number < 0) badCall("unknown function");
      const address = exports.rm_sections_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      const status = run(number);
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
    /** @param {unknown} x @returns {boolean} */
    const isRecord = (x) => typeof x === "object" && x !== null && "value" in x && "stdDev" in x;
    /** @param {unknown} x @param {string} input @returns {[number, number]} */
    const measured = (x, input) => {
      if (typeof x === "number") return [x, 0];
      if (typeof x === "object" && x !== null && x.constructor?.name === "Uncertain") {
        throw new TypeError(`${input}: an Uncertain object of the RiceMath uncertain library is not accepted: its correlations would be lost; pass { value, stdDev }`);
      }
      if (!isRecord(x)) throw new TypeError(`${input} must be a number or a { value, stdDev } record`);
      const { value, stdDev } = /** @type {{value: number, stdDev: number}} */ (x);
      if (typeof value !== "number" || typeof stdDev !== "number") throw new TypeError(`${input}: value and stdDev must be numbers`);
      return [value, stdDev];
    };
    /** Uncertain call. Look for a record only when an argument is not a number.
     * @param {string} name @param {string[]} inputs @param {string[]} outputs @param {unknown[]} args */
    const uncertain = (name, inputs, outputs, args) => {
      const flat = args.flatMap((a, i) => (inputs.length > args.length && i === 0 && typeof a === "object" && !isRecord(a)
        ? ["ixx", "iyy", "ixy"].map((k) => /** @type {Record<string, unknown>} */ (a)[k]) : [a]));
      if (flat.length !== inputs.length) badCall("wrong argument count");
      const pairs = flat.map((x, i) => measured(x, inputs[i]));
      const values = call(name, pairs.flat(), invokeU);
      const n = inputs.length;
      /** @type {string[]} */ const warnings = [];
      /** @type {Record<string, string>} */ const unavailable = {};
      const out = outputs.map((output, k) => {
        const at = k * (3 + n);
        const note = values[at + 2];
        const gradient = Array.from(values.subarray(at + 3, at + 3 + n));
        if ((note & 255) === 2) {
          unavailable[output] = "no correct stdDev: a formula seam is a jump here";
          return { value: null, stdDev: null, gradient };
        }
        if ((note & 255) === 1) {
          const input = inputs[(note >> 8) - 1] ?? "an input";
          warnings.push(`near_limit: ${input} is within 2 standard deviations of its limit or of a formula seam (${output})`);
        }
        return { value: values[at], stdDev: values[at + 1], gradient };
      });
      for (const w of warnings) console.warn(w);
      return outputs.length === 1 && outputs[0] === "j"
        ? { ...out[0], warnings, unavailable }
        : { ...Object.fromEntries(outputs.map((o, k) => [o, out[k]])), warnings, unavailable };
    };
    /** @param {unknown[]} args */
    const plain = (args) => args.every((a) => typeof a === "number");
    /** @param {string} name @param {string[]} inputs */
    const scalar = (name, inputs) => (/** @type {unknown[]} */ ...args) =>
      plain(args) ? call(name, /** @type {number[]} */ (args))[0] : uncertain(name, inputs, ["j"], args);
    /** @type {Record<string, any>} */
    const api = { call };
    for (const [member, name, count] of shapes) {
      api[member] = (/** @type {number[]} */ ...args) => {
        if (args.length !== count) badCall("wrong argument count");
        return sectionOf(call(name, args));
      };
    }
    Object.assign(api, {
      polygon: (/** @type {Vertices} */ vertices) => sectionOf(call("polygon", vertices.flat())),
      composite: (/** @type {PartArg[]} */ parts) => sectionOf(call("composite", parts.flatMap((part) => {
        const shape = shapes.find(([member, name]) => member === part.shape || name === part.shape);
        if (!shape) badCall("bad shape");
        if (part.params.length > 6) badCall("too many shape parameters");
        return [functionNames.indexOf(shape[1]), ...Array.from({ length: 6 },
          (_, /** @type {number} */ i) => part.params[i] ?? 0), part.dx, part.dy, part.angle, part.weight];
      }))),
      torsionCircle: scalar("torsion_circle", ["diameter"]),
      torsionHollowCircle: scalar("torsion_hollow_circle", ["diameter", "thickness"]),
      torsionEllipse: scalar("torsion_ellipse", ["width", "height"]),
      torsionEquilateralTriangle: scalar("torsion_equilateral_triangle", ["side"]),
      torsionRectangle: scalar("torsion_rectangle", ["width", "height"]),
      torsionThinWallClosed: (/** @type {number} */ area, /** @type {Vertices} */ segments) =>
        call("torsion_thin_wall_closed", [area, ...segments.flat()])[0],
      torsionThinWallOpenApprox: (/** @type {Vertices} */ segments) =>
        call("torsion_thin_wall_open_approx", segments.flat())[0],
      femTorsionConstant: (/** @type {Vertices} */ nodes, /** @type {Triangles} */ triangles) =>
        call("fem_torsion_constant", [nodes.length, ...nodes.flat(), ...triangles.flat()])[0],
      femWarpingConstant: (/** @type {Vertices} */ nodes, /** @type {Triangles} */ triangles) =>
        call("fem_warping_constant", [nodes.length, ...nodes.flat(), ...triangles.flat()])[0],
      femShearCentre: (/** @type {Vertices} */ nodes, /** @type {Triangles} */ triangles) => {
        const [x, y] = call("fem_shear_centre", [nodes.length, ...nodes.flat(), ...triangles.flat()]);
        return { x, y };
      },
      femShearAreasPilkey: (/** @type {Vertices} */ nodes, /** @type {Triangles} */ triangles,
        /** @type {number} */ poissonRatio) =>
        objectOf(["asy", "asz", "ky", "kz"],
          call("fem_shear_areas_pilkey", [poissonRatio, nodes.length, ...nodes.flat(), ...triangles.flat()])),
      femShearAreasCowper: (/** @type {Vertices} */ nodes, /** @type {Triangles} */ triangles,
        /** @type {number} */ poissonRatio) =>
        objectOf(["asy", "asz", "ky", "kz"],
          call("fem_shear_areas_cowper", [poissonRatio, nodes.length, ...nodes.flat(), ...triangles.flat()])),
      polygonPlastic: (/** @type {Vertices} */ vertices) =>
        objectOf(["zpx", "zpy", "xPna", "yPna"], call("polygon_plastic", vertices.flat())),
      shift: (/** @type {any} */ m, /** @type {any} */ area, /** @type {any} */ dx, /** @type {any} */ dy) =>
        plain([m.ixx, m.iyy, m.ixy, area, dx, dy]) ? momentsOf(call("shift", [...momentArgs(m), area, dx, dy]))
          : uncertain("shift", ["ixx", "iyy", "ixy", "area", "dx", "dy"], ["ixx", "iyy", "ixy"], [m, area, dx, dy]),
      rotate: (/** @type {any} */ m, /** @type {any} */ angle) =>
        plain([m.ixx, m.iyy, m.ixy, angle]) ? momentsOf(call("rotate", [...momentArgs(m), angle]))
          : uncertain("rotate", ["ixx", "iyy", "ixy", "angle"], ["ixx", "iyy", "ixy"], [m, angle]),
      principal: (/** @type {any} */ m) =>
        plain(momentArgs(m)) ? objectOf(["i1", "i2", "theta"], call("principal", momentArgs(m)))
          : uncertain("principal", ["ixx", "iyy", "ixy"], ["i1", "i2", "theta"], [m]),
    });
    return /** @type {import('./sections.js').Functions} */ (api);
  };
  return { version, exports: instance.exports, functionNames,
    f64: functions(exports.rm_sections_wasm_call, exports.rm_sections_wasm_call_u),
    f32: functions(exports.rm_sections_wasm_call_f32, exports.rm_sections_wasm_call_f32_u) };
}
