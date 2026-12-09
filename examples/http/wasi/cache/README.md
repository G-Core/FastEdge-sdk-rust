[← Back to examples](../../../README.md)

# Cache (WASI)

Demonstrates the cache-aside pattern with origin forwarding using `fastedge::cache`. Forwards incoming requests to `ORIGIN_HOST`, caches successful responses (status, headers and body) keyed by path and query string, and serves them directly on subsequent matching requests.

## Configuration

| Env var | Required | Description |
|---|---|---|
| `ORIGIN_HOST` | Yes | Base URL of the upstream origin (e.g. `https://api.example.com`). Returns 500 if unset. |
| `CACHE_TTL_MS` | No | How long to cache responses in milliseconds. Default: `60000` (60 s). |
| `ADMIN_TOKEN` (secret) | No | Bearer token for the admin routes below. While unset, they answer 403. |

## How it works

```
GET /data?id=1  →  cache miss  →  forward to ORIGIN_HOST/data?id=1  →  cache 2xx body  →  200 (x-cache: miss)
GET /data?id=1  →  cache hit   →  return cached body                                   →  200 (x-cache: hit)
```

Cache key is `cache:v2:<path>?<query>`. The `v2` keeps entries in the current format apart from raw bodies stored under `cache:` by older versions of this example, which could otherwise be misread as status and headers. Only 2xx responses from the origin are cached — error responses pass through without being stored, and so do responses marked `Cache-Control: private` or `no-store`, which may carry data meant for one caller only. A cache hit returns the origin's status and headers, plus `x-cache: hit`. `Set-Cookie`, `Content-Length`, hop-by-hop headers (`Connection`, `Keep-Alive`, `Proxy-Authenticate`, `Proxy-Authorization`, `Proxy-Connection`, `TE`, `Trailer`, `Transfer-Encoding`, `Upgrade`) and any header named in `Connection` are not stored, so a cookie set for one user is never replayed to another.

Each entry is stored as `<status>\n<name>: <value>\n…\n\n<body>`. An entry that does not decode, for example one written by an older version of this app, is treated as a miss.

## Admin routes

These change the cache, so they need `Authorization: Bearer <ADMIN_TOKEN>`. Without the token they answer 401; while `ADMIN_TOKEN` is not set they answer 403. They never call the origin.

| Route | Effect |
|---|---|
| `GET /purge` | Purge every cached key (204) |
| `GET /purge/<path_and_query>` | Purge keys starting with `cache:v2:/<path_and_query>` (204) |
| `GET /delete/<path_and_query>` | Delete the key `cache:v2:/<path_and_query>` (204) |

A `cache-ttl-ms` request header overrides `CACHE_TTL_MS` only on requests that carry the admin token; other callers always get the configured TTL.

```sh
curl -H "Authorization: Bearer $ADMIN_TOKEN" https://<your-app>/purge
```

## Build

```sh
cargo build --release
# Output: target/wasm32-wasip2/release/cache_wasi.wasm
```

## APIs used

- `fastedge::cache::get(key)` — retrieve cached bytes by key; returns `Ok(Option<Vec<u8>>)`
- `fastedge::cache::set(key, bytes, ttl_ms)` — store bytes with optional TTL in milliseconds; `None` means no expiry
- `fastedge::cache::purge()` / `purge_prefix(prefix)` / `delete(key)` — admin routes
- `fastedge::secret::get("ADMIN_TOKEN")` — admin token for those routes
- `wstd::http::Client::new().send(req).await` — async outbound HTTP request to origin
