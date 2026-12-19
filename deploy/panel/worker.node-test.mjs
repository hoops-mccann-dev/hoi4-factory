import { test } from 'node:test';
import assert from 'node:assert/strict';
import { isServerPath, proxy } from './worker.js';

test('only server paths reach the Worker', () => {
  assert.ok(isServerPath('/api/v1/auth/me'));
  assert.ok(isServerPath('/readyz'));
  assert.ok(!isServerPath('/signin'));
  assert.ok(!isServerPath('/apiary'));
});

test('no server address answers 503 in the server error shape', async () => {
  const r = await proxy(new Request('https://panel.example/api/v1/auth/me'), { API_ORIGIN: '' });
  assert.equal(r.status, 503);
  assert.equal((await r.json()).error.code, 'server_unreachable');
});

test('a failed connection answers 503', async () => {
  const r = await proxy(new Request('https://panel.example/readyz'), { API_ORIGIN: 'https://api.example' }, async () => {
    throw new Error('down');
  });
  assert.equal(r.status, 503);
});

test('a tunnel with no service answers 503', async () => {
  const r = await proxy(new Request('https://panel.example/readyz'), { API_ORIGIN: 'https://api.example' }, async () =>
    new Response('error 1033', { status: 530, headers: { 'content-type': 'text/html' } }));
  assert.equal(r.status, 503);
});

test('forwards method, body and path, and rewrites a redirect to the panel', async () => {
  let seen;
  const r = await proxy(
    new Request('https://panel.example/api/v1/auth/signin?x=1', {
      method: 'POST',
      body: '{"a":1}',
      headers: { 'cf-connecting-ip': '203.0.113.9', 'content-type': 'application/json' },
    }),
    { API_ORIGIN: 'https://api.example/' },
    async (url, init) => {
      seen = { url, init, body: await new Response(init.body).text() };
      return new Response(null, { status: 303, headers: { location: 'https://api.example/signin?ok=1' } });
    },
  );
  assert.equal(seen.url, 'https://api.example/api/v1/auth/signin?x=1');
  assert.equal(seen.init.method, 'POST');
  assert.equal(seen.body, '{"a":1}');
  assert.equal(seen.init.headers.get('x-forwarded-for'), '203.0.113.9');
  assert.equal(seen.init.headers.get('x-forwarded-host'), 'panel.example');
  assert.equal(r.status, 303);
  assert.equal(r.headers.get('location'), 'https://panel.example/signin?ok=1');
});
