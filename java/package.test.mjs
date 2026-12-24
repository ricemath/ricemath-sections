import assert from 'node:assert/strict';
import { readFileSync, mkdtempSync, mkdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const workflow = readFileSync('.github/workflows/maven.yml', 'utf8');
const pom = readFileSync('java/pom.xml', 'utf8');

test('Given maven.yml, when inspected, then only v tags publish and all actions are pinned', () => {
  assert.match(workflow, /push:\n    tags: \['v\*'\]/);
  assert.match(workflow, /  workflow_dispatch:/);
  const publish = workflow.split('\n  publish:\n')[1];
  assert.ok(publish);
  assert.match(publish, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /needs: \[jar, replay\]/);
  for (const line of workflow.split('\n').filter(line => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /^\s*- uses: [\w.-]+\/[\w.-]+@[a-f0-9]{40} # /);
    assert.doesNotMatch(line, /uses: ricemath\//);
    assert.doesNotMatch(line, /\.github\/workflows\//);
  }
  assert.match(publish, /already on Maven Central; nothing to publish/);
  assert.match(publish, /if error.code != 404:\n\s+raise/);
  assert.match(publish, /test -n "\$\{!name\}"/);
  assert.match(publish, /if: steps.release.outputs.publish == 'true'/);
  assert.doesNotMatch(workflow.split('\n  publish:\n')[0], /-Pcentral|\bdeploy\b|secrets\./);
});

test('Given the C release matrix, when Java platforms are compared, then every native runner is retained and replayed', () => {
  const c = readFileSync('.github/workflows/c-release.yml', 'utf8');
  const pairs = text => [...text.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map(m => m.slice(1));
  // The C release also builds Windows on ARM64 and processor-level archives; the Java platforms stay the baseline set.
  const baseline = [...c.matchAll(/- target: (\S+)\n\s+os: (\S+)\n[^\n]*\n[^\n]*\n\s+level: baseline/g)]
    .map(m => m.slice(1)).filter(([target]) => target !== 'aarch64-pc-windows-msvc');
  assert.deepEqual(pairs(workflow), baseline);
  assert.match(workflow, /matrix: &platforms/);
  assert.match(workflow, /matrix: \*platforms/);
  assert.match(workflow, /needs: jar/);
  assert.match(workflow, /-Djava.library.path= -cp .*BindingTest results.tsv/);
  assert.match(workflow, /unset RICEMATH_SECTIONS_LIB JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS LD_LIBRARY_PATH DYLD_LIBRARY_PATH/);
});

test('Given a POM with missing metadata or a stale version, when validated, then it is rejected', () => {
  const directory = mkdtempSync(join(tmpdir(), 'sections-pom-'));
  mkdirSync(join(directory, 'java'));
  writeFileSync(join(directory, 'Cargo.toml'), readFileSync('Cargo.toml'));
  const script = readFileSync('java/check-pom.py', 'utf8').replace(
    'ROOT = Path(__file__).resolve().parent.parent', `ROOT = Path(${JSON.stringify(directory)})`);
  const check = text => {
    writeFileSync(join(directory, 'java/pom.xml'), text);
    return spawnSync('python3', ['-c', script], { encoding: 'utf8', timeout: 5000 });
  };
  assert.equal(check(pom).status, 0);
  for (const field of ['name', 'description', 'url', 'developers', 'licenses', 'scm']) {
    const missing = pom.replace(new RegExp(`<${field}>[\\s\\S]*?</${field}>`), '');
    assert.notEqual(missing, pom);
    assert.notEqual(check(missing).status, 0, `missing ${field}`);
  }
  assert.notEqual(check(pom.replace(/<version>[^<]+<\/version>/, '<version>0.0.0</version>')).status, 0);
  assert.notEqual(check('<project>').status, 0);
});
