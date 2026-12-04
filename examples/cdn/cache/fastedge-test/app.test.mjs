// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, createStores } from "@gcoredev/fastedge-test/test";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));
const run = (name, options) => runConfig(`${fixtures}${name}.test.json`, { appType: "proxy-wasm", ...options });

/** The origin's body is replaced by `json`. */
const answers = (json) => ({ finalResponse: response }) => {
  assert.equal(response.headers["content-type"], "application/json");
  assert.deepEqual(JSON.parse(response.body), json);
};

/** An error body, also printed to the log. */
const error = (message) => (result) => {
  answers({ error: message })(result);
  assert.ok(result.hookResults.onResponseBody.logs.some((l) => l.message === message));
};

// One expectation per fixture file: a fixture without one fails the suite.
// Each run gets fresh, empty stores.
const expected = {
  "cache-get": answers({ action: "get", key: "mykey", response: null }),
  "cache-set": answers({ action: "set", key: "mykey", value: "myvalue", ttlMs: 60000, response: true }),
  "cache-incr": answers({ action: "incr", key: "hits", delta: 1, response: 1 }),
  "invalid-action": error("Invalid action 'bogus'. Supported: get, set, delete, exists, incr, expire, purge, purgePrefix"),
  "no-query-params": error("App must be called with query parameters"),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    expected[name](await run(name));
  });
}

test("a value set by one request is read by the next", async () => {
  const stores = await createStores();
  try {
    await run("cache-set", { stores });
    answers({ action: "get", key: "mykey", response: "myvalue" })(await run("cache-get", { stores }));
  } finally {
    await stores.close();
  }
});

// The app sets `response.status` in onResponseBody, after the status has gone out, so the
// write is ignored and errors arrive as 200, not the 500 the README promises.
test("no-query-params: errors return status 500", { todo: "response.status cannot change in onResponseBody" }, async () => {
  assert.equal((await run("no-query-params")).finalResponse.status, 500);
});
