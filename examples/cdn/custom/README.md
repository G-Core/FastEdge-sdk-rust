[← Back to examples](../../README.md)

# Custom (CDN)

Returns HTTP status codes based on the request path, with optional delay support. Useful for testing and debugging CDN behaviour.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture
```

- `fixtures/*.test.json` are the scenarios, one per path; each declares the origin's response inline. Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
