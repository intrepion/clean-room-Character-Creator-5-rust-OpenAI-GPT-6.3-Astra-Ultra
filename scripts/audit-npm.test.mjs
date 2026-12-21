import { test } from 'node:test';
import assert from 'node:assert/strict';
import { verify } from './audit-npm.mjs';

test('reviewed npm packages and build tools are inventoried', () => {
  const packages = {
    '': { private: true },
    'node_modules/example': { version: '1', license: 'MIT' },
    'node_modules/lightningcss': { version: '2', license: 'MPL-2.0' },
  };
  assert.deepEqual(verify(packages), [
    ['example', '1', 'MIT'],
    ['lightningcss', '2', 'MPL-2.0'],
  ]);
});

test('new or missing licenses and build-only terms on other packages fail', () => {
  for (const license of [undefined, 'UNLICENSED', 'MPL-2.0', 'LGPL-3.0-or-later', 'OFL-1.1']) {
    const pkg = { version: '1', license };
    assert.throws(() => verify({ 'node_modules/example': pkg }), /Review license/);
  }
  assert.throws(() => verify({}), /Empty inventory/);
});
