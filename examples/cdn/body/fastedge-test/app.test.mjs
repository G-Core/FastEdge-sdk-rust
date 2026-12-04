// Runs every fixture in ../fixtures as the debugger would, plus the CDN resource file.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, createResource } from "@gcoredev/fastedge-test/test";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const fixtures = here("../fixtures/");

/** What every response gets: a chunked body and the url / content type logged. */
function rewrittenHeaders(response, responseBodyLogs) {
  assert.equal(response.status, 200);
  assert.equal(response.headers["transfer-encoding"], "Chunked");
  assert.equal(response.headers["content-length"], undefined);
  assert.deepEqual(responseBodyLogs.map((l) => l.message), [
    "url=https://example.com/messages",
    "content_type=text/plain",
  ]);
}

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  client: ({ finalResponse: response, hookResults }) => {
    rewrittenHeaders(response, hookResults.onResponseBody.logs);
    assert.equal(hookResults.onRequestBody.output.request.body, "Client's original message body (36 bytes) redacted.\n");
    assert.equal(
      response.body,
      "Original message body (32 bytes) redacted.\nURL: https://example.com/messages\nContent-Type: text/plain\n",
    );
  },
  skip: ({ finalResponse: response, hookResults }) => {
    rewrittenHeaders(response, hookResults.onResponseBody.logs);
    assert.equal(hookResults.onRequestBody.output.request.body, "Hello World, this is a test message");
    assert.equal(response.body, "Hello World, here is your reply");
  },
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    expected[name](await runConfig(fixtures + file, { appType: "proxy-wasm" }));
  });
}

test("resource: the request and the origin's reply are both redacted", async () => {
  const resource = await createResource(here("../.fastedge-debug/fastedge-cdn-resource.test.json"), { stores: false });
  try {
    const result = await resource.request();
    assert.equal(result.hooks.onRequestBody.result.output.request.body, "Client's original message body (36 bytes) redacted.\n");
    assert.match(result.finalResponse.body, /^Original message body \(32 bytes\) redacted\./);
  } finally {
    await resource.cleanup();
  }
});
