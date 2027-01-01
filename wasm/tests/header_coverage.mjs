// Coverage: every function of the C header capi/include/ricemath_sections.h is in the JavaScript package
// (wasm/js/sections.js), or is named in exceptions with its reason. Run: node header_coverage.mjs <repo root>
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

const root = process.argv[2] ?? join(import.meta.dirname, '..', '..');
const header = await readFile(join(root, 'capi/include/ricemath_sections.h'), 'utf8');
const src = await readFile(join(root, 'wasm/js/sections.js'), 'utf8');
const types = await readFile(join(root, 'wasm/js/sections.d.ts'), 'utf8');

// C names without the prefix and the _f32 suffix that the JavaScript package does not offer as a function.
const exceptions = new Map([
  ['version', 'the package has its own version field, not a function'],
  ['error_kind', 'errors are SectionsError objects with a code (sections.js), not a call'],
  ['error_kind_name', 'errors are SectionsError objects with a code (sections.js), not a call'],
  ['status_name', 'the STATUS table in sections.js gives the names'],
]);

const names = new Set([...header.matchAll(/rm_sections_([a-z0-9_]+)\(/g)].map((m) => m[1].replace(/_f32$/, '')));
const missing = [];
for (const n of [...names].sort()) {
  if (/_(ratio|i64)$/.test(n)) {
    const member = n.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
    assert.ok(types.includes(`  ${member}(`), `missing form declaration: ${member}`);
    assert.ok(src.includes(`api.${member} =`), `missing form wrapper: ${member}`);
    continue;
  }
  if (exceptions.has(n)) continue;
  // a function is offered as a key of the package object (name: or 'name' or name(), not a word in a comment)
  const re = new RegExp(`(^|[^A-Za-z0-9_])${n}\\s*:|['"]${n}['"]|\\.${n}\\b`);
  if (!re.test(src)) missing.push(n);
}
assert.deepEqual(missing, [], `functions of the C header missing from wasm/js/sections.js: ${missing.join(', ')}`);
console.log(`header coverage OK: ${names.size} names, ${exceptions.size} exceptions`);
