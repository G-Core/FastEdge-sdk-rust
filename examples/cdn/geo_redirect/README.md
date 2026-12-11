[← Back to examples](../../README.md)

# Geo Redirect (CDN)

Routes CDN requests to country-specific origins based on the geoIP country code using the proxy-wasm ABI.

## Configuration

- Environment variable: `DEFAULT` — fallback origin URL
- Environment variable: `<COUNTRY_CODE>` — optional per-country origin URLs (e.g. `US`, `DE`, `GB`)

## Where the request goes

The app runs in `onRequestHeaders` before the CDN cache (the default stage). There, writing a `request.url` with a host:
- sends the request straight to the new address with the client's `Host` header, so the origin must accept that `Host`. The CDN cache layer, the shield and the app's later hooks (`onRequestBody`, `onResponseHeaders`, `onResponseBody`) are skipped.
- is ignored if the new host does not resolve or resolves to a private address; the request then goes to the configured origin.

To reroute and keep the later hooks, run the app's request-headers hook after the cache instead (`on_request_headers_after_cache` in the CDN rule's FastEdge options): the request is then rerouted with the CDN's origin `Host` setting, over `https`.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture
```

- `fixtures/*.test.json` are the scenarios; `client` sets the visitor's country and `fixtures/.env` sets the origins. The origins are httpbin.org pages, which echo the request they got, so the tests check where it landed (this needs internet access). Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
