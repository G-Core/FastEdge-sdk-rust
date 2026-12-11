// Runs every fixture in ../fixtures as the debugger would, plus the CDN resource file.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, createResource } from "@gcoredev/fastedge-test/test";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const fixtures = here("../fixtures/");
const cors = (headers) => Object.keys(headers).filter((h) => h.startsWith("access-control-") || h === "vary");

/** The origin's response, with exactly the CORS headers in `headers`. */
const served = (headers) => ({ finalResponse: response }) => {
  assert.equal(response.status, 200);
  assert.equal(response.body, '{"data": "ok"}');
  assert.deepEqual(cors(response.headers).sort(), Object.keys(headers).sort());
  for (const [name, value] of Object.entries(headers)) assert.equal(response.headers[name], value);
};

const allowedApp = {
  "access-control-allow-origin": "https://app.example.com",
  "access-control-expose-headers": "X-Request-Id, X-RateLimit-Remaining",
  vary: "Origin",
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "happy-path": served(allowedApp),
  "disallowed-origin": served({}),
  "no-origin": served({}),
  "wildcard-origins": served({ "access-control-allow-origin": "*" }),
  preflight: ({ finalResponse: response, hookResults }) => {
    assert.equal(response.status, 204);
    assert.equal(response.body, "");
    assert.deepEqual(response.headers, {
      "access-control-allow-origin": "https://app.example.com",
      "access-control-allow-methods": "GET, POST, PUT, DELETE, OPTIONS",
      "access-control-allow-headers": "Content-Type, Authorization, X-Custom-Header",
      "access-control-max-age": "86400",
      "content-length": "0",
      vary: "Origin",
    });
    assert.equal(hookResults.onResponseHeaders, undefined, "the origin is not called");
  },
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    expected[name](await runConfig(fixtures + file, { appType: "proxy-wasm" }));
  });
}

test("resource: an allowed origin gets the CORS headers", async () => {
  const resource = await createResource(here("../.fastedge-debug/fastedge-cdn-resource.test.json"), { stores: false });
  try {
    served(allowedApp)(await resource.request());
  } finally {
    await resource.cleanup();
  }
});
