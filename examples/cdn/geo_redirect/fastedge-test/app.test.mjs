// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig } from "@gcoredev/fastedge-test/test";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));
/** The app logs the new origin and rewrites request.url to it; the request passes on. */
const routedTo = (url) => (result) => {
  const hook = result.hookResults.onRequestHeaders;
  assert.equal(result.finalResponse.status, 200);
  assert.ok(hook.logs.some((log) => log.message === `Redirecting to: ${url}`), "logs the new origin");
  assert.equal(hook.output.properties["request.url"], url);
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  default: routedTo("https://default-origin.example.com/test"),
  germany: routedTo("https://de-origin.example.com/test"),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const result = await runConfig(fixtures + file, { appType: "proxy-wasm" });
    expected[name](result);
  });
}
