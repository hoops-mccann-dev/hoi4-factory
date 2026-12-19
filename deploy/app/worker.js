// app.hoi4factory.app: a short name for HOI4 Agentic Setup's web edition, which lives on the
// main site at https://hoi4factory.app/setup/ (deployed from Setup's own CI build). Every path
// redirects there, so old or shared links keep working.

export function redirectTarget(requestUrl, env) {
  const base = (env.SETUP_WEB_URL || 'https://hoi4factory.app/setup/').replace(/\/+$/, '') + '/';
  const url = new URL(requestUrl);
  return base + url.pathname.replace(/^\/+/, '') + url.search;
}

export default {
  fetch: (request, env) => Response.redirect(redirectTarget(request.url, env), 302),
};
