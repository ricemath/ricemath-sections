import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = `aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck g++ gcc go
  gofmt gofumpt goimports golangci-lint gnatcheck gnatformat gnatprove gprbuild gprls
  cobc dotnet gfortran jar java javac javadoc kotlinc php podchecker pkg-config nm swift maturin mh_lint mh_metric mh_style mkoctfile
  node octave perl perlcritic perltidy prove python3 qemu-aarch64 R Rscript ruff rustup
  staticcheck eslint prettier tsc wine x86_64-w64-mingw32-gcc
  awk bash basename cat chmod cmp cp cut diff dirname env find git grep head
  mkdir mktemp readelf readlink rm sed sh sort tail tar tee touch uname`.split(/\s+/);
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf',
  'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function runGate(t, { missingTool, missingTools = [], missingTarget, brokenRustup = false, missingModule, preflightOnly = false, extraGnatcheck = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'sections-gate-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  mkdirSync(join(root, 'tools'));
  // A preflight-only copy cannot enter any of the build steps.
  const script = preflightOnly
    ? gate.slice(0, gate.indexOf('# A review names')) + '\nprintf "PREFLIGHT OK\\n"\n'
    : gate;
  writeFileSync(join(root, 'tools/gate.sh'), script.replace('[ -d /usr/aarch64-linux-gnu ]', `[ -d '${root}' ]`));
  const include = join(root, 'include');
  mkdirSync(include);
  writeFileSync(join(include, 'Python.h'), '');
  for (const name of ['@types/node', 'typescript-eslint']) {
    mkdirSync(join(root, 'js-tools/node_modules', name), { recursive: true });
  }
  for (const tool of tools.filter((name) => name !== missingTool && !missingTools.includes(name))) {
    const body = tool === 'python3'
      ? `case "$*" in *sysconfig*) printf '%s\\n' '${include}';; *'import ${missingModule}'*) exit 1;; esac`
      : tool === 'perl' ? `case "$*" in *'-M${missingModule}'*) exit 1;; esac`
      : tool === 'Rscript' ? `case "$*" in *'library(${missingModule})'*) exit 1;; esac`
      : tool === 'cargo' ? preflightOnly ? 'exit 0' : 'echo "unexpected cargo invocation" >&2; exit 73' 
      : tool === 'rustup' ? brokenRustup ? 'exit 9'
        : `printf '%s\\n' ${targets.filter((name) => name !== missingTarget).join(' ')}`
        : 'exit 0';
    writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
  }
  if (extraGnatcheck) {
    const location = join(root, '.local/opt/gnatcheck/gate-bin');
    mkdirSync(location, { recursive: true });
    writeFileSync(join(location, 'gnatcheck'), '#!/bin/bash\nexit 0\n', { mode: 0o755 });
  }
  return spawnSync('/bin/bash', [join(root, 'tools/gate.sh')], {
    encoding: 'utf8', timeout: 2000,
    env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: join(root, 'js-tools') },
  });
}

function failedBeforeBuild(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given missing ${tool}, when the gate starts, then it fails before cargo`, (t) => {
    failedBeforeBuild(runGate(t, { missingTool: tool }), `MISSING TOOL: ${tool}`);
  });
}
for (const target of targets) {
  test(`Given missing ${target}, when the gate starts, then it fails before cargo`, (t) => {
    failedBeforeBuild(runGate(t, { missingTarget: target }),
      `MISSING TOOL: Rust target ${target}`);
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
  // release.yml is the light check and trusted publishing; the full gate runs in ci.yml, not here.
  const releaseWorkflow = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
  assert.equal(checkPins(t, releaseWorkflow).status, 0);
  assert.doesNotMatch(releaseWorkflow, /run: nice -n 10 tools\/gate\.sh/);
  assert.doesNotMatch(releaseWorkflow, /secrets\./);
  assert.doesNotMatch(releaseWorkflow, /gate\.log|tee |tail -n/);
});
test('Given the release workflow, when its jobs are read, then each job tests the unpacked package', () => {
  const workflow = readFileSync(new URL('./release-ci.yml', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  const job = (name) => {
    const start = workflow.indexOf(`\n  ${name}:\n`);
    assert.notEqual(start, -1, name);
    const next = workflow.slice(start + 1).search(/\n  [a-z]+:\n/);
    return next === -1 ? workflow.slice(start) : workflow.slice(start, start + 1 + next);
  };
  for (const name of ['native', 'musl', 'emulated']) {
    const text = job(name);
    assert.match(text, /cargo package --no-verify --allow-dirty --locked/, name);
    assert.match(text, /"\$LIB_CRATE"-\*\.crate/, name);
    assert.match(text, /tar -xzf /, name);
    assert.match(text, /package-test/, name);
    assert.doesNotMatch(text, /cargo test --release --locked --workspace/, name);
  }
  for (const name of ['native', 'musl', 'emulated']) {
    assert.match(job(name), /expected exactly one \.crate file/, name);
  }
  assert.match(job('native'), /RUNNER_OS" = Windows \]; then pkg_dir="\$\(cygpath -u "\$pkg_dir"\)"/);
  assert.match(job('emulated'), /CROSS_CONFIG="\$GITHUB_WORKSPACE\/\.github\/cross\.toml"/);
  const cross = readFileSync(new URL('../cross.toml', import.meta.url), 'utf8');
  for (const target of ['i686-unknown-linux-gnu', 'armv7-unknown-linux-gnueabihf', 's390x-unknown-linux-gnu',
    'riscv64gc-unknown-linux-gnu', 'powerpc64le-unknown-linux-gnu']) {
    assert.match(cross, new RegExp(`\\[target\\.${target}\\]`), target);
  }
  assert.match(cross, /\[target\.s390x-unknown-linux-gnu\]\nrunner = "native"/);
  assert.match(cross, /\[target\.powerpc64le-unknown-linux-gnu\]\nrunner = "native"/);
});
for (const action of ['actions/checkout@1234 # v4',
  'actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683']) {
  test(`Given invalid pin ${action}, when checked, then it fails`, (t) => {
    assert.notEqual(checkPins(t, `uses: ${action}\n`).status, 0);
  });
}
test('Given mandatory gate steps, when inspected, then only repository file guards may skip', () => {
  assert.doesNotMatch(gate, /\b(?:if|elif|do) have\b|\bhave(?:_go|_xll)\b|\bhave\(\)|CGO_ENABLED=0 go test/);
  assert.doesNotMatch(gate, /SKIPPED/);

});

test('Given PATH without gprbuild, when the Ada gate runs, then it fails naming the package', () => {
  const start = gate.indexOf('step "Ada: build with warnings as errors (ada/)"');
  const end = gate.indexOf('\nstep "Ada: gnatformat --check"', start);
  assert.notEqual(start, -1);
  assert.notEqual(end, -1);
  const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\nADA_OBJ=/tmp/ada-gate-test\nstep() { :; }\nfail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }\nrequire_tool() { command -v "$1" >/dev/null 2>&1 || fail "MISSING TOOL: $1"; }\n${gate.slice(start, end)}`], {
    encoding: 'utf8', timeout: 2000, env: { PATH: '/no-gprbuild-here' },
  });
  assert.equal(result.error, undefined);
  assert.notEqual(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stderr, /gprbuild/);
  assert.match(result.stderr, /MISSING TOOL: gprbuild/);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED/);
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
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain|rustup toolchain install|setup-node|setup-go/);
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

const repoRoot = new URL('../..', import.meta.url).pathname;
function repoPackageList() {
  const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
    cwd: repoRoot, encoding: 'utf8', timeout: 50000,
  });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.split('\n').filter((line) => line.trim() !== '');
}

function checkPackage(t, { list, cargoExit = 0 }) {
  const root = mkdtempSync(join(tmpdir(), 'sections-package-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  writeFileSync(join(root, 'list.txt'), list.join('\n') + '\n');
  // Stub cargo: prints the given file list, or exits with the given code.
  writeFileSync(join(bin, 'cargo'), cargoExit === 0
    ? `#!/bin/bash\ncat "${join(root, 'list.txt')}"\n`
    : `#!/bin/bash\necho "stub cargo failed" >&2\nexit ${cargoExit}\n`, { mode: 0o755 });
  const marker = 'step "crates.io package: file list and size"';
  const start = gate.indexOf(marker);
  assert.notEqual(start, -1, 'gate must check the crates.io package');
  const end = gate.indexOf('\nstep ', start + marker.length);
  assert.notEqual(end, -1);
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
    cwd: root, encoding: 'utf8', timeout: 5000,
    env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
  });
}

test('Given the package list of this repository, when the package step runs, then it passes', (t) => {
  const list = repoPackageList();
  const result = checkPackage(t, { list });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, new RegExp(`^crates\\.io package: ${list.length} files, archive \\d+ bytes$`, 'm'));
});
test('Given an extra path tools/gate.sh, when the package step runs, then it fails and names it', (t) => {
  const result = checkPackage(t, { list: [...repoPackageList(), 'tools/gate.sh'] });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: .*not allowed: tools\/gate\.sh/);
});
test('Given a list without LICENSE-MIT, when the package step runs, then it fails', (t) => {
  const result = checkPackage(t, { list: repoPackageList().filter((path) => path !== 'LICENSE-MIT') });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: .*LICENSE-MIT/);
});
test('Given a failing cargo, when the package step runs, then it fails', (t) => {
  const result = checkPackage(t, { list: [], cargoExit: 1 });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: cargo package --list failed \(exit 1\)/);
});

function checkReleaseWorkflow(t, workflow) {
  assert.equal(checkPins(t, workflow).status, 0);
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches:/);
  assert.doesNotMatch(workflow, /secrets\./);
  assert.equal((workflow.match(/CARGO_REGISTRY_TOKEN:/g) ?? []).length, 1, 'one token reference');
  assert.match(workflow, /CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
  for (const line of workflow.split('\n').filter((l) => /^\s*-?\s*uses:/.test(l))) {
    assert.match(line, /uses: [\w.-]+\/[\w.-]+@[0-9a-f]{40} # \S+$/, line);
  }
  const [check, publish] = workflow.split(/^ {2}publish-crate:$/m);
  assert.ok(publish !== undefined, 'publish-crate job');
  assert.match(check, /^ {2}check:$/m);
  assert.doesNotMatch(check, /id-token/);
  assert.doesNotMatch(check, /tools\/gate\.sh|gate-setup\.sh|gate-prerequisites/);
  assert.match(check, /run: cargo test --workspace --locked --release/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /run: cargo package --locked/);
  assert.match(publish, /^ {4}needs: check$/m);
  assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^ {4}environment: crates-io$/m);
  assert.match(publish, /permissions:\n {6}contents: read\n {6}id-token: write\n/);
  assert.match(publish, /id: exists/);
  assert.match(publish, /index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  const publishSteps = publish.split(/^ {6}- /m).slice(1);
  const cargoSteps = publishSteps.filter((step) => /^run: cargo publish --locked$/m.test(step));
  assert.equal(cargoSteps.length, 1, 'one cargo publish step');
  assert.match(cargoSteps[0], /^run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n\s*$/);
}

test('Given the tag release workflow, when inspected, then only the publish step uses the trusted token', (t) => {
  checkReleaseWorkflow(t, readFileSync(new URL('./release.yml', import.meta.url), 'utf8'));
});

// Mutation tests: each change must fail the check.
const releaseMutations = [
  ['a stored secret reference', (w) => w.replace('CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}',
    'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}')],
  ['id-token in the check job', (w) => w.replace('    runs-on: ubuntu-24.04\n    steps:\n      - uses: actions/checkout',
    '    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:\n      - uses: actions/checkout')],
  ['no environment on the publish job', (w) => w.replace('    environment: crates-io\n', '')],
  ['the full gate in the check job', (w) => w.replace('      - run: cargo package --locked\n',
    '      - run: cargo package --locked\n      - run: nice -n 10 tools/gate.sh\n')],
];
for (const [label, mutate] of releaseMutations) {
  test(`Given ${label} in the release workflow, when inspected, then the workflow fails the check`, (t) => {
    const workflow = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
    const mutated = mutate(workflow);
    assert.notEqual(mutated, workflow, `mutation applied: ${label}`);
    assert.throws(() => checkReleaseWorkflow(t, mutated), { code: 'ERR_ASSERTION' });
  });
}

for (const workflow of ['release.yml']) {
  test(`Given ${workflow}, when setup is checked, then it uses the same fixed tool versions`, () => {
    const text = readFileSync(new URL(`./${workflow}`, import.meta.url), 'utf8');
    // release.yml pins the Rust version once in env and passes it to the toolchain action.
    assert.match(text, /^ {2}LIB_TOOLCHAIN: 1\.100\.1$/m);
    assert.equal((text.match(/toolchain: \$\{\{ env\.LIB_TOOLCHAIN \}\}/g) ?? []).length, 2);
    assert.doesNotMatch(text, /gate-setup\.sh|tools\/gate\.sh/);
  });
}

test('Given a gate workflow, when inspected, then its package baseline is Ubuntu 24.04', () => {
  for (const name of ['ci.yml', 'release.yml']) {
    const workflow = readFileSync(new URL(`./${name}`, import.meta.url), 'utf8');
    const gateJob = workflow.split(/\n  (?:gate|check):\n/)[1].split(/\n  [\w-]+:\n/)[0];
    assert.match(gateJob, /^    runs-on: ubuntu-24\.04$/m, name);
  }
});

// Tool installs in the setup script: each pattern is one way to add a tool to the runner.
const toolInstall = /\b(?:apt-get|apt|npm|pip3?|go install|cargo install|rustup|brew|snap|curl|wget)\b/;
test('Given the gate job, when inspected, then it uses the shared gate image by sha256 digest', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^ {4}container:\n {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m);
  assert.match(workflow, /image: ghcr\.io\/ricemath\/ricemath-gate@sha256:5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c$/m);
});
test('Given the gate job checkout, when inspected, then it fetches the full history', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n\s+with:\n\s+fetch-depth: 0\n/);
});
test('Given the gate job, when inspected, then the workspace is a safe directory', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"/);
});
test('Given gate-setup.sh, when inspected, then it installs no tool', () => {
  const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  assert.doesNotMatch(setup, toolInstall);
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});
test('Given a tool install in the setup script, when checked, then the check fails', () => {
  assert.match('sudo apt-get install -y gcc\n', toolInstall);
  assert.match('npm install --prefix x eslint@9.39.1\n', toolInstall);
  assert.match('go install mvdan.cc/gofumpt@v0.8.0\n', toolInstall);
  assert.doesNotMatch('cargo fetch --locked\n', toolInstall);
});

// The startup check must name every missing program before any build starts.
test('Given multiple missing tools, when the gate starts, then it names all of them', (t) => {
  const result = runGate(t, { missingTools: ['cargo', 'gnatcheck', 'swift', 'prettier'] });
  for (const name of ['cargo', 'gnatcheck', 'swift', 'prettier']) {
    failedBeforeBuild(result, `MISSING TOOL: ${name}`);
  }
});

for (const [name, label] of [
  ['pytest', 'Python module pytest'], ['pip', 'Python module pip'],
  ['venv', 'Python module venv'], ['FFI::Platypus', 'Perl module FFI::Platypus'],
  ['Test2::V0', 'Perl module Test2::V0'], ['testthat', 'R package testthat'],
  ['codetools', 'R package codetools'],
]) {
  test(`Given missing ${name}, when preflight runs, then it fails naming the module`, (t) => {
    failedBeforeBuild(runGate(t, { missingModule: name, preflightOnly: true }), `MISSING TOOL: ${label}`);
  });
}
test('Given all prerequisites, when preflight runs, then it succeeds without a build', (t) => {
  const result = runGate(t, { preflightOnly: true });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /PREFLIGHT OK/);
});
test('Given gnatcheck in its gate folder, when preflight runs, then it finds the tool', (t) => {
  const result = runGate(t, { missingTool: 'gnatcheck', extraGnatcheck: true, preflightOnly: true });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
for (const [folder, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
  test(`Given missing ${tool}, when the ${folder} gate starts, then it fails naming the tool`, (t) => {
    const root = mkdtempSync(join(tmpdir(), 'sections-package-gate-'));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    mkdirSync(join(root, folder));
    mkdirSync(join(root, 'bin'));
    writeFileSync(join(root, folder, 'gate.sh'), readFileSync(new URL(`../../${folder}/gate.sh`, import.meta.url)));
    writeFileSync(join(root, 'bin/dirname'), '#!/bin/bash\nprintf "%s\\n" "${1%/*}"\n', { mode: 0o755 });
    const result = spawnSync('/bin/bash', [join(root, folder, 'gate.sh')], {
      encoding: 'utf8', timeout: 2000, env: { HOME: root, PATH: join(root, 'bin') },
    });
    failedBeforeBuild(result, `MISSING TOOL: ${tool}`);
  });
}

test('Given a source package check, when inspected, then maturin remains an executable prerequisite', () => {
  const script = readFileSync(new URL('../../tools/python/sdist_install_check.sh', import.meta.url), 'utf8');
  assert.match(script, /else[\s\S]*maturin build --release --offline/);
  assert.doesNotMatch(gate, /import maturin|import build|Python module (?:maturin|build)/);
});
