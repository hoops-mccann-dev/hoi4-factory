// Checks for the static site files that need no browser: the Setup defaults mapping and the
// markup rules for the decorative mascots. Run: node --test deploy/site/site.node-test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const src = (name) => readFileSync(path.join(here, 'src', name), 'utf8');
const require = createRequire(import.meta.url);
const P = require('./src/account-prefs.js');
const pref = (key) => P.PREFS.find((p) => p.key === key);

test('every Setup default shows the value the Setup app uses, marked as the default', () => {
  const expected = {
    assistant: 'free',
    coding_client: 'claude_code',
    agent_permissions: 'run_without_asking',
    git_mode: 'initialize',
    imagegen_route: 'chatgpt_login',
    portraits_route: 'disabled',
    models_3d_route: 'mcp',
  };
  for (const [key, value] of Object.entries(expected)) {
    const p = pref(key);
    assert.equal(p.default, value, key);
    const o = p.options.find((x) => x.value === value);
    assert.ok(o, `${key}: default ${value} is one of its options`);
    assert.equal(P.shown(p, undefined), value, `${key}: an unsaved field shows the default`);
    assert.ok(P.atDefault(p, undefined), `${key}: an untouched field is at its default`);
    assert.ok(P.atDefault(p, value), `${key}: the default value is the default`);
    assert.ok(!P.atDefault(p, p.options.find((x) => x.value !== value).value), `${key}: another value is not the default`);
    assert.ok(P.isDefault(p, undefined));
    assert.ok(P.isDefault(p, value));
    assert.ok(!P.isDefault(p, p.options.find((x) => x.value !== value).value));
  }
  // List defaults are empty: nothing ticked.
  for (const key of ['extra_clients', 'components', 'workflows']) {
    const p = pref(key);
    assert.equal(p.type, 'list');
    assert.deepEqual(p.default, []);
    assert.equal(P.summary(p, undefined).text, 'None (default)');
  }
  // Every single-choice default is offered, and no list default is a value.
  for (const p of P.PREFS) {
    if (p.type === 'list') continue;
    assert.ok(p.options.some((o) => o.value === p.default), `${p.key}: default is offered`);
  }
});

test('an untouched field saves nothing; choosing the default removes the key; a real change saves', () => {
  const assistant = pref('assistant');
  assert.equal(P.pick(assistant, 'claude_account').value, 'claude_account');
  assert.equal(P.pick(assistant, 'free'), null, 'choosing the default removes the key');
  assert.equal(P.pick(assistant, ''), null);
  const git = pref('git_mode');
  assert.equal(P.pick(git, 'skip').value, 'skip');
  assert.equal(P.pick(git, 'initialize'), null);
  const components = pref('components');
  assert.equal(P.pick(components, ['docs.source']).value[0], 'docs.source');
  assert.equal(P.pick(components, []), null, 'clearing components removes the key');
  // extra_clients: no other clients is a real saved value.
  assert.deepEqual(P.pick(pref('extra_clients'), []), { value: [] });
  assert.deepEqual(P.pick(pref('extra_clients'), ['codex']), { value: ['codex'] });
});

test('list summaries: default, saved empty, and names', () => {
  const workflows = pref('workflows');
  assert.equal(P.summary(workflows, undefined).text, 'None (default)');
  assert.deepEqual(P.summary(workflows, []).text, 'None (default)');
  assert.deepEqual(P.summary(workflows, ['workflow.3d', 'workflow.super_events']).names, ['3D models', 'Super Events']);
  assert.equal(P.summary(pref('extra_clients'), []).text, 'None');
  assert.equal(P.summary(pref('extra_clients'), undefined).text, 'None (default)');
});

test('the account page has no "Not chosen yet" wording and loads the prefs module first', () => {
  for (const f of ['account.js', 'account.html', 'account-prefs.js']) assert.ok(!/Not chosen yet/.test(src(f)), f);
  const html = src('account.html');
  const i = html.indexOf('src="account-prefs.js"');
  const j = html.indexOf('src="account.js"');
  assert.ok(i > 0 && j > 0 && i < j, 'account-prefs.js loads before account.js');
  assert.ok(/Each change saves at once/.test(html));
  assert.ok(/\(default\)/.test(src('account.js')), 'the default mark is shown');
  // Rendering the list never saves: savePref is only called from change/toggle handlers.
  const js = src('account.js');
  assert.equal((js.match(/savePref\(/g) || []).length, 3, 'one definition and two call sites (select change, list tick)');
});

test('every mascot image on the site pages is decorative, lazy and has fixed dimensions', () => {
  const pages = { 'index.html': 2, 'get-started.html': 3, 'tools.html': 1, 'community.html': 1 };
  for (const [page, extra] of Object.entries(pages)) {
    const html = src(page);
    const imgs = [...html.matchAll(/<img\b[^>]*class="mascot-peek[^"]*"[^>]*>/g)].map((m) => m[0]);
    assert.equal(imgs.length, extra, `${page}: mascot-peek count`);
    const poses = [];
    for (const tag of imgs) {
      assert.match(tag, /alt=""/, `${page}: decorative alt`);
      assert.match(tag, /aria-hidden="true"/, `${page}: hidden from assistive tech`);
      assert.match(tag, /loading="lazy"/, `${page}: lazy`);
      assert.match(tag, /width="\d+" height="\d+"/, `${page}: fixed size`);
      const pose = tag.match(/src="img\/mascot\/([a-z-]+)\.webp"/);
      assert.ok(pose, `${page}: an existing pose`);
      assert.ok(existsSync(path.join(here, 'src', 'img', 'mascot', `${pose[1]}.webp`)), `${page}: ${pose[1]} exists in the mascot library`);
      poses.push(pose[1]);
    }
    assert.equal(new Set(poses).size, poses.length, `${page}: each mascot on a page has its own pose`);
  }
});
