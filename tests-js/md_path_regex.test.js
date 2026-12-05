const fs = require('fs');
const test = require('node:test');
const assert = require('node:assert');
const src = fs.readFileSync(__dirname + '/../assets/app.js', 'utf8');
const line = src.split('\n').find((l) => l.includes('const TERMINAL_MD_PATH_RE ='));
const re = new Function(line + '; return TERMINAL_MD_PATH_RE;')();

function matches(text) {
  re.lastIndex = 0;
  return [...text.matchAll(re)].map((m) => m[0]);
}

test('detecta ruta con ~ del plan de Claude', () => {
  assert.deepStrictEqual(matches('Plan: ~/.claude/plans/agregar-nuevo-campo-en-goofy-bengio.md'), [
    '~/.claude/plans/agregar-nuevo-campo-en-goofy-bengio.md'
  ]);
});

test('relativas, absolutas y varias en una línea', () => {
  assert.deepStrictEqual(matches('ver docs/PLAN.md y /tmp/a/b.md ./README.md'), [
    'docs/PLAN.md',
    '/tmp/a/b.md',
    './README.md'
  ]);
});

test('no toma URLs ni extensiones parciales', () => {
  assert.deepStrictEqual(matches('https://github.com/x/README.md'), []);
  assert.deepStrictEqual(matches('archivo.mdx2 y foo.mdown'), []);
});
