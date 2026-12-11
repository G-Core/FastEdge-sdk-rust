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
