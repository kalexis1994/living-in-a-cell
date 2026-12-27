import argparse
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from functools import partial
from pathlib import Path


class DevelopmentServer(ThreadingHTTPServer):
    # Allow parallel module and shader requests during a cold start.
    request_queue_size = 128


class DevelopmentHandler(SimpleHTTPRequestHandler):
    def send_head(self):
        del self.headers["If-Modified-Since"]
        return super().send_head()

    def end_headers(self):
        self.send_header("Cache-Control", "no-store, max-age=0")
        super().end_headers()


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=8765)
    port = parser.parse_args().port
    handler = partial(DevelopmentHandler, directory=str(Path(__file__).resolve().parent / "web"))
    with DevelopmentServer(("127.0.0.1", port), handler) as server:
        print(f"Living in a Cell · http://localhost:{port}/")
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass
