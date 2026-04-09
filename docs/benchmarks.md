# Benchmarks

Sequential loopback load with one connection per request, because the server
closes after each response. This measures handler and kernel overhead, not
concurrency.

- **Machine:** AMD Ryzen 7 7435HS (8 cores, 16 threads), 15 GiB RAM, Linux
  7.3.6-zen1-1-zen. Rust 1.100.0, release build.
- **Workload:** `GET /test.json HTTP/1.1` on a 12-byte file.
- **Sample size:** 2,000 sequential requests from a Python raw-socket client.
- **Method:** the client timer starts before `sendall` and stops when the server
  closes the connection, so connection setup and delivery are included.

```text
n=2000 min 0.052 p50 0.074 p90 0.099 p99 0.139 max 0.660 ms
mean 0.077 ms
```

That is about 13,000 requests per second with one client and no pipelining. It
says nothing about throughput under concurrent load, which I did not measure.

To repeat it:

```sh
printf '{"ok":true}' > /tmp/webroot/test.json
./target/release/sifr-serve /tmp/webroot --port 8899 &
python3 - <<'PY'
import socket, statistics, time
REQ = b"GET /test.json HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
times = []
for _ in range(2000):
    s = socket.create_connection(("127.0.0.1", 8899))
    t0 = time.perf_counter()
    s.sendall(REQ)
    data = b""
    while True:
        chunk = s.recv(65536)
        if not chunk:
            break
        data += chunk
    t1 = time.perf_counter()
    s.close()
    assert data.startswith(b"HTTP/1.1 200"), data[:40]
    times.append((t1 - t0) * 1000)
times.sort()
print(f"n={len(times)} min {times[0]:.3f} p50 {statistics.median(times):.3f} "
      f"p90 {times[int(0.9*len(times))]:.3f} p99 {times[int(0.99*len(times))]:.3f} max {times[-1]:.3f} ms")
print(f"mean {sum(times)/len(times):.3f} ms")
PY
```
