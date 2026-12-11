[← Back to examples](../../README.md)

# CORS (CDN)

Handles Cross-Origin Resource Sharing: preflight OPTIONS responses and CORS headers on all responses for allowed origins.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture and the CDN resource
```

- `fixtures/*.test.json` are the scenarios; `fixtures/.env` sets an allow list and `fixtures/wildcard/.env` allows every origin. Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- `.fastedge-debug/fastedge-cdn-resource.test.json` runs the app on the request and response headers hooks of a CDN resource. When you deploy, point it at your real origin.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
