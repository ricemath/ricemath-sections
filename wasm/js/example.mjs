import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync(process.argv[2]));
const show = (label, o, keys, p) =>
  console.log(`${label}: ` + keys.map((k) => `${k}=${o[k] === null ? "null" : o[k].toPrecision(p)}`).join(" "));
const rect = (width, height) => ({ shape: "rectangle", params: [width, height], dx: 0, dy: 0, angle: 0, weight: 1 });
show("hollowCircle f64", m.f64.hollowCircle(100, 5), ["area", "ixx", "zx_top", "zpx"], 17);
show("iShapeSymmetric f32", m.f32.iShapeSymmetric(10, 6, 1, 0.5), ["area", "ixx", "zpx"], 9);
const p = m.f64.polygon([[0, 0], [4, 0], [4, 6], [0, 6]]);
console.log(`polygon: area=${p.area} cx=${p.cx} cy=${p.cy} zpx=${p.zpx}`);
const c = m.f64.composite([rect(4, 6), { ...rect(2, 2), dx: 1, dy: 2, weight: -1 }]);
console.log(`composite: area=${c.area} cy=${c.cy} ixx=${c.ixx}`);
console.log(`torsionRectangle: ${m.f64.torsionRectangle(4, 6)}`);
const q = m.f64.principal({ ixx: 4, iyy: 1, ixy: 0.5 });
console.log(`principal: i1=${q.i1} i2=${q.i2} theta=${q.theta}`);
try {
  m.f64.rectangle(0, 6);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`error: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
