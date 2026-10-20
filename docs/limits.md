# Limits

**English** | [العربية](ar/limits.md)

Every boundary is a constant in `src/main.rs` or a consequence of the connection
model. This page lists them together with the mechanism that enforces each one
and what a client sees when it is crossed.

## Request head

- **16 KiB** (`MAX_HEAD_BYTES`). Reading stops at `CRLFCRLF`, so only the head is
  counted; a body never enters the buffer. A head that reaches the limit without
  a terminator is answered **431** and the connection closed.
- Leading empty lines before the request line are ignored, which RFC 9112
  permits.
- A head that ends early because the peer closed is answered **400** if any byte
  arrived, and dropped without a response if the connection was idle.
- **10 seconds** (`HEAD_READ_TIMEOUT`) per read call. More bytes arriving
  restarts the clock, so a slow but progressing client is served; a silent one is
  answered **400** and closed.

The limit is a count of buffered bytes, so it also bounds the number of headers:
the minimum header is two bytes plus separators, and no head can exceed 16 KiB in
total.

## Request body

- **64 KiB** (`MAX_BODY_BYTES`) is the largest declared `Content-Length` the
  server acknowledges. Above it the answer is **413**.
- Bodies are never read. The server answers, closes, and leaves any unread body in
  the kernel socket buffer. A client that sends a large body can therefore see a
  reset instead of a clean close after the response; this is a deliberate trade so
  an upload cannot consume server memory.
- `Transfer-Encoding` is accepted only as `identity`, and never together with
  `Content-Length`. Anything else is **400**. There is no chunked decoding.

## Responses

- **One response per connection.** Every response carries `Connection: close` and
  the socket is closed when `handle` returns. There is no keep-alive, no
  pipelining and no request queue. Each served request leaves a `TIME_WAIT` entry
  on the side that closes first, so sustained load is bounded by the kernel's
  connection table, not by the server.
- **30 seconds** (`RESPONSE_WRITE_TIMEOUT`) per write call. A client that stops
  reading mid-response cannot hold a worker thread longer than one timeout per
  attempt.
- **No file size limit.** The file is read with `fs::read` into a `Vec`, then
  copied into the serialized response buffer, so one in-flight response of size
  `n` needs about `2n` bytes. Eight concurrent 10 MiB responses were measured at
  187 MB resident (see [benchmarks.md](benchmarks.md)). A large file served to
  many clients is the fastest way to exhaust memory.

## Connections

- **One thread per connection, no pool.** Idle cost is the thread stack plus the
  head buffer. Under load the process creates as many threads as there are open
  connections, so a flood of slow clients costs memory and scheduler time rather
  than being queued.
- **Listen backlog 128.** The standard library's `TcpListener::bind` requests a
  backlog of 128 on Linux; `ss -ltn` reports it as the `Send-Q` column. Beyond
  that, new connections wait in the kernel or are refused. At 200 concurrent
  clients the measured tail latency reached 3.5 seconds.
- **Loopback only.** The listener binds `127.0.0.1`. There is no `--host` option
  and no way to bind a public interface from the command line.
- **Single-threaded accept loop.** `main` accepts and spawns; it does no I/O per
  request, but every connection still passes through one thread.

## Validators

- **`ETag` is `"{mtime:x}-{size:x}"`.** It is strong in form but derived from
  metadata, not content. Two different files with the same modification time in
  seconds and the same size collide, and a client holding the first tag can get a
  **304** for the second. A content hash would remove that; it would also read
  every file twice.
- **`Last-Modified` has one second resolution.** An edit within the same second
  that keeps the size unchanged leaves both validators identical.
- **`If-Modified-Since` accepts IMF-fixdate only.** RFC 850 and asctime dates are
  rejected, and a rejected date is ignored, so the full representation is served.
- **`If-None-Match` is compared weakly.** `W/"tag"` and `"tag"` match each other.
  The grammar allows `*` only as the whole header value; a `*` inside a list is
  treated as a literal tag and does not match.
- Conditional evaluation happens only for GET and HEAD, because every other method
  is answered **405** first.

## Paths

- **Percent-decoded to UTF-8.** Decoding is lossy: a path containing bytes that
  are not valid UTF-8 becomes U+FFFD and cannot address a file whose name has
  those bytes. Such names are unreachable over HTTP.
- **Query strings are stripped**, so `?v=1` is served as the same file.
- **Canonicalization is the traversal guard.** The candidate must exist and its
  canonical form must start with the canonical root. Symlinks inside the root are
  followed; a symlink whose target is outside is **403**.
- **`index.html` only.** A directory without that exact file is **404**. There is
  no listing fallback.
- **Regular files only.** Directories after index resolution, FIFOs, sockets and
  devices are **404**, which keeps a FIFO from blocking a worker thread.

## Process

- **Root is canonicalized once at startup.** A root that cannot be canonicalized
  exits with status 2 before binding.
- **No privilege drop, chroot, `setrlimit`, sandbox or signal handling.** Stopping
  the process is the only shutdown path; in-flight responses are cut off.
- **No logging.** The only output is the startup line; request errors are silent
  apart from the status code sent to the client.
