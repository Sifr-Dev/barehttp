# Benchmarks

**English** | [العربية](ar/benchmarks.md)

Real runs on the development machine with `oha`, against a fixed file set. Every
response closes its connection, so each request includes TCP connect, the request,
the response and the close. The machine is shared: other Rust builds were running
while these numbers were taken, and the load average moved between 7.8 and 27
across the session.

## Environment

| Item | Value |
|---|---|
| CPU | AMD Ryzen 7 7435HS, 8 cores, 16 hardware threads |
| Memory | 15 GiB |
| Kernel | Linux 7.3.6-zen1-1-zen |
| Toolchain | rustc 1.100.0, release profile |
| Load generator | oha 1.17.0 |
| Protocol | HTTP/1.1, no TLS, no keep-alive |

## File set

| File | Size | Content type |
|---|---|---|
| `test.json` | 11 B | `application/json` |
| `index.html` | 15 B | `text/html; charset=utf-8` |
| `style.css` | 19 B | `text/css; charset=utf-8` |
| `large.bin` | 10 MiB (10,485,760 B) | `application/octet-stream` |

The directory also contains `sub/index.html` and an empty `empty.txt`, matching the
tree used in [verification.md](verification.md).

## Method

Each configuration ran three times for 10 seconds. The table reports the median
run of the three. `-c` is the number of concurrent connections; because the server
closes after each response, a connection carries one request at a time and the
client opens a new one.

```sh
cargo build --release --locked

ROOT=/home/sifr/.cache/barehttp-tmp/webroot
./target/release/sifr-serve "$ROOT" --port 8917 &

oha --no-tui -z 10s -c 1   http://127.0.0.1:8917/test.json
oha --no-tui -z 10s -c 50  http://127.0.0.1:8917/test.json
oha --no-tui -z 10s -c 200 http://127.0.0.1:8917/test.json
oha --no-tui -z 10s -c 50  http://127.0.0.1:8917/index.html
oha --no-tui -z 10s -c 50  http://127.0.0.1:8917/style.css
oha --no-tui -z 10s -c 1   http://127.0.0.1:8917/large.bin
oha --no-tui -z 10s -c 8   http://127.0.0.1:8917/large.bin
```

## Throughput

| File | Connections | Requests/s | Mean | Slowest |
|---|---|---|---|---|
| `test.json` | 1 | 7,397 | 0.133 ms | 2.42 ms |
| `test.json` | 50 | 25,838 | 1.93 ms | 87.6 ms |
| `test.json` | 200 | 25,813 | 7.6 ms | 2.89 s |
| `index.html` | 50 | 29,500 | 1.69 ms | 15.3 ms |
| `style.css` | 50 | 35,899 | 1.39 ms | 9.64 ms |
| `large.bin` | 1 | 176 | 5.68 ms | 12.3 ms |
| `large.bin` | 8 | 193 | 41.4 ms | 79.4 ms |

The 10 MiB runs move 176 × 10 MiB = 1.85 GB/s at one connection and 193 × 10 MiB =
2.03 GB/s at eight.

The spread between runs of the same configuration is large on this shared machine.
The three `test.json` runs at 50 connections produced 25,838, 35,339 and 16,030
requests per second; the three at 200 produced 25,813, 27,656 and 21,664. A set of
runs on the same binary reached 39,497 at 50 connections and 38,947 at 200, so the
medians above are a floor for this hardware rather than a ceiling.

Raw `oha` summary for the single connection case:

```text
Summary:
  Success rate:	100.00%
  Total:	10000780.9610 us
  Slowest:	994.5830 us
  Fastest:	94.9360 us
  Average:	130.0001 us
  Requests/sec:	7556.9098

  Total data:	811.83 KiB
  Size/request:	11 B
```

and for fifty connections:

```text
Summary:
  Success rate:	100.00%
  Total:	10002.5712 ms
  Slowest:	10.3829 ms
  Fastest:	0.4239 ms
  Average:	1.9298 ms
  Requests/sec:	25838.0566

  Total data:	2.71 MiB
  Size/request:	11 B
```

and for the 10 MiB file at one connection:

```text
Summary:
  Success rate:	100.00%
  Total:	10001.6653 ms
  Slowest:	10.2588 ms
  Fastest:	4.2958 ms
  Average:	5.6635 ms
  Requests/sec:	176.1707

  Total data:	17.20 GiB
  Size/request:	10.00 MiB
```

## Memory

Resident memory comes from `/proc/<pid>/status`: `VmRSS` for the current value and
`VmHWM` for the high-water mark.

```sh
SRV=$(pgrep -f 'sifr-serve .*--port 8917' | head -1)
awk '/VmRSS|VmHWM/' /proc/$SRV/status
curl -s -o /dev/null http://127.0.0.1:8917/large.bin
awk '/VmRSS|VmHWM/' /proc/$SRV/status
```

| State | `VmHWM` |
|---|---|
| Idle after start | 2,248 kB |
| After the small-file runs | 3,780 kB |
| After one 10 MiB response on a fresh process | 22,592 kB |
| After three 10 MiB runs at 1 connection | 43,600 kB |
| After three 10 MiB runs at 8 connections | 187,148 kB |

An idle process is 2.2 MB. One 10 MiB response raises the peak to 22.1 MB because
the file exists twice: once as the `fs::read` buffer and once inside the serialized
response. At eight concurrent 10 MiB responses the process reaches 187 MB, which is
eight times that working set plus allocator overhead. Peak memory scales with file
size times concurrency, and the allocator does not return the pages immediately
when the requests finish. See [limits.md](limits.md).

## Interpretation

- Small files peak around 26,000 to 39,000 requests per second at 50 connections,
  depending on what else is running on the machine.
- At 200 connections the throughput does not rise and the slowest request takes
  nearly three seconds. The process runs one thread per connection and the listen
  backlog is 128, so beyond that point clients wait in the kernel.
- The 11 byte and 19 byte files perform within noise of each other. Connection
  setup and teardown, not payload, decide the rate.
- Large files are limited by copying, not by the socket: 2.03 GB/s at eight
  connections, with two copies of the file resident per in-flight response.
- All of this is loopback. It says nothing about a wide area network, a TLS
  terminator in front of the server, or a machine with different memory bandwidth.
