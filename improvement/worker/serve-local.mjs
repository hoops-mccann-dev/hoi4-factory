// Local server for the end-to-end test: wraps the Worker with the node:sqlite D1 stand-in.
// Usage: READ_SECRET=... node serve-local.mjs [port] [db-file]
import http from "node:http";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { makeD1 } from "./d1-shim.mjs";
import worker from "./worker.mjs";

const port = Number(process.argv[2] || 8787);
const dbPath = process.argv[3] || ":memory:";
const db = makeD1(dbPath);
db.exec(readFileSync(fileURLToPath(new URL("./schema.sql", import.meta.url)), "utf8"));
const env = {
  DB: db,
  READ_SECRET: process.env.READ_SECRET,
  DAILY_CAP: process.env.DAILY_CAP,
  INSTALL_DAILY_CAP: process.env.INSTALL_DAILY_CAP,
};

http
  .createServer(async (req, res) => {
    const chunks = [];
    for await (const c of req) chunks.push(c);
    const body = Buffer.concat(chunks);
    const headers = new Headers();
    for (const [k, v] of Object.entries(req.headers)) if (typeof v === "string") headers.set(k, v);
    headers.set("cf-connecting-ip", "127.0.0.1");
    const init = { method: req.method, headers };
    if (body.length > 0 && req.method !== "GET" && req.method !== "HEAD") init.body = body;
    const out = await worker.fetch(new Request(`http://localhost:${port}${req.url}`, init), env, { waitUntil() {} });
    res.writeHead(out.status, { "content-type": out.headers.get("content-type") || "application/json" });
    res.end(Buffer.from(await out.arrayBuffer()));
  })
  .listen(port, "127.0.0.1", () => console.log(`improvement worker on http://127.0.0.1:${port}`));
