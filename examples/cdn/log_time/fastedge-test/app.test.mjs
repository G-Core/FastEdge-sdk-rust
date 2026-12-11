// Runs every fixture in ../fixtures as the debugger would, plus the CDN resource file.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, createResource } from "@gcoredev/fastedge-test/test";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const fixtures = here("../fixtures/");

/** Each hook logs, at info level, the hours since the UNIX epoch. */
function logsHour(hookResult, hook) {
  const hour = Math.floor(Date.now() / 3_600_000);
  const line = hookResult.logs.find((l) => l.message.startsWith(`${hook}: `));
  assert.ok(line, `${hook} logs`);
  assert.equal(line.level, 2); // info
  assert.ok(Math.abs(Number(line.message.slice(hook.length + 2)) - hour) <= 1, line.message);
}

function logged(response, hookResult) {
  assert.equal(response.status, 200);
  assert.equal(response.body, "OK"); // the origin's response passes through
  logsHour(hookResult("onRequestHeaders"), "on_http_request_headers");
  logsHour(hookResult("onResponseHeaders"), "on_http_response_headers");
}

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "happy-path": (result) => logged(result.finalResponse, (hook) => result.hookResults[hook]),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const result = await runConfig(fixtures + file, { appType: "proxy-wasm" });
    expected[name](result);
  });
}

test("resource: both header hooks log the hour", async () => {
  const resource = await createResource(here("../.fastedge-debug/fastedge-cdn-resource.test.json"), { stores: false });
  try {
    const result = await resource.request();
    logged(result.finalResponse, (hook) => result.hooks[hook].result);
  } finally {
    await resource.cleanup();
  }
});
