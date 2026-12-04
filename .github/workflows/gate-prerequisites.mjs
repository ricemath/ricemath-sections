import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = `aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck g++ gcc go
  gofumpt goimports golangci-lint maturin mh_lint mh_metric mh_style mkoctfile
  node octave perl perlcritic perltidy prove python3 qemu-aarch64 ruff rustup
  staticcheck tsc wine x86_64-w64-mingw32-gcc`.split(/\s+/);
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf',
  'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function runGate(t, { missingTool, missingTarget, brokenRustup = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'sections-gate-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  mkdirSync(join(root, 'tools'));
  writeFileSync(join(root, 'tools/gate.sh'), gate);
  // dirname is needed before the prerequisite block, without exposing the host PATH.
  writeFileSync(join(bin, 'dirname'), '#!/bin/bash\nprintf "%s\\n" "${1%/*}"\n', { mode: 0o755 });
  for (const tool of tools.filter((name) => name !== missingTool)) {
    const body = tool === 'cargo' ? 'echo "unexpected cargo invocation" >&2; exit 73'
      : tool === 'rustup' ? brokenRustup ? 'exit 9'
        : `printf '%s\\n' ${targets.filter((name) => name !== missingTarget).join(' ')}`
        : 'exit 0';
    writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
  }
  return spawnSync('/bin/bash', [join(root, 'tools/gate.sh')], {
    encoding: 'utf8', timeout: 2000,
    env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: join(root, 'js-tools') },
  });
}

function failedBeforeBuild(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given missing ${tool}, when the gate starts, then it fails before cargo`, (t) => {
    failedBeforeBuild(runGate(t, { missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`Given missing ${target}, when the gate starts, then it fails before cargo`, (t) => {
    failedBeforeBuild(runGate(t, { missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('Given failing rustup, when the gate starts, then it reports the listing failure', (t) => {
  failedBeforeBuild(runGate(t, { brokenRustup: true }), 'cannot list installed Rust targets');
});

function checkPins(t, workflow) {
  const root = mkdtempSync(join(tmpdir(), 'sections-pins-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  if (workflow !== undefined) {
    mkdirSync(join(root, '.github/workflows'), { recursive: true });
    writeFileSync(join(root, '.github/workflows/test.yml'), workflow);
  }
  const marker = 'step "workflow actions are pinned by full commit hash"';
  const start = gate.indexOf(marker);
  assert.notEqual(start, -1, 'gate must validate workflow action pins');
  const end = gate.indexOf('\nstep ', start + marker.length);
  assert.notEqual(end, -1);
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
    cwd: root, encoding: 'utf8', timeout: 2000,
    env: { ...process.env, PATH: process.env.PATH },
  });
}
test('Given an unpinned action, when pins are checked, then the check fails', (t) => {
  assert.notEqual(checkPins(t, '- uses: actions/checkout@v4\n').status, 0);
});
test('Given a full action pin and tag, when pins are checked, then the check passes', (t) => {
  assert.equal(checkPins(t, '- uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n').status, 0);
});
test('Given no workflow folder, when pins are checked, then the check passes', (t) => {
  assert.equal(checkPins(t).status, 0);
});
test('Given the release workflow, when pins are checked, then every action is pinned', (t) => {
  const workflow = readFileSync(new URL('./release-ci.yml', import.meta.url), 'utf8');
  assert.equal(checkPins(t, workflow).status, 0);
  assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh/);
  assert.match(workflow, /run: node --test \.github\/workflows\/gate-prerequisites\.mjs/);
  assert.match(workflow, /run: nice -n 10 tools\/gate\.sh/);
  assert.doesNotMatch(workflow, /gate\.log|tee |tail -n/);
});
for (const action of ['actions/checkout@1234 # v4',
  'actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683']) {
  test(`Given invalid pin ${action}, when checked, then it fails`, (t) => {
    assert.notEqual(checkPins(t, `uses: ${action}\n`).status, 0);
  });
}
test('Given mandatory gate steps, when inspected, then only repository file guards may skip', () => {
  assert.doesNotMatch(gate, /\b(?:if|elif|do) have\b|\bhave(?:_go|_xll)\b|\bhave\(\)|CGO_ENABLED=0 go test/);
  for (const line of gate.split('\n').filter((line) => line.includes('SKIPPED:'))) {
    assert.match(line, /SKIPPED: (?:no C files|excel\/(?:tools\/addin\.mjs|manifest\.xml) is not present)/);
  }
});

function checkReleaseFiles(t, { citation, zenodo } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'sections-release-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  writeFileSync(join(root, 'CITATION.cff'), citation ??
    readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8'));
  writeFileSync(join(root, '.zenodo.json'), zenodo ??
    readFileSync(new URL('../../.zenodo.json', import.meta.url), 'utf8'));
  const marker = 'step "release files: CITATION.cff and .zenodo.json"';
  const start = gate.indexOf(marker);
  assert.notEqual(start, -1, 'gate must validate release metadata');
  const end = gate.indexOf('\nstep ', start + marker.length);
  assert.notEqual(end, -1);
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
    cwd: root, encoding: 'utf8', timeout: 2000,
  });
}

test('Given the real release files, when the release step runs, then blank owner fields pass', (t) => {
  const result = checkReleaseFiles(t);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
for (const file of ['CITATION.cff', '.zenodo.json']) {
  test(`Given a filled doi in ${file}, when the release step runs, then it fails`, (t) => {
    const input = file === 'CITATION.cff'
      ? { citation: readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8') + '\ndoi: "filled"\n' }
      : { zenodo: JSON.stringify({ ...JSON.parse(readFileSync(new URL('../../.zenodo.json', import.meta.url), 'utf8')), doi: 'filled' }) };
    const result = checkReleaseFiles(t, input);
    assert.equal(result.error, undefined);
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /doi/);
  });
}

test('Given the push and PR workflow, when inspected, then it runs the pinned gate setup and checks', (t) => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.equal(checkPins(t, workflow).status, 0);
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
  assert.match(workflow, /node-version: 22/);
  assert.match(workflow, /go-version: '1\.26\.11'\n\s+cache: false/);
  assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh/);
  assert.match(workflow, /run: node --test \.github\/workflows\/gate-prerequisites\.mjs/);
  assert.match(workflow, /run: nice -n 10 tools\/gate\.sh/);
});

test('Given explicitly empty citation owner fields, when the release step runs, then it passes', (t) => {
  const citation = readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8') +
    '\norcid: ""\ndoi: ""\ndate-released: ""\n';
  const result = checkReleaseFiles(t, { citation });
  assert.equal(result.status, 0, result.stderr);
});

for (const [key, value] of [
  ['cff-version', '1.1.0'], ['title', '""'], ['license', '"MIT"'],
  ['orcid', '"filled"'], ['date-released', '"filled"'], ['doi', 'null'],
]) {
  test(`Given invalid citation ${key}, when the release step runs, then it fails`, (t) => {
    let citation = readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8');
    const field = new RegExp(`^${key}:.*$`, 'm');
    citation = field.test(citation) ? citation.replace(field, `${key}: ${value}`)
      : citation + `\n${key}: ${value}\n`;
    const result = checkReleaseFiles(t, { citation });
    assert.equal(result.error, undefined);
    assert.notEqual(result.status, 0);
    assert.ok(result.stderr.includes(key), result.stderr);
  });
}

for (const [label, change] of [
  ['title mismatch', (data) => { data.title = 'different'; }],
  ['license mismatch', (data) => { data.license = 'MIT'; }],
  ['filled publication_date', (data) => { data.publication_date = 'filled'; }],
  ['missing doi', (data) => { delete data.doi; }],
  ['null doi', (data) => { data.doi = null; }],
  ['filled creator orcid', (data) => { data.creators[0].orcid = 'filled'; }],
  ['filled second creator orcid', (data) => { data.creators.push({ name: 'Rice, Kevin J.', orcid: 'filled' }); }],
  ['missing creator orcid', (data) => { delete data.creators[0].orcid; }],
  ['empty creators', (data) => { data.creators = []; }],
]) {
  test(`Given Zenodo ${label}, when the release step runs, then it fails`, (t) => {
    const data = JSON.parse(readFileSync(new URL('../../.zenodo.json', import.meta.url), 'utf8'));
    change(data);
    const result = checkReleaseFiles(t, { zenodo: JSON.stringify(data) });
    assert.equal(result.error, undefined);
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /gate: ERROR:/);
  });
}

test('Given malformed Zenodo JSON, when the release step runs, then it fails', (t) => {
  const result = checkReleaseFiles(t, { zenodo: '{' });
  assert.equal(result.error, undefined);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /JSONDecodeError/);
});
