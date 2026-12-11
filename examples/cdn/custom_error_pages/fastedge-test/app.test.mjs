// Runs every fixture in ../fixtures as the debugger would, plus the CDN resource file.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, createResource } from "@gcoredev/fastedge-test/test";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const fixtures = here("../fixtures/");
/** The embedded image as the page carries it: Handlebars escapes the base64 padding `=` as `&#x3D;`. */
const image = (file) =>
  `data:image/jpeg;base64,${readFileSync(here(`../public/images/${file}`)).toString("base64")}`.replaceAll("=", "&#x3D;");

/** The origin's error is replaced by the rendered page: title, description and image. */
const errorPage = (status, title, description, imageFile) => (response) => {
  assert.equal(response.status, status);
  assert.equal(response.headers["content-type"], "text/html");
  assert.equal(response.headers["transfer-encoding"], "Chunked");
  assert.equal(response.headers["content-length"], undefined);
  assert.match(response.body, /^<html/);
  assert.ok(response.body.includes(`${status}\n      -\n      ${title}`), "title");
  assert.ok(response.body.includes(description), "description");
  if (imageFile) {
    assert.ok(response.body.includes(`<img src='${image(imageFile)}'`), `image ${imageFile}`);
  } else {
    assert.ok(!response.body.includes("<img"), "no image");
    assert.match(response.body, new RegExp(`<h1[^>]*>\\s*${status}\\s*</h1>`));
  }
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "200-passthrough": (response) => {
    assert.equal(response.status, 200);
    assert.equal(response.headers["content-type"], "text/plain");
    assert.equal(response.body, "Hello from the origin\n");
  },
  "400-bad-request": errorPage(400, "Bad Request", "The server could not understand your request.", "400.jpg"),
  "404-not-found": errorPage(404, "Oops! Page Not Found", "doesn’t exist or has been moved.", "404.jpg"),
  "418-fallback": errorPage(418, "Unexpected Client Error", "The server responded with a 418 error.", "4xx.jpg"),
  "500-internal-server-error": errorPage(500, "Internal Server Error", "An unexpected condition was encountered.", null),
  "502-bad-gateway": errorPage(
    502,
    "Bad Gateway",
    "The server received an invalid response from the upstream server.",
    "502.jpg",
  ),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    const result = await runConfig(fixtures + file, { appType: "proxy-wasm" });
    expected[name](result.finalResponse);
  });
}

test("resource: the origin's 404 becomes the 404 page", async () => {
  const resource = await createResource(here("../.fastedge-debug/fastedge-cdn-resource.test.json"), { stores: false });
  try {
    expected["404-not-found"]((await resource.request()).finalResponse);
  } finally {
    await resource.cleanup();
  }
});
