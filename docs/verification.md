# Verification

## Test suites

```console
$ cargo test --locked
running 37 tests
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

The 37 tests are unit, end-to-end and framing tests inside `src/main.rs`. The
end-to-end ones bind an ephemeral loopback port, send real bytes and read the
real response, so framing and socket behaviour are exercised, not mocked. The
release run repeats the same 37 tests:

```sh
cargo build --locked
cargo test --locked
cargo test --release --locked
```

CI (`.github/workflows/ci.yml`) runs those three commands.

## Live check

A release binary serving a folder with `index.html` and `style.css`:

```console
$ curl -si localhost:8899/ | head -6
HTTP/1.1 200 OK
Connection: close
Content-Type: text/html; charset=utf-8
Last-Modified: Tue, 01 Dec 2026 05:27:58 GMT
Cache-Control: no-cache
Content-Length: 15

$ curl -si localhost:8899/style.css | head -6
HTTP/1.1 200 OK
Connection: close
Content-Type: text/css; charset=utf-8
Last-Modified: Tue, 01 Dec 2026 05:27:58 GMT
Cache-Control: no-cache
Content-Length: 19

$ curl -si localhost:8899/nope.txt | head -1
HTTP/1.1 404 Not Found
$ curl -si --path-as-is localhost:8899/../etc/passwd | head -1
HTTP/1.1 404 Not Found
$ curl -si localhost:8899/%2e%2e/%2e%2e/etc/passwd | head -1
HTTP/1.1 404 Not Found

$ curl -si -X POST localhost:8899/ | head -3
HTTP/1.1 405 Method Not Allowed
Connection: close
Allow: GET, HEAD

$ curl -si -H "If-Modified-Since: Tue, 01 Dec 2026 05:27:58 GMT" localhost:8899/ | head -1
HTTP/1.1 304 Not Modified
$ curl -si -H "Content-Length: 999999" localhost:8899/ | head -1
HTTP/1.1 413 Payload Too Large
$ curl -si -X POST -H "Transfer-Encoding: chunked" localhost:8899/ | head -1
HTTP/1.1 400 Bad Request
```

With a file sitting outside the served folder, the escape that resolves to it is
refused with 403 and the encoded form with 404, so the body is never served:

```console
$ mkdir -p ../etc && echo secret > ../etc/passwd
$ curl -si --path-as-is localhost:8899/../../etc/passwd | head -1
HTTP/1.1 403 Forbidden
$ curl -si localhost:8899/%2e%2e/%2e%2e/etc/passwd | head -1
HTTP/1.1 404 Not Found
$ rm -r ../etc
```

## Header limit

A raw socket that sends more than 16 KiB of headers:

```console
$ python3 - <<'PY'
import socket
s = socket.create_connection(("127.0.0.1", 8899))
s.sendall(b"GET / HTTP/1.1\r\nHost: x\r\n" + b"X-Pad: " + b"a" * 17000 + b"\r\n\r\n")
print(s.recv(200).decode(errors="replace").split("\r\n")[0])
PY
HTTP/1.1 431 Request Header Fields Too Large
```
