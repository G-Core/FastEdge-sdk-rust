[← Back to examples](../../README.md)

# Custom Error Pages (CDN)

Intercepts 4xx and 5xx error responses and replaces them with branded HTML error pages using Handlebars templates.

## How it works

A [build script](./build.rs) runs at compile time to embed images and messages from the `public/` folder into the WASM binary (since there is no filesystem at runtime).

At runtime, when an error response is detected:
1. **on_response_headers** — sets `Content-Type` to `text/html` for error responses
2. **on_response_body** — looks up the status code in the embedded image/message maps, falls back to generic `4xx`/`5xx` templates, and renders the error page using Handlebars

## Adding a custom error page

1. Add an image: `public/images/<status>.jpg`
2. Add a message file: `public/messages/<status>.hbs` (first line = title, second line = description)
3. Recompile and deploy

## Styling

Styles are in [`public/styles.css`](./public/styles.css) — plain CSS, no build tools required. Edit directly.

## Test it

```sh
cd fastedge-test
npm install
npm test    # builds the app, then runs every fixture and the CDN resource
```

- `fixtures/*.test.json` are the scenarios; each declares the origin's error (or 200) response inline. Open a fixture in the FastEdge debugger (or VS Code) to step through it.
- `.fastedge-debug/fastedge-cdn-resource.test.json` runs the app on the response hooks of a CDN resource in front of an origin that answers 404. When you deploy, point it at your real origin.
- Build with Rust 1.99 or older for now: CDN apps do not link on Rust 1.100+ until the next proxy-wasm release.
