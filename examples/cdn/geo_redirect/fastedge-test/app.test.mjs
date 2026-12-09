// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig } from "@gcoredev/fastedge-test/test";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));
/**
 * The app logs the new origin and writes it to request.url. The request goes straight there
 * (httpbin.org echoes what it got) with the client's Host, and the later hooks do not run.
 */
const routedTo = (url) => (result) => {
  const hook = result.hookResults.onRequestHeaders;
  assert.equal(result.finalResponse.status, 200);
  assert.ok(hook.logs.some((log) => log.message === `Redirecting to: ${url}`), "logs the new origin");
  const echo = JSON.parse(result.finalResponse.body);
  const { protocol, pathname } = new URL(url);
  assert.equal(new URL(echo.url).protocol, protocol);
  assert.equal(new URL(echo.url).pathname, pathname);
  assert.equal(echo.headers.Host, "example.com");
  assert.deepEqual(Object.keys(result.hookResults), ["onRequestHeaders"]);
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  default: routedTo("https://httpbin.org/anything/default/test"),
  germany: routedTo("https://httpbin.org/anything/germany/test"),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const result = await runConfig(fixtures + file, { appType: "proxy-wasm" });
    expected[name](result);
  });
}
