[← Back to examples](../../README.md)

# Markdown to HTML (CDN)

Converts Markdown documents returned by the origin server to HTML using the proxy-wasm ABI.

## Configuration

- Environment variable: `BASE` — (optional) URL prefix to prepend to the request path

## How it works

Uses three CDN triggers:

1. **on_request_headers** — optionally prepends `BASE` to the request path
2. **on_response_headers** — detects `text/plain` or `text/markdown` responses and sets `Content-Type` to `text/html`
3. **on_response_body** — parses the Markdown body and converts it to HTML using pulldown-cmark

## Safety

The rendered page is served from the CDN resource's origin, so the Markdown is treated as untrusted:

- Raw HTML in the document (`<script>`, `<img onerror=…>`, …) is shown as escaped text, not passed through.
- Link and image URLs may only be `http`, `https`, `mailto` or relative; any other scheme (`javascript:`, `data:`, …) is replaced with `#`.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture and the CDN resource
```

- `fixtures/*.test.json` are the scenarios; `fixtures/origin/` stands in for your origin and `fixtures/.env` sets `BASE`. Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- `.fastedge-debug/fastedge-cdn-resource.test.json` runs the app on all three hooks of a CDN resource. When you deploy, point it at your real origin.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
