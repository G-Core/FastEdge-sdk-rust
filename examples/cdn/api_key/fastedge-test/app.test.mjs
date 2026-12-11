// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig } from "@gcoredev/fastedge-test/test";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));
const logs = (result) => result.hookResults.onRequestHeaders.logs.map((l) => l.message);

const rejected = (status, body, headers = {}) => ({ finalResponse: response }) => {
  assert.equal(response.status, status);
  assert.equal(response.body, body);
  for (const [name, value] of Object.entries(headers)) assert.equal(response.headers[name], value);
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "happy-path": (result) => {
    assert.equal(result.finalResponse.status, 200);
    // The built-in origin echoes the request it received: the key is not forwarded. (On the edge
    // the origin gets an empty x-api-key header; the debugger drops it.)
    const echo = JSON.parse(result.finalResponse.body);
    assert.equal(echo.requestUrl, "https://api.example.com/v1/items");
    assert.equal(echo.reqHeaders["x-api-key"], undefined);
    assert.ok(logs(result).includes("API key validated successfully"));
  },
  "invalid-key": (result) => {
    rejected(403, "Invalid API key")(result);
    assert.ok(logs(result).includes("API key validation failed"));
  },
  "missing-header": rejected(401, "Missing X-API-Key header", { "www-authenticate": "API-Key" }),
  "missing-secret": rejected(500, "App misconfigured"),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    expected[name](await runConfig(fixtures + file, { appType: "proxy-wasm" }));
  });
}
