// A local stand-in for the D1 subset the Worker uses (prepare, bind, run, all, first, batch).
// It is for local tests only and is never deployed. Backed by node:sqlite.
import { DatabaseSync } from "node:sqlite";

export function makeD1(path = ":memory:") {
  const db = new DatabaseSync(path);
  const meta = (r) => ({ changes: Number(r.changes ?? 0), last_row_id: Number(r.lastInsertRowid ?? 0) });
  function prepare(sql) {
    let params = [];
    const stmt = {
      bind(...p) {
        params = p;
        return stmt;
      },
      async run() {
        return { success: true, meta: meta(db.prepare(sql).run(...params)) };
      },
      async all() {
        return { success: true, results: db.prepare(sql).all(...params).map((r) => ({ ...r })), meta: {} };
      },
      async first() {
        const r = db.prepare(sql).get(...params);
        return r === undefined ? null : { ...r };
      },
      _exec() {
        return db.prepare(sql).run(...params);
      },
    };
    return stmt;
  }
  return {
    prepare,
    async batch(statements) {
      db.exec("BEGIN");
      try {
        const out = statements.map((s) => ({ success: true, meta: meta(s._exec()) }));
        db.exec("COMMIT");
        return out;
      } catch (e) {
        db.exec("ROLLBACK");
        throw e;
      }
    },
    exec: (sql) => db.exec(sql),
    close: () => db.close(),
  };
}
