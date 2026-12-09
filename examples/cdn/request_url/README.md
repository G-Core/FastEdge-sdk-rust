[← Back to examples](../../README.md)

# Request URL (CDN)

A CDN proxy-wasm filter that rewrites outbound request properties — URL, host, path, and query string — based on incoming request headers.

## What it does

On each incoming HTTP request the filter reads the following special headers and, if present, overwrites the corresponding request property before the request is forwarded to the origin:

| Header | Property overwritten |
|--------|----------------------|
| `set-url` | `request.url` — full request URL |
| `set-host` | `request.host` — host name |
| `set-path` | `request.path` — URL path |
| `set-query` | `request.query` — query string |

It also writes a custom Nginx log field `nginx.log_field1` on every request.

## Use cases

- Rewrite the upstream URL at the edge without changing client-visible headers.
- Override the request host for multi-tenant routing.
- Strip or replace the path / query string before hitting the origin.

## Build

```bash
cargo build --target wasm32-wasip1 --release
```

## Example

Forward a request but override the path and query string:

```http
GET /original-path HTTP/1.1
Host: example.com
set-path: /new-path
set-query: page=2&limit=10
```

The filter rewrites `request.path` to `/new-path` and `request.query` to `page=2&limit=10` before the request reaches the origin.

## Where the request goes

The app runs in `onRequestHeaders` before the CDN cache (the default stage). There, writing a `request.url` with a host (`set-url`) or `request.host` (`set-host`):
- uses the url's scheme, or `http` for a bare host; `set-path` and `set-query` still apply to the new address;
- sends the request straight to the new address with the client's `Host` header, so the origin must accept that `Host`. The CDN cache layer, the shield and the app's later hooks (`onRequestBody`, `onResponseHeaders`, `onResponseBody`) are skipped.
- is ignored if the url has no host, or if the new host does not resolve or resolves to a private address; the request then goes to the configured origin.

To reroute and keep the later hooks, run the app's request-headers hook after the cache instead (`on_request_headers_after_cache` in the CDN rule's FastEdge options): the request is then rerouted with the CDN's origin `Host` setting, over `https`.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture
```

- `fixtures/*.test.json` are the scenarios. `no-overrides` reaches the debugger's built-in responder; the others reroute to httpbin.org (this needs internet access). Both echo the request they got as JSON. Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
