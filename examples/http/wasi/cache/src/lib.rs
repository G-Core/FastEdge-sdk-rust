/*
 * Copyright 2025 G-Core Innovations SARL
 */
/*
Example app demonstrating response caching and cache purging via the cache interface.

The app reads ORIGIN_HOST from the environment, forwards the incoming request
to that origin, and caches the response keyed by the request path: status,
headers (except Set-Cookie and hop-by-hop ones) and body. On subsequent
requests for the same path the cached response is returned directly without
hitting the origin.

Cache reads and writes use the synchronous `fastedge::cache` API; upstream
HTTP I/O still uses the async `wstd` client.

Admin routes (handled before any origin call) need `Authorization: Bearer <ADMIN_TOKEN>`:
  GET /purge                   — purge all cached keys
  GET /purge/<path_and_query>  — purge keys whose cache key starts with cache:v2:/<path_and_query>
  GET /delete/<path_and_query> — delete the key cache:v2:/<path_and_query>
The `cache-ttl-ms` request header overrides the TTL only on requests with that token.

Environment variables:
  ORIGIN_HOST   Base URL of the upstream origin, e.g. https://api.example.com
  CACHE_TTL_MS  How long to cache responses in milliseconds (default: 60000)

Secrets:
  ADMIN_TOKEN   Bearer token for the admin routes. While unset, they answer 403.

Build:
  cargo build --release
*/

use std::env;

use anyhow::anyhow;
use fastedge::{cache, secret};
use wstd::http::body::Body;
use wstd::http::{Client, Request, Response};

/// Cache keys are `cache:v2:<path_and_query>`. The version keeps entries in the
/// current format apart from raw bodies stored under `cache:` by older versions
/// of this app, which could otherwise be misread as status and headers.
const KEY_PREFIX: &str = "cache:v2:";

#[wstd::http_server]
async fn main(req: Request<Body>) -> anyhow::Result<Response<Body>> {
    let origin = env::var("ORIGIN_HOST")
        .map_err(|_| anyhow!("ORIGIN_HOST environment variable is not set"))?;

    let admin = admin_access(&req);

    // Only an admin may override the TTL; anyone else gets the configured one.
    let ttl_ms = req
        .headers()
        .get("cache-ttl-ms")
        .filter(|_| admin == AdminAccess::Granted)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| {
            env::var("CACHE_TTL_MS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(60_000)
        });

    // Build cache key from the request path (and query string if present)
    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("/");


    // Purge and delete are admin operations: check the token first.
    let is_admin_route = path_and_query == "/purge"
        || path_and_query.starts_with("/purge/")
        || path_and_query.starts_with("/delete/");
    if is_admin_route {
        if let Some(denied) = admin.denied_response() {
            return denied;
        }
    }

    // Handle purge requests before any cache/origin logic
    if path_and_query == "/purge" {
        let deleted = cache::purge()?;
        println!("purge all: {deleted} keys removed");
        return Ok(Response::builder()
            .status(204)
            .body(Body::empty())?);
    }
    if let Some(prefix) = path_and_query.strip_prefix("/purge/") {
        let prefix = format!("{KEY_PREFIX}/{prefix}");
        let deleted = cache::purge_prefix(&prefix)?;
        println!("purge prefix '{prefix}': {deleted} keys removed");
        return Ok(Response::builder()
            .status(204)
            .body(Body::empty())?);
    }

    if let Some(prefix) = path_and_query.strip_prefix("/delete/") {
        let prefix = format!("{KEY_PREFIX}/{prefix}");
        cache::delete(&prefix)?;
        println!("prefix '{prefix}': removed");
        return Ok(Response::builder()
            .status(204)
            .body(Body::empty())?);
    }

    let cache_key = format!("{KEY_PREFIX}{path_and_query}");

    // Return cached response if available. An entry that does not decode
    // (for example one stored by an older version of this app) is a miss.
    if let Some(cached) = cache::get(&cache_key)?.as_deref().and_then(decode_entry) {
        println!("cache hit: {cache_key}");
        let mut builder = Response::builder()
            .status(cached.status)
            .header("x-cache", "hit");
        for (k, v) in cached.headers {
            builder = builder.header(k, v);
        }
        return Ok(builder.body(Body::from(cached.body.to_vec()))?);
    }

    // Cache miss — forward request to origin
    let upstream_url = format!("{}{}", origin.trim_end_matches('/'), path_and_query);
    println!("cache miss: {cache_key} → {upstream_url}");

    let upstream_req = Request::get(&upstream_url)
        .body(Body::empty())
        .map_err(|e| anyhow!("failed to build upstream request: {e}"))?;

    let upstream_resp = Client::new()
        .send(upstream_req)
        .await
        .map_err(|e| anyhow!("upstream request failed: {e}"))?;

    let status = upstream_resp.status();
    let headers: Vec<(String, String)> = upstream_resp
        .headers()
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
        .collect();

    // Read body bytes
    let mut body = upstream_resp.into_body();
    let body_bytes = body.contents().await?.to_vec();

    // Only cache successful responses that the origin allows a shared cache to
    // store: a `private` or `no-store` response, or one that sets a cookie, may
    // carry per-user data (e.g. a session or CSRF token header) that must not be
    // replayed to other callers.
    let shareable = !headers.iter().any(|(k, v)| {
        k.eq_ignore_ascii_case("set-cookie")
            || (k.eq_ignore_ascii_case("cache-control") && forbids_shared_caching(v))
    });
    if status.is_success() && shareable {
        let entry = encode_entry(status.as_u16(), &headers, &body_bytes);
        cache::set(&cache_key, &entry, Some(ttl_ms))?;
    }

    // Replay original response
    let mut builder = Response::builder()
        .status(status)
        .header("x-cache", "miss");
    for (k, v) in &headers {
        builder = builder.header(k, v);
    }
    Ok(builder.body(Body::from(body_bytes))?)
}

/// Whether a `Cache-Control` value contains `private` (with or without a
/// field list) or `no-store`; directive names are case-insensitive.
fn forbids_shared_caching(cache_control: &str) -> bool {
    cache_control.split(',').any(|directive| {
        let name = directive.split('=').next().unwrap_or("").trim();
        name.eq_ignore_ascii_case("private") || name.eq_ignore_ascii_case("no-store")
    })
}

#[derive(PartialEq)]
enum AdminAccess {
    Granted,
    Denied,
    Disabled,
}

impl AdminAccess {
    /// The response for a request that may not use the admin routes.
    fn denied_response(&self) -> Option<anyhow::Result<Response<Body>>> {
        let (status, msg) = match self {
            AdminAccess::Granted => return None,
            AdminAccess::Denied => (401, "Unauthorized\n"),
            AdminAccess::Disabled => (403, "Cache administration is disabled: ADMIN_TOKEN is not set\n"),
        };
        Some(
            Response::builder()
                .status(status)
                .header("www-authenticate", "Bearer")
                .body(Body::from(msg))
                .map_err(Into::into),
        )
    }
}

/// Checks `Authorization: Bearer <token>` against the `ADMIN_TOKEN` secret.
fn admin_access(req: &Request<Body>) -> AdminAccess {
    let expected = match secret::get("ADMIN_TOKEN") {
        Ok(Some(token)) if !token.is_empty() => token,
        _ => return AdminAccess::Disabled,
    };
    let provided = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(bearer_token);
    match provided {
        Some(token) if constant_time_eq(token.as_bytes(), expected.as_bytes()) => {
            AdminAccess::Granted
        }
        _ => AdminAccess::Denied,
    }
}

/// Compares two byte strings in time independent of where they differ.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Headers that are not stored with a cached response: Set-Cookie belongs to
/// the user who caused the miss, the hop-by-hop ones (RFC 9110 §7.6.1) describe
/// one connection, and Content-Length / x-cache are set for each response.
const UNCACHED_HEADERS: &[&str] = &[
    "set-cookie",
    "connection",
    "keep-alive",
    "proxy-authenticate",
    "proxy-authorization",
    "proxy-connection",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
    "content-length",
    "x-cache",
];

/// Stores a response as `<status>\n<name>: <value>\n...\n\n<body>`.
fn encode_entry(status: u16, headers: &[(String, String)], body: &[u8]) -> Vec<u8> {
    // Fields named in Connection are hop-by-hop for this response too.
    let connection_fields: Vec<String> = headers
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case("connection"))
        .flat_map(|(_, value)| value.split(','))
        .map(|field| field.trim().to_ascii_lowercase())
        .filter(|field| !field.is_empty())
        .collect();

    let mut entry = format!("{status}\n");
    for (name, value) in headers {
        let name_lower = name.to_ascii_lowercase();
        if !UNCACHED_HEADERS.contains(&name_lower.as_str())
            && !connection_fields.contains(&name_lower)
        {
            entry.push_str(&format!("{name}: {value}\n"));
        }
    }
    entry.push('\n');
    let mut entry = entry.into_bytes();
    entry.extend_from_slice(body);
    entry
}

/// A response read back from the cache.
struct CachedResponse<'a> {
    status: u16,
    headers: Vec<(&'a str, &'a str)>,
    body: &'a [u8],
}

/// Reverses [`encode_entry`]; `None` if the entry is not in that format.
fn decode_entry(entry: &[u8]) -> Option<CachedResponse<'_>> {
    // Header lines never contain an empty line, so the first one ends them.
    let split = entry.windows(2).position(|w| w == b"\n\n")?;
    let head = std::str::from_utf8(&entry[..split]).ok()?;
    let body = &entry[split + 2..];
    let mut lines = head.split('\n');
    let status = lines.next()?.parse().ok()?;
    let headers = lines
        .map(|line| line.split_once(": "))
        .collect::<Option<Vec<_>>>()?;
    Some(CachedResponse {
        status,
        headers,
        body,
    })
}

/// The token of a `Bearer` Authorization value; the scheme is case-insensitive.
fn bearer_token(value: &str) -> Option<&str> {
    let (scheme, token) = value.split_once(' ')?;
    scheme
        .eq_ignore_ascii_case("bearer")
        .then(|| token.trim_start())
}
