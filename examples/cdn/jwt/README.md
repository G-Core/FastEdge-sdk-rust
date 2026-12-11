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
   - `aud`, if present, must be a string or an array of strings; any other form is rejected
   - `iss` and `aud` are required and must match when `JWT_ISSUER` / `JWT_AUDIENCE` are set
4. Checks `exp`: the token is rejected from the second it expires (`now >= exp`)
5. Returns 401 for a missing header, 403 for an invalid or expired token, or continues the request if valid

The 403 body is `Invalid token` or `Token expired`; the token itself is never echoed back. The reason a token was rejected is logged.

`jsonwebtoken` 10 needs a crypto backend selected at build time; this example enables its `rust_crypto` feature.
