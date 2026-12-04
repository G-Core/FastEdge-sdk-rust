// Runs every fixture in ../fixtures as the debugger would, plus the CDN resource file.
// `npm test` builds the app first (see package.json).
// KV stores are seeded from ../fixtures/stores/ (this example's own, not the repository's).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, createResource, createStores } from "@gcoredev/fastedge-test/test";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const fixtures = here("../fixtures/");
const stores = () => createStores({ fixtures: here("..") });

/** The app replaces the origin's body with `json`. */
const answers = (json, log) => (response, logs) => {
  assert.equal(response.headers["content-type"], "application/json");
  assert.deepEqual(JSON.parse(response.body), json);
  if (log) assert.ok(logs.includes(log), `logs "${log}"`);
  // The app also sets response.status to 500 on an error, but in onResponseBody that write is
  // ignored (as on the edge), so the status is not asserted.
};

const found = answers({ store: "mystore", action: "get", key: "mykey", response: "myvalue" });

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "kv-get": found,
  "missing-store-param": answers({ error: "Missing required param 'store'" }, "Missing required param 'store'"),
  "no-query-params": answers(
    { error: "App must be called with query parameters" },
    "App must be called with query parameters",
  ),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const s = await stores();
    try {
      const result = await runConfig(fixtures + file, { appType: "proxy-wasm", stores: s });
      expected[name](result.finalResponse, result.hookResults.onResponseBody.logs.map((l) => l.message));
    } finally {
      await s.close();
    }
  });
}

test("resource: the default request reads mykey", async () => {
  const s = await stores();
  const resource = await createResource(here("../.fastedge-debug/fastedge-cdn-resource.test.json"), { stores: s });
  try {
    found((await resource.request()).finalResponse);
  } finally {
    await resource.cleanup();
    await s.close();
  }
});
