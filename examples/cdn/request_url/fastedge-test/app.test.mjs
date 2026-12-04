// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
// The fixtures' origin is the built-in responder, which answers with a JSON echo of the request it got.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig } from "@gcoredev/fastedge-test/test";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));

/** The request-* headers the origin got: the URL parts as the client sent them. */
const original = {
  "request-uri": "https://example.com/original-path?page=1",
  "request-host": "example.com",
  "request-path": "/original-path?page=1",
  "request-query": "page=1",
};

/** What reached the origin, and the request properties after onRequestHeaders. */
function check(result, { requestUrl, properties }) {
  assert.equal(result.finalResponse.status, 200);
  const echo = JSON.parse(result.finalResponse.body);
  assert.equal(echo.requestUrl, requestUrl);
  for (const [name, value] of Object.entries(original)) assert.equal(echo.reqHeaders[name], value, name);
  const output = result.hookResults.onRequestHeaders.output.properties;
  for (const [name, value] of Object.entries(properties)) assert.equal(output[name], value, name);
  assert.equal(output["nginx.log_field1"], "from_wasm nginx.log_field1");
}

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "no-overrides": (result) =>
    check(result, {
      requestUrl: "https://example.com/original-path?page=1",
      properties: {
        "request.url": "https://example.com/original-path?page=1",
        "request.host": "example.com",
        "request.path": "/original-path?page=1",
        "request.query": "page=1",
      },
    }),
  "set-url": (result) =>
    check(result, {
      requestUrl: "https://example.com/new-path?page=2",
      properties: { "request.url": "https://example.com/new-path?page=2" },
    }),
  "set-host-path-query": (result) =>
    check(result, {
      requestUrl: "https://example.com/original-path?page=1",
      properties: {
        "request.host": "other.example.com",
        "request.path": "/new-path",
        "request.query": "page=2&limit=10",
      },
    }),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    expected[name](await runConfig(fixtures + file, { appType: "proxy-wasm" }));
  });
}
