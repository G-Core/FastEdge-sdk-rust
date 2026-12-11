use fastedge::db::sql::{params, Database, Error, QueryAs, QueryAsError};
use serde::{Deserialize, Serialize};
use wstd::http::body::Body;
use wstd::http::{Request, Response};

#[derive(Debug, Deserialize, Serialize)]
struct User {
    id: i64,
    email: String,
    nickname: Option<String>,
    created: String, // timestamptz, UTC text
    meta: Meta,      // jsonb, decoded into a struct
}

#[derive(Debug, Deserialize, Serialize)]
struct Meta {
    // Optional: the schema's default `meta` is `{}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    plan: Option<String>,
}

const SELECT_USERS: &str = "select id, email, nickname, created, meta from example_users";

#[wstd::http_server]
async fn main(request: Request<Body>) -> anyhow::Result<Response<Body>> {
    // Decode the query string so `?id=2`, `?id=%32` and `?%69d=2` all mean the same.
    let id = form_urlencoded::parse(request.uri().query().unwrap_or("").as_bytes())
        .find(|(k, _)| k == "id")
        .map(|(_, v)| v.parse::<i64>())
        .transpose();
    // Bad input is the client's error: answer 400 before touching the database.
    let Ok(id) = id else {
        return json(400, &serde_json::json!({ "error": "invalid id" }));
    };

    // "main" is the binding name; the host resolves it to the app's database.
    let db = match Database::open("main") {
        Ok(db) => db,
        Err(Error::NoSuchDatabase) => {
            return json(500, &serde_json::json!({ "error": "no such database" }))
        }
        Err(e) => {
            println!("db open failed: {e:?}");
            return internal_error(None);
        }
    };

    let users = match id {
        Some(id) => db.query_as::<User>(&format!("{SELECT_USERS} where id = $1"), params![id]),
        None => db.query_as::<User>(&format!("{SELECT_USERS} order by id"), params![]),
    };

    match (id, users) {
        (Some(_), Ok(mut users)) => match users.pop() {
            Some(user) => json(200, &user),
            None => json(404, &serde_json::json!({ "error": "not found" })),
        },
        (None, Ok(users)) => json(200, &users),
        // Database messages and decode errors can name tables, columns and values: log them
        // (stdout is captured) and answer with a generic body. The SQLSTATE `code` is safe to
        // return, e.g. 42P01 (undefined_table) when schema.sql has not been applied yet.
        (_, Err(QueryAsError::Db(Error::Query(e)))) => {
            println!("query failed: {:?} {}", e.code, e.message);
            internal_error(e.code.as_deref())
        }
        (_, Err(e)) => {
            println!("query failed: {e}");
            internal_error(None)
        }
    }
}

fn internal_error(code: Option<&str>) -> anyhow::Result<Response<Body>> {
    let body = match code {
        Some(code) => serde_json::json!({ "error": "database error", "code": code }),
        None => serde_json::json!({ "error": "database error" }),
    };
    json(500, &body)
}

fn json(status: u16, body: &impl Serialize) -> anyhow::Result<Response<Body>> {
    Ok(Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(body)?))?)
}
