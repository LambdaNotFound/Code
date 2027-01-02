"""Sends streaming chat requests and counts the streams that break.

usage: stream_load.py URL SECONDS [CONCURRENCY]
A stream is good only if it ends with "data: [DONE]".
"""
import collections
import http.client
import json
import sys
import threading
import time
import urllib.parse

url = urllib.parse.urlsplit(sys.argv[1])
stop_at = time.monotonic() + float(sys.argv[2])
concurrency = int(sys.argv[3]) if len(sys.argv) > 3 else 10
body = json.dumps({
    "model": "demo",
    "stream": True,
    "max_tokens": 80,
    "ignore_eos": True,
    "messages": [{"role": "user", "content": "hello"}],
})
results = collections.Counter()
lock = threading.Lock()


def one_request() -> str:
    conn = http.client.HTTPConnection(url.hostname, url.port or 80, timeout=30)
    try:
        conn.request("POST", "/v1/chat/completions", body, {"Content-Type": "application/json"})
        reply = conn.getresponse()
        if reply.status != 200:
            return f"HTTP {reply.status}"
        last = b""
        for line in reply:
            last = line.strip() or last
        return "ok" if last == b"data: [DONE]" else "cut off mid-stream"
    except OSError as e:
        return type(e).__name__
    except http.client.HTTPException as e:
        return f"cut off mid-stream ({type(e).__name__})"
    finally:
        conn.close()


def worker() -> None:
    while time.monotonic() < stop_at:
        outcome = one_request()
        with lock:
            results[outcome] += 1
        if outcome != "ok":
            time.sleep(0.2)


threads = [threading.Thread(target=worker) for _ in range(concurrency)]
for t in threads:
    t.start()
for t in threads:
    t.join()
total = sum(results.values())
print(f"{total} requests, {total - results['ok']} failed: {dict(results)}")
