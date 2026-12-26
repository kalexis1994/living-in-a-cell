from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from functools import partial
from pathlib import Path

if __name__ == "__main__":
    handler = partial(SimpleHTTPRequestHandler, directory=str(Path(__file__).resolve().parent / "web"))
    with ThreadingHTTPServer(("127.0.0.1", 8765), handler) as server:
        print("Living in a Cell · http://localhost:8765/lab.html")
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass
