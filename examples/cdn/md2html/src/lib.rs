use proxy_wasm::traits::*;
use proxy_wasm::types::*;
use pulldown_cmark::{CowStr, Event, Options, Parser, Tag};
use std::env;

const BAD_REQUEST: u32 = 400;

proxy_wasm::main! {{
    proxy_wasm::set_log_level(LogLevel::Trace);
    proxy_wasm::set_root_context(|_| -> Box<dyn RootContext> { Box::new(HttpBodyRoot) });
}}

struct HttpBodyRoot;

impl Context for HttpBodyRoot {}

impl RootContext for HttpBodyRoot {
    fn get_type(&self) -> Option<ContextType> {
        Some(ContextType::HttpContext)
    }

    fn create_http_context(&self, _: u32) -> Option<Box<dyn HttpContext>> {
        Some(Box::new(HttpBody))
    }
}

struct HttpBody;

impl Context for HttpBody {}

impl HttpContext for HttpBody {
    fn on_http_request_headers(&mut self, _: usize, _: bool) -> Action {
        // Ask for an uncompressed body; the origin may still compress, which
        // on_http_response_headers checks.
        self.set_http_request_header("Accept-Encoding", Some("identity"));
        let Ok(base) = env::var("BASE") else {
            println!("BASE is not set - URL is not modified");
            return Action::Continue;
        };
        let url = match self.get_property(vec!["request.path"]) {
            Some(url) => match std::str::from_utf8(&url) {
                Ok(u) => u.to_string(),
                Err(e) => {
                    println!("Error parsing URL path: {}", e);
                    self.send_http_response(BAD_REQUEST, vec![], None);
                    return Action::Pause;
                }
            },
            None => {
                // should never happen
                println!("URL path is missing");
                "/".to_string()
            }
        };
        let new_url = format!("{}{}", base.trim_end_matches('/'), url);
        self.set_property(vec!["request.path"], Some(new_url.as_bytes()));
        println!("URL modified: {} -> {}", url, new_url);
        Action::Continue
    }

    fn on_http_response_headers(&mut self, _: usize, _: bool) -> Action {
        println!("On response headers");
        // The body is converted as text, so an encoded (e.g. gzip) body would
        // be corrupted: pass it through unchanged instead.
        if let Some(encoding) = self
            .get_http_response_header("Content-Encoding")
            .filter(|encoding| !encoding.trim().eq_ignore_ascii_case("identity"))
        {
            println!("Response is {} encoded, not converting", encoding);
            return Action::Continue;
        }
        if let Some(content_type) = self.get_http_response_header("Content-Type") {
            if content_type.starts_with("text/plain") || content_type.starts_with("text/markdown") {
                println!("Response is markdown, converting to HTML");
                self.set_http_response_header("Content-Length", None);
                self.set_http_response_header("Transfer-Encoding", Some("Chunked"));
                self.set_http_response_header("Content-Type", Some("text/html"));
                self.set_property(vec!["response.markdown"], Some(b"true"));
                println!("Response is markdown, converting to HTML");
            }
        }
        Action::Continue
    }

    fn on_http_response_body(&mut self, body_size: usize, end_of_stream: bool) -> Action {
        // only process markdown
        if None == self.get_property(vec!["response.markdown"]) {
            return Action::Continue;
        }

        if !end_of_stream {
            // wait for complete body
            return Action::Pause;
        }

        let Some(body_bytes) = self.get_http_response_body(0, body_size) else {
            return Action::Continue;
        };
        // Content-Type is already text/html, so never pass the original body
        // through: decode invalid UTF-8 lossily and sanitize it like the rest.
        let md = String::from_utf8_lossy(&body_bytes);

        let parser =
            Parser::new_ext(&md, Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES).map(sanitize);
        let mut html = String::new();
        html.push_str("<!DOCTYPE html><html><body>");
        pulldown_cmark::html::push_html(&mut html, parser);
        html.push_str("</body></html>");

        let body = html.as_bytes();
        self.set_http_response_body(0, body_size, body);
        println!("Converted");

        Action::Continue
    }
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
