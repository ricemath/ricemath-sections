// Copyright (c) 2026 Kevin J. Rice
// Given the Markdown notebook, when generated and checked, then outputs are reproducible.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = fileURLToPath(new URL('../', import.meta.url));
function python(code) {
  return spawnSync('python3', ['-c', code], {
    cwd: root, encoding: 'utf8', timeout: 10000,
    env: { ...process.env, PYTHONDONTWRITEBYTECODE: '1' },
  });
}
function succeeds(code) {
  const result = python(code);
  assert.equal(result.status, 0, result.stdout + result.stderr);
}

test('Given Markdown, when generated twice, then bytes match the committed notebook', () => {
  succeeds(`
import sys
sys.path.insert(0, 'tools')
import gen_notebook as g
assert g.render() == g.render() == g.NOTEBOOK.read_bytes()
`);
});

test('Given the notebook, when checked, then stored outputs and guide references agree', () => {
  succeeds(`
import sys
sys.path.insert(0, 'tools')
import check_notebook as c
c.check(c.NOTEBOOK)
`);
});

test('Given a changed stored number, when checked, then failure names its cell', () => {
  succeeds(`
import json, sys, tempfile
from pathlib import Path
sys.path.insert(0, 'tools')
import check_notebook as c
book = json.loads(c.NOTEBOOK.read_text())
cell = next(cell for cell in book['cells'] if cell.get('outputs'))
cell['outputs'][0]['text'] = ['999999.0\\n']
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / 'changed.ipynb'
    path.write_text(json.dumps(book))
    try:
        c.check(path)
    except ValueError as error:
        assert cell['id'] in str(error), str(error)
    else:
        raise AssertionError('changed output passed')
`);
});
