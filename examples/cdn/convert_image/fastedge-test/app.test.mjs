// Runs every fixture in ../fixtures as the debugger would, plus the CDN resource file.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, createResource } from "@gcoredev/fastedge-test/test";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const fixtures = here("../fixtures/");
const origin = (file) => readFileSync(`${fixtures}origin/${file}`);
const bytes = (response) => Buffer.from(response.body, response.isBase64 ? "base64" : "utf8");

/** An AVIF file starts with an ISO-BMFF `ftyp` box whose brand is `avif`. */
const isAvif = (response) => bytes(response).subarray(4, 12).toString("latin1") === "ftypavif";

function converted(response) {
  assert.equal(response.status, 200);
  assert.equal(response.headers["content-type"], "image/avif");
  assert.equal(response.headers.vary, "Image-Format");
  assert.ok(isAvif(response), "body is AVIF");
}

const untouched = (file, contentType) => (response) => {
  assert.equal(response.status, 200);
  assert.equal(response.headers["content-type"], contentType);
  assert.deepEqual(bytes(response), origin(file));
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "conversion-scheduled": converted,
  "extension-not-in-list": untouched("frog.gif", "image/gif"),
  "no-extension": untouched("frog", "application/octet-stream"),
  "ua-in-ignore-list": untouched("frog.jpg", "image/jpeg"),
  "formats-not-set": untouched("frog.png", "image/png"),
  "origin-not-found": (response) => {
    assert.equal(response.status, 404);
    assert.notEqual(response.headers["content-type"], "image/avif");
  },
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const result = await runConfig(fixtures + file, { appType: "proxy-wasm" });
    expected[name](result.finalResponse);
  });
}

test("resource: the default request is converted", async () => {
  const resource = await createResource(here("../.fastedge-debug/fastedge-cdn-resource.test.json"), { stores: false });
  try {
    converted((await resource.request()).finalResponse);
  } finally {
    await resource.cleanup();
  }
});
