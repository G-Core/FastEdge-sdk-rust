// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig } from "@gcoredev/fastedge-test/test";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));
const logs = (result) => Object.values(result.hookResults).flatMap((hook) => hook.logs.map((log) => log.message));

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "happy-path": (result) => {
    const response = result.finalResponse;
    assert.equal(response.status, 200);
    assert.equal(response.headers["x-powered-by"], "FastEdge");
    assert.equal(response.body, "<html><body>Hello World</body></html>");
    assert.deepEqual(logs(result), [
      "Hello from on_http_request_headers",
      "Hello from on_http_request_body",
      "Hello from on_http_response_headers",
      "Hello from on_http_response_body",
    ]);
  },
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const result = await runConfig(fixtures + file, { appType: "proxy-wasm" });
    expected[name](result);
  });
}
