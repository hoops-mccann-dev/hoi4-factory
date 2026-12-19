// The HOI4 Factory panel at panel.hoi4factory.app.
//
// Static assets (the web/ client build plus preview.js) are served by Workers static assets
// without running this script. Only the server paths below reach it (run_worker_first in
// wrangler.toml), and it forwards them to API_ORIGIN, so the client keeps talking to its own
// origin: no CORS, and the session cookie stays first-party.

const SERVER_PATHS = ['/api/', '/healthz', '/readyz'];

function unreachable(detail) {
  // The server's own error envelope, so the client shows its normal error state.
  return new Response(
    JSON.stringify({
      error: {
        code: 'server_unreachable',
        message: 'The HOI4 Factory server is not reachable right now.',
        retry_class: 'later',
        detail,
      },
    }),
    {
      status: 503,
      headers: { 'content-type': 'application/json', 'cache-control': 'no-store', 'retry-after': '60' },
    },
  );
}

export function isServerPath(pathname) {
  return SERVER_PATHS.some((p) => (p.endsWith('/') ? pathname.startsWith(p) : pathname === p));
}

export async function proxy(request, env, fetchImpl = fetch) {
  const origin = (env.API_ORIGIN || '').replace(/\/+$/, '');
  if (!/^https:\/\/[^/]+$/.test(origin)) return unreachable('no server address is configured');

  const incoming = new URL(request.url);
  const target = new URL(incoming.pathname + incoming.search, origin);

  const headers = new Headers(request.headers);
  headers.delete('host');
  headers.set('x-forwarded-host', incoming.host);
  headers.set('x-forwarded-proto', 'https');
  const client = request.headers.get('cf-connecting-ip');
  if (client) headers.set('x-forwarded-for', client);

  let response;
  try {
    response = await fetchImpl(target.toString(), {
      method: request.method,
      headers,
      body: request.method === 'GET' || request.method === 'HEAD' ? undefined : request.body,
      redirect: 'manual',
    });
  } catch {
    return unreachable('the connection failed');
  }
  // A tunnel with no running service answers 502 or 530 from Cloudflare itself.
  if (response.status === 530 || (response.status === 502 && !response.headers.get('content-type')?.includes('json'))) {
    return unreachable('the server is offline');
  }

  const out = new Response(response.body, response);
  const location = out.headers.get('location');
  if (location && location.startsWith(origin)) {
    out.headers.set('location', incoming.origin + location.slice(origin.length));
  }
  return out;
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (isServerPath(url.pathname)) return proxy(request, env);
    return env.ASSETS.fetch(request);
  },
};
