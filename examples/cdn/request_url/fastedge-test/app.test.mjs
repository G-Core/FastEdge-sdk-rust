// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
// no-overrides reaches the built-in responder, which answers with a JSON echo of the request it got.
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

/**
 * A url or host write sends the request straight to the new address (httpbin.org, which echoes what
 * it got) with the client's Host, and the later hooks do not run.
 */
const rerouted = (scheme, path) => (result) => {
  assert.equal(result.finalResponse.status, 200);
  const echo = JSON.parse(result.finalResponse.body);
  const got = new URL(echo.url);
  assert.equal(got.protocol, scheme);
  assert.equal(got.pathname + got.search, path);
  assert.equal(echo.headers.Host, "example.com");
  for (const [name, value] of Object.entries(original)) assert.equal(echo.headers[name.replace(/(^|-)\w/g, (c) => c.toUpperCase())], value, name);
  assert.deepEqual(Object.keys(result.hookResults), ["onRequestHeaders"]);
  assert.equal(result.hookResults.onRequestHeaders.output.properties["nginx.log_field1"], "from_wasm nginx.log_field1");
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "no-overrides": (result) => {
    assert.equal(result.finalResponse.status, 200);
    const echo = JSON.parse(result.finalResponse.body);
    assert.equal(echo.requestUrl, "https://example.com/original-path?page=1");
    for (const [name, value] of Object.entries(original)) assert.equal(echo.reqHeaders[name], value, name);
    assert.equal(result.hookResults.onRequestHeaders.output.properties["nginx.log_field1"], "from_wasm nginx.log_field1");
  },
  // The url's scheme, path and query are used.
  "set-url": rerouted("https:", "/anything/new-path?page=2"),
  // A bare host goes over http; the path and query writes apply too.
  "set-host-path-query": rerouted("http:", "/anything/new-path?page=2&limit=10"),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    expected[name](await runConfig(fixtures + file, { appType: "proxy-wasm" }));
  });
}
