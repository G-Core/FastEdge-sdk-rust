[← Back to examples](../../README.md)

# Properties (CDN)

Extracts and manipulates request properties — URL, path, host, and geo data — using the proxy-wasm ABI. Forwards each extracted value as a response header so downstream clients or logging pipelines can inspect them.

## What it does

On every request, reads the following properties and adds each as a response header:

| Property key | Response header |
|---|---|
| `request.url` | `request-uri` |
| `request.host` | `request-host` |
| `request.path` | `request-path` |
| `request.scheme` | `request-scheme` |
| `request.extension` | `request-extension` |
| `request.query` | `request-query` |
| `request.x_real_ip` | `request-x-real-ip` |
| `request.country` | `request-country` |
| `request.city` | `request-city` |
| `request.asn` | `request-asn` |
| `request.geo.long` | `request-long` |
| `request.geo.lat` | `request-lat` |
| `request.country.name` | `request-country-names` |
| `request.region` | `request-country-region` |
| `request.continent` | `request-continent` |

If any property is missing the handler sends a 55x error response and stops — each property has a unique status code to identify exactly which lookup failed. `request.extension` is the exception: because a URL path often has no file extension, a missing value defaults to an empty string instead of triggering an error.

## Query-param overrides

After extracting all properties, the handler checks for override query parameters and rewrites the corresponding upstream request property if present:

| Query param | Overwrites |
|---|---|
| `?url=<value>` | `request.url` |
| `?host=<value>` | `request.host` |
| `?path=<value>` | `request.path` |

## Where the request goes

The app runs in `onRequestHeaders` before the CDN cache (the default stage). There, writing a `request.url` with a host (`?url=`) or `request.host` (`?host=`):
- uses the url's scheme, or `http` for a bare host; `?path=` still applies to the new address;
- sends the request straight to the new address with the client's `Host` header, so the origin must accept that `Host`. The CDN cache layer, the shield and the app's later hooks (`onRequestBody`, `onResponseHeaders`, `onResponseBody`) are skipped.
- is ignored if the url has no host, or if the new host does not resolve or resolves to a private address; the request then goes to the configured origin.

To reroute and keep the later hooks, run the app's request-headers hook after the cache instead (`on_request_headers_after_cache` in the CDN rule's FastEdge options): the request is then rerouted with the CDN's origin `Host` setting, over `https`.

## nginx log field

Sets `nginx.log_field1` to `"from_wasm nginx.log_field1"` on every request, demonstrating how to write custom values into the CDN access log.

## Build

```sh
cargo build --release
# Output: target/wasm32-wasip1/release/properties.wasm
```

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture
```

- `fixtures/*.test.json` are the scenarios. The URL gives the `request.*` properties and the `client` preset gives the geo ones; `force-server-properties` sets the geo properties explicitly instead. `fixtures/origin/` stands in for your origin; the override fixtures reroute to httpbin.org, which echoes the request it got (this needs internet access). Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
