import argparse
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from functools import partial
from ipaddress import IPv4Interface, ip_address
from pathlib import Path


class DevelopmentServer(ThreadingHTTPServer):
    # Allow parallel module and shader requests during a cold start.
    request_queue_size = 128

    def __init__(self, interface, port, handler):
        self.network = interface.network
        super().__init__((str(interface.ip), port), handler)

    def verify_request(self, request, client_address):
        return ip_address(client_address[0]) in self.network


class DevelopmentHandler(SimpleHTTPRequestHandler):
    def list_directory(self, path):
        self.send_error(403)

    def send_head(self):
        path = Path(self.translate_path(self.path)).resolve()
        if not path.is_relative_to(Path(self.directory).resolve()):
            self.send_error(403)
            return None
        del self.headers["If-Modified-Since"]
        return super().send_head()

    def end_headers(self):
        self.send_header("Cache-Control", "no-store, max-age=0")
        super().end_headers()


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=8765)
    parser.add_argument("--interface", type=IPv4Interface, default="127.0.0.1/8",
                        help="IPv4 address and local subnet prefix")
    args = parser.parse_args()
    port = args.port
    interface = args.interface
    if not interface.ip.is_loopback and not (
        interface.ip.is_private and not interface.ip.is_unspecified
        and interface.network.prefixlen >= 24
    ):
        parser.error("Choose a specific LAN address with a /24 or narrower prefix")
    handler = partial(DevelopmentHandler, directory=str(Path(__file__).resolve().parent / "web"))
    with DevelopmentServer(interface, port, handler) as server:
        print(f"Living in a Cell · http://{interface.ip}:{port}/")
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass
