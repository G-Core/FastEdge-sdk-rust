[← Back to examples](../../README.md)

# Geo Redirect (CDN)

Routes CDN requests to country-specific origins based on the geoIP country code using the proxy-wasm ABI.

## Configuration

- Environment variable: `DEFAULT` — fallback origin URL
- Environment variable: `<COUNTRY_CODE>` — optional per-country origin URLs (e.g. `US`, `DE`, `GB`)

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture
```

- `fixtures/*.test.json` are the scenarios; `client` sets the visitor's country and `fixtures/.env` sets the origins. The tests check the rewritten `request.url`; the response comes from a stand-in origin declared in each fixture. Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
