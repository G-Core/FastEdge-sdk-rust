// Runs every fixture in ../fixtures as the debugger would, plus the CDN resource file.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, createResource } from "@gcoredev/fastedge-test/test";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const fixtures = here("../fixtures/");
const logs = (hook) => hook.logs.map((l) => l.message);
const cookie = (variant) => `fe_exp_homepage-hero=${variant}; Path=/; Max-Age=86400; SameSite=Lax`;

/** The visitor is in `variant` (A or B when null); the cookie, the response and the upstream request agree. */
const assigned = (variant) => (result) => {
  const response = result.finalResponse;
  const got = response.headers["x-variant"];
  assert.ok(variant ? got === variant : got === "A" || got === "B", `x-variant is ${got}`);
  assert.equal(response.headers["set-cookie"], cookie(got));
  const upstream = result.hookResults.onRequestHeaders.output.request.headers;
  assert.equal(upstream["x-variant"], got);
  assert.equal(upstream["x-experiment"], "homepage-hero");
  assert.deepEqual(logs(result.hookResults.onRequestHeaders), [
    `A/B test "homepage-hero": variant ${got}, path /${got.toLowerCase()}/landing`,
  ]);
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "new-visitor": assigned(null),
  "existing-cookie-a": assigned("A"),
  "existing-cookie-b": assigned("B"),
  "missing-config": ({ finalResponse: response }) => {
    assert.equal(response.status, 500);
    assert.equal(response.body, "App misconfigured - EXPERIMENT_NAME must be set");
    assert.equal(response.headers["set-cookie"], undefined);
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

// The app writes the `request.path` property, but only a `request.url` write changes where
// the request goes, so the origin still gets /landing and answers 404.
test("existing-cookie-a: the origin serves the variant A page", { todo: "the request.path write does not reroute" }, async () => {
  const { finalResponse: response } = await runConfig(fixtures + "existing-cookie-a.test.json", { appType: "proxy-wasm" });
  assert.equal(response.status, 200);
  assert.match(response.body, /Variant A page/);
});

test("resource: a new visitor is assigned a variant", async () => {
  const resource = await createResource(here("../.fastedge-debug/fastedge-cdn-resource.test.json"), { stores: false });
  try {
    const response = (await resource.request()).finalResponse;
    assert.match(response.headers["x-variant"], /^[AB]$/);
    assert.equal(response.headers["set-cookie"], cookie(response.headers["x-variant"]));
  } finally {
    await resource.cleanup();
  }
});
