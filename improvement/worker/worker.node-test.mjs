import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import worker, { validateRecord, notePatternProblems } from "./worker.mjs";
import { makeD1 } from "./d1-shim.mjs";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const fixtures = JSON.parse(readFileSync(here("../tests/fixtures/records.json"), "utf8"));
const schemaSql = readFileSync(here("./schema.sql"), "utf8");
const SECRET = "test-read-secret";
const IP = "203.0.113.77";
const INSTALL_B = "9a8b7c6d-5e4f-4a3b-8c2d-1e0f9a8b7c6d";

function makeEnv(extra = {}) {
  const DB = makeD1();
  DB.exec(schemaSql);
  return { DB, READ_SECRET: SECRET, ...extra };
}
const call = (env, method, path, { body, headers = {} } = {}) =>
  worker.fetch(new Request(`https://x.test${path}`, { method, body: body === undefined ? undefined : typeof body === "string" ? body : JSON.stringify(body), headers: { "cf-connecting-ip": IP, ...headers } }), env, {});
const auth = { authorization: `Bearer ${SECRET}` };
let counter = 0;
const fresh = (over = {}) => {
  counter += 1;
  const id = `00000000-0000-4000-8000-${String(counter).padStart(12, "0")}`;
  return { ...structuredClone(fixtures.valid[1]), record_id: id, ...over };
};
const build = (c) => {
  const r = structuredClone(fixtures.valid[0]);
  if (c.patch) Object.assign(r, c.patch);
  if (c.remove) delete r[c.remove];
  return r;
};

test("valid fixtures are accepted", () => {
  for (const r of fixtures.valid) assert.deepEqual(validateRecord(r), []);
});
for (const c of fixtures.invalid) {
  test(`invalid is refused: ${c.why}`, () => assert.notDeepEqual(validateRecord(build(c)), []));
}
test("record over 4096 bytes is refused", () => {
  const r = structuredClone(fixtures.valid[1]);
  r.faults = Array.from({ length: 10 }, () => ({ tool: "t".repeat(64), code: "c".repeat(64) }));
  r.tools_used = Array.from({ length: 30 }, () => "n".repeat(64));
  r.failed_checks = Array.from({ length: 10 }, () => "f".repeat(64));
  assert.ok(validateRecord(r).some((p) => p.includes("4096")));
});
for (const n of fixtures.notes_ok) test(`note ok: ${n}`, () => {
  assert.deepEqual(notePatternProblems(n), []);
  assert.deepEqual(validateRecord({ ...fixtures.valid[1], note: n }), []);
});
for (const c of fixtures.notes_refused_by_pattern) test(`note refused: ${c.why}`, () => {
  assert.notDeepEqual(notePatternProblems(c.note), []);
  assert.notDeepEqual(validateRecord({ ...fixtures.valid[1], note: c.note }), []);
});

test("POST then GET with and without the secret", async () => {
  const env = makeEnv();
  const res = await call(env, "POST", "/v1/records", { body: fixtures.valid });
  assert.equal(res.status, 200);
  assert.deepEqual(await res.json(), { accepted: fixtures.valid.length, refused: [] });
  assert.equal((await call(env, "GET", "/v1/records")).status, 401);
  assert.equal((await call(env, "GET", "/v1/records", { headers: { authorization: "Bearer wrong" } })).status, 401);
  const ok = await call(env, "GET", "/v1/records", { headers: auth });
  const data = await ok.json();
  assert.equal(data.records.length, fixtures.valid.length);
  assert.deepEqual(data.records[0].record, fixtures.valid[0]);
  assert.match(data.records[0].received_day, /^\d{4}-\d{2}-\d{2}$/);
  assert.equal(data.next, data.records[data.records.length - 1].seq);
  assert.equal((await call({ ...env, READ_SECRET: undefined }, "GET", "/v1/records", { headers: auth })).status, 503);
});

test("POST reports refused records with their index", async () => {
  const env = makeEnv();
  const res = await call(env, "POST", "/v1/records", { body: [fresh(), { ...fresh(), client: "vscode" }] });
  const out = await res.json();
  assert.equal(out.accepted, 1);
  assert.equal(out.refused[0].index, 1);
  assert.ok(out.refused[0].problems.length > 0);
});

test("GET pages with after and limit", async () => {
  const env = makeEnv();
  await call(env, "POST", "/v1/records", { body: [fresh(), fresh(), fresh()] });
  const a = await (await call(env, "GET", "/v1/records?limit=2", { headers: auth })).json();
  assert.equal(a.records.length, 2);
  const b = await (await call(env, "GET", `/v1/records?after=${a.next}&limit=2`, { headers: auth })).json();
  assert.equal(b.records.length, 1);
  assert.ok(b.records[0].seq > a.next);
  const c = await (await call(env, "GET", `/v1/records?after=${b.next}`, { headers: auth })).json();
  assert.deepEqual(c, { records: [], next: b.next });
  assert.equal((await call(env, "GET", "/v1/records?limit=1001", { headers: auth })).status, 400);
});

test("DELETE removes only that install", async () => {
  const env = makeEnv();
  await call(env, "POST", "/v1/records", { body: [fresh(), fresh(), fresh({ install_id: INSTALL_B })] });
  assert.equal((await call(env, "DELETE", "/v1/records?install_id=nope")).status, 400);
  const res = await call(env, "DELETE", `/v1/records?install_id=${fixtures.valid[1].install_id}`);
  assert.deepEqual(await res.json(), { deleted: 2 });
  const left = await (await call(env, "GET", "/v1/records", { headers: auth })).json();
  assert.equal(left.records.length, 1);
  assert.equal(left.records[0].record.install_id, INSTALL_B);
});

test("duplicate record_id is ignored", async () => {
  const env = makeEnv();
  const r = fresh();
  assert.equal((await (await call(env, "POST", "/v1/records", { body: r })).json()).accepted, 1);
  assert.equal((await (await call(env, "POST", "/v1/records", { body: r })).json()).accepted, 0);
  assert.equal((await env.DB.prepare("SELECT COUNT(*) AS n FROM records").first()).n, 1);
});

test("per install daily cap", async () => {
  const env = makeEnv({ INSTALL_DAILY_CAP: "2" });
  const out = await (await call(env, "POST", "/v1/records", { body: [fresh(), fresh(), fresh(), fresh({ install_id: INSTALL_B })] })).json();
  assert.equal(out.accepted, 3);
  assert.deepEqual(out.refused, [{ index: 2, problems: ["install_daily_cap"] }]);
  const again = await (await call(env, "POST", "/v1/records", { body: fresh() })).json();
  assert.equal(again.refused[0].problems[0], "install_daily_cap");
});

test("global cap answers 503", async () => {
  const env = makeEnv({ DAILY_CAP: "2" });
  assert.equal((await (await call(env, "POST", "/v1/records", { body: [fresh(), fresh(), fresh({ install_id: INSTALL_B })] })).json()).accepted, 2);
  const res = await call(env, "POST", "/v1/records", { body: fresh({ install_id: INSTALL_B }) });
  assert.equal(res.status, 503);
  assert.deepEqual(await res.json(), { error: "daily_cap" });
});

test("rate limiter answers 429 and gets the address as key", async () => {
  const keys = [];
  const env = makeEnv({ RATE_LIMITER: { limit: async ({ key }) => (keys.push(key), { success: false }) } });
  const res = await call(env, "POST", "/v1/records", { body: fresh() });
  assert.equal(res.status, 429);
  assert.deepEqual(keys, [IP]);
  assert.equal((await env.DB.prepare("SELECT COUNT(*) AS n FROM records").first()).n, 0);
});

test("body over 64 KB answers 413", async () => {
  const env = makeEnv();
  const res = await call(env, "POST", "/v1/records", { body: JSON.stringify([fresh()]) + " ".repeat(70000) });
  assert.equal(res.status, 413);
  assert.equal((await call(env, "POST", "/v1/records", { body: "{" })).status, 400);
  assert.equal((await call(env, "POST", "/v1/records", { body: Array.from({ length: 51 }, fresh) })).status, 400);
});

test("other routes answer 404", async () => {
  const env = makeEnv();
  assert.equal((await call(env, "GET", "/")).status, 404);
  assert.equal((await call(env, "PUT", "/v1/records")).status, 404);
});

test("scheduled retention deletes old rows", async () => {
  const env = makeEnv({ RETENTION_DAYS: "180" });
  const old = new Date(Date.now() - 200 * 86400000).toISOString().slice(0, 10);
  await call(env, "POST", "/v1/records", { body: [fresh(), fresh()] });
  await env.DB.prepare("UPDATE records SET received_day = ? WHERE seq = 1").bind(old).run();
  await worker.scheduled({}, env, {});
  const rows = (await env.DB.prepare("SELECT seq FROM records").all()).results;
  assert.deepEqual(rows.map((r) => r.seq), [2]);
});

test("no response body or stored row holds the client address", async () => {
  const env = makeEnv({ RATE_LIMITER: { limit: async () => ({ success: true }) } });
  const bodies = [];
  for (const [m, p, o] of [
    ["POST", "/v1/records", { body: [fresh(), { bad: 1 }] }],
    ["GET", "/v1/records", { headers: auth }],
    ["GET", "/v1/records", {}],
    ["DELETE", `/v1/records?install_id=${INSTALL_B}`, {}],
    ["GET", "/nothing", {}],
  ]) bodies.push(await (await call(env, m, p, o)).text());
  for (const b of bodies) assert.ok(!b.includes(IP));
  const rows = JSON.stringify((await env.DB.prepare("SELECT * FROM records").all()).results);
  assert.ok(!rows.includes(IP));
});

test("an older client's record with only the missed-feature note and a newer one with an enhancement are both stored", async () => {
  const env = makeEnv();
  const old = { ...structuredClone(fixtures.valid[0]), record_id: "00000000-0000-4000-8000-0000000e0001" };
  const wish = { ...structuredClone(fixtures.valid[2]), record_id: "00000000-0000-4000-8000-0000000e0002" };
  assert.equal("enhancement" in old, false);
  const res = await call(env, "POST", "/v1/records", { body: [old, wish] });
  assert.deepEqual(await res.json(), { accepted: 2, refused: [] });
  const page = await (await call(env, "GET", "/v1/records?after=0", { headers: auth })).json();
  assert.deepEqual(page.records.map((r) => r.record.enhancement ?? null), [null, { client: "agent_tools", ask: "drawn_picture_reference_river" }]);
});

test("an enhancement ask that could carry text is refused", () => {
  for (const ask of ["Velmora", "river_tool_2", "maps/river", "river tool", "a_b", "aa_bb_cc_dd_ee_ff_gg", "x".repeat(65)]) {
    assert.notDeepEqual(validateRecord({ ...fixtures.valid[2], enhancement: { client: "kit", ask } }), [], ask);
  }
});
