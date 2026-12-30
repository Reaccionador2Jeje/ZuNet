"""Validate the starter site's links and fetch each file via a real ZNP v1 node."""
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlsplit, unquote
import threading
import unittest
from zunet import Server, Handler, fetch

SITE = (Path(__file__).resolve().parents[1] / "sites/portal").resolve()

class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.urls = []
    def handle_starttag(self, tag, attrs):
        if tag in ("script", "iframe", "form"):
            raise AssertionError(f"Unsupported tag: {tag}")
        for name, value in attrs:
            if name in ("href", "src") and value:
                self.urls.append(value)

class PortalTest(unittest.TestCase):
    def test_portal_links(self):
        files = sorted(SITE.glob("*.html"))
        self.assertEqual(len(files), 10)
        for file in files:
            parser = Links()
            parser.feed(file.read_text(encoding="utf-8"))
            for value in parser.urls:
                url = urlsplit(value)
                self.assertFalse(url.scheme or url.netloc or url.query, value)
                target = (file.parent / unquote(url.path)).resolve() if url.path else file
                self.assertTrue(target.is_relative_to(SITE) and target.is_file(), (file.name, value))
        for file in SITE.rglob("*"):
            if file.is_file():
                self.assertLessEqual(file.stat().st_size, 1024 * 1024)

    def test_all_pages_over_znp_v1(self):
        with Server(("127.0.0.1", 0), Handler) as node:
            node.root = SITE
            node.name = "atdev.zu"
            thread = threading.Thread(target=node.serve_forever, daemon=True)
            thread.start()
            try:
                peer = "127.0.0.1:" + str(node.server_address[1])
                for file in sorted(SITE.rglob("*")):
                    if file.is_file():
                        with self.subTest(file=file.name):
                            url = "zu://atdev.zu/" + file.relative_to(SITE).as_posix()
                            self.assertEqual(fetch(peer, url), file.read_bytes())
                self.assertEqual(fetch(peer, "zu://atdev.zu"), (SITE / "index.html").read_bytes())
            finally:
                node.shutdown()
                thread.join()

if __name__ == "__main__":
    unittest.main()
