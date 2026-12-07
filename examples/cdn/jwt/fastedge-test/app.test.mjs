// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig } from "@gcoredev/fastedge-test/test";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));
const logs = (result) => result.hookResults.onRequestHeaders.logs.map((l) => l.message);

/** The app answers itself with `status` and `body`, after logging `log`; the origin is not reached. */
const rejected = (status, body, log) => (result) => {
  assert.equal(result.finalResponse.status, status);
  assert.match(result.finalResponse.body, body);
  assert.ok(logs(result).includes(log), `logs "${log}"`);
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "valid-token": (result) => {
    assert.equal(result.finalResponse.status, 200);
    assert.equal(result.finalResponse.body, "OK"); // the origin's body
    assert.ok(logs(result).includes("Token ok"));
  },
  "expired-token": rejected(403, /^Token expired$/, "Token expired"),
  "invalid-token": rejected(403, /^Could not decode token /, "Token is invalid"),
  "missing-auth-header": rejected(401, /^No Authorization header$/, "No auth header"),
  "not-bearer": rejected(403, /^Token not found$/, "Auth header doesn't contain token"),
  "missing-secret": rejected(500, /^App misconfigured$/, "'secret' param not set"),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const result = await runConfig(fixtures + file, { appType: "proxy-wasm" });
    expected[name](result);
  });
}
