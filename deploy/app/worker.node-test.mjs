import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker, { redirectTarget } from './worker.js';

const env = { SETUP_WEB_URL: 'https://site.example/setup/' };

test('every path lands under /setup/', () => {
  assert.equal(redirectTarget('https://app.example/', env), 'https://site.example/setup/');
  assert.equal(redirectTarget('https://app.example/a/b?x=1', env), 'https://site.example/setup/a/b?x=1');
});

test('answers a temporary redirect', async () => {
  const r = await worker.fetch(new Request('https://app.example/x'), env);
  assert.equal(r.status, 302);
  assert.equal(r.headers.get('location'), 'https://site.example/setup/x');
});
