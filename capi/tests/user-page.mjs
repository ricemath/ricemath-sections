// Given the C page, compile every example and compare its printed output with the next block.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export function checkCExamples(root) {
  const page = readFileSync(join(root, 'docs/c-api.md'), 'utf8');
  const examples = [...page.matchAll(/```c\n([\s\S]*?)```\s*```text\n([\s\S]*?)```/g)];
  assert.ok(examples.length >= 37, 'every C function and quick start needs an example');
  assert.equal((page.match(/^```c$/gm) || []).length, examples.length, 'every example needs output');
  const tmp = mkdtempSync(join(tmpdir(), 'sections-c-page-'));
  const program = examples.map((m, i) => m[1].replace(/int main\(void\)/, `int example_${i}(void)`)).join('\n');
  const calls = examples.map((_, i) => `if (example_${i}() != 0) return 1;`).join('\n');
  writeFileSync(join(tmp, 'examples.c'), `${program}\nint main(void) {\n${calls}\nreturn 0;\n}\n`);
  execFileSync('cc', ['-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic', '-I', join(root, 'capi/include'),
    join(tmp, 'examples.c'), join(root, 'target/release/libricemath_sections_capi.a'),
    '-ldl', '-lpthread', '-lm', '-o', join(tmp, 'examples')], { timeout: 30000 });
  const output = execFileSync(join(tmp, 'examples'), { encoding: 'utf8', timeout: 5000 });
  assert.equal(output, examples.map((m) => m[2]).join(''));
}
