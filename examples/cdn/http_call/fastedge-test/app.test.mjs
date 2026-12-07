// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
// The app calls httpbin.org; here that call is answered locally, so the tests need no network.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, mockOrigins } from "@gcoredev/fastedge-test/test";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "happy-path": (result) => {
    assert.equal(result.finalResponse.status, 200);
    assert.equal(result.finalResponse.body, "OK"); // the origin's body: the request went on
    const logs = result.hookResults.onRequestHeaders.logs.map((l) => l.message);
    assert.ok(logs.includes("state: 0"));
    assert.ok(logs.some((l) => l.startsWith("Dispatched http call with token id:")));
    assert.ok(logs.some((l) => /^Received http call response with token id: \d+, num_headers: [1-9]/.test(l)));
    assert.ok(logs.includes('Response headers: ["content-type: application/json",":status: 200"]'));
    assert.ok(logs.includes("HTTP call response was received successfully, resuming request."));
  },
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const mocks = mockOrigins();
    try {
      mocks
        .origin("https://httpbin.org")
        .intercept({ path: "/ip" })
        .reply(200, '{"origin":"203.0.113.7"}', { headers: { "content-type": "application/json" } });
      const result = await runConfig(fixtures + file, { appType: "proxy-wasm" });
      expected[name](result);
      mocks.assertAllCalled();
    } finally {
      await mocks.close();
    }
  });
}
