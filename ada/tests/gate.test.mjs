import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const block = gate.split('# Ada gate begins. All outputs stay outside the Ada source tree.\n')[1].split('# Ada gate ends.')[0];
const tools = ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'gprls'];

function run({ missing = [], fail = '', dirty = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'sections-ada-'));
  mkdirSync(join(root, 'bin'));
  mkdirSync(join(root, 'ada'));
  writeFileSync(join(root, 'Cargo.toml'), '[package]\nversion = "0.1.1"\n');
  writeFileSync(join(root, 'ada/alire.toml'), 'version = "0.1.1"\n');
  for (const name of ['find', 'sha256sum', 'sort', 'mkdir', 'python3', 'nice', 'timeout']) {
    const location = spawnSync('/bin/bash', ['-c', `command -v ${name}`], { encoding: 'utf8' });
    assert.equal(location.status, 0);
    const executable = "'" + location.stdout.trim().replaceAll("'", "'\\''") + "'";
    writeFileSync(join(root, 'bin', name), `#!/bin/bash\nexec ${executable} "$@"\n`, { mode: 0o755 });
  }
  for (const name of tools.filter(name => !missing.includes(name))) {
    writeFileSync(join(root, 'bin', name), `#!/bin/bash
if [ '${name}' = '${fail}' ]; then exit 17; fi
if [ '${name}' = gprbuild ]; then
  /bin/mkdir -p "$ADA_BUILD_ROOT/tests"
  /bin/printf '#!/bin/bash\\nexit 0\\n' > "$ADA_BUILD_ROOT/tests/run_tests"
  /bin/chmod +x "$ADA_BUILD_ROOT/tests/run_tests"
  ${dirty ? '/bin/touch ada/unwanted.o' : ':'}
fi
`, { mode: 0o755 });
  }
  // Run the actual gate block. The recursive Node regression step is excluded.
  const script = block.replace('node --test ada/tests/gate.test.mjs', ':');
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail
step() { :; }
fail() { echo "$*" >&2; exit 1; }
${script}
echo 'GATE GREEN'`], {
    cwd: root, encoding: 'utf8', timeout: 3000,
    env: { PATH: join(root, 'bin') },
  });
}

test('Given no gprbuild, when Ada gate runs, then every step skips and ends green', () => {
  const result = run({ missing: ['gprbuild'] });
  assert.equal(result.status, 0, result.stderr);
  for (const name of ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'AUnit']) {
    assert.equal(result.stdout.split(`SKIPPED: ${name}\n`).length - 1, 1);
  }
  assert.ok(result.stdout.endsWith('GATE GREEN\n'));
});

test('Given all tools, when Ada gate runs, then each step succeeds without skips', () => {
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
});

for (const tool of ['gnatformat', 'gnatcheck', 'gnatprove']) {
  test(`Given missing ${tool}, when Ada gate runs, then only that step skips`, () => {
    const result = run({ missing: [tool] });
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout, `SKIPPED: ${tool}\nGATE GREEN\n`);
  });
  test(`Given failing ${tool}, when Ada gate runs, then it fails`, () => {
    const result = run({ fail: tool });
    assert.equal(result.status, 17, result.stderr);
  });
}

test('Given generated files under ada, when Ada gate ends, then it rejects the build', () => {
  const result = run({ dirty: true });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /Ada steps changed a file/);
});
