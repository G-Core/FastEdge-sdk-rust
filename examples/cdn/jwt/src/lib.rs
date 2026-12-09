use std::env;
use std::time::{SystemTime, UNIX_EPOCH};
use headers::HeaderValue;
use headers::authorization::{Bearer, Credentials};

use fastedge::proxywasm::secret;
use jsonwebtoken::{decode, DecodingKey, Validation};
use proxy_wasm::traits::*;
use proxy_wasm::types::*;
use serde::Deserialize;

proxy_wasm::main! {{
    proxy_wasm::set_log_level(LogLevel::Trace);
    proxy_wasm::set_root_context(|_| -> Box<dyn RootContext> { Box::new(HttpHeadersRoot) });
}}

struct HttpHeadersRoot;

impl Context for HttpHeadersRoot {}

impl RootContext for HttpHeadersRoot {
    fn create_http_context(&self, _context_id: u32) -> Option<Box<dyn HttpContext>> {
        Some(Box::new(HttpHeaders {}))
    }

    fn get_type(&self) -> Option<ContextType> {
        Some(ContextType::HttpContext)
    }
}

struct HttpHeaders {}

impl Context for HttpHeaders {}

const UNAUTHORIZED: u32 = 401;
const FORBIDDEN: u32 = 403;
const INTERNAL_SERVER_ERROR: u32 = 500;

#[derive(Debug, Deserialize, Default)]
struct Claims {
    exp: u64,
    /// Declared so that a malformed `aud` (e.g. `["other-service", 1]`) fails
    /// to decode: jsonwebtoken skips its audience check for an `aud` it cannot
    /// parse, so without this such a token would be accepted.
    #[serde(default)]
    #[allow(dead_code)]
    aud: Option<Audience>,
}

/// The two forms RFC 7519 allows for `aud`: one string or an array of strings.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Audience {
    #[allow(dead_code)]
    One(String),
    #[allow(dead_code)]
    Many(Vec<String>),
}

impl HttpContext for HttpHeaders {
    fn on_http_request_headers(&mut self, _: usize, _: bool) -> Action {
        let Ok(Some(secret)) = secret::get("secret") else {
            println!("'secret' param not set");
            self.send_http_response(INTERNAL_SERVER_ERROR, vec![], Some(b"App misconfigured"));
            return Action::Pause;
        };
        let Some(value) = self.get_http_request_header("Authorization") else {
            println!("No auth header");
            self.send_http_response(UNAUTHORIZED, vec![], Some(b"No Authorization header"));
            return Action::Pause;
        };

       if value.is_empty() {
            println!("Auth header is empty");
            self.send_http_response(UNAUTHORIZED, vec![], Some(b"No Authorization header"));
            return Action::Pause;
        };

        let Ok(header) = value.parse::<HeaderValue>() else {
            println!("Auth header is invalid");
            self.send_http_response(UNAUTHORIZED, vec![], Some(b"Invalid Authorization header"));
            return Action::Pause;
        };


        let Some(bearer) = Bearer::decode(&header) else {
            println!("Auth header doesn't contain token");
            self.send_http_response(FORBIDDEN, vec![], Some(b"Token not found"));
            return Action::Pause;
        };

        let token = bearer.token();

        let decoding_key = DecodingKey::from_secret(&secret);
        let validation = validation();

        let token_data = match decode::<Claims>(token, &decoding_key, &validation) {
            Ok(token_data) => token_data,
            Err(error) => {
                // Log why, but never echo the token back to the caller.
                println!("Token is invalid: {}", error);
                self.send_http_response(FORBIDDEN, vec![], Some(b"Invalid token"));
                return Action::Pause;
            }
        };

        let claims = token_data.claims;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // RFC 7519: the token must not be accepted on or after its `exp`.
        if now >= claims.exp {
            println!("Token expired");
            self.send_http_response(FORBIDDEN, vec![], Some(b"Token expired"));
            return Action::Pause;
        }

        println!("Token ok");
        Action::Continue
    }
}

/// Signature (HS256), `nbf` and `aud` are always checked; `iss` and `aud` must
/// also match `JWT_ISSUER` and `JWT_AUDIENCE` when those are set. Set both in
/// production: without them a token signed with the same key for another
/// service is accepted. `exp` is checked separately, without leeway.
fn validation() -> Validation {
    let issuer = env::var("JWT_ISSUER").ok().filter(|v| !v.is_empty());
    let audience = env::var("JWT_AUDIENCE").ok().filter(|v| !v.is_empty());

    let mut validation = Validation::default();
    let mut required = vec!["exp"];
    validation.validate_exp = false; // checked separately, rejecting now == exp
    validation.validate_nbf = true;
    validation.leeway = 0;
    // A token naming an audience is rejected unless that audience is ours.
    validation.validate_aud = true;
    if let Some(issuer) = &issuer {
        validation.set_issuer(&[issuer]);
        required.push("iss");
    }
    if let Some(audience) = &audience {
        validation.set_audience(&[audience]);
        required.push("aud");
    }
    validation.set_required_spec_claims(&required);
    validation
}
