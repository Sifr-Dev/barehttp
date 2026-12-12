<div align="center">

<p align="center"><img src="assets/brand/product.svg" alt="barehttp" width="64" height="64"></p>

# barehttp

```text
████   ███  ████  █████ █   █ █████ █████ ████
█   █ █   █ █   █ █     █   █   █     █   █   █
████  █████ ████  ████  █████   █     █   ████
█   █ █   █ █  █  █     █   █   █     █   █
████  █   █ █   █ █████ █   █   █     █   █
```

**A static file server in Rust with no crates and no async runtime.**

<p>
  <img alt="Rust 2021" src="https://img.shields.io/badge/RUST-2021-dea584?style=for-the-badge&logo=rust&logoColor=white&labelColor=05070a">
  <img alt="Build: Cargo" src="https://img.shields.io/badge/BUILD-CARGO-c8cdd7?style=for-the-badge&labelColor=05070a">
  <img alt="Tests: 47 passing" src="https://img.shields.io/badge/TESTS-47_PASSING-39c5cf?style=for-the-badge&labelColor=05070a">
  <img alt="License MIT" src="https://img.shields.io/badge/LICENSE-MIT-2ea043?style=for-the-badge&labelColor=05070a">
  <img alt="CI" src="https://github.com/Sifr-Dev/barehttp/actions/workflows/ci.yml/badge.svg">
</p>

</div>

barehttp serves one directory of files over HTTP/1.1. It answers GET and HEAD,
maps file extensions to MIME types, resolves directory requests to `index.html`,
answers conditional requests with 304, and refuses any path that would leave the
served directory. Everything is `std`, so the release binary is a single 547 KiB
file that builds from a clean checkout without network access.

It is a reference implementation: small enough to read in one sitting, strict
about the parts of HTTP it implements, and explicit about the parts it does not.
The repository is barehttp; the crate and the binary are named `barehttp`. The
crate is not published to crates.io, because the name `barehttp` is already taken
and this project exists as a public reference rather than a package.

<p align="center"><a href="README.ar.md">العربية</a> · <strong>English</strong></p>

## Quick start

```sh
git clone https://github.com/Sifr-Dev/barehttp.git
cd barehttp
cargo build --release --locked

mkdir -p /tmp/opencode/webroot
printf '<h1>barehttp</h1>\n' > /tmp/opencode/webroot/index.html
printf 'body { margin: 0 }\n' > /tmp/opencode/webroot/style.css
./target/release/barehttp /tmp/opencode/webroot --port 8080
```

```console
$ ./target/release/barehttp /tmp/opencode/webroot --port 8080
barehttp root=/tmp/opencode/webroot url=http://127.0.0.1:8080/

$ curl -si http://127.0.0.1:8080/
HTTP/1.1 200 OK
Date: Wed, 02 Dec 2026 07:43:25 GMT
Connection: close
Content-Type: text/html; charset=utf-8
Last-Modified: Wed, 02 Dec 2026 07:43:25 GMT
ETag: "6b0fcc1d-12"
Cache-Control: no-cache
Content-Length: 18

<h1>barehttp</h1>

$ curl -si http://127.0.0.1:8080/style.css
HTTP/1.1 200 OK
Date: Wed, 02 Dec 2026 07:43:25 GMT
Connection: close
Content-Type: text/css; charset=utf-8
Last-Modified: Wed, 02 Dec 2026 07:43:25 GMT
ETag: "6b0fcc1d-13"
Cache-Control: no-cache
Content-Length: 19

body { margin: 0 }
```

The first argument is the directory to serve and defaults to the current
directory. `--port N` sets the port and defaults to 8080. `--help` prints the
usage and `--version` prints the version. The server prints one startup line with
the canonical root and the URL, then stays quiet: there is no access log.

## Why zero dependencies and a blocking model

No crate is used, not even for argument parsing or dates. That removes the
dependency graph from the trust surface, keeps the build reproducible offline, and
means every byte of protocol behaviour in this server is visible in `src/main.rs`.
The cost is that the project implements its own HTTP parsing, date formatting and
date parsing, and its own MIME table, and that it cannot pull in a TLS stack or a
router.

The server is blocking and uses one thread per connection. Static file serving is
a sequence of blocking system calls (`accept`, `read`, `metadata`, `read`,
`write_all`, `close`), so an async runtime would add a state machine, a reactor
and a dependency tree without removing any of those calls. A thread per connection
is the direct expression of the work being done, and it makes the error paths
readable. The price is thread memory and scheduler pressure under high
concurrency, which the measurements below show.

Each connection is bounded in time and memory: the request head is capped at
16 KiB, a read may not block for more than 10 seconds, a write for more than 30
seconds, and the connection closes after one response. A peer cannot grow a
buffer without bound or hold a thread forever.

## What it answers

| Request | Response |
|---|---|
| `GET /file` | 200 with `Content-Type`, `Content-Length`, `Last-Modified`, `ETag` and the body |
| `HEAD /file` | The same headers and status, with no body |
| `GET /dir/` containing `index.html` | 200 with that file |
| `GET /dir/` without `index.html` | 404 |
| `GET /missing` | 404 |
| `GET` with a matching `If-None-Match` | 304 with `ETag` and `Last-Modified`, no body, no `Content-Length` |
| `GET` with `If-Modified-Since` at or after the file time | 304, same framing |
| `POST`, `PUT`, `DELETE`, `OPTIONS`, anything else | 405 with `Allow: GET, HEAD` |
| Malformed request line, bad header, bad or duplicate `Content-Length` | 400 |
| `Transfer-Encoding` other than `identity`, or combined with `Content-Length` | 400 |
| Declared request body above 64 KiB | 413 |
| Request head above 16 KiB | 431 |
| Path that resolves outside the served directory and exists | 403 |
| Path that resolves outside the served directory and does not exist | 404 |

Real responses for every row are recorded in
[docs/verification.md](docs/verification.md).

## Conformance subset

The target is the part of RFC 9110 and RFC 9112 that a static file server needs,
not a general-purpose HTTP implementation. The exact subset:

- **Versions.** HTTP/1.1 and HTTP/1.0 requests. Responses always use an HTTP/1.1
  status line.
- **Request target.** Origin-form only (`/path`). Absolute-form and
  authority-form targets are not recognised.
- **Methods.** GET and HEAD. Method names are case-sensitive, as the grammar
  requires, so `get` is not GET.
- **Message framing.** A head is read until `CRLFCRLF`, up to 16 KiB, with
  leading empty lines before the request line ignored. Request bodies are never
  read. A body is allowed only when its declared framing is acceptable: one
  decimal `Content-Length` of at most 64 KiB, or `Transfer-Encoding: identity`
  alone.
  Duplicated or contradictory declarations, and any other transfer coding, are
  400.
- **Response framing.** Every response carries `Date`, `Connection: close` and a
  body length, except 304, which has no body and therefore no `Content-Length`.
  The connection closes after every response, so each response is self-delimiting.
- **Validators.** A strong `ETag` is derived from the file's modification time and
  size. `If-None-Match` supports a list, weak tags (`W/"..."`) and `*`, compared
  weakly. `If-Modified-Since` is parsed as an IMF-fixdate and compared as an
  instant, so any date at or after the file time is a match. When
  `If-None-Match` is present, `If-Modified-Since` is ignored.
- **Content negotiation.** None. The `Content-Type` comes from the extension
  table and `Accept` is ignored.
- **Paths.** The query string is stripped, percent escapes are decoded, and the
  candidate is canonicalized. Symlinks are followed only while they resolve
  inside the served directory. A directory resolves to `index.html`, which is
  canonicalized and checked again. Sockets, FIFOs and devices are 404.
- **Status codes.** 200, 304, 400, 403, 404, 405, 413 and 431.

## What it does not do

- No TLS. Terminate it in front of the server if traffic leaves the machine.
- No HTTP/2, no HTTP/3.
- No keep-alive, no pipelining. One request and one response per connection.
- No byte ranges. A `Range` header is ignored and the full file is sent with 200.
- No compression, no content coding.
- No CGI, no proxying, no scripting.
- No directory listing and no custom error pages.
- No uploads: request bodies are refused or ignored, never stored.
- No authentication, no access control, no `Referer` or `Host` checks.
- No access log, no metrics endpoint, no TLS certificate handling.
- No production hardening: no privilege drop, no chroot, no `setrlimit`, no
  connection pool, no rate limit.

## Limits

| Boundary | Value | Effect |
|---|---|---|
| Request head | 16 KiB | 431 |
| Declared request body | 64 KiB | 413, and the body is never read |
| Head read timeout | 10 s | 400, then close |
| Response write timeout | 30 s per write | A stalled reader cannot pin a thread past one call |
| File size | None | The whole file is buffered, about twice over, before it is sent |
| Concurrent connections | None | One thread each; memory is file size times concurrency |
| Responses per connection | 1 | `Connection: close` |

The full list, including why each number exists, is in
[docs/limits.md](docs/limits.md).

## Performance

Measured on this machine with `oha 1.17.0`: three 10 second runs per
configuration, one loopback client per connection, median reported. Other Rust
builds were running on the same machine during the runs, so the table is a floor
rather than a ceiling. Fixed directory: `test.json` (11 B), `index.html` (15 B),
`style.css` (19 B) and `large.bin` (10 MiB). AMD Ryzen 7 7435HS, 16 hardware
threads, 15 GiB RAM, Linux 7.3.6-zen1-1-zen, Rust 1.100.0, release build.

| File | Concurrency | Requests/s | Mean latency |
|---|---|---|---|
| `test.json` | 1 | 7,397 | 0.133 ms |
| `test.json` | 50 | 25,838 | 1.93 ms |
| `test.json` | 200 | 25,813 | 7.6 ms, 2.9 s worst |
| `index.html` | 50 | 29,500 | 1.69 ms |
| `style.css` | 50 | 35,899 | 1.39 ms |
| `large.bin` | 1 | 176 | 5.68 ms, 1.85 GB/s |
| `large.bin` | 8 | 193 | 41.4 ms, 2.03 GB/s |

Idle resident memory is 2.2 MB. One 10 MiB response raises the high-water mark to
22.1 MB, because the file is read into a buffer and then copied into the response
buffer. Eight concurrent 10 MiB responses reach 187 MB. For the 11 byte file,
throughput stays around 26,000 requests per second from 50 to 200 connections,
and at 200 the slowest request takes nearly three seconds because the process
runs one thread per connection and the listen backlog is 128.

The commands, the raw `oha` output and the memory method are in
[docs/benchmarks.md](docs/benchmarks.md).

## Testing

```sh
cargo build --locked
cargo test --locked
cargo test --release --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
```

```console
$ cargo test --locked
running 47 tests
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

The 47 tests are inline in `src/main.rs`: unit tests for the parser, date code,
MIME table, percent decoder, response renderer and path resolver, plus end-to-end
and framing tests that bind an ephemeral loopback port and read the real
response. The test inventory and the live transcript are in
[docs/verification.md](docs/verification.md); the function map is in
[docs/architecture.md](docs/architecture.md). The Arabic versions of these four
documents are in [docs/ar/](docs/ar/).

<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="assets/brand/lockup-horizontal-light.svg"><img src="assets/brand/lockup-horizontal-dark.svg" alt="Sifr" width="240"></picture><br><sub><a href="https://sifr.is-a.dev/p/barehttp/">barehttp</a> · part of <a href="https://sifr.is-a.dev">Sifr</a> · <a href="assets/brand/README.md">Brand assets</a></sub></p>

## License

MIT. Copyright (c) 2026 Mohamed Salahy. See [LICENSE](LICENSE).
