[← Back to examples](../../README.md)

# Headers (CDN)

Validates and manipulates HTTP request and response headers using the proxy-wasm ABI.

## What it does

Each hook reads, adds, replaces and removes headers, then checks the result. A failed check answers with its own status instead of passing the request on:

| Status | Check that failed |
|---|---|
| 550 | The hook saw no headers |
| 551 | `onRequestHeaders`: no `host` request header |
| 552 | The headers after the changes are not the expected ones |
| 553 | `onRequestHeaders`: a response header read returned a value before there is a response |
| 555, 556 | `onRequestHeaders`: the response headers are not just `new-response-header: value-02` |

Removing a header (`set_http_*_header(name, None)`) deletes it. A response header added in `onRequestHeaders` reaches the response.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture
```

- `fixtures/happy-path.test.json` sends a request to an origin declared in the fixture. The test checks the request headers the app passes on and the response headers it returns. Open the fixture in the FastEdge debugger (or VS Code) to step through it.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
