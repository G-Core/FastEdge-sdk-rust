// Runs every fixture in ../fixtures as the debugger would, plus the CDN resource file.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, createResource } from "@gcoredev/fastedge-test/test";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const fixtures = here("../fixtures/");

/** The origin's response keeps its status and body, and gets `cacheControl` (and `vary`, if given). */
const cached = (cacheControl, vary) => ({ finalResponse: response, hookResults }) => {
  assert.equal(response.status, 200);
  assert.equal(response.headers["cache-control"], cacheControl);
  assert.equal(response.headers.vary, vary);
  const contentType = response.headers["content-type"];
  assert.deepEqual(hookResults.onResponseHeaders.logs.map((l) => l.message), [
    `Cache-Control: ${cacheControl} (content-type: ${contentType})`,
  ]);
};

/** The origin's own Cache-Control forbids shared caching: it is kept as it is. */
const kept = (cacheControl) => ({ finalResponse: response, hookResults }) => {
  assert.equal(response.status, 200);
  assert.equal(response.headers["cache-control"], cacheControl);
  assert.deepEqual(hookResults.onResponseHeaders.logs.map((l) => l.message), [`Cache-Control: kept origin value '${cacheControl}'`]);
};

const html = "public, max-age=3600, must-revalidate";
const immutable = "public, max-age=31536000, immutable";
const noCache = "no-cache, no-store, must-revalidate";

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "happy-path": cached(html, "Accept-Encoding"),
  "javascript-asset": cached(immutable),
  "static-asset": cached(immutable),
  "json-api": cached(noCache, "Accept, Authorization"),
  "xml-api": cached(noCache, "Accept, Authorization"),
  "api-max-age-set": cached("private, max-age=120, must-revalidate", "Accept, Authorization"),
  "unknown-content-type": cached("public, max-age=600"),
  "origin-no-store": kept("No-Store"),
  "origin-private": kept("private, max-age=60"),
  "error-status": ({ finalResponse: response, hookResults }) => {
    assert.equal(response.status, 500);
    assert.equal(response.headers["cache-control"], "no-store");
    assert.deepEqual(hookResults.onResponseHeaders.logs, []);
  },
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    expected[name](await runConfig(fixtures + file, { appType: "proxy-wasm" }));
  });
}

test("resource: the origin's HTML gets the HTML cache policy", async () => {
  const resource = await createResource(here("../.fastedge-debug/fastedge-cdn-resource.test.json"), { stores: false });
  try {
    const response = (await resource.request()).finalResponse;
    assert.equal(response.headers["cache-control"], html);
    assert.equal(response.headers.vary, "Accept-Encoding");
  } finally {
    await resource.cleanup();
  }
});
