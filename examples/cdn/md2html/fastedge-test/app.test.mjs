// Runs every fixture in ../fixtures as the debugger would, plus the CDN resource file.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, createResource, assertLog, assertNoLog } from "@gcoredev/fastedge-test/test";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const fixtures = here("../fixtures/");
const origin = (file) => readFileSync(`${fixtures}origin/repo/main/${file}`, "utf8");

const html =
  "<!DOCTYPE html><html><body><h1>Hello World</h1>\n" +
  "<p>This is a <strong>markdown</strong> document.</p>\n" +
  "<ul>\n<li>Item 1</li>\n<li>Item 2</li>\n</ul>\n" +
  "</body></html>";

/** `responseBody` is the onResponseBody hook result. */
function converted(response, responseBody) {
  assert.equal(response.status, 200);
  assert.equal(response.headers["content-type"], "text/html");
  assert.equal(response.headers["content-length"], undefined);
  assert.equal(response.body, html);
  assertLog(responseBody, "Converted");
}

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "convert-to-html": (result) => {
    converted(result.finalResponse, result.hookResults.onResponseBody);
    const request = result.hookResults.onRequestHeaders;
    assertLog(request, "URL modified: /readme.md -> /repo/main/readme.md");
    assert.equal(request.output.request.headers["accept-encoding"], undefined);
  },
  "html-passthrough": ({ finalResponse: response, hookResults }) => {
    assert.equal(response.status, 200);
    assert.equal(response.headers["content-type"], "text/html; charset=utf-8");
    assert.equal(response.body, origin("page.html"));
    assertLog(hookResults.onResponseHeaders, "On response headers");
    assertNoLog(hookResults.onResponseHeaders, "converting to HTML");
    assertNoLog(hookResults.onResponseBody, "Converted");
  },
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    expected[name](await runConfig(fixtures + file, { appType: "proxy-wasm" }));
  });
}

test("resource: the default request is converted", async () => {
  const resource = await createResource(here("../.fastedge-debug/fastedge-cdn-resource.test.json"), { stores: false });
  try {
    const result = await resource.request();
    converted(result.finalResponse, result.hooks.onResponseBody.result);
  } finally {
    await resource.cleanup();
  }
});
