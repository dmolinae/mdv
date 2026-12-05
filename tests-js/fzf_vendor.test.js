const fs = require('fs');
const vm = require('vm');
const test = require('node:test');
const assert = require('node:assert');

// fzf se carga como script clásico en el navegador (expone globalThis.fzf); se evalúa igual aquí.
const ctx = {};
ctx.globalThis = ctx;
vm.createContext(ctx);
vm.runInContext(fs.readFileSync(__dirname + '/../assets/vendor/fzf.umd.js', 'utf8'), ctx);
const { Fzf, byLengthAsc } = ctx.fzf;

const items = [
  { r: 'docs/PLAN.md' },
  { r: 'README.md' },
  { r: '.claude/plans/agregar-nuevo-campo-en-goofy-bengio.md' },
  { r: 'src/plugin-notes.md' }
];
const mk = () => new Fzf(items, { selector: (e) => e.r, casing: 'case-insensitive', limit: 10, tiebreakers: [byLengthAsc] });

test('encuentra por letras salteadas e ignora mayúsculas', () => {
  const f = mk();
  assert.strictEqual(f.find('agrcamp')[0].item.r, '.claude/plans/agregar-nuevo-campo-en-goofy-bengio.md');
  assert.strictEqual(f.find('RDME')[0].item.r, 'README.md');
  assert.ok(f.find('pln').some((x) => x.item.r === 'docs/PLAN.md'));
});

test('devuelve posiciones para resaltar y descarta lo que no coincide', () => {
  const f = mk();
  const hit = f.find('plan')[0];
  // (el Set viene de otro contexto de vm: no se usa instanceof)
  assert.ok(typeof hit.positions.has === 'function' && hit.positions.size === 4);
  assert.strictEqual(f.find('zzzq').length, 0);
});
