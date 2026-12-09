// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
// The fixtures' origin is the built-in responder, which answers with a JSON echo of the request it got.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, assertLog } from "@gcoredev/fastedge-test/test";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "happy-path": (result) => {
    assert.equal(result.finalResponse.status, 200);
    const { reqHeaders } = JSON.parse(result.finalResponse.body);
    assert.equal(reqHeaders["x-env-username"], "cdn-test-user");
    assert.equal(reqHeaders["x-env-password"], "cdn-test-secret");
    const hook = result.hookResults.onRequestHeaders;
    assertLog(hook, "USERNAME: cdn-test-user");
    assertLog(hook, "PASSWORD: set (15 bytes)"); // the value itself is never logged
  },
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    expected[name](await runConfig(fixtures + file, { appType: "proxy-wasm" }));
  });
}
