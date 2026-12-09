[← Back to examples](../../README.md)

# JWT Validation (CDN)

Validates JWT tokens on incoming requests using the proxy-wasm ABI. Checks the `Authorization` header for a Bearer token, verifies the signature using a secret, and validates expiration.

## Configuration

| Key | Type | Required | Description |
|---|---|---|---|
| `secret` | Secret | Yes | HMAC key used to verify HS256 signatures |
| `JWT_ISSUER` | Environment variable | Recommended | Expected `iss`. When set, tokens must carry exactly this issuer |
| `JWT_AUDIENCE` | Environment variable | Recommended | Expected `aud`. When set, tokens must name this audience |

Set `JWT_ISSUER` and `JWT_AUDIENCE` in production. Without them, any token signed with the same key is accepted, including one issued for another service that shares the key.

## How it works

1. Reads the `secret` from FastEdge secrets
2. Extracts the Bearer token from the `Authorization` header
3. Verifies the HS256 signature and the claims:
   - `nbf`, if present, must not be in the future (no leeway)
   - `aud`, if present, must be `JWT_AUDIENCE`; a token naming any audience is rejected while `JWT_AUDIENCE` is unset
   - `iss` and `aud` are required and must match when `JWT_ISSUER` / `JWT_AUDIENCE` are set
4. Checks `exp`: the token is rejected from the second it expires (`now >= exp`)
5. Returns 401 for a missing header, 403 for an invalid or expired token, or continues the request if valid

The 403 body is `Invalid token`, `Token expired`, or `Token not found` when the header is not a Bearer token; the token itself is never echoed back. The reason a token was rejected is logged.

`jsonwebtoken` 10 needs a crypto backend selected at build time; this example enables its `rust_crypto` feature.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture
```

- `fixtures/*.test.json` are the scenarios and `fixtures/.env` sets the `secret` the tokens are signed with; `fixtures/claims/.env` also sets `JWT_ISSUER` and `JWT_AUDIENCE`. Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
