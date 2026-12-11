[← Back to examples](../../README.md)

# Log Time (CDN)

Logs request and response timestamps (hours since UNIX epoch) using the proxy-wasm ABI.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture and the CDN resource
```

- `fixtures/*.test.json` are the scenarios. Open a fixture in the FastEdge debugger (or VS Code) to step through it and see the logs of each hook.
- `.fastedge-debug/fastedge-cdn-resource.test.json` runs the app on the request and response header hooks of a CDN resource. When you deploy, point it at your real origin.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
