// Layout check for the static sites (hoi4factory.app and its docs).
// Usage: node run.mjs <config.json> [playwright module path]
// appPages: URL parts of pages that are another app inside the site (the browser edition at /setup/, which is
// only on the deployed site, so add https://hoi4factory.app/setup/ to pages for a live run). They get the chrome,
// overflow and scroll checks, not the site's type scale.
// config.json: { "pages": ["http://127.0.0.1:8080/", ...], "audit": { scroller, card, heading, loose, looseExempt, sizes, weights, colors } }
// Runs auditLayout (layout-rules.ts, from HOI4 Agentic Setup's capture tests) on every page
// at desktop 1280x820 and phone 390x844, prints the findings and exits 1 when there are any.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { auditLayout } from './layout-rules.ts';

const [configPath, pwPath = 'playwright'] = process.argv.slice(2);
if (!configPath) { console.error('usage: node run.mjs <config.json> [playwright path]'); process.exit(2); }
const config = JSON.parse(readFileSync(configPath, 'utf8'));
const { chromium } = createRequire(import.meta.url)(pwPath);

const viewports = [
  { name: 'desktop', width: 1280, height: 820, mobile: false },
  { name: 'phone', width: 390, height: 844, mobile: true },
];
let total = 0;

// Scroll test: a page taller than the window must scroll with the mouse wheel until the footer's bottom is in view.
async function scrollTest(page, viewportHeight) {
  const out = [];
  await page.evaluate(() => window.scrollTo(0, 0));
  const tall = await page.evaluate(() => document.documentElement.scrollHeight > innerHeight + 2);
  if (!tall) return out;
  await page.mouse.move(Math.round((page.viewportSize()?.width ?? 800) / 2), Math.round(viewportHeight / 2));
  for (let i = 0; i < 80; i++) {
    await page.mouse.wheel(0, 400);
    await page.waitForTimeout(25);
    const done = await page.evaluate(() => { const f = document.querySelector('footer'); return f ? f.getBoundingClientRect().bottom <= innerHeight + 2 : true; });
    if (done) return out;
  }
  const state = await page.evaluate(() => ({ y: Math.round(scrollY), h: document.documentElement.scrollHeight, oy: getComputedStyle(document.documentElement).overflowY + '/' + getComputedStyle(document.body).overflowY }));
  out.push({ rule: 'scroll', detail: `the wheel did not reach the footer (scrollY ${state.y} of ${state.h}, overflow ${state.oy})` });
  return out;
}

// Tall screen test: the main pages must be taller than a 1440 px window, so they scroll on a large monitor, and must reach the footer.
async function tallScreenTest(browser, pages, scrollPages) {
  let count = 0;
  const context = await browser.newContext({ viewport: { width: 2560, height: 1440 } });
  const page = await context.newPage();
  for (const url of pages) {
    await page.goto(url, { waitUntil: 'load' });
    await page.evaluate(() => document.fonts.ready);
    const findings = [];
    const h = await page.evaluate(() => document.documentElement.scrollHeight);
    if (h <= 1440) findings.push({ rule: 'scroll', detail: `page is ${h}px tall, not taller than a 1440 px window, so it cannot scroll on a large monitor` });
    findings.push(...await scrollTest(page, 1440));
    count += findings.length;
    console.log(`2560x1440 ${url}: ${findings.length} finding(s)`);
    for (const f of findings) console.log(`  [${f.rule}] ${f.detail}`);
  }
  await context.close();
  return count;
}
// Focus test: on each form page, a real mouse click into every field of every view must leave the
// focus in that field 500 ms later, and typed text must land there. The accounts API is answered
// with 401 (signed out, service up), so the forms are enabled whatever host serves the page.
// Config: "focusPages": [{ "url": ".../signin", "views": ["", "#create-account", "#forgot"], "toggle": "#signin-show" }]
async function focusTest(browser, focusPages) {
  let count = 0;
  for (const vp of viewports) {
    const context = await browser.newContext({ viewport: { width: vp.width, height: vp.height }, isMobile: vp.mobile, hasTouch: vp.mobile });
    await context.route(/\/api\/v1\//, (route) => route.fulfill({ status: 401, contentType: 'application/json', headers: { 'access-control-allow-origin': route.request().headers().origin || '*', 'access-control-allow-credentials': 'true' }, body: '{"error":{"code":"unauthenticated","message":"Sign in to continue."}}' }));
    const page = await context.newPage();
    for (const fp of focusPages) {
      const findings = [];
      for (const view of fp.views || ['']) {
        await page.goto(fp.url + view, { waitUntil: 'load' });
        await page.waitForFunction(() => document.body.dataset.accounts && document.body.dataset.accounts !== 'checking');
        if (await page.evaluate(() => document.body.dataset.accounts) !== 'up') { findings.push({ rule: 'focus', detail: `view "${view || 'default'}": the forms stayed disabled (accounts not up)` }); continue; }
        const ids = await page.evaluate(() => [...document.querySelectorAll('form:not([hidden]) input:not([type=hidden])')].filter((i) => i.offsetParent).map((i) => i.id));
        if (!ids.length) findings.push({ rule: 'focus', detail: `view "${view || 'default'}" shows no input` });
        for (const id of ids) {
          await page.mouse.click(5, 5);
          await page.locator('#' + id).click();
          await page.keyboard.type('ab');
          await page.waitForTimeout(500);
          const state = await page.evaluate((i) => ({ active: document.activeElement && document.activeElement.id, value: document.getElementById(i).value }), id);
          if (state.active !== id) findings.push({ rule: 'focus', detail: `view "${view || 'default'}": clicking #${id} left the focus on ${state.active ? '#' + state.active : 'the page'}` });
          else if (!state.value.endsWith('ab')) findings.push({ rule: 'focus', detail: `view "${view || 'default'}": typing into #${id} did not reach it` });
        }
        if (fp.toggle && !view && await page.locator(fp.toggle).isVisible()) {
          const field = await page.evaluate((t) => document.querySelector(t).closest('form').querySelector('input[type=password]')?.id, fp.toggle);
          await page.locator(fp.toggle).click();
          const type = field ? await page.evaluate((i) => document.getElementById(i).type, field) : null;
          if (type !== 'text') findings.push({ rule: 'focus', detail: `${fp.toggle} did not show the password` });
        }
      }
      count += findings.length;
      console.log(`${vp.name} focus ${fp.url}: ${findings.length} finding(s)`);
      for (const f of findings) console.log(`  [${f.rule}] ${f.detail}`);
    }
    await context.close();
  }
  return count;
}

// Provider test: the accounts API answers signed out and lists some sign-in providers. The page must show exactly
// those buttons, in the order Discord, Google, GitHub, with the agreed wording, above the email form and inside the
// window. Discord is the primary one: larger and filled. Tab reaches every button in order with a visible focus ring,
// each links to its start route with return_to=/account, and a click opens that route. An empty list shows no block.
// A provider error in the address (?error=discord_email_unavailable) is named in the sign-in form's error line.
// Config: "providerPages": [{ "url": ".../signin" }]
const PROVIDER_TEXT = { discord: 'Continue with Discord', google: 'Continue with Google', github: 'Continue with GitHub' };
async function providerTest(browser, providerPages, audit) {
  let count = 0;
  for (const vp of viewports) {
    for (const fp of providerPages) {
      const findings = [];
      for (const listed of [['discord', 'google', 'github'], ['google', 'github'], ['discord'], []]) {
        const label = `[${listed.join(', ')}]`;
        const context = await browser.newContext({ viewport: { width: vp.width, height: vp.height }, isMobile: vp.mobile, hasTouch: vp.mobile });
        await context.route(/\/api\/v1\//, (route) => {
          const url = new URL(route.request().url());
          const headers = { 'access-control-allow-origin': route.request().headers().origin || '*', 'access-control-allow-credentials': 'true' };
          if (url.pathname.endsWith('/auth/providers')) return route.fulfill({ status: 200, contentType: 'application/json', headers, body: JSON.stringify({ providers: listed }) });
          if (/\/auth\/[a-z]+\/start$/.test(url.pathname)) return route.fulfill({ status: 200, contentType: 'text/html', body: '<!doctype html><title>provider</title><p>provider page</p>' });
          return route.fulfill({ status: 401, contentType: 'application/json', headers, body: '{"error":{"code":"unauthenticated","message":"Sign in to continue."}}' });
        });
        const page = await context.newPage();
        await page.goto(fp.url, { waitUntil: 'load' });
        await page.waitForFunction(() => document.body.dataset.accounts && document.body.dataset.accounts !== 'checking');
        await page.waitForLoadState('networkidle', { timeout: 5000 }).catch(() => {});
        const s = await page.evaluate(() => {
          const block = document.getElementById('providers');
          const buttons = [...document.querySelectorAll('#providers a[data-provider]')].filter((a) => a.offsetParent).map((a) => {
            const r = a.getBoundingClientRect();
            const cs = getComputedStyle(a);
            return { id: a.dataset.provider, text: a.textContent.trim(), href: a.getAttribute('href'), bottom: r.bottom, right: r.right, height: r.height, bg: cs.backgroundColor, logo: !!a.querySelector('svg'), lines: (() => { const t = a.querySelector('span'); return t ? Math.round(t.getBoundingClientRect().height / (parseFloat(getComputedStyle(t).fontSize) * 1.6) + 0.4) : 0; })() };
          });
          return { api: document.body.getAttribute('data-api'), shown: !!(block && block.offsetParent), buttons, formTop: document.getElementById('signin-email').getBoundingClientRect().top };
        });
        // The buttons keep to the site type scale and colours while they show.
        if (listed.length === 3) findings.push(...(await page.evaluate(auditLayout, audit)).map((f) => ({ rule: f.rule, detail: `${label}: ${f.detail}${f.sample ? ` :: ${f.sample}` : ""}` })));
        const ids = s.buttons.map((b) => b.id);
        if (ids.join() !== listed.join()) findings.push({ rule: 'providers', detail: `${label}: the page shows [${ids.join(', ')}]` });
        if (!listed.length && s.shown) findings.push({ rule: 'providers', detail: 'an empty list still shows the provider block' });
        for (const b of s.buttons) {
          if (b.text !== PROVIDER_TEXT[b.id]) findings.push({ rule: 'providers', detail: `${label}: the ${b.id} button reads "${b.text}"` });
          if (b.lines !== 1) findings.push({ rule: 'providers', detail: `${label}: the ${b.id} label takes ${b.lines} lines` });
          if (!b.logo) findings.push({ rule: 'providers', detail: `${label}: the ${b.id} button has no logo` });
          const want = `${s.api.replace(/\/+$/, '')}/api/v1/auth/${b.id}/start?return_to=%2Faccount`;
          if (b.href !== want) findings.push({ rule: 'providers', detail: `${label}: the ${b.id} button links to ${b.href}, not ${want}` });
          if (b.bottom > s.formTop) findings.push({ rule: 'providers', detail: `${label}: the ${b.id} button is not above the email form` });
          if (b.right > vp.width) findings.push({ rule: 'providers', detail: `${label}: the ${b.id} button runs past the window` });
        }
        const discord = s.buttons.find((b) => b.id === 'discord');
        for (const other of s.buttons.filter((b) => b.id !== 'discord')) {
          if (discord && !(discord.height > other.height)) findings.push({ rule: 'providers', detail: `${label}: Discord is not taller than ${other.id}` });
          if (discord && discord.bg === other.bg) findings.push({ rule: 'providers', detail: `${label}: Discord has the same fill as ${other.id}` });
        }
        if (discord && /rgba\(0, 0, 0, 0\)|transparent/.test(discord.bg)) findings.push({ rule: 'providers', detail: `${label}: Discord is not filled` });
        // Keyboard: Tab from the top of the page reaches each button in order, with a visible focus ring.
        if (listed.length) {
          await page.evaluate(() => { document.activeElement && document.activeElement.blur && document.activeElement.blur(); window.scrollTo(0, 0); });
          const reached = [];
          for (let i = 0; i < 80 && reached.length < listed.length; i++) {
            await page.keyboard.press('Tab');
            const f = await page.evaluate(() => { const a = document.activeElement; if (!a || !a.dataset || !a.dataset.provider) return null; const cs = getComputedStyle(a); return { id: a.dataset.provider, ring: cs.outlineStyle !== 'none' && parseFloat(cs.outlineWidth) >= 1 }; });
            if (f && !reached.includes(f.id)) { reached.push(f.id); if (!f.ring) findings.push({ rule: 'providers', detail: `${label}: the ${f.id} button shows no focus ring` }); }
          }
          if (reached.join() !== listed.join()) findings.push({ rule: 'providers', detail: `${label}: Tab reached [${reached.join(', ')}]` });
          // Enter on the focused first button opens its start route.
          await page.evaluate(() => window.scrollTo(0, 0));
          await page.locator(`#provider-${listed[0]}`).focus();
          await Promise.all([page.waitForURL(/\/auth\/[a-z]+\/start/, { timeout: 5000 }).catch(() => {}), page.keyboard.press('Enter')]);
          if (!page.url().includes(`/auth/${listed[0]}/start`)) findings.push({ rule: 'providers', detail: `${label}: Enter on ${listed[0]} opened ${page.url()}` });
          await page.goto(fp.url, { waitUntil: 'load' });
          await page.waitForLoadState('networkidle', { timeout: 5000 }).catch(() => {});
          const last = listed[listed.length - 1];
          await Promise.all([page.waitForURL(/\/auth\/[a-z]+\/start/, { timeout: 5000 }).catch(() => {}), page.locator(`#provider-${last}`).click()]);
          if (!page.url().includes(`/auth/${last}/start`)) findings.push({ rule: 'providers', detail: `${label}: clicking ${last} opened ${page.url()}` });
        }
        await context.close();
      }
      // A provider error comes back in the address and is named, then removed from the address.
      const context = await browser.newContext({ viewport: { width: vp.width, height: vp.height }, isMobile: vp.mobile, hasTouch: vp.mobile });
      await context.route(/\/api\/v1\//, (route) => route.fulfill({ status: 401, contentType: 'application/json', headers: { 'access-control-allow-origin': route.request().headers().origin || '*', 'access-control-allow-credentials': 'true' }, body: '{"error":{"code":"unauthenticated","message":"Sign in to continue."}}' }));
      const page = await context.newPage();
      await page.goto(fp.url + '?error=discord_email_unavailable', { waitUntil: 'load' });
      const err = await page.evaluate(() => { const e = document.getElementById('signin-error'); return { text: e && !e.hidden ? e.textContent : '', search: location.search }; });
      if (!err.text.startsWith('Discord did not share a verified email address')) findings.push({ rule: 'providers', detail: `the Discord error reads "${err.text}"` });
      if (err.search.includes('error=')) findings.push({ rule: 'providers', detail: 'the error stays in the address' });
      await context.close();
      count += findings.length;
      console.log(`${vp.name} providers ${fp.url}: ${findings.length} finding(s)`);
      for (const f of findings) console.log(`  [${f.rule}] ${f.detail}`);
    }
  }
  return count;
}

// "mockAccount": true answers the accounts API as a signed-in account with sample data, so the
// account page and the signed-in header are audited in their full state on any host.
async function mockAccount(context) {
  const acct = { id: 'a', email: 'modder@example.com', email_verified: true, display_name: 'Field Marshal', has_password: true, github_linked: false, created_at: '2026-12-19T19:00:00Z', avatar_color: 'teal' };
  const data = { '/auth/me': { account: acct }, '/sync/preferences': { preferences: {}, version: 1 }, '/sync/projects': { projects: [{ id: 'p', name: 'Sample mod', mod_folder: 'sample_mod', updated_at: '2026-12-19T18:00:00Z' }] }, '/account/sessions': { sessions: [{ id: 's', created_at: '2026-12-19T19:00:00Z', last_seen_at: '2026-12-19T19:30:00Z', user_agent: 'Mozilla/5.0 (Windows NT 10.0) Chrome/131', current: true }] } };
  await context.route(/\/api\/v1\//, (route) => {
    const path = new URL(route.request().url()).pathname.replace('/api/v1', '');
    const headers = { 'access-control-allow-origin': route.request().headers().origin || '*', 'access-control-allow-credentials': 'true' };
    route.fulfill({ status: data[path] ? 200 : 404, contentType: 'application/json', headers, body: JSON.stringify(data[path] || { error: { code: 'not_found' } }) });
  });
}

const browser = await chromium.launch();
try {
  total += await focusTest(browser, config.focusPages || []);
  total += await providerTest(browser, config.providerPages || [], config.audit);
  for (const vp of viewports) {
    const context = await browser.newContext({ viewport: { width: vp.width, height: vp.height }, isMobile: vp.mobile, hasTouch: vp.mobile });
    if (config.mockAccount) await mockAccount(context);
    const page = await context.newPage();
    for (const url of config.pages) {
      await page.goto(url, { waitUntil: 'load' });
      // Pages that fill in from an API (the account page) are audited once it has answered.
      await page.waitForLoadState('networkidle', { timeout: 5000 }).catch(() => {});
      await page.evaluate(() => document.fonts.ready);
      // An app page (the browser edition at /setup/) has its own type scale and tokens: there only the shared
      // header and footer, overflow and scrolling are the site's to check.
      const appPage = (config.appPages || []).some((p) => url.includes(p));
      const findings = (await page.evaluate(auditLayout, config.audit)).filter((f) => !appPage || f.rule !== 'text-style');
      // "chrome": every page carries the shared header and footer, with their links.
      if (config.chrome) findings.push(...await page.evaluate((c) => { const out = []; if (!document.querySelector(c.header)) out.push({ rule: 'chrome', detail: 'the header has no ' + c.header }); const F = document.querySelector('footer.site, footer.hf-site-footer'); const links = F ? [...F.querySelectorAll('a')].filter((a) => !a.hidden).map((a) => { const c = a.cloneNode(true); c.querySelectorAll('.fnew').forEach((n) => n.remove()); return c.textContent.trim(); }) : []; if (F && c.cap && F.getBoundingClientRect().height > c.cap[c.mobile ? 'phone' : 'desktop']) out.push({ rule: 'chrome', detail: 'the footer is ' + Math.round(F.getBoundingClientRect().height) + ' px tall, over its cap of ' + c.cap[c.mobile ? 'phone' : 'desktop'] }); for (const el of F ? F.querySelectorAll('a[target="_blank"]') : []) if (!el.querySelector('.fnew')) out.push({ rule: 'chrome', detail: 'a footer link that opens a new tab does not say so: ' + el.textContent.trim() }); for (const want of c.footerLinks) if (!links.includes(want)) out.push({ rule: 'chrome', detail: 'the footer has no "' + want + '" link' }); for (const el of document.querySelectorAll('header.site a, header.site button, header.site summary, header.hf-site a, header.hf-site button, header.hf-site summary')) { if (!el.offsetParent || el.closest('nav, .apop, [hidden]')) continue; if (el.scrollWidth > el.clientWidth + 1) out.push({ rule: 'chrome', detail: 'a header control spills out of its box: ' + (el.getAttribute('aria-label') || el.textContent.trim()).slice(0, 30) }); } return out; }, { ...config.chrome, mobile: !!vp.mobile, cap: (appPage && config.chrome.appFooterMaxHeight) || config.chrome.footerMaxHeight }));
      findings.push(...await scrollTest(page, vp.height));
      // A mobile browser widens its layout viewport to fit wide content, so compare with the device width.
      if (vp.mobile && await page.evaluate((w) => document.documentElement.scrollWidth > w + 1 || innerWidth > w + 1, vp.width)) findings.push({ rule: 'overflow-x', detail: 'the page scrolls sideways at phone width' });
      // Content can also run past the edge while an ancestor clips it, so nothing scrolls: find it by box.
      if (vp.mobile) { const past = await page.evaluate((w) => { const out = []; for (const el of document.querySelectorAll('main *')) { const r = el.getBoundingClientRect(); if (r.width && r.height && r.right > w + 1 && getComputedStyle(el).position !== 'fixed' && !el.closest('[hidden], details:not([open]) > :not(summary)') && !(function () { for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) { const o = getComputedStyle(p).overflowX; if (o !== 'visible' && p.getBoundingClientRect().right <= w + 1) return true; } return false; })()) out.push((el.id ? '#' + el.id : el.tagName.toLowerCase() + (el.className && typeof el.className === 'string' ? '.' + el.className.split(' ')[0] : '')) + ' right ' + Math.round(r.right)); } return out.slice(0, 3); }, vp.width); if (past.length) findings.push({ rule: 'overflow-x', detail: 'content runs past the right edge at phone width: ' + past.join(', ') }); }
      total += findings.length;
      console.log(`${vp.name} ${url}: ${findings.length} finding(s)`);
      for (const f of findings) console.log(`  [${f.rule}] ${f.detail}${f.sample ? ` :: ${f.sample}` : ''}`);
    }
    await context.close();
  }
  total += await tallScreenTest(browser, config.scrollPages || [], config.scrollPages);
} finally {
  await browser.close();
}
console.log(`total findings: ${total}`);
process.exit(total ? 1 : 0);
