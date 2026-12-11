[← Back to examples](../../README.md)

# Local Response (CDN)

Answers the client from the app itself with `send_http_response`, using the proxy-wasm ABI. Each hook sends its own response, with the headers `Powered-By: proxy-wasm` and `Key: Value`:

| Hook | Status |
|------|--------|
| `on_http_request_headers` | 251 |
| `on_http_response_headers` | 252 |
| `on_http_request_body` | 253 |
| `on_http_response_body` | 254 |

The first hook the app runs on answers, so with the app on every hook the client gets 251 and the origin is never reached. Put the app on a single hook to see that hook's response.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture and the CDN resource
```

- `fixtures/*.test.json` are the scenarios. Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- `.fastedge-debug/fastedge-cdn-resource.test.json` puts the app on a different hook per path (`/`, `/request-body`, `/response-headers`, `/response-body`), so each response can be seen. When you deploy, point it at your real origin.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
