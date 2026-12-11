//! Customer-owned databases bound to the app by name (`gcore:db`).
//!
//! The connection details stay with the host; the app only knows the binding name.

/// SQL database, `gcore:db/sql-sync`.
///
/// The interface is dialect-neutral, but the host's SQL backend is PostgreSQL: write PostgreSQL SQL
/// (`$1`, `$2`, ... placeholders, `RETURNING`, `jsonb`, ...), and error codes are PostgreSQL
/// SQLSTATEs (e.g. `"23505"` for a unique violation, in [`DbError::code`]).
///
/// Calls are blocking. Each `query` auto-commits; each `batch` runs in one transaction.
///
/// # Examples
///
/// ```no_run
/// use fastedge::db::sql::{params, Database};
///
/// let db = Database::open("main")?;
/// let result = db.query("select id, email from users where id = $1", params![42i64])?;
/// println!("{} rows", result.row_count);
/// # Ok::<(), fastedge::db::sql::Error>(())
/// ```
///
/// With the `json` feature, rows decode into any `serde::Deserialize` type by column name:
///
/// ```ignore
/// use fastedge::db::sql::{params, Database, QueryAs};
///
/// #[derive(serde::Deserialize)]
/// struct User { id: i64, email: String, nickname: Option<String> }
///
/// let users: Vec<User> = Database::open("main")?
///     .query_as("select id, email, nickname from users where id = $1", params![42i64])?;
/// ```
pub mod sql {
    #[doc(inline)]
    pub use crate::gcore::db::sql_sync::Database;
    #[doc(inline)]
    pub use crate::gcore::db::sql_types::{Column, DbError, Error, QueryResult, Statement, Value};

    #[doc(inline)]
    pub use crate::__db_sql_params as params;

    /// Converts a Rust value into a SQL parameter [`Value`].
    ///
    /// Implemented for `bool`, `i32`, `i64`, `f64`, `&str`, `String`, `Vec<u8>` (bytea) and
    /// `Option<T>` (`None` is SQL `NULL`).
    pub trait ToSql {
        /// The parameter value.
        fn to_sql(self) -> Value;
    }

    macro_rules! to_sql {
        ($($t:ty => $v:ident),*) => {$(
            impl ToSql for $t {
                fn to_sql(self) -> Value {
                    Value::$v(self.into())
                }
            }
        )*};
    }
    to_sql!(bool => Boolean, i32 => Int32, i64 => Int64, f64 => Float64, String => Text,
        &str => Text, Vec<u8> => Bytes);

    impl<T: ToSql> ToSql for Option<T> {
        fn to_sql(self) -> Value {
            self.map_or(Value::Null, ToSql::to_sql)
        }
    }

    #[cfg(feature = "json")]
    pub use typed::{rows_as, QueryAs, QueryAsError};

    #[cfg(feature = "json")]
    mod typed {
        use super::{Database, Error, QueryResult, Value};
        use serde::de::DeserializeOwned;
        use serde_json::{Map, Value as Json};

        /// Error from [`QueryAs::query_as`].
        #[derive(Debug, thiserror::Error)]
        pub enum QueryAsError {
            /// The database or host reported an error.
            #[error("{0}")]
            Db(#[from] Error),
            /// A row didn't match the target type (missing column, wrong type).
            #[error("row decode: {0}")]
            Decode(String),
        }

        /// Typed queries: decode rows into any `serde::Deserialize` type by column name.
        pub trait QueryAs {
            /// Run one statement and decode every row into `T`.
            fn query_as<T: DeserializeOwned>(
                &self,
                sql: &str,
                params: &[Value],
            ) -> Result<Vec<T>, QueryAsError>;
        }

        impl QueryAs for Database {
            fn query_as<T: DeserializeOwned>(
                &self,
                sql: &str,
                params: &[Value],
            ) -> Result<Vec<T>, QueryAsError> {
                rows_as(self.query(sql, params)?)
            }
        }

        /// Decode every row of a result (e.g. one entry of a `batch` result) into `T`.
        ///
        /// `json`/`jsonb` columns are parsed, so a field can be a nested struct. `int8` is a
        /// JSON number, `numeric` and text-format types (timestamps, uuid, ...) are strings,
        /// `bytea` is a byte array, `NULL` is `None`.
        ///
        /// Fails with [`QueryAsError::Decode`] if two columns share a name (alias one of them),
        /// a row's length differs from the column count, or a `json`/`jsonb` value does not
        /// parse, holds a number outside the `f64` range (`1e400`), or holds an integer literal
        /// (no `.` or exponent) outside the `i64`/`u64` range. Integer literals decode exactly;
        /// numbers written with `.` or an exponent are `f64` and round like any float.
        pub fn rows_as<T: DeserializeOwned>(result: QueryResult) -> Result<Vec<T>, QueryAsError> {
            let mut names = std::collections::HashSet::with_capacity(result.columns.len());
            if let Some(c) = result
                .columns
                .iter()
                .find(|c| !names.insert(c.name.as_str()))
            {
                return Err(QueryAsError::Decode(format!(
                    "duplicate column name `{}`; alias one of the columns",
                    c.name
                )));
            }
            result
                .rows
                .into_iter()
                .map(|row| {
                    if row.len() != result.columns.len() {
                        return Err(QueryAsError::Decode(format!(
                            "row has {} values for {} columns",
                            row.len(),
                            result.columns.len()
                        )));
                    }
                    let obj = result
                        .columns
                        .iter()
                        .zip(row)
                        .map(|(c, v)| Ok((c.name.clone(), to_json(&c.name, v)?)))
                        .collect::<Result<Map<String, Json>, QueryAsError>>()?;
                    serde_json::from_value(Json::Object(obj))
                        .map_err(|e| QueryAsError::Decode(e.to_string()))
                })
                .collect()
        }

        fn to_json(column: &str, v: Value) -> Result<Json, QueryAsError> {
            Ok(match v {
                Value::Null => Json::Null,
                Value::Boolean(b) => b.into(),
                Value::Int32(i) => i.into(),
                Value::Int64(i) => i.into(),
                // JSON has no NaN/Infinity (serde_json would make them null): keep them as
                // strings so an `f64` field fails to decode instead of reading NULL.
                Value::Float64(f) if !f.is_finite() => Json::String(f.to_string()),
                Value::Float64(f) => f.into(),
                // Never fall back to a string: that would let a `String` field decode a JSON
                // value of another type.
                Value::Json(s) => {
                    let json = serde_json::from_str(&s).map_err(|e| {
                        QueryAsError::Decode(format!("column `{column}`: invalid json value: {e}"))
                    })?;
                    if let Some(n) = out_of_range_integer(&s) {
                        return Err(QueryAsError::Decode(format!(
                            "column `{column}`: json integer {n} is outside the 64-bit range"
                        )));
                    }
                    json
                }
                Value::Numeric(s) | Value::Text(s) => s.into(),
                Value::Bytes(b) => b.into(),
            })
        }

        /// serde_json (without `arbitrary_precision`) reads an integer literal outside the
        /// `i64`/`u64` range as an `f64`, silently changing its value. Finds such a literal in
        /// valid JSON. Tokens with `.` or an exponent are floats by design and are not checked.
        fn out_of_range_integer(s: &str) -> Option<&str> {
            let b = s.as_bytes();
            let (mut i, mut in_string) = (0, false);
            while i < b.len() {
                let c = b[i];
                if in_string {
                    match c {
                        b'\\' => i += 1, // skip the escaped byte
                        b'"' => in_string = false,
                        _ => {}
                    }
                    i += 1;
                } else if c == b'"' {
                    in_string = true;
                    i += 1;
                } else if c == b'-' || c.is_ascii_digit() {
                    let start = i;
                    while i < b.len()
                        && matches!(b[i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                    {
                        i += 1;
                    }
                    let n = &s[start..i];
                    let integer = !n.contains(['.', 'e', 'E']);
                    if integer && n.parse::<i64>().is_err() && n.parse::<u64>().is_err() {
                        return Some(n);
                    }
                } else {
                    i += 1;
                }
            }
            None
        }

        #[cfg(test)]
        mod tests {
            use super::super::Column;
            use super::*;
            use serde_json::json;

            fn result(columns: &[&str], rows: Vec<Vec<Value>>) -> QueryResult {
                let row_count = rows.len() as u64;
                let columns = columns
                    .iter()
                    .map(|c| Column {
                        name: c.to_string(),
                        type_name: String::new(),
                    })
                    .collect();
                QueryResult {
                    columns,
                    rows,
                    row_count,
                }
            }

            #[test]
            fn decodes_rows() {
                let r = result(
                    &["id", "name"],
                    vec![
                        vec![Value::Int64(1), Value::Text("a".into())],
                        vec![Value::Int64(2), Value::Null],
                    ],
                );
                let rows: Vec<Json> = rows_as(r).unwrap();
                assert_eq!(
                    rows,
                    [
                        json!({"id": 1, "name": "a"}),
                        json!({"id": 2, "name": null})
                    ]
                );
            }

            #[test]
            fn rejects_duplicate_column_names() {
                let r = result(&["id", "name", "id"], vec![]);
                let err = rows_as::<Json>(r).unwrap_err();
                assert!(
                    matches!(err, QueryAsError::Decode(m) if m.contains("duplicate column name `id`"))
                );
            }

            #[test]
            fn rejects_short_row() {
                let r = result(&["id", "name"], vec![vec![Value::Int64(1)]]);
                let err = rows_as::<Json>(r).unwrap_err();
                assert!(
                    matches!(err, QueryAsError::Decode(m) if m.contains("1 values for 2 columns"))
                );
            }

            #[test]
            fn rejects_long_row() {
                let r = result(
                    &["id", "name"],
                    vec![vec![Value::Int64(1), Value::Null, Value::Int64(3)]],
                );
                assert!(matches!(rows_as::<Json>(r), Err(QueryAsError::Decode(_))));
            }

            #[test]
            fn decodes_json_column() {
                let r = result(&["meta"], vec![vec![Value::Json(r#"{"a":[1,2]}"#.into())]]);
                let rows: Vec<Json> = rows_as(r).unwrap();
                assert_eq!(rows, [json!({"meta": {"a": [1, 2]}})]);
            }

            #[test]
            fn round_trips_64_bit_json_integers() {
                let text = r#"{"max":18446744073709551615,"min":-9223372036854775808,"s":"1844674407370955161700 \" 99999999999999999999"}"#;
                let r = result(&["meta"], vec![vec![Value::Json(text.into())]]);
                let rows: Vec<Json> = rows_as(r).unwrap();
                assert_eq!(rows[0]["meta"].to_string(), text);
            }

            #[test]
            fn rejects_out_of_range_json_integer() {
                let r = result(
                    &["meta"],
                    vec![vec![Value::Json(r#"{"n":[18446744073709551617]}"#.into())]],
                );
                let err = rows_as::<Json>(r).unwrap_err();
                assert!(
                    matches!(err, QueryAsError::Decode(m) if m.contains("18446744073709551617 is outside"))
                );
            }

            #[test]
            fn rejects_out_of_range_json_number() {
                let r = result(&["meta"], vec![vec![Value::Json("1e400".into())]]);
                let err = rows_as::<Json>(r).unwrap_err();
                assert!(
                    matches!(err, QueryAsError::Decode(m) if m.contains("column `meta`: invalid json"))
                );
            }
        }
    }
}

/// Builds a `&[Value]` parameter list from plain Rust values; see [`sql::ToSql`].
#[doc(hidden)]
#[macro_export]
macro_rules! __db_sql_params {
    ($($p:expr),* $(,)?) => { &[$($crate::db::sql::ToSql::to_sql($p)),*] };
}
