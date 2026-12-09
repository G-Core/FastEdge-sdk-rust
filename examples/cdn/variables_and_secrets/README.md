[← Back to examples](../../README.md)

# Variables and Secrets (CDN)

Reads `USERNAME` from environment variables and `PASSWORD` from secrets for request forwarding using the proxy-wasm ABI.

It logs the username and whether the password is set (`PASSWORD: set (<n> bytes)` or `PASSWORD: not set`), never the password itself. Both values are forwarded to the origin as `x-env-username` and `x-env-password` request headers, so only use this pattern when the upstream channel is trusted.
