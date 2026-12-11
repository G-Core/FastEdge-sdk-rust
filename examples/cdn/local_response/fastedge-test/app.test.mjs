// Runs every fixture in ../fixtures as the debugger would, plus the CDN resource file.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, createResource } from "@gcoredev/fastedge-test/test";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const fixtures = here("../fixtures/");

/** The app's own response from `hook`, whatever the origin had. */
const localResponse = (status, hook) => (response) => {
  assert.equal(response.status, status);
  assert.equal(response.headers["powered-by"], "proxy-wasm");
  assert.equal(response.headers.key, "Value");
  assert.equal(response.body, `${hook} response from proxywasm local response example`);
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "request-headers": localResponse(251, "on_http_request_headers"),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const result = await runConfig(fixtures + file, { appType: "proxy-wasm" });
    expected[name](result.finalResponse);
  });
}

// The resource puts the app on a different hook per path, so every hook's response shows.
const perHook = [
  ["/", {}, localResponse(251, "on_http_request_headers")],
  ["/request-body", { method: "POST", body: "hello" }, localResponse(253, "on_http_request_body")],
  ["/response-headers", {}, localResponse(252, "on_http_response_headers")],
  ["/response-body", {}, localResponse(254, "on_http_response_body")],
];

for (const [path, request, check] of perHook) {
  test(`resource: ${path}`, async () => {
    const resource = await createResource(here("../.fastedge-debug/fastedge-cdn-resource.test.json"), { stores: false });
    try {
      check((await resource.request({ url: `https://example.com${path}`, ...request })).finalResponse);
    } finally {
      await resource.cleanup();
    }
  });
}
