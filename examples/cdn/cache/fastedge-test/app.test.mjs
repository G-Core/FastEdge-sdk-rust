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

/** A change without the admin token: answered locally, the origin is not called. */
const refused = (status, message) => ({ finalResponse: response, hookResults }) => {
  assert.equal(response.status, status);
  assert.equal(response.headers["www-authenticate"], "Bearer");
  assert.deepEqual(JSON.parse(response.body), { error: message });
  assert.equal(hookResults.onResponseHeaders, undefined);
};

// One expectation per fixture file: a fixture without one fails the suite.
// Each run gets fresh, empty stores.
const expected = {
  "cache-get": answers({ action: "get", key: "mykey", response: null }),
  "cache-set": answers({ action: "set", key: "mykey", value: "myvalue", ttlMs: 60000, response: true }),
  "cache-incr": answers({ action: "incr", key: "hits", delta: 1, response: 1 }),
  "invalid-action": error("Invalid action 'bogus'. Supported: get, set, delete, exists, incr, expire, purge, purgePrefix"),
  "no-query-params": error("App must be called with query parameters"),
  "admin-disabled": refused(403, "Cache administration is disabled: ADMIN_TOKEN is not set"),
  "admin-unauthorized": refused(401, "Unauthorized"),
  "admin-wrong-token": refused(401, "Unauthorized"),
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

// Errors are written in onResponseBody, after the status has gone out: the origin's status stays.
test("no-query-params: an error keeps the origin's status", async () => {
  assert.equal((await run("no-query-params")).finalResponse.status, 200);
});
