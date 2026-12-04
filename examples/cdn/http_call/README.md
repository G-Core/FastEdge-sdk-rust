[← Back to examples](../../README.md)

# HTTP Call (CDN)

Makes asynchronous HTTP calls to external services with timeout handling using the proxy-wasm ABI.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture
```

- `fixtures/*.test.json` are the scenarios, each with a declared origin response. Open a fixture in the FastEdge debugger (or VS Code) to step through it: there the call to httpbin.org is real. The tests answer it locally instead, so they need no network.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
