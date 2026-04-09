# Architecture

Everything lives in `src/main.rs`, deliberately. There is no module split because
the whole server is small enough to read in one pass, and it depends only on
`std::net`, `std::fs`, `std::io`, `std::thread` and `std::time`.

| Area | Functions |
|---|---|
| Head reading and parsing | `read_request_head`, `find_head_terminator`, `parse_request_checked` |
| Framing policy | `framing_status`, `parse_request_checked` |
| Response serialization | `render`, `send`, `http_date`, `civil_from_days` |
| Path and MIME resolution | `resolve_target`, `percent_decode`, `mime_type` |
| Connection loop and CLI | `handle`, `main` |
| Tests | `#[cfg(test)]` unit, end-to-end and loopback framing modules |

## Connection handling

`main` parses the folder and `--port`, binds a `TcpListener`, and accepts in a
loop. Each accepted stream gets a thread that sets a 10-second read timeout, then
calls `handle`. `handle` reads the request head incrementally until `CRLFCRLF`,
capped at 16 KiB, and parses it once the terminator arrives.

## Framing

`parse_request_checked` rejects a duplicated or conflicting `Content-Length`,
any `Transfer-Encoding`, and a declared body over 64 KiB. `framing_status` maps
those conditions to 400 and 413 so the connection can be answered and closed
without reading a body.

## Paths

`resolve_target` strips the query string, decodes percent escapes, joins the
result under the root, then canonicalizes the candidate and requires it to stay
under the canonical root. A request that would leave the root is answered 403
when the outside target exists and 404 when it does not. A directory resolves to
its `index.html`.

## Responses

`render` writes a fixed header order: status line, `Connection: close`,
`Content-Type`, `Last-Modified`, `Cache-Control: no-cache`, `Content-Length`.
`If-Modified-Since` is compared with the emitted `Last-Modified` string and a
match returns 304 with no body. HEAD runs the same path and drops the body.
