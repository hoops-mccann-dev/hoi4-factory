// app.hoi4factory.app: HOI4 Agentic Setup's own web edition, served unchanged.
// Setup's CI builds and publishes it (GitHub Pages of HOI4-Mod-Setup). This Worker only forwards
// requests to that build, so the site never rebuilds or forks it.

export function upstreamUrl(requestUrl, env) {
  const origin = (env.SETUP_WEB_ORIGIN || 'https://klimpaskov.github.io').replace(/\/+$/, '');
  const base = '/' + (env.SETUP_WEB_BASE || 'HOI4-Mod-Setup').replace(/^\/+|\/+$/g, '');
  const url = new URL(requestUrl);
  const path = url.pathname === base || url.pathname.startsWith(base + '/') ? url.pathname : base + url.pathname;
  return { target: origin + path + url.search, origin, base };
}

export async function handle(request, env, fetchImpl = fetch) {
  if (request.method !== 'GET' && request.method !== 'HEAD') {
    return new Response('Method not allowed', { status: 405, headers: { allow: 'GET, HEAD' } });
  }
  const incoming = new URL(request.url);
  const { target, origin, base } = upstreamUrl(request.url, env);
  let response;
  try {
    response = await fetchImpl(target, { method: request.method, redirect: 'manual', headers: { accept: request.headers.get('accept') || '*/*' } });
  } catch {
    return new Response('HOI4 Agentic Setup is not reachable right now. Please try again in a minute.', {
      status: 503,
      headers: { 'content-type': 'text/plain; charset=utf-8', 'retry-after': '60' },
    });
  }
  const out = new Response(response.body, response);
  const location = out.headers.get('location');
  if (location) {
    const abs = new URL(location, origin);
    if (abs.origin === origin) {
      const p = abs.pathname.startsWith(base + '/') ? abs.pathname.slice(base.length) : abs.pathname;
      out.headers.set('location', incoming.origin + p + abs.search + abs.hash);
    }
  }
  return out;
}

export default { fetch: (request, env) => handle(request, env) };
