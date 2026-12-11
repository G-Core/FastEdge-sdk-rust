[← Back to examples](../../README.md)

# A/B Testing (CDN)

Cookie-based A/B traffic splitting at the CDN layer, routing requests to different origin paths based on variant assignment.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture and the CDN resource
```

- `fixtures/*.test.json` are the scenarios; `fixtures/origin/` stands in for your site (an `a/` and a `b/` variant) and `fixtures/.env` sets the variables. Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- `.fastedge-debug/fastedge-cdn-resource.test.json` runs the app on the request and response headers hooks of a CDN resource. When you deploy, point it at your real origin.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
