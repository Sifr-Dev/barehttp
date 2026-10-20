# Architecture

**English** | [العربية](ar/architecture.md)

The whole server is `src/main.rs`. There is no module split: the code is small
enough to read in one pass, and splitting it would add file navigation without
adding a boundary. The only dependencies are `std::net`, `std::fs`, `std::io`,
`std::path`, `std::thread`, `std::time` and `std::str`.

| Area | Functions |
|---|---|
| Request head reading | `read_request_head`, `find_head_terminator` |
| Request parsing and framing | `parse_request_checked`, `framing_status`, `RequestError` |
| Conditional requests | `etag_for`, `if_none_match_hits`, `weak_tag`, `parse_http_date`, `days_from_civil` |
| Dates outward | `http_date`, `civil_from_days`, `now_secs` |
| Response serialization | `render`, `send` |
| Path and MIME resolution | `resolve_target`, `percent_decode`, `mime_type` |
| Connection and process | `handle`, `main` |
| Tests | `verification` and `loopback_framing` modules |

## Request lifecycle

`main` parses the arguments, canonicalizes the root, binds `TcpListener` on
`127.0.0.1`, prints one startup line and accepts in a loop. Every accepted stream
is moved to a new thread running `handle`, which owns the stream until the
response has been written and the connection closed.

`handle` runs these steps in order:

1. Set a 10 second read timeout, so an incomplete head cannot hold the thread
   indefinitely.
2. `read_request_head` buffers bytes until `CRLFCRLF`, up to `MAX_HEAD_BYTES`.
3. `parse_request_checked` turns the head into a `Request` or a `RequestError`.
4. Reject any method other than GET and HEAD with 405 and `Allow: GET, HEAD`.
5. Reject an unacceptable declared body framing with 413.
6. `resolve_target` maps the path to a file under the root or to 404/403.
7. `fs::metadata` supplies the modification time and size, which produce
   `Last-Modified` and `ETag`.
8. Evaluate `If-None-Match`, then `If-Modified-Since` if the first is absent.
9. On a match, render 304. Otherwise `fs::read` the file and render 200.

Nothing is written to the socket until the status and headers are known, so no
response can be sent twice and no error path can append a body after a 304.

## Head reading

TCP does not preserve message boundaries, so one `read()` is not one request.
`read_request_head` accumulates into a `Vec` of at most `MAX_HEAD_BYTES` (16 KiB),
searches for the four byte terminator on every iteration, and only then returns
the bytes through the end of the terminator. Anything after it is a request body
and is never passed to the parser.

Four outcomes are distinct:

| Outcome | Condition | Response |
|---|---|---|
| `Complete` | Terminator found | Parsed normally |
| `TooLarge` | 16 KiB buffered without a terminator | 431 |
| `TimedOut` | Read timed out mid-head | 400 |
| `Incomplete` | EOF or error before the terminator | 400 if any bytes arrived, silence if none |

Leading `CRLF` pairs are dropped while the buffer still starts with them, which
tolerates a stray empty line before the request line. The buffer only grows by
`READ_CHUNK` bytes per read and never past the limit, so a peer cannot make the
allocation grow without bound.

## Parsing and framing

`parse_request_checked` requires three whitespace separated tokens on the request
line: method, target and version, with version exactly `HTTP/1.1` or `HTTP/1.0`.
Header lines are split on the first colon, names and values are trimmed, and
names are matched case-insensitively. A line without a colon is ignored. The scan
stops at the blank line, so a header-looking line after the terminator is body.

Two headers decide framing:

- `Content-Length` must appear at most once, be a nonempty run of decimal digits,
  and not coexist with `Transfer-Encoding`. Contradictory declarations are always
  400, including two identical values, because accepting duplicates makes this
  parser disagree with stricter peers.
- `Transfer-Encoding` must appear once and be `identity`, and must not coexist
  with `Content-Length`. Any other coding is `UnsupportedTransferEncoding`, which
  is answered 400: the body cannot be framed without decoding it.

`framing_status` maps a declared length above `MAX_BODY_BYTES` (64 KiB) to 413.
Request bodies are never read. The answer is sent and the connection closed, so a
large upload is refused cheaply rather than buffered.

## Paths

`resolve_target` receives the raw request target and performs, in order:

1. Strip the query string at the first `?`.
2. Percent-decode the path, leaving malformed escapes as literal bytes.
3. Drop the leading `/` and join the remainder under the root.
4. Canonicalize the candidate. A failure here is 404, which covers missing files
   and paths that cannot exist.
5. Require the canonical path to start with the canonical root. `Path::starts_with`
   compares whole components, so `/srv/web` does not match `/srv/web-evil`, and
   canonicalization has already resolved symlinks. Failure is 403.
6. If the result is a directory, canonicalize `index.html` inside it, check it
   against the root again, and use it. Failure is 404 or 403.
7. Require the result to be a regular file. Anything else is 404, so a FIFO cannot
   block a worker thread.

The difference between 403 and 404 follows from what exists: a path that resolves
outside the root to an existing file is a forbidden target, while a path that
resolves outside the root to nothing is simply not found. Neither body is ever
read.

## Conditional requests

A representation's validators are derived from its metadata:

- `Last-Modified` is `http_date(mtime)` with one second resolution.
- `ETag` is `"{mtime:x}-{size:x}"`, a strong tag: an edit that changes either the
  modification time or the size changes it.

`If-None-Match` is evaluated first, with weak comparison as the method requires:
`W/` prefixes are stripped from both sides, the tag values are compared exactly,
and a comma separated list matches if any member matches. `*` matches any existing
representation. A match returns 304.

When `If-None-Match` is absent, `If-Modified-Since` is parsed as an IMF-fixdate and
compared as an instant: the representation is unchanged when its mtime is at or
before the given date. The parser rejects the obsolete RFC 850 and asctime forms,
impossible dates such as 31 February, and impossible clock values; an unparsable
date is ignored rather than treated as a match.

A 304 repeats `ETag`, `Last-Modified` and `Cache-Control`, carries no body, and
carries no `Content-Length`, because it has no body to delimit.

## Responses

`render` builds the response in a fixed order:

```text
HTTP/1.1 <status> <reason>
Date: <IMF-fixdate>
Connection: close
<response headers>
Content-Length: <n>          (omitted on 304)
<blank line>
<body>                       (omitted for HEAD and 304)
```

`send` computes the `Date` value once and writes the serialized bytes with a single
`write_all`. HEAD runs exactly the same path as GET and suppresses only the body,
so its `Content-Length` describes what a GET would return.

## Concurrency and memory

There is no pool and no queue inside the process. `TcpListener` accepts, and each
connection gets a thread. Memory per idle connection is the thread stack plus the
head buffer, which grows only as bytes arrive and is freed when `handle` returns.

A response holds the file twice at peak: once as the `Vec` returned by `fs::read`
and once inside the serialized output buffer. Peak memory is therefore roughly
twice the file size per in-flight response, and roughly twice the file size times
the number of concurrent large transfers for the process. This is measured in
[benchmarks.md](benchmarks.md).

## Error mapping

| Condition | Status |
|---|---|
| Bad request line, version, UTF-8, header framing | 400 |
| Path resolves outside the root to an existing target | 403 |
| Missing file, missing index, non-regular file | 404 |
| Method other than GET or HEAD | 405 |
| Declared body above 64 KiB | 413 |
| Head above 16 KiB | 431 |

Every error body is plain text and has a matching `Content-Length`, except on a
HEAD request, where the body is suppressed and the length is still reported.
