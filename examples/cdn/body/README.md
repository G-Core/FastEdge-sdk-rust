[← Back to examples](../../README.md)

# Body (CDN)

Redacts HTTP request and response bodies that contain the string "Client" using the proxy-wasm ABI.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture and the CDN resource
```

- `fixtures/*.test.json` are the scenarios; each declares the origin's reply. Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- `.fastedge-debug/fastedge-cdn-resource.test.json` runs the app on all four hooks of a CDN resource. When you deploy, point it at your real origin.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
