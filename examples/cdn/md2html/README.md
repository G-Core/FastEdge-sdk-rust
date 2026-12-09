[← Back to examples](../../README.md)

# Markdown to HTML (CDN)

Converts Markdown documents returned by the origin server to HTML using the proxy-wasm ABI.

## Configuration

- Environment variable: `BASE` — (optional) URL prefix to prepend to the request path

## How it works

Uses three CDN triggers:

1. **on_request_headers** — asks the origin for an uncompressed body (`Accept-Encoding: identity`) and optionally prepends `BASE` to the request path
2. **on_response_headers** — detects `text/plain` or `text/markdown` responses and sets `Content-Type` to `text/html`; a response with a `Content-Encoding` other than `identity` (e.g. gzip) is passed through unchanged
3. **on_response_body** — parses the Markdown body and converts it to HTML using pulldown-cmark

## Safety

The rendered page is served from the CDN resource's origin, so the Markdown is treated as untrusted:

- Raw HTML in the document (`<script>`, `<img onerror=…>`, …) is shown as escaped text, not passed through.
- Link and image URLs may only be `http`, `https`, `mailto` or relative; any other scheme (`javascript:`, `data:`, …) is replaced with `#`.
