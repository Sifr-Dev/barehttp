<div align="center">

<img src="assets/banner.svg" alt="barehttp — static file HTTP/1.1 server" width="100%">

# barehttp

```text
████   ███  ████  █████ █   █ █████ █████ ████
█   █ █   █ █   █ █     █   █   █     █   █   █
████  █████ ████  ████  █████   █     █   ████
█   █ █   █ █  █  █     █   █   █     █   █
████  █   █ █   █ █████ █   █   █     █   █
```

**Zero-dependency static file HTTP/1.1 server in Rust — no crates, no async runtime.**

<p>
  <img alt="Rust 2021" src="https://img.shields.io/badge/RUST-2021-dea584?style=for-the-badge&logo=rust&logoColor=white&labelColor=05070a">
  <img alt="Build: Cargo" src="https://img.shields.io/badge/BUILD-CARGO-c8cdd7?style=for-the-badge&labelColor=05070a">
  <img alt="Tests: 37 passing" src="https://img.shields.io/badge/TESTS-37_PASSING-39c5cf?style=for-the-badge&labelColor=05070a">
  <img alt="License MIT" src="https://img.shields.io/badge/LICENSE-MIT-2ea043?style=for-the-badge&labelColor=05070a">
  <img alt="CI" src="https://github.com/Sifr-Dev/barehttp/actions/workflows/ci.yml/badge.svg">
</p>

</div>

A small static file server in Rust with no crates and no async runtime. It serves
one folder over HTTP/1.1, refuses path tricks like `../`, and answers
conditional requests.

<p align="center"><a href="README.ar.md">العربية</a> · <strong>English</strong></p>

Good for local previews, learning, and reading the code. Not for the public
internet: no TLS, no keep-alive and no access control.

## Install

```sh
git clone https://github.com/Sifr-Dev/barehttp.git
cd barehttp
cargo build --release --locked
```

The binary is `./target/release/sifr-serve`, and `cargo install --path .` puts it
on `PATH`. The crate and the command are both named `sifr-serve`; the repository
is called barehttp.

## Run it

```sh
mkdir -p /tmp/webroot
echo '<h1>index</h1>' > /tmp/webroot/index.html
echo 'body { margin: 0 }' > /tmp/webroot/style.css
./target/release/sifr-serve /tmp/webroot --port 8899 &
```

```console
$ ./target/release/sifr-serve /tmp/webroot --port 8899 &
sifr-serve root=/tmp/webroot url=http://127.0.0.1:8899/

$ curl -si localhost:8899/
HTTP/1.1 200 OK
Connection: close
Content-Type: text/html; charset=utf-8
Last-Modified: Wed, 02 Dec 2026 01:40:35 GMT
Cache-Control: no-cache
Content-Length: 15

<h1>index</h1>

$ curl -si localhost:8899/style.css | head -4
HTTP/1.1 200 OK
Connection: close
Content-Type: text/css; charset=utf-8
Last-Modified: Wed, 02 Dec 2026 01:40:35 GMT
```

The first argument is the folder to serve, and it defaults to the current
folder. `--port N` is the only option and it defaults to 8080. There is no
`--help` flag yet.

## What it does

| Request | Result |
|---|---|
| GET or HEAD for a file | 200 with the right `Content-Type` and `Content-Length`; HEAD sends no body |
| A folder | Serves its `index.html`, or 404 |
| `../` or encoded escapes | 403 if the target exists outside the folder, 404 if not, never served |
| Same `Last-Modified` in `If-Modified-Since` | 304 |
| Other methods | 405 with `Allow: GET, HEAD` |
| Bad or conflicting `Content-Length`, any `Transfer-Encoding` | 400 |
| A declared body over 64 KiB | 413 |
| A header block over 16 KiB | 431 |

A client that sends nothing for 10 seconds is dropped, so a silent peer cannot
hold a thread forever.

```console
$ curl -si localhost:8899/nope.txt | head -1
HTTP/1.1 404 Not Found
$ curl -si --path-as-is localhost:8899/../etc/passwd | head -1
HTTP/1.1 404 Not Found
$ curl -si -H 'Content-Length: 999999' localhost:8899/ | head -1
HTTP/1.1 413 Payload Too Large
$ curl -si -X POST -H 'Transfer-Encoding: chunked' localhost:8899/ | head -1
HTTP/1.1 400 Bad Request
```

## Limits

- One response per connection. No keep-alive, pipelining, HTTP/2 or TLS.
- Request bodies are never read, only their declared framing is checked. No
  uploads, ranges, compression or access control.
- One thread per connection with no pool, so a flood of slow clients costs one
  thread each for up to 10 seconds.
- `If-Modified-Since` must match the sent `Last-Modified` exactly. It is not a
  full HTTP date comparison.
- No directory listing.
- Symlinks are followed when they resolve inside the folder.
- Each file is read fully into memory before sending.

## What it does not do

- No keep-alive, pipelining or byte ranges.
- No thread pool or event loop.
- No directory listings and no custom error pages.
- No TLS termination.
- No `--help` or `--version` flag.

## Performance

About 13,000 requests per second for a 12-byte file with one local client
(median 0.074 ms). That is one client and no pipelining; concurrent load was not
measured. Method and hardware are in [docs/benchmarks.md](docs/benchmarks.md).

## Testing

```sh
cargo build --locked
cargo test --locked
cargo test --release --locked
```

```console
$ cargo test --locked
running 37 tests
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

37 tests, including real loopback exchanges on ephemeral ports for framing,
fragmented headers, traversal and conditional requests. The recorded runs and
the status table behind them are in
[docs/verification.md](docs/verification.md); everything lives in `src/main.rs`,
with the function map in [docs/architecture.md](docs/architecture.md).

## License

MIT, see [LICENSE](LICENSE).

---

<p align="center">
  <img src="assets/negative-mark.svg" alt="Negative mark" width="40" height="40"><br>
  <a href="README.ar.md">العربية</a>
</p>
