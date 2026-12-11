// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig } from "@gcoredev/fastedge-test/test";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));
/** The app answers by itself: the status and body are its own, not the origin's. */
const answers = (status, body) => ({ finalResponse: response }) => {
  assert.equal(response.status, status);
  assert.equal(response.body, body);
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "allowed-country": answers(200, "Hello from the origin\n"),
  "blocked-country": answers(403, "Request blacklisted"),
  "missing-config": answers(500, "App misconfigured"),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const result = await runConfig(fixtures + file, { appType: "proxy-wasm" });
    expected[name](result);
  });
}
