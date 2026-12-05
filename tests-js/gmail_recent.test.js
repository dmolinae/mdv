const fs = require('fs');
const test = require('node:test');
const assert = require('node:assert');
const src = fs.readFileSync(__dirname + '/../assets/app.js', 'utf8');
const start = src.indexOf('const GMAIL_NOTIFY_MAX_AGE_MS');
const end = src.indexOf('const gnotify = {');
const isRecent = new Function(src.slice(start, end) + '; return isMailRecentForNotify;')();
const DAY = 24 * 3600 * 1000;
const now = Date.UTC(2026, 11, 5, 18, 0, 0);

test('correos de hace 1 día se notifican; de hace 3 días no', () => {
  assert.strictEqual(isRecent({ internalDateMs: now - DAY }, now), true);
  assert.strictEqual(isRecent({ internalDateMs: now - 3 * DAY }, now), false);
});

test('borde de 2 días y fechas inválidas', () => {
  assert.strictEqual(isRecent({ internalDateMs: now - 2 * DAY }, now), true);
  assert.strictEqual(isRecent({ internalDateMs: now - 2 * DAY - 1 }, now), false);
  assert.strictEqual(isRecent({}, now), false);
  assert.strictEqual(isRecent({ internalDateMs: 0 }, now), false);
  assert.strictEqual(isRecent({ internalDateMs: 'x' }, now), false);
  assert.strictEqual(isRecent(null, now), false);
});
