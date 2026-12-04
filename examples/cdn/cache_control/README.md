[← Back to examples](../../README.md)

# Cache Control (CDN)

Sets `Cache-Control` response headers based on content type and response status, providing fine-grained control over CDN caching behaviour.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture and the CDN resource
```

- `fixtures/*.test.json` are the scenarios; each declares the origin's reply. `fixtures/.env` sets the variables, and `fixtures/api-max-age/.env` sets a non-zero `API_MAX_AGE`. Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- `.fastedge-debug/fastedge-cdn-resource.test.json` runs the app on the response headers hook of a CDN resource. When you deploy, point it at your real origin.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
