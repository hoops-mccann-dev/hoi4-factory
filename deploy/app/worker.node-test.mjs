import { test } from 'node:test';
import assert from 'node:assert/strict';
import { upstreamUrl, handle } from './worker.js';

const env = { SETUP_WEB_ORIGIN: 'https://pages.example', SETUP_WEB_BASE: 'Setup' };

test('maps the root and the base path to the published build', () => {
  assert.equal(upstreamUrl('https://app.example/', env).target, 'https://pages.example/Setup/');
  assert.equal(upstreamUrl('https://app.example/assets/a.js?v=1', env).target, 'https://pages.example/Setup/assets/a.js?v=1');
  assert.equal(upstreamUrl('https://app.example/Setup/assets/a.js', env).target, 'https://pages.example/Setup/assets/a.js');
});

test('rewrites a redirect back to the app host', async () => {
  const r = await handle(new Request('https://app.example/docs'), env, async () =>
    new Response(null, { status: 301, headers: { location: 'https://pages.example/Setup/docs/' } }));
  assert.equal(r.headers.get('location'), 'https://app.example/docs/');
});

test('refuses writes and answers 503 when the build is unreachable', async () => {
  assert.equal((await handle(new Request('https://app.example/', { method: 'POST' }), env)).status, 405);
  assert.equal((await handle(new Request('https://app.example/'), env, async () => { throw new Error('x'); })).status, 503);
});
