# FastEdge Rust SDK — Host Services

Host-provided service modules for key-value storage, secret management, configuration dictionaries, diagnostic utilities, and customer-owned SQL databases.

The host-service modules documented here (`fastedge::key_value`, `fastedge::secret`, `fastedge::dictionary`, `fastedge::utils`, `fastedge::db::sql`) are part of the standard `fastedge` crate. No additional Cargo.toml changes are needed beyond the standard `fastedge` dependency to use these services. The exceptions are `fastedge::db::sql`, which ships in the beta release `0.5.0-beta.1` (see [SQL Database (Beta)](#sql-database-beta)), and its typed-row helpers, which also require the `json` feature (see [Typed Rows (`json` feature)](#typed-rows-json-feature)).

---

## Key-Value Storage

The `fastedge::key_value` module provides persistent storage with support for simple key-value pairs, glob-style key scanning, sorted sets, and bloom filters. Data is organized into named stores; access to a store must be granted via platform configuration.

### Opening a Store

```rust
pub fn new() -> Result<Self, Error>
pub fn open(name: &str) -> Result<Self, Error>
```

`Store::new()` opens the default store. `Store::open(name)` opens a named store. Both return `Err(Error::NoSuchStore)` if the store label is not recognized and `Err(Error::AccessDenied)` if the application is not authorized.

```rust,no_run
use fastedge::key_value::Store;
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    // Open the default store
    let _default_store = Store::new()?;

    // Open a named store
    let _named_store = Store::open("user-data")?;

    Ok(Response::builder()
        .status(200)
        .body(Body::from("ok"))?)
}
```

### Reading Values

```rust
pub fn get(&self, key: &str) -> Result<Option<Vec<u8>>, Error>
```

Returns `Ok(Some(bytes))` if the key exists, `Ok(None)` if it does not.

```rust,no_run
use fastedge::key_value::Store;
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    let store = Store::open("user-data")?;

    match store.get("user:123:profile")? {
        Some(data) => Ok(Response::builder()
            .status(200)
            .body(Body::from(data))?),
        None => Ok(Response::builder()
            .status(404)
            .body(Body::from("not found"))?),
    }
}
```

### Pattern Scanning

```rust
pub fn scan(&self, pattern: &str) -> Result<Vec<String>, Error>
```

Scans the store for keys matching a glob-style pattern. Returns a list of matching key names. Returns an empty `Vec` if no keys match.

Supported glob syntax:

| Pattern | Matches                                     |
| ------- | ------------------------------------------- |
| `*`     | Any sequence of characters within a segment |
| `?`     | Any single character                        |
| `[abc]` | Any character in the set                    |

```rust,no_run
use fastedge::key_value::Store;
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    let store = Store::open("user-data")?;

    let keys = store.scan("user:123:*")?;
    for key in &keys {
        println!("Found key: {}", key);
    }

    Ok(Response::builder()
        .status(200)
        .body(Body::from(format!("{} keys found", keys.len())))?)
}
```

### Sorted Sets

Sorted sets store members associated with a `f64` score. Members are ordered from lowest to highest score.

```rust
pub fn zrange_by_score(&self, key: &str, min: f64, max: f64) -> Result<Vec<(Vec<u8>, f64)>, Error>
pub fn zscan(&self, key: &str, pattern: &str) -> Result<Vec<(Vec<u8>, f64)>, Error>
```

`zrange_by_score` returns all members of the sorted set stored at `key` whose score falls in the inclusive range `[min, max]`. Use `f64::NEG_INFINITY` and `f64::INFINITY` for unbounded ranges.

`zscan` returns members of the sorted set at `key` whose member value matches the glob-style `pattern`.

Both return an empty `Vec` when the key does not exist or no members fall within the specified range or pattern.

```rust,no_run
use fastedge::key_value::Store;
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    let store = Store::open("game-data")?;

    // Retrieve all leaderboard entries with scores >= 1000
    let top_players = store.zrange_by_score("leaderboard", 1000.0, f64::INFINITY)?;
    for (member, score) in &top_players {
        let name = String::from_utf8_lossy(member);
        println!("Player: {}, Score: {}", name, score);
    }

    // Retrieve sorted set members matching a pattern
    let guild_members = store.zscan("guild:42:members", "player:*")?;
    println!("Guild members found: {}", guild_members.len());

    Ok(Response::builder()
        .status(200)
        .body(Body::from(format!("{} top players", top_players.len())))?)
}
```

### Bloom Filters

```rust
pub fn bf_exists(&self, key: &str, item: &str) -> Result<bool, Error>
```

Tests whether `item` is a member of the bloom filter stored at `key`. Returns `true` if the item was probably added to the filter (subject to the false-positive rate of the filter), or `false` if the key does not exist or the item was definitely not added.

Bloom filters cannot produce false negatives: if `bf_exists` returns `false`, the item has not been added.

```rust,no_run
use fastedge::key_value::Store;
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    let store = Store::open("rate-limit")?;

    let client_ip = "203.0.113.42";

    if store.bf_exists("blocked_ips", client_ip)? {
        return Ok(Response::builder()
            .status(403)
            .body(Body::from("Blocked"))?);
    }

    Ok(Response::builder()
        .status(200)
        .body(Body::empty())?)
}
```

### Error Handling

All `Store` methods return `Result<_, Error>`. The `Error` type has three variants:

| Variant                | Description                                                     |
| ---------------------- | --------------------------------------------------------------- |
| `Error::NoSuchStore`   | The requested store label is not recognized by the host         |
| `Error::AccessDenied`  | The application does not have permission to access the store    |
| `Error::Other(String)` | An implementation-specific error (I/O or internal host failure) |

```rust,no_run
use fastedge::key_value::{Error, Store};
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    let store = match Store::open("config") {
        Ok(s) => s,
        Err(Error::NoSuchStore) => {
            return Ok(Response::builder()
                .status(500)
                .body(Body::from("Store not configured"))?);
        }
        Err(Error::AccessDenied) => {
            return Ok(Response::builder()
                .status(403)
                .body(Body::from("Access denied"))?);
        }
        Err(Error::Other(msg)) => {
            return Err(anyhow::anyhow!("KV store error: {}", msg));
        }
    };

    let _ = store.get("key")?;

    Ok(Response::builder()
        .status(200)
        .body(Body::empty())?)
}
```

CDN apps use `fastedge::proxywasm::key_value` instead — see [CDN_APPS.md](CDN_APPS.md) for the ProxyWasm API surface and usage examples.

---

## Secret Management

The `fastedge::secret` module provides access to encrypted secrets such as API keys, passwords, and certificates. Secrets are encrypted at rest and support versioned retrieval for rotation scenarios.

### Reading Secrets

```rust
pub fn get(key: &str) -> Result<Option<String>, Error>
```

Returns the currently effective value of the named secret. Returns `Ok(None)` if no secret with that name is configured. Access failures are reported as `Err(secret::Error)`.

```rust,no_run
use fastedge::secret;
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    let api_key = match secret::get("UPSTREAM_API_KEY")? {
        Some(key) => key,
        None => {
            return Ok(Response::builder()
                .status(500)
                .body(Body::from("API key not configured"))?);
        }
    };

    // Use api_key for authentication — do not log or include in responses
    let _ = api_key;

    Ok(Response::builder()
        .status(200)
        .body(Body::empty())?)
}
```

### Time-Based Retrieval

```rust
pub fn get_effective_at(key: &str, at: u32) -> Result<Option<String>, Error>
```

Returns the value of the named secret that was effective at the given Unix timestamp (`at`, seconds since epoch). This is useful during secret rotation: you can verify that both the old and new versions of a secret are accessible before completing a rotation.

Returns `Ok(None)` if no version of the secret was configured at that time.

```rust,no_run
use fastedge::secret;
use std::time::{SystemTime, UNIX_EPOCH};
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    // Retrieve the secret that was valid 5 minutes ago
    let five_minutes_ago = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs() as u32
        - 300;

    let previous_secret = secret::get_effective_at("SIGNING_KEY", five_minutes_ago)?;
    let current_secret = secret::get("SIGNING_KEY")?;

    // Use previous_secret and current_secret for rotation validation
    let _ = (previous_secret, current_secret);

    Ok(Response::builder()
        .status(200)
        .body(Body::empty())?)
}
```

### Security Notes

- Never include secret values in HTTP responses, log output, or diagnostic messages.
- Secret values are returned as `String`. Do not print or echo them, including in error messages.
- Access to secrets is controlled by platform configuration. Unauthorized access returns `Err(secret::Error)`, not `Ok(None)`. `Ok(None)` means the secret is not configured or not found — it does not indicate an authorization failure.
- Keep secret material in local variables with the narrowest scope possible so it is dropped as soon as it is no longer needed.

CDN apps use `fastedge::proxywasm::secret` instead — see [CDN_APPS.md](CDN_APPS.md) for the ProxyWasm API surface and usage examples.

---

## Dictionary

The `fastedge::dictionary` module provides fast, read-only lookups for configuration values that do not change during the lifetime of a deployment.

### Configuration Lookups

```rust
pub fn get(key: &str) -> Option<String>
```

Returns `Some(value)` if the key exists and its value is valid UTF-8, or `None` if the key is not found or the value cannot be decoded as UTF-8.

Dictionary values are environment variables set at deployment time via the platform — the same management mechanism as secrets, but without encryption. They are not writable from application code.

```rust,no_run
use fastedge::dictionary;
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    let upstream = dictionary::get("upstream_origin")
        .unwrap_or_else(|| "https://default.example.com".to_string());

    let timeout_ms: u64 = dictionary::get("timeout_ms")
        .and_then(|v| v.parse().ok())
        .unwrap_or(5000);

    Ok(Response::builder()
        .status(200)
        .body(Body::from(format!(
            "Upstream: {}, Timeout: {}ms",
            upstream, timeout_ms
        )))?)
}
```

### When to Use Dictionary vs Key-Value vs Secrets

| Criterion                    | `dictionary`                          | `key_value`                               | `secret`                                    |
| ---------------------------- | ------------------------------------- | ----------------------------------------- | ------------------------------------------- |
| **Mutability**               | Read-only; set at deployment time     | Read-only from application code           | Read-only; managed by platform              |
| **Value type**               | UTF-8 strings only                    | Arbitrary bytes                           | UTF-8 strings                               |
| **Advanced data structures** | No                                    | Sorted sets, bloom filters, glob scan     | No                                          |
| **Confidentiality**          | Not encrypted; visible in config      | Not encrypted at the application layer    | Encrypted at rest; access-controlled        |
| **Typical use cases**        | Feature flags, routing config, tuning | Caching, counters, state, rate-limit data | API keys, tokens, certificates, credentials |
| **Versioning / rotation**    | No                                    | No                                        | Yes, via `get_effective_at`                 |

Use `dictionary` for simple, non-sensitive string configuration that is known at deployment time. Use `key_value` for larger datasets, binary values, or data that requires advanced query patterns. Use `secret` for any value that must be kept confidential. For data the application must write or update transactionally, use the SQL database (see [SQL Database (Beta)](#sql-database-beta)).

CDN apps use `fastedge::proxywasm::dictionary` instead — see [CDN_APPS.md](CDN_APPS.md) for the ProxyWasm API surface and usage examples.

---

## Utilities

The `fastedge::utils` module provides diagnostic functions for monitoring and debugging edge applications.

### Diagnostics

```rust
pub fn set_user_diag(value: &str)
```

Writes a diagnostic string that appears in the FastEdge platform logs associated with the current request. This is intended for debugging and operational monitoring. There is no return value.

The FastEdge platform captures only **stdout** for application log output. `stderr` is silently discarded and will not appear in the platform's log viewer. Use `println!` (or logging crates that write to stdout) for any output you need to observe. Do not use `eprintln!` — it produces no visible output on the platform.

```rust,no_run
use fastedge::key_value::Store;
use fastedge::utils::set_user_diag;
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    set_user_diag("handler entered");

    let store = Store::open("cache")?;

    match store.get("config:version")? {
        Some(v) => {
            set_user_diag(&format!("config version: {}", String::from_utf8_lossy(&v)));
        }
        None => {
            set_user_diag("config version: not found");
        }
    }

    Ok(Response::builder()
        .status(200)
        .body(Body::empty())?)
}
```

One diagnostic message per request is the typical pattern. If `set_user_diag` is called multiple times, the platform may record only the last value or concatenate them depending on runtime behavior.

Do not write sensitive values (secrets, credentials, personally identifiable information) to diagnostics, as the output appears in platform logs that may be accessible to operations personnel.

CDN apps use `fastedge::proxywasm::utils` instead — see [CDN_APPS.md](CDN_APPS.md) for the ProxyWasm API surface and usage examples.

---

## SQL Database (Beta)

`fastedge::db::sql` is in beta; its API may change. It ships in the beta release `0.5.0-beta.1`, so every `Cargo.toml` in this section pins that version exactly. Cargo selects a pre-release only when the requirement names it, so `fastedge = "0.4"` (or any plain `0.x` requirement) does not include `db`.

The module gives an app access to a SQL database that the customer owns. The database is bound to the app by name (for example `"main"`). The binding is made in the app's configuration, outside the code: the host holds the connection details, and the app only knows the name.

The host runs `fastedge::db::sql` on PostgreSQL. The interface itself is dialect-neutral, but the SQL the app sends is PostgreSQL SQL: `$1`, `$2`, ... placeholders, `RETURNING`, `jsonb`, `ON CONFLICT`, casts such as `$1::int`. The error codes in `DbError::code` are PostgreSQL SQLSTATEs (for example `"23505"` for a unique violation).

Calls are blocking. Each `query` auto-commits; each `batch` runs in one transaction. There are no interactive transactions. Session state (`SET`, roles, session-level locks, temporary tables) may or may not survive from one call to the next, so do not rely on it.

`fastedge::db::sql` is an HTTP-app API only. CDN apps do not have access to it.

### Choosing Storage

| Storage                              | Access                          | Placement                | Use for                                                |
| ------------------------------------ | ------------------------------- | ------------------------ | ------------------------------------------------------ |
| Edge Storage (`fastedge::key_value`) | Read-only from application code | Replicated to every edge | Fast lookups of data that is published elsewhere       |
| SQL database (`fastedge::db::sql`)   | Writable, transactional         | Regional                 | Data the app must write, update, or query relationally |

### Opening a Database

```rust
pub fn open(name: &str) -> Result<Database, Error>
```

`Database::open(name)` opens the database bound to `name`. It returns `Err(Error::NoSuchDatabase)` if the name is not recognized.

The module re-exports these items:

| Item                                                  | Description                                          |
| ----------------------------------------------------- | ---------------------------------------------------- |
| `Database`                                            | Handle to a bound database: `open`, `query`, `batch` |
| `QueryResult`, `Column`, `Statement`, `Value`         | Result and parameter types                           |
| `Error`, `DbError`                                    | Error types                                          |
| `params!`, `ToSql`                                    | Parameter construction                               |
| `QueryAs`, `rows_as`, `QueryAsError` (`json` feature) | Typed row decoding                                   |

### Queries and Parameters

```rust
pub fn query(&self, sql: &str, params: &[Value]) -> Result<QueryResult, Error>
```

Runs one statement with positional parameters (`$1`, `$2`, ...) and auto-commits. `sql` must contain exactly one statement.

#### QueryResult

| Field       | Type              | Description                                                           |
| ----------- | ----------------- | --------------------------------------------------------------------- |
| `columns`   | `Vec<Column>`     | Result columns                                                        |
| `rows`      | `Vec<Vec<Value>>` | Rows in column order; empty for statements that return no rows        |
| `row_count` | `u64`             | Rows returned (`SELECT`) or affected (`INSERT` / `UPDATE` / `DELETE`) |

#### Column

| Field       | Type     | Description                                                      |
| ----------- | -------- | ---------------------------------------------------------------- |
| `name`      | `String` | Column name or alias                                             |
| `type_name` | `String` | Database type name in lower case, such as `"int4"`; may be empty |

`type_name` holds the database's own name for the column type (for example `"int4"`, `"timestamptz"`, `"int4[]"`). It is empty when the backend does not report a type the host can name.

#### Value

A parameter or result value. Results use the narrowest variant that holds the column's type without loss.

| Variant                  | Used for                                       |
| ------------------------ | ---------------------------------------------- |
| `Value::Null`            | SQL `NULL`                                     |
| `Value::Boolean(bool)`   | Booleans                                       |
| `Value::Int32(i32)`      | 16- and 32-bit integers                        |
| `Value::Int64(i64)`      | 64-bit integers                                |
| `Value::Float64(f64)`    | Floating point                                 |
| `Value::Numeric(String)` | Exact decimals, as decimal text                |
| `Value::Text(String)`    | Everything else, in the database's text format |
| `Value::Bytes(Vec<u8>)`  | Binary data (`bytea`)                          |
| `Value::Json(String)`    | JSON text (`json` / `jsonb`)                   |

`Value::Numeric` carries decimal text such as `"12345678901234567890.123"`. `Value::Text` covers text, UUIDs, dates and times, and arrays; use `Column::type_name` to interpret it. Parameters are converted to the target column type by the database.

#### params! and ToSql

`params!` builds a `&[Value]` from plain Rust values. Each argument is converted with `ToSql`:

```rust
pub trait ToSql {
    fn to_sql(self) -> Value;
}
```

`ToSql` is implemented for:

| Rust type   | `Value` variant                            |
| ----------- | ------------------------------------------ |
| `bool`      | `Value::Boolean`                           |
| `i32`       | `Value::Int32`                             |
| `i64`       | `Value::Int64`                             |
| `f64`       | `Value::Float64`                           |
| `&str`      | `Value::Text`                              |
| `String`    | `Value::Text`                              |
| `Vec<u8>`   | `Value::Bytes` (`bytea`)                   |
| `Option<T>` | `T`'s variant, or `Value::Null` for `None` |

Add the dependencies to `Cargo.toml`:

```toml
[dependencies]
fastedge = "=0.5.0-beta.1"
wstd = "0.6"
anyhow = "1"
```

```rust,no_run
use fastedge::db::sql::{params, Database, Value};
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    // "main" is the binding name; the host resolves it to the app's database.
    let db = Database::open("main")?;

    let result = db.query(
        "select id, email, nickname from users where id = $1",
        params![42i64],
    )?;

    for column in &result.columns {
        println!("column {} ({})", column.name, column.type_name);
    }

    let mut emails = Vec::new();
    for row in &result.rows {
        if let Some(Value::Text(email)) = row.get(1) {
            emails.push(email.clone());
        }
    }

    Ok(Response::builder()
        .status(200)
        .body(Body::from(format!(
            "{} rows: {}",
            result.row_count,
            emails.join(", ")
        )))?)
}
```

### Batches and Transactions

```rust
pub fn batch(&self, statements: &[Statement]) -> Result<Vec<QueryResult>, Error>
```

Runs several statements in one transaction: either all commit or none do. Returns one `QueryResult` per statement, in order. If a statement fails, nothing is committed and its error is returned.

A statement that matches zero rows still succeeds, so a `batch` commits even when one `update` changed nothing. The batch is atomic but does not check `row_count`; inspect the returned results if the app needs that guarantee.

After `Error::Timeout`, or `Error::Connection` once the batch was sent, the transaction may or may not have committed.

#### Statement

| Field    | Type         | Description           |
| -------- | ------------ | --------------------- |
| `sql`    | `String`     | One SQL statement     |
| `params` | `Vec<Value>` | Positional parameters |

```rust,no_run
use fastedge::db::sql::{params, Database, Statement};
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    let db = Database::open("main")?;

    // Two independent writes in one transaction: both commit, or neither does.
    let results = db.batch(&[
        Statement {
            sql: "insert into audit_log (action, actor) values ($1, $2)".to_string(),
            params: params!["page_view", "anonymous"].to_vec(),
        },
        Statement {
            sql: "update counters set value = value + 1 where name = $1".to_string(),
            params: params!["page_views"].to_vec(),
        },
    ])?;

    let affected: u64 = results.iter().map(|r| r.row_count).sum();

    Ok(Response::builder()
        .status(200)
        .body(Body::from(format!("{} rows affected", affected)))?)
}
```

### Typed Rows (`json` feature)

With the `json` feature enabled, rows decode into any `serde::Deserialize` type by column name.

```toml
[dependencies]
fastedge = { version = "=0.5.0-beta.1", features = ["json"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
wstd = "0.6"
anyhow = "1"
```

```rust
pub trait QueryAs {
    fn query_as<T: DeserializeOwned>(
        &self,
        sql: &str,
        params: &[Value],
    ) -> Result<Vec<T>, QueryAsError>;
}

pub fn rows_as<T: DeserializeOwned>(result: QueryResult) -> Result<Vec<T>, QueryAsError>
```

`Database` implements `QueryAs`. `query_as::<T>` runs one statement and decodes every row into `T`. `rows_as` decodes an existing `QueryResult` (for example one entry of a `batch` result).

Column values map to JSON before decoding:

| SQL value                       | Decoded as                                     |
| ------------------------------- | ---------------------------------------------- |
| `NULL`                          | `None` / JSON `null`                           |
| `json` / `jsonb`                | Parsed JSON, so a field can be a nested struct |
| `int4`, `int8`                  | JSON number                                    |
| `float8` (finite)               | JSON number                                    |
| `float8` NaN or infinity        | String, so an `f64` field fails to decode      |
| `numeric` and text-format types | String                                         |
| `bytea`                         | Byte array                                     |

Timestamps, `uuid`, and other text-format types decode as strings.

Decoding fails with `QueryAsError::Decode` when:

- A row does not match the target type (missing column, wrong type).
- Two result columns share a name. Alias one of them in the query.
- A row's length differs from the column count.
- A `json` / `jsonb` value does not parse as JSON, for example a number outside the `f64` range such as `1e400`.
- A `json` / `jsonb` value contains an integer literal (no `.` or exponent) outside the `i64` / `u64` range. Such an integer is rejected instead of being rounded to a nearby value.

Integer literals in `json` / `jsonb` values decode exactly. Numbers written with `.` or an exponent are `f64` and round like any float.

#### QueryAsError

| Variant                        | Description                                     |
| ------------------------------ | ----------------------------------------------- |
| `QueryAsError::Db(Error)`      | The database or host reported an error          |
| `QueryAsError::Decode(String)` | A row could not be decoded into the target type |

```rust,no_run
use fastedge::db::sql::{params, Database, QueryAs};
use serde::{Deserialize, Serialize};
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[derive(Deserialize, Serialize)]
struct User {
    id: i64,
    email: String,
    nickname: Option<String>,
}

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    let db = Database::open("main")?;

    let users: Vec<User> = db.query_as(
        "select id, email, nickname from users where id = $1",
        params![42i64],
    )?;

    Ok(Response::builder()
        .status(200)
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&users)?))?)
}
```

### Error Handling

`Database::open`, `query`, and `batch` return `Result<_, Error>`. `query_as` returns `Result<_, QueryAsError>`.

#### Error

| Variant                     | Description                                                                |
| --------------------------- | -------------------------------------------------------------------------- |
| `Error::NoSuchDatabase`     | The host does not recognize the database name                              |
| `Error::AccessDenied`       | The app does not have access to the database                               |
| `Error::Config(DbError)`    | The binding is misconfigured; not retryable without a configuration change |
| `Error::Connection(String)` | The database could not be reached (network, DNS, TLS, backend unavailable) |
| `Error::Timeout`            | The call exceeded the host's time limit; outcome unknown                   |
| `Error::Limit(String)`      | A host or backend limit was exceeded (response size, statements per batch) |
| `Error::Query(DbError)`     | The database rejected the statement (syntax, constraint, permission, ...)  |
| `Error::InternalError`      | An unexpected internal error occurred                                      |

`Error::AccessDenied` is returned whether or not the database exists. After `Error::Timeout`, the statement may or may not have been applied. A bad credential, unknown database name, or invalid connection setting surfaces as `Error::Config`.

#### DbError

Fields are set when the database reports them.

| Field        | Type             | Description                                                   |
| ------------ | ---------------- | ------------------------------------------------------------- |
| `code`       | `Option<String>` | PostgreSQL SQLSTATE (for example `"23505"`, unique violation) |
| `message`    | `String`         | Error message                                                 |
| `detail`     | `Option<String>` | Additional detail                                             |
| `hint`       | `Option<String>` | Suggested fix                                                 |
| `constraint` | `Option<String>` | Name of the violated constraint, for constraint errors        |

```rust,no_run
use fastedge::db::sql::{params, Database, Error};
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[wstd::http_server]
async fn main(_request: Request<Body>) -> anyhow::Result<Response<Body>> {
    let db = match Database::open("main") {
        Ok(db) => db,
        Err(Error::NoSuchDatabase) => {
            return Ok(Response::builder()
                .status(500)
                .body(Body::from("database not bound"))?);
        }
        Err(e) => return Err(anyhow::anyhow!("open failed: {e:?}")),
    };

    let inserted = db.query(
        "insert into users (email) values ($1)",
        params!["alice@example.com"],
    );

    match inserted {
        Ok(result) => Ok(Response::builder()
            .status(201)
            .body(Body::from(format!("{} row inserted", result.row_count)))?),
        // 23505 = unique_violation
        Err(Error::Query(e)) if e.code.as_deref() == Some("23505") => {
            Ok(Response::builder()
                .status(409)
                .body(Body::from(format!(
                    "already exists (constraint: {})",
                    e.constraint.unwrap_or_default()
                )))?)
        }
        Err(Error::Timeout) => Ok(Response::builder()
            .status(504)
            .body(Body::from("database timeout"))?),
        Err(e) => Err(anyhow::anyhow!("query failed: {e:?}")),
    }
}
```

Diagnostics for these errors must go to stdout (`println!`); `eprintln!` output is discarded by the platform.

---

## See Also

- [SDK_API.md](SDK_API.md) — Core HTTP handler, `send_request`, `Body`, and the `#[fastedge::http]` macro
- [CDN_APPS.md](CDN_APPS.md) — ProxyWasm API for CDN apps (`fastedge::proxywasm::*`)
- [quickstart.md](quickstart.md) — Getting started guide
- [INDEX.md](INDEX.md) — Documentation index
