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

/** Every property header the app adds, and the page the origin served (page) or a check of the response. */
const reported = (url, geo, page) => (result) => {
  const response = result.finalResponse;
  const { host, pathname, search } = new URL(url);
  assert.equal(response.status, 200);
  if (typeof page === "function") page(response);
  else assert.equal(response.body, origin(page));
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

const overridden = (url, scheme, logs) => (result) => {
  reported(url, germany, (response) => {
    const echo = new URL(JSON.parse(response.body).url);
    assert.equal(echo.protocol, scheme);
    assert.equal(echo.pathname, "/anything/rewritten.txt");
    assert.equal(JSON.parse(response.body).headers.Host, "example.com");
  })(result);
  assert.deepEqual(Object.keys(result.hookResults), ["onRequestHeaders"]);
  for (const log of logs) assertLog(result.hookResults.onRequestHeaders, log);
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
  // A url or host write sends the request straight to the new address (httpbin.org, which echoes
  // what it got) with the client's Host. The headers added in onRequestHeaders still reach the client.
  "url-override": overridden(
    "https://example.com/test.txt?url=https://httpbin.org/anything/rewritten.txt",
    "https:",
    ["change url to: https://httpbin.org/anything/rewritten.txt"],
  ),
  // A bare host goes over http; the path write applies too, and the query is kept.
  "host-override": overridden(
    "https://example.com/test.txt?host=httpbin.org&path=/anything/rewritten.txt",
    "http:",
    ["change host to: httpbin.org", "change path to: /anything/rewritten.txt"],
  ),
};

for (const file of readdirSync(fixtures).filter((f) => f.endsWith(".test.json"))) {
  const name = file.slice(0, -".test.json".length);
  test(`fixture ${name}`, async () => {
    assert.ok(expected[name], `no expectation for fixtures/${file}`);
    expected[name](await runConfig(fixtures + file, { appType: "proxy-wasm" }));
  });
}
