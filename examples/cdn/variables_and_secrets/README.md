[← Back to examples](../../README.md)

# Variables and Secrets (CDN)

Reads `USERNAME` from environment variables and `PASSWORD` from secrets for request forwarding using the proxy-wasm ABI.

It logs the username and whether the password is set (`PASSWORD: set (<n> bytes)` or `PASSWORD: not set`), never the password itself. Both values are forwarded to the origin as `x-env-username` and `x-env-password` request headers, so only use this pattern when the upstream channel is trusted.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture
```

- `fixtures/happy-path.test.json` is the scenario; `fixtures/.env` sets `USERNAME` (`FASTEDGE_VAR_ENV_`) and the `PASSWORD` secret (`FASTEDGE_VAR_SECRET_`). Its origin is the debugger's built-in responder, which answers with the request it got as JSON. Open the fixture in the FastEdge debugger (or VS Code) to step through it.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
