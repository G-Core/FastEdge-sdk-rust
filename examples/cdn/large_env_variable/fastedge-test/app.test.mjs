// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig } from "@gcoredev/fastedge-test/test";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));

/** The built-in origin echoes the request it got: the app's x-config-size header is in it. */
const configSize = (size) => (result) => {
  assert.equal(result.finalResponse.status, 200);
  const echoed = JSON.parse(result.finalResponse.body);
  assert.equal(echoed.reqHeaders["x-config-size"], String(size));
  const logs = result.hookResults.onRequestHeaders.logs.map((l) => l.message);
  assert.ok(logs.includes(`LARGE_CONFIG size: ${size} bytes`));
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "happy-path": configSize(109), // the length of LARGE_CONFIG in fixtures/.env
  "missing-config": configSize(0),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const result = await runConfig(fixtures + file, { appType: "proxy-wasm" });
    expected[name](result);
  });
}
