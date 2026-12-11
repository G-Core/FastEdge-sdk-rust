/*
Example app to demonstrate how to remder Markdown docs to HTML
App needs following env vars to be set:
BASE - origin server URL. Whateven passed in URL path for this app is concatenanted to BASE
*/

use fastedge::{
    body::Body,
    http::{header, Error, Method, Request, Response, StatusCode},
};
use pulldown_cmark::{CowStr, Event, Options, Parser, Tag};
use std::env;
use url::{Origin, Url};

#[fastedge::http]
fn main(req: Request<Body>) -> Result<Response<Body>, Error> {
    match req.method() {
        &Method::GET | &Method::HEAD => (),
        _ => {
            return Response::builder()
                .status(StatusCode::METHOD_NOT_ALLOWED)
                .header(header::ALLOW, "GET, HEAD")
                .body(Body::from("This method is not allowed\n"))
        }
    };

    let Ok(base) = env::var("BASE") else {
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Body::from("Misconfigured app\n"));
    };
    let base = base.trim_end_matches('/').to_string();
    // Redirects are followed only within BASE's origin (scheme, host and port).
    let Ok(allowed_origin) = Url::parse(&base).map(|url| url.origin()) else {
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Body::from("Misconfigured app\n"));
    };

    let path = req.uri().path();
    if path.is_empty() || path == "/" {
        return Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(Body::from("Missing file path\n"));
    }

    let Ok(sub_req) = Request::builder()
        .method(Method::GET)
        .header(header::USER_AGENT, "fastedge")
        .uri(base + path)
        .body(Body::empty())
    else {
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Body::empty());
    };

    let rsp = match request(sub_req, &allowed_origin) {
        Err(status) => return Response::builder().status(status).body(Body::empty()),
        Ok(s) => s,
    };
    let Ok(md) = String::from_utf8(rsp.body().to_vec()) else {
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Body::empty());
    };

    let parser = Parser::new_ext(
        md.as_str(),
        Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES,
    )
    .map(sanitize);

    let mut html = String::new();
    html.push_str("<!DOCTYPE html><html>");
    match env::var("HEAD").ok() {
        None => {}
        Some(h) => {
            html.push_str("<head>");
            html.push_str(h.as_str());
            html.push_str("</head>");
        }
    }

    html.push_str("<body>");
    pulldown_cmark::html::push_html(&mut html, parser);
    html.push_str("</body></html>");

    let rsp = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime::TEXT_HTML.to_string())
        .body(Body::from(html))?;

    Ok(rsp)
}

const MAX_REDIRECTS: u8 = 5;

fn request(req: Request<Body>, allowed_origin: &Origin) -> Result<Response<Body>, StatusCode> {
    request_inner(req, allowed_origin, 0)
}

fn request_inner(
    req: Request<Body>,
    allowed_origin: &Origin,
    depth: u8,
) -> Result<Response<Body>, StatusCode> {
    let current_url = req.uri().to_string();
    let rsp = match fastedge::send_request(req) {
        Err(error) => {
            let status_code = match error {
                fastedge::Error::UnsupportedMethod(_) => StatusCode::METHOD_NOT_ALLOWED,
                fastedge::Error::BindgenHttpError(_) => StatusCode::INTERNAL_SERVER_ERROR,
                fastedge::Error::HttpError(_) => StatusCode::INTERNAL_SERVER_ERROR,
                fastedge::Error::InvalidBody => StatusCode::BAD_REQUEST,
                fastedge::Error::InvalidStatusCode(_) => StatusCode::BAD_REQUEST,
            };
            return Err(status_code);
        }
        Ok(r) => r,
    };

    let status = rsp.status();
    if is_redirect(status) && depth < MAX_REDIRECTS {
        if let Some(location) = rsp.headers().get(header::LOCATION) {
            let location = location
                .to_str()
                .or(Err(StatusCode::INTERNAL_SERVER_ERROR))?;
            // Location may be relative: resolve it against the URL just fetched.
            let new_url = Url::parse(&current_url)
                .and_then(|current| current.join(location))
                .or(Err(StatusCode::INTERNAL_SERVER_ERROR))?;
            if new_url.origin() != *allowed_origin {
                // Log only the origin: the full URL may carry credentials or a signed query.
                println!(
                    "refusing redirect outside BASE origin: {}",
                    new_url.origin().ascii_serialization()
                );
                return Err(StatusCode::BAD_GATEWAY);
            }

            let sub_req = Request::builder()
                .method(Method::GET)
                .uri(new_url.as_str())
                .body(Body::empty())
                .or(Err(StatusCode::INTERNAL_SERVER_ERROR))?;

            return request_inner(sub_req, allowed_origin, depth + 1);
        }
    }
    if status == StatusCode::OK {
        return Ok(rsp);
    }

    Err(status)
}

// List of acceptable 300-series redirect codes.
const REDIRECT_CODES: &[StatusCode] = &[
    StatusCode::MOVED_PERMANENTLY,
    StatusCode::FOUND,
    StatusCode::SEE_OTHER,
    StatusCode::TEMPORARY_REDIRECT,
    StatusCode::PERMANENT_REDIRECT,
];

fn is_redirect(status_code: StatusCode) -> bool {
    return REDIRECT_CODES.contains(&status_code);
}

/// Makes Markdown safe to serve as HTML on this app's origin: raw HTML in the
/// document is shown as text, and links and images may only point to http(s),
/// mailto or relative URLs. Without this, a document containing `<script>` or
/// `[x](javascript:...)` runs script for anyone who opens the rendered page.
fn sanitize(event: Event<'_>) -> Event<'_> {
    match event {
        Event::Html(html) | Event::InlineHtml(html) => Event::Text(html),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => Event::Start(Tag::Link {
            link_type,
            dest_url: safe_url(dest_url),
            title,
            id,
        }),
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) => Event::Start(Tag::Image {
            link_type,
            dest_url: safe_url(dest_url),
            title,
            id,
        }),
        other => other,
    }
}

/// Keeps relative URLs and http, https and mailto ones; anything else becomes `#`.
fn safe_url(url: CowStr<'_>) -> CowStr<'_> {
    // A URL has a scheme only if a `:` comes before any `/`, `?` or `#`.
    let Some(colon) = url.find(':') else {
        return url;
    };
    if url[..colon].contains(['/', '?', '#']) {
        return url;
    }
    // Browsers ignore whitespace and control characters inside the scheme
    // ("java\tscript:"), so drop them before comparing.
    let scheme: String = url[..colon]
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .collect::<String>()
        .to_ascii_lowercase();
    match scheme.as_str() {
        "http" | "https" | "mailto" => url,
        _ => CowStr::Borrowed("#"),
    }
}
