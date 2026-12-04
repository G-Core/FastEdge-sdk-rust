// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig } from "@gcoredev/fastedge-test/test";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));

/** What each hook leaves behind: -01 removed, -02 replaced, -03 added twice. */
function changed(headers) {
  assert.equal(headers["new-header-01"], undefined);
  assert.equal(headers["new-header-bytes-01"], undefined);
  assert.equal(headers["new-header-02"], "new-value-02");
  assert.equal(headers["new-header-bytes-02"], "new-value-bytes-02");
  assert.deepEqual(headers["new-header-03"], ["value-03", "value-03-a"]);
  assert.deepEqual(headers["new-header-bytes-03"], ["value-bytes-03", "value-bytes-03-a"]);
}

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "happy-path": (result) => {
    const request = result.hookResults.onRequestHeaders;
    const response = result.finalResponse;
    // A 55x status means one of the app's own checks failed.
    assert.equal(response.status, 200);
    assert.equal(response.body, "Hello from the origin\n");
    assert.ok(request.logs.some((log) => log.message.endsWith("-> host: example.com")));
    changed(request.output.request.headers);
    changed(response.headers);
    // Added and replaced in onRequestHeaders, it reaches the response.
    assert.equal(response.headers["new-response-header"], "value-02");
  },
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const result = await runConfig(fixtures + file, { appType: "proxy-wasm" });
    expected[name](result);
  });
}
