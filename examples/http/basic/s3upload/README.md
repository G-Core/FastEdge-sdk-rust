[← Back to examples](../../../README.md)

# S3 Upload

FastEdge edge function that accepts a file upload, signs an S3 PUT request on the fly, uploads the file directly to an S3-compatible bucket, and returns the clean object URL to the caller.

> **Legacy handler:** Uses `#[fastedge::http]` (sync, `wasm32-wasip1`). For new apps prefer the async WASI handler — see [`examples/http/wasi/`](../../wasi/).

## What it does

1. Accepts `POST` or `PUT` only — returns 405 for other methods
2. Requires `?name=<filename>` query parameter and a non-empty body — returns 400 otherwise. The name may contain `/` for sub-paths (e.g. `photos/cat.jpg`), but must not be empty, start with `/`, contain `\` or control characters, or have a `.` or `..` path segment, so it cannot leave the configured bucket
3. Enforces `MAX_FILE_SIZE` if set — returns 413 if exceeded, and 500 if the value is not a number
4. Calls `prepare_s3()` to build a 1-hour presigned `PUT` URL using `rusty_s3`
5. Forwards the file body to S3 via `fastedge::send_request`
6. On success (S3 returns 200): responds with the clean object URL (no query string)
7. On S3 error: forwards the S3 status and error body back to the caller

## Configuration

| Key | Required | Description |
|---|---|---|
| `ACCESS_KEY` | ✅ | S3 access key |
| `SECRET_KEY` | ✅ | S3 secret key |
| `REGION` | ✅ | S3 region (e.g. `s-ed1`) |
| `BASE_HOSTNAME` | ✅ | S3 base hostname (e.g. `cloud.gcore.lu`) |
| `BUCKET` | ✅ | S3 bucket name |
| `SCHEME` | optional | `https` (default) or `http` |
| `MAX_FILE_SIZE` | optional | Maximum upload size in bytes — no limit if unset; a non-numeric value fails every upload |

The constructed endpoint is `<SCHEME>://<REGION>.<BASE_HOSTNAME>/<BUCKET>/<name>`.

## Build

```sh
cargo build --release
# Output: target/wasm32-wasip1/release/s3upload.wasm
```

## Usage

```
POST /upload?name=photo.jpg
Content-Type: image/jpeg

<file bytes>
```

On success (200), the response body is the clean S3 object URL (presign query parameters stripped).

## Notes

- The `OPTIONS` method returns 204 but does **not** include CORS headers — add `Access-Control-Allow-*` headers if browser preflight support is needed.
- The presigned URL expires after 1 hour, but since the upload is performed server-side this has no practical impact.
- **No caller authentication.** This is a demo: anyone who can reach the app can write any allowed name in the bucket with the app's credentials, including overwriting an existing object. Scope the S3 credentials to a dedicated bucket, and add authentication (for example a bearer token kept in a secret) before using this pattern in a real application.
