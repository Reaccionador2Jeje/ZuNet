import unittest, threading, tempfile, pathlib
from zunet import Server, Handler, fetch
class NetworkTest(unittest.TestCase):
    def test_transfer(self):
        with tempfile.TemporaryDirectory() as d:
            root=pathlib.Path(d)
            (root/"index.html").write_bytes(b"ZuNet")
            with Server(("127.0.0.1",0),Handler) as s:
                s.root=root; s.name="atdev.zu"
                t=threading.Thread(target=s.serve_forever,daemon=True); t.start()
                try:
                    peer="127.0.0.1:"+str(s.server_address[1])
                    self.assertEqual(fetch(peer,"zu://atdev.zu"),b"ZuNet")
                    with self.assertRaises(ValueError): fetch(peer,"zu://atdev.zu/../missing")
                finally: s.shutdown(); t.join()
