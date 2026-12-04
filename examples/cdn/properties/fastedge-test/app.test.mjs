// Runs every fixture in ../fixtures as the debugger would.
// `npm test` builds the app first (see package.json).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runConfig, assertLog } from "@gcoredev/fastedge-test/test";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const fixtures = here("../fixtures/");
const origin = (file) => readFileSync(`${fixtures}origin/${file}`, "utf8");

/** The values the `de` client preset gives. */
const germany = {
  "request-x-real-ip": "192.0.2.10",
  "request-country": "DE",
  "request-city": "Frankfurt am Main",
  "request-asn": "62240",
  "request-long": "8.59520",
  "request-lat": "50.09710",
  "request-country-names": "Germany",
  "request-country-region": "HE",
  "request-continent": "EU",
};

/** Every property header the app adds, and the page the origin served. */
const reported = (url, geo, page) => (result) => {
  const response = result.finalResponse;
  const { host, pathname, search } = new URL(url);
  assert.equal(response.status, 200);
  assert.equal(response.body, origin(page));
  assert.deepEqual(
    Object.fromEntries(Object.entries(response.headers).filter(([name]) => name.startsWith("request-"))),
    {
      "request-uri": url,
      "request-host": host,
      "request-path": pathname + search,
      "request-scheme": "https",
      "request-extension": "txt",
      "request-query": search.slice(1),
      ...geo,
    },
  );
  const hook = result.hookResults.onRequestHeaders;
  assertLog(hook, `query=${search.slice(1)}`);
  assert.equal(hook.output.properties["nginx.log_field1"], "from_wasm nginx.log_field1");
};

// One expectation per fixture file: a fixture without one fails the suite.
const expected = {
  "happy-path": reported("https://example.com/test.txt?test=value", germany, "test.txt"),
  "force-server-properties": reported(
    "https://example.com/test.txt?another=value",
    {
      "request-x-real-ip": "203.0.113.1",
      "request-country": "LU",
      "request-city": "Luxembourg",
      "request-asn": "12345",
      "request-long": "6.1319",
      "request-lat": "49.6116",
      "request-country-names": "Luxembourg",
      "request-country-region": "LU",
      "request-continent": "EU",
    },
    "test.txt",
  ),
  // Only the request.url write reroutes: the origin serves rewritten.txt, not ignored.txt.
  "url-override": (result) => {
    const url =
      "https://example.com/test.txt?url=https://example.com/rewritten.txt&path=/ignored.txt&host=other.example.com";
    reported(url, germany, "rewritten.txt")(result);
    const hook = result.hookResults.onRequestHeaders;
    assertLog(hook, "change url to: https://example.com/rewritten.txt");
    assertLog(hook, "change host to: other.example.com");
    assertLog(hook, "change path to: /ignored.txt");
  },
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    expected[name](await runConfig(fixtures + file, { appType: "proxy-wasm" }));
  });
}
