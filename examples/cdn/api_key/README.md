[← Back to examples](../../README.md)

# API Key (CDN)

Validates requests using an `X-API-Key` header checked against a stored secret. Returns 401 if missing, 403 if invalid, and removes the key before forwarding to upstream. On the edge the origin still receives an empty `X-API-Key` header (the name without its value); the FastEdge debugger drops the header completely.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture
```

- `fixtures/*.test.json` are the scenarios and `fixtures/.env` sets the `API_KEY` secret. The built-in origin echoes the request it received, so you can see the key is not forwarded (in the debugger the header is gone; on the edge it arrives empty). Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
