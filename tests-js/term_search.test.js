const fs = require('fs');
const test = require('node:test');
const assert = require('node:assert');
const src = fs.readFileSync(__dirname + '/../assets/app.js', 'utf8');
const start = src.indexOf('function searchTerminalBuffer');
const end = src.indexOf('async function copyTextToClipboard');
const fn = new Function(src.slice(start, end) + '; return searchTerminalBuffer;')();

function fakeBuf(rows) {
  // rows: [{text, wrapped}]
  return {
    length: rows.length,
    getLine: (i) => rows[i] && {
      isWrapped: Boolean(rows[i].wrapped),
      length: rows[i].text.length,
      translateToString: () => rows[i].text.replace(/ +$/, '')
    }
  };
}

test('simple, multiple and case handling', () => {
  const b = fakeBuf([{ text: 'Hello hello HELLO' }, { text: 'nothing' }]);
  assert.strictEqual(fn(b, 'hello').matches.length, 3);
  assert.strictEqual(fn(b, 'hello', { caseSensitive: true }).matches.length, 1);
  assert.strictEqual(fn(b, 'zzz').matches.length, 0);
});

test('match crossing wrapped rows', () => {
  const b = fakeBuf([{ text: 'abcde' }, { text: 'fghij', wrapped: true }]);
  const r = fn(b, 'defg').matches;
  assert.strictEqual(r.length, 1);
  assert.deepStrictEqual(r[0].start, { row: 0, col: 3 });
  assert.deepStrictEqual(r[0].end, { row: 1, col: 1 });
});

test('regex, invalid regex and special chars', () => {
  const b = fakeBuf([{ text: 'a1 b22 c333' }, { text: 'x.y' }]);
  assert.strictEqual(fn(b, '\\d+', { regex: true }).matches.length, 3);
  assert.ok(fn(b, '(', { regex: true }).error);
  assert.strictEqual(fn(b, '.').matches.length, 1); // literal dot
});

test('cap on matches', () => {
  const b = fakeBuf([{ text: 'a'.repeat(100) }]);
  assert.strictEqual(fn(b, 'a', { maxMatches: 10 }).matches.length, 10);
});
