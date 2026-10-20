# Verification

**English** | [العربية](ar/verification.md)

Everything below was run against this checkout. The addresses and ports are the
ones used on this machine: the release binary serving
`/home/sifr/.cache/barehttp-tmp/webroot` on port 8917.

## Test suites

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
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s

$ cargo test --release --locked
running 47 tests
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
```

The 47 tests are inline in `src/main.rs`. Thirty-eight live in `verification` and
nine in `loopback_framing`. The framing tests bind an ephemeral loopback port,
write real bytes, and read the real response through EOF, so request splitting,
coalescing and the header limit are exercised over a socket rather than mocked.

| Group | Tests |
|---|---|
| Request line and headers | `parses_get_with_version_and_headers`, `header_name_and_value_are_trimmed_and_case_insensitive`, `parses_if_none_match`, `accepts_http_1_0_and_1_1_only`, `rejects_non_utf8_and_empty_input`, `header_scan_stops_at_the_blank_line`, `absolute_path_is_preserved_verbatim`, `method_is_case_sensitive_by_design` |
| Dates | `formats_known_epoch_instants`, `weekday_matches_the_calendar_date`, `civil_from_days_handles_leap_years_and_century_rules`, `date_output_is_always_fixed_width`, `parses_the_dates_it_formats`, `rejects_dates_that_are_not_imf_fixdate` |
| Validators | `entity_tags_are_stable_and_distinct`, `if_none_match_uses_weak_comparison_over_a_list` |
| MIME table | `maps_extensions_to_content_types` |
| Percent decoding | `decodes_percent_escapes`, `leaves_malformed_escapes_alone`, `decoded_bytes_are_lossy_utf8_not_a_panic` |
| Response framing | `renders_status_headers_and_content_length`, `head_suppresses_the_body_but_keeps_its_length`, `error_responses_report_their_body_length`, `not_modified_has_no_body_and_no_content_length` |
| Paths | `serves_a_file_inside_the_root`, `directory_request_resolves_to_index_html`, `directory_without_index_is_not_found`, `missing_file_is_not_found`, `query_string_is_ignored`, `traversal_out_of_the_root_is_rejected`, `sibling_directory_with_shared_prefix_is_rejected`, `symlinks_are_followed_only_inside_the_root`, `special_files_are_not_served` |
| End to end | `end_to_end_get_head_and_errors`, `end_to_end_conditional_request_matches_its_own_last_modified`, `end_to_end_if_none_match_round_trip`, `if_none_match_overrides_if_modified_since`, `if_modified_since_compares_instants_not_strings` |
| Framing over sockets | `headers_and_delimiters_fragmented_across_many_writes_are_served`, `coalesced_requests_only_serve_the_first_complete_head`, `malformed_content_length_is_rejected`, `duplicate_or_conflicting_content_lengths_are_rejected`, `transfer_encoding_conflicts_and_duplicates_are_rejected`, `eof_before_the_complete_delimiter_is_rejected`, `over_limit_socket_head_returns_431`, `declared_body_over_the_existing_limit_returns_413`, `unterminated_reader_input_stops_at_the_buffer_limit` |

## Reading, HEAD and errors

The directory contains `index.html` (15 B), `style.css` (19 B), `test.json`
(11 B), `empty.txt`, `sub/index.html`, `noindex/` and `large.bin` (10 MiB).

```console
$ curl -si http://127.0.0.1:8917/
HTTP/1.1 200 OK
Date: Wed, 02 Dec 2026 08:48:44 GMT
Connection: close
Content-Type: text/html; charset=utf-8
Last-Modified: Wed, 02 Dec 2026 07:30:23 GMT
ETag: "6b0fc90f-f"
Cache-Control: no-cache
Content-Length: 15

<h1>index</h1>

$ curl -sI http://127.0.0.1:8917/style.css
HTTP/1.1 200 OK
Date: Wed, 02 Dec 2026 08:48:44 GMT
Connection: close
Content-Type: text/css; charset=utf-8
Last-Modified: Wed, 02 Dec 2026 07:30:23 GMT
ETag: "6b0fc90f-13"
Cache-Control: no-cache
Content-Length: 19

$ curl -si http://127.0.0.1:8917/test.json
HTTP/1.1 200 OK
Date: Wed, 02 Dec 2026 08:48:44 GMT
Connection: close
Content-Type: application/json
Last-Modified: Wed, 02 Dec 2026 07:30:23 GMT
ETag: "6b0fc90f-b"
Cache-Control: no-cache
Content-Length: 11

{"ok":true}
$ curl -si http://127.0.0.1:8917/missing.txt
HTTP/1.1 404 Not Found
Date: Wed, 02 Dec 2026 08:48:44 GMT
Connection: close
Content-Type: text/plain
Content-Length: 14

404 not found
$ curl -si -X POST http://127.0.0.1:8917/
HTTP/1.1 405 Method Not Allowed
Date: Wed, 02 Dec 2026 08:48:44 GMT
Connection: close
Allow: GET, HEAD
Content-Type: text/plain
Content-Length: 23

405 method not allowed
```

HEAD sends the same headers with no body, including the real `Content-Length`.

## Conditional requests

`ETag` and `Last-Modified` are read from the first response and echoed back:

```console
$ curl -si -H 'If-None-Match: "6b0fc90f-f"' http://127.0.0.1:8917/
HTTP/1.1 304 Not Modified
Date: Wed, 02 Dec 2026 08:50:13 GMT
Connection: close
ETag: "6b0fc90f-f"
Last-Modified: Wed, 02 Dec 2026 07:30:23 GMT
Cache-Control: no-cache

$ curl -si -H 'If-None-Match: W/"x", W/"6b0fc90f-f"' http://127.0.0.1:8917/
HTTP/1.1 304 Not Modified
Date: Wed, 02 Dec 2026 08:50:13 GMT
Connection: close
ETag: "6b0fc90f-f"
Last-Modified: Wed, 02 Dec 2026 07:30:23 GMT
Cache-Control: no-cache

$ curl -si -H 'If-None-Match: "nope"' http://127.0.0.1:8917/ | head -1
HTTP/1.1 200 OK
$ curl -si -H 'If-Modified-Since: Wed, 02 Dec 2026 07:30:23 GMT' http://127.0.0.1:8917/
HTTP/1.1 304 Not Modified
Date: Wed, 02 Dec 2026 08:50:13 GMT
Connection: close
ETag: "6b0fc90f-f"
Last-Modified: Wed, 02 Dec 2026 07:30:23 GMT
Cache-Control: no-cache

$ curl -si -H 'If-Modified-Since: Fri, 01 Jan 2100 00:00:00 GMT' http://127.0.0.1:8917/ | head -1
HTTP/1.1 304 Not Modified
$ curl -si -H 'If-Modified-Since: Thu, 01 Jan 1970 00:00:00 GMT' http://127.0.0.1:8917/ | head -1
HTTP/1.1 200 OK
```

The 304 has no body and no `Content-Length`. A tag or date that does not match
returns the full representation. When both conditional headers are sent and
`If-None-Match` does not match, the response is 200 even if the date would match;
that precedence is covered by `if_none_match_overrides_if_modified_since`.

## Paths and traversal

A file outside the root is at `../outside/secret.txt`, and the root itself is
`/home/sifr/.cache/barehttp-tmp/webroot`:

```console
$ curl -si --path-as-is 'http://127.0.0.1:8917/../outside/secret.txt' | head -5
HTTP/1.1 403 Forbidden
Date: Wed, 02 Dec 2026 08:50:30 GMT
Connection: close
Content-Type: text/plain
Content-Length: 14
$ curl -si --path-as-is 'http://127.0.0.1:8917/%2e%2e/outside/secret.txt' | head -5
HTTP/1.1 403 Forbidden
Date: Wed, 02 Dec 2026 08:50:30 GMT
Connection: close
Content-Type: text/plain
Content-Length: 14
$ curl -si --path-as-is 'http://127.0.0.1:8917/..%2foutside%2fsecret.txt' | head -5
HTTP/1.1 403 Forbidden
Date: Wed, 02 Dec 2026 08:50:30 GMT
Connection: close
Content-Type: text/plain
Content-Length: 14
$ curl -si http://127.0.0.1:8917/noindex/ | head -1
HTTP/1.1 404 Not Found
$ curl -si http://127.0.0.1:8917/sub/ | head -1
HTTP/1.1 200 OK
$ curl -si http://127.0.0.1:8917/empty.txt
HTTP/1.1 200 OK
Date: Wed, 02 Dec 2026 08:50:30 GMT
Connection: close
Content-Type: text/plain; charset=utf-8
Last-Modified: Wed, 02 Dec 2026 07:30:23 GMT
ETag: "6b0fc90f-0"
Cache-Control: no-cache
Content-Length: 0
```

The same escape is refused in literal and percent-encoded form. A path that
resolves outside the root but does not exist is answered 404; the test
`traversal_out_of_the_root_is_rejected` accepts either status only because the
file must never be served, and this live run shows 403 for the existing case.

Symlink behaviour is covered by `symlinks_are_followed_only_inside_the_root`: a
link to a file inside the root is served through its target, a link to a file
outside is 403, and a directory whose `index.html` links outside is 403.

## Byte ranges

There is no range support. `Range` is ignored and the full representation is
returned:

```console
$ curl -si -r 0-9 http://127.0.0.1:8917/test.json
HTTP/1.1 200 OK
Date: Wed, 02 Dec 2026 08:50:30 GMT
Connection: close
Content-Type: application/json
Last-Modified: Wed, 02 Dec 2026 07:30:23 GMT
ETag: "6b0fc90f-b"
Cache-Control: no-cache
Content-Length: 11

{"ok":true}
```

## Framing limits

```console
$ curl -si -H 'Content-Length: 999999' http://127.0.0.1:8917/ | head -1
HTTP/1.1 413 Payload Too Large
$ curl -si -X POST -H 'Transfer-Encoding: chunked' http://127.0.0.1:8917/ | head -1
HTTP/1.1 400 Bad Request
$ curl -si -H 'Content-Length: 1' -H 'Content-Length: 2' http://127.0.0.1:8917/ | head -1
HTTP/1.1 400 Bad Request
```

A 17 KiB head, written by a raw socket:

```console
$ python3 - <<'PY'
import socket
s = socket.create_connection(("127.0.0.1", 8917))
s.sendall(b"GET / HTTP/1.1\r\nHost: x\r\n" + b"X-Pad: " + b"a" * 17000 + b"\r\n\r\n")
print(s.recv(200).decode(errors="replace").split("\r\n")[0])
PY
HTTP/1.1 431 Request Header Fields Too Large
```

## Large file

A 10 MiB file is served byte for byte:

```console
$ curl -sI http://127.0.0.1:8917/large.bin
HTTP/1.1 200 OK
Date: Wed, 02 Dec 2026 08:52:58 GMT
Connection: close
Content-Type: application/octet-stream
Last-Modified: Wed, 02 Dec 2026 07:30:23 GMT
ETag: "6b0fc90f-a00000"
Cache-Control: no-cache
Content-Length: 10485760

$ curl -s -o got2.bin http://127.0.0.1:8917/large.bin
$ sha256sum webroot/large.bin got2.bin
996dd35447e76ecd948560eef94943022bd44f5727b3dfc63f4d26a96e7c914a  webroot/large.bin
996dd35447e76ecd948560eef94943022bd44f5727b3dfc63f4d26a96e7c914a  got2.bin
$ cmp webroot/large.bin got2.bin && echo "byte identical"
byte identical
```

## Lints and formatting

```console
$ cargo clippy --locked --all-targets -- -D warnings
    Checking sifr-serve v0.1.0 (/home/sifr/Workspaces/sifr/repos/barehttp)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.58s

$ cargo fmt --check
$ echo $?
0
```

CI runs formatting, build, clippy, debug tests and release tests on every push and
pull request.
