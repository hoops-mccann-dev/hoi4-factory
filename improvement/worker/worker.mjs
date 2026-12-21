// The improvement loop ingest Worker (Cloudflare Worker with a D1 database).
// Contract: docs/02-architecture/improvement-loop-contract.md section 3.
// POST and DELETE need no credential. GET needs the read secret. No address, header or body is
// stored, logged or returned. The receipt day is stamped here, never taken from the client.

const MAX_BODY_BYTES = 64 * 1024;
const MAX_RECORD_BYTES = 4096;
const MAX_BATCH = 50;

const ENUMS = {
  client: ["setup", "kit", "agent_tools", "imagegen", "live_tools", "chaosx"],
  os: ["windows", "macos", "linux"],
  agent_client: ["claude_code", "codex", "other", "none"],
  model_family: ["haiku", "sonnet", "opus", "fable", "gpt", "other", "none"],
  task_category: ["country_setup", "focus_tree", "events", "decisions", "ideas", "technology", "characters", "map", "localisation", "interface", "graphics", "portraits", "units_3d", "ai", "balance", "compatibility", "crash_debug", "live_testing", "install_setup", "release", "explain", "other"],
  request_shape: ["broad_idea", "detailed_spec", "fix", "question", "continue", "review"],
  autonomy: ["interactive", "balanced", "autonomous"],
  outcome: ["worked", "worked_after_retry", "refused", "failed", "abandoned"],
};
const REQUIRED = ["schema", "record_id", "install_id", "client", "client_version", "os", "agent_client", "model_family", "task_category", "request_shape", "autonomy", "outcome"];
const OPTIONAL = ["tools_used", "faults", "failed_checks", "corrections", "counts", "missing_capability", "note", "enhancement"];
const ASK_RE = /^[a-z]{2,24}(_[a-z]{2,24}){0,5}$/;
const CORRECTION_KEYS = ["ignored_instruction", "wrong_target", "too_many_questions", "stopped_early", "broke_mod", "other"];
const COUNT_KEYS = ["tool_calls", "retries", "turns", "duration_s"];

const NAME_RE = /^[A-Za-z0-9_:.-]{1,64}$/;
const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;
const VERSION_RE = /^(0|[1-9][0-9]{0,5})\.(0|[1-9][0-9]{0,5})\.(0|[1-9][0-9]{0,5})(-[0-9A-Za-z.-]{1,32})?$/;

const isObject = (v) => typeof v === "object" && v !== null && !Array.isArray(v);
const isName = (v) => typeof v === "string" && NAME_RE.test(v);
const isCount = (v) => Number.isInteger(v) && v >= 0 && v <= 1000000;
const utf8Length = (s) => new TextEncoder().encode(s).length;

function checkArray(out, record, key, max, item) {
  const v = record[key];
  if (!Array.isArray(v)) return out.push(`${key} must be an array`);
  if (v.length > max) out.push(`${key} has more than ${max} items`);
  v.forEach((x, i) => item(x, `${key}[${i}]`));
}

function checkCounts(out, v, key, keys) {
  if (!isObject(v)) return out.push(`${key} must be an object`);
  for (const [k, n] of Object.entries(v)) {
    if (!keys.includes(k)) out.push(`${key}.${k} is not allowed`);
    else if (!isCount(n)) out.push(`${key}.${k} must be a whole number from 0 to 1000000`);
  }
}

/** Problems with one record, mirroring improvement/schema/usage-record-1.json. Empty when valid. */
export function validateRecord(record) {
  if (!isObject(record)) return ["record must be an object"];
  const out = [];
  for (const k of Object.keys(record)) {
    if (!REQUIRED.includes(k) && !OPTIONAL.includes(k)) out.push(`${k} is not allowed`);
  }
  for (const k of REQUIRED) if (!(k in record)) out.push(`${k} is required`);
  if ("schema" in record && record.schema !== "usage-record/1") out.push("schema must be usage-record/1");
  for (const k of ["record_id", "install_id"]) {
    if (k in record && !(typeof record[k] === "string" && UUID_RE.test(record[k]))) out.push(`${k} must be a version 4 uuid`);
  }
  if ("client_version" in record && !(typeof record.client_version === "string" && VERSION_RE.test(record.client_version))) out.push("client_version is not a version");
  for (const [k, list] of Object.entries(ENUMS)) {
    if (k in record && !list.includes(record[k])) out.push(`${k} is not an allowed value`);
  }
  if ("tools_used" in record) checkArray(out, record, "tools_used", 30, (x, p) => { if (!isName(x)) out.push(`${p} is not a name`); });
  if ("failed_checks" in record) checkArray(out, record, "failed_checks", 10, (x, p) => { if (!isName(x)) out.push(`${p} is not a name`); });
  if ("faults" in record) {
    checkArray(out, record, "faults", 10, (x, p) => {
      if (!isObject(x)) return out.push(`${p} must be an object`);
      for (const k of Object.keys(x)) if (k !== "tool" && k !== "code") out.push(`${p}.${k} is not allowed`);
      for (const k of ["tool", "code"]) {
        if (!(k in x)) out.push(`${p}.${k} is required`);
        else if (!isName(x[k])) out.push(`${p}.${k} is not a name`);
      }
    });
  }
  if ("corrections" in record) checkCounts(out, record.corrections, "corrections", CORRECTION_KEYS);
  if ("counts" in record) checkCounts(out, record.counts, "counts", COUNT_KEYS);
  if ("missing_capability" in record && typeof record.missing_capability !== "boolean") out.push("missing_capability must be true or false");
  if ("note" in record) {
    const n = record.note;
    if (typeof n !== "string") out.push("note must be text");
    else if ([...n].length < 1 || [...n].length > 160) out.push("note must be 1 to 160 characters");
    else out.push(...notePatternProblems(n).map((p) => `note: ${p}`));
  }
  if ("enhancement" in record) {
    const e = record.enhancement;
    if (!isObject(e) || Object.keys(e).length !== 2 || !("client" in e) || !("ask" in e)) out.push("enhancement must hold only a client and an ask");
    else {
      if (!ENUMS.client.includes(e.client)) out.push("enhancement.client is not an allowed value");
      if (!(typeof e.ask === "string" && e.ask.length <= 64 && ASK_RE.test(e.ask))) out.push("enhancement.ask must be one to six lower-case words joined by underscores");
    }
  }
  if (out.length === 0 && utf8Length(JSON.stringify(record)) > MAX_RECORD_BYTES) out.push("record is larger than 4096 bytes");
  return out;
}

const NOTE_RULES = [
  ["path", /[A-Za-z]:[\\/]|\w[\\/]\w|(^|\s)[\\/]\w/],
  ["file name", /\b\w+\.[A-Za-z]{2,5}\b/],
  ["url or domain", /https?:\/\/|www\.|\b[\w-]+\.(com|org|net|io|dev|gg|app)\b/i],
  ["email", /\S@\S+\.\S/],
  ["handle or mention", /(^|[^\w])@\w|<@/],
  ["long number", /\d{7,}/],
  ["token", /(^|[^A-Za-z0-9])(sk|pk|rk)-|\bgh[pousr]_|github_pat_|\bxox[a-z]-|\bAKIA|\beyJ/],
];

/** Reasons a note must be refused for its shape. Empty when it passes. */
export function notePatternProblems(text) {
  const out = [];
  for (const [why, re] of NOTE_RULES) if (re.test(text)) out.push(`looks like a ${why}`);
  for (const m of text.matchAll(/[A-Za-z0-9_+/=-]{20,}/g)) {
    if (/[A-Za-z]/.test(m[0]) && /\d/.test(m[0])) {
      out.push("looks like a secret");
      break;
    }
  }
  return out;
}

function json(status, body) {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json", "cache-control": "no-store" } });
}

const today = () => new Date().toISOString().slice(0, 10);

async function equalSecret(a, b) {
  const enc = new TextEncoder();
  const [x, y] = await Promise.all([crypto.subtle.digest("SHA-256", enc.encode(a)), crypto.subtle.digest("SHA-256", enc.encode(b))]);
  const xa = new Uint8Array(x);
  const ya = new Uint8Array(y);
  let diff = 0;
  for (let i = 0; i < xa.length; i++) diff |= xa[i] ^ ya[i];
  return diff === 0;
}

async function limited(request, env) {
  if (!env.RATE_LIMITER) return false;
  const key = request.headers.get("cf-connecting-ip") ?? "unknown";
  const { success } = await env.RATE_LIMITER.limit({ key });
  return !success;
}

async function post(request, env) {
  if (await limited(request, env)) return json(429, { error: "rate_limited" });
  if (Number(request.headers.get("content-length") ?? "0") > MAX_BODY_BYTES) return json(413, { error: "too_large" });
  const text = await request.text();
  if (utf8Length(text) > MAX_BODY_BYTES) return json(413, { error: "too_large" });
  let body;
  try {
    body = JSON.parse(text);
  } catch {
    return json(400, { error: "not_json" });
  }
  const records = Array.isArray(body) ? body : [body];
  if (records.length > MAX_BATCH) return json(400, { error: "too_many_records" });

  const day = today();
  const globalCap = Number(env.DAILY_CAP || 20000);
  const installCap = Number(env.INSTALL_DAILY_CAP || 200);
  const row = await env.DB.prepare("SELECT COUNT(*) AS n FROM records WHERE received_day = ?").bind(day).first();
  let total = Number(row?.n ?? 0);
  if (total >= globalCap) return json(503, { error: "daily_cap" });

  const refused = [];
  const installCounts = new Map();
  const statements = [];
  for (let i = 0; i < records.length; i++) {
    const r = records[i];
    const problems = validateRecord(r);
    if (problems.length > 0) {
      refused.push({ index: i, problems });
      continue;
    }
    if (!installCounts.has(r.install_id)) {
      const c = await env.DB.prepare("SELECT COUNT(*) AS n FROM records WHERE install_id = ? AND received_day = ?").bind(r.install_id, day).first();
      installCounts.set(r.install_id, Number(c?.n ?? 0));
    }
    if (installCounts.get(r.install_id) >= installCap) {
      refused.push({ index: i, problems: ["install_daily_cap"] });
      continue;
    }
    if (total >= globalCap) {
      refused.push({ index: i, problems: ["daily_cap"] });
      continue;
    }
    installCounts.set(r.install_id, installCounts.get(r.install_id) + 1);
    total += 1;
    statements.push(env.DB.prepare("INSERT OR IGNORE INTO records (record_id, install_id, received_day, body) VALUES (?, ?, ?, ?)").bind(r.record_id, r.install_id, day, JSON.stringify(r)));
  }
  let accepted = 0;
  if (statements.length > 0) {
    const results = await env.DB.batch(statements);
    for (const res of results) accepted += Number(res?.meta?.changes ?? 0);
  }
  return json(200, { accepted, refused });
}

async function del(request, env, url) {
  const id = url.searchParams.get("install_id") ?? "";
  if (!UUID_RE.test(id)) return json(400, { error: "bad_install_id" });
  if (await limited(request, env)) return json(429, { error: "rate_limited" });
  const res = await env.DB.prepare("DELETE FROM records WHERE install_id = ?").bind(id).run();
  return json(200, { deleted: Number(res?.meta?.changes ?? 0) });
}

async function get(request, env, url) {
  if (!env.READ_SECRET) return json(503, { error: "not_configured" });
  const auth = request.headers.get("authorization") ?? "";
  const given = auth.startsWith("Bearer ") ? auth.slice(7) : "";
  if (!(await equalSecret(given, env.READ_SECRET))) return json(401, { error: "unauthorized" });
  const afterText = url.searchParams.get("after") ?? "0";
  const limitText = url.searchParams.get("limit") ?? "500";
  if (!/^\d{1,15}$/.test(afterText) || !/^\d{1,4}$/.test(limitText)) return json(400, { error: "bad_query" });
  const after = Number(afterText);
  const limit = Number(limitText);
  if (limit < 1 || limit > 1000) return json(400, { error: "bad_query" });
  const { results } = await env.DB.prepare("SELECT seq, received_day, body FROM records WHERE seq > ? ORDER BY seq LIMIT ?").bind(after, limit).all();
  const records = results.map((r) => ({ seq: r.seq, received_day: r.received_day, record: JSON.parse(r.body) }));
  return json(200, { records, next: records.length > 0 ? records[records.length - 1].seq : after });
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname !== "/v1/records") return json(404, { error: "not_found" });
    try {
      if (request.method === "POST") return await post(request, env);
      if (request.method === "DELETE") return await del(request, env, url);
      if (request.method === "GET") return await get(request, env, url);
    } catch {
      return json(500, { error: "server_error" });
    }
    return json(404, { error: "not_found" });
  },

  async scheduled(event, env) {
    const days = Number(env.RETENTION_DAYS || 180);
    const cutoff = new Date(Date.now() - days * 86400000).toISOString().slice(0, 10);
    await env.DB.prepare("DELETE FROM records WHERE received_day < ?").bind(cutoff).run();
  },
};
