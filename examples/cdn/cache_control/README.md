[← Back to examples](../../README.md)

# Cache Control (CDN)

Sets `Cache-Control` response headers based on content type and response status, providing fine-grained control over CDN caching behaviour.

## Behaviour

| Response | `Cache-Control` set |
|---|---|
| Status outside 200–399 | `no-store` |
| Origin `Cache-Control` contains `private` or `no-store` | Origin value kept unchanged |
| Static asset (images, fonts, JS, CSS, wasm) | `public, max-age=<STATIC_MAX_AGE>, immutable` |
| `text/html` | `public, max-age=<HTML_MAX_AGE>, must-revalidate`, plus `Vary: Accept-Encoding` |
| JSON or XML | `no-cache, no-store, must-revalidate` when `API_MAX_AGE=0`, else `private, max-age=<API_MAX_AGE>, must-revalidate`; plus `Vary: Accept, Authorization` |
| Anything else | `public, max-age=600` |

The origin check comes first so that a personalised response (`private`) or one that must not be stored (`no-store`) is never turned into a `public` one that shared caches would serve to other users.

## Configuration

| Environment variable | Default |
|---|---|
| `STATIC_MAX_AGE` | `31536000` |
| `HTML_MAX_AGE` | `3600` |
| `API_MAX_AGE` | `0` (no caching) |

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture and the CDN resource
```

- `fixtures/*.test.json` are the scenarios; each declares the origin's reply. `fixtures/.env` sets the variables, and `fixtures/api-max-age/.env` sets a non-zero `API_MAX_AGE`. Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- `.fastedge-debug/fastedge-cdn-resource.test.json` runs the app on the response headers hook of a CDN resource. When you deploy, point it at your real origin.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
