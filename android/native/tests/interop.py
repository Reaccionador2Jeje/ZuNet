"""End-to-end ZNP v2 checks against a real, headless desktop node."""
import pathlib
import queue
import shutil
import subprocess
import tempfile
import threading
import time

ROOT = pathlib.Path(__file__).resolve().parents[3]
CLI = ROOT / "android/native/target/debug/check_peer"

with tempfile.TemporaryDirectory() as d:
    tmp = pathlib.Path(d)
    site = tmp / "site"
    site.mkdir()
    (site / "docs").mkdir()
    shutil.copytree(ROOT / "sites/portal", site / "portal")
    (site / "index.html").write_bytes((ROOT / "example/index.html").read_bytes())
    (site / "docs/index.html").write_bytes(b"<h1>Nested document</h1>")
    (site / "style.css").write_bytes(b"body { color: navy; }")
    binary = bytes(range(256)) * 4096
    (site / "binary.dat").write_bytes(binary)
    (site / "too-big.dat").write_bytes(binary + b"x")
    (tmp / "private.txt").write_bytes(b"must not be served")
    (site / "escape.txt").symlink_to(tmp / "private.txt")

    cmd = [str(ROOT / "target/debug/zunet"), str(site), str(tmp / "server.key"),
           str(tmp / "names"), str(tmp / "node.sock"), "--headless"]
    with subprocess.Popen(cmd, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, text=True) as node:
        lines = queue.Queue()
        def drain():
            for line in node.stdout:
                print(line.rstrip(), flush=True)
                lines.put(line)
        reader = threading.Thread(target=drain, daemon=True)
        reader.start()
        try:
            deadline = time.monotonic() + 20
            endpoint = None
            while time.monotonic() < deadline:
                try:
                    line = lines.get(timeout=1)
                except queue.Empty:
                    if node.poll() is not None:
                        raise RuntimeError("desktop node exited")
                    continue
                if line.startswith("Listening: /ip4/127.0.0.1/"):
                    endpoint = line.strip().removeprefix("Listening: ")
                    break
            assert endpoint, "No loopback QUIC listener"

            def request(path):
                return subprocess.run([str(CLI), str(tmp / "mobile.key"), endpoint, path],
                                      capture_output=True, timeout=35)

            def expect(path, expected):
                result = request(path)
                assert result.returncode == 0, (path, result.stderr.decode(errors="replace"))
                assert result.stdout == expected, f"Incorrect content at {path!r}"
                print(f"OK: {path!r} ({len(expected)} bytes)", flush=True)

            def reject(path, reason):
                result = request(path)
                error = result.stderr.decode(errors="replace")
                assert result.returncode != 0, f"Unexpected success at {path!r}"
                assert reason.lower() in error.lower(), (path, error)
                assert str(tmp) not in error, "The node leaked a local filesystem path"
                print(f"Rejected {path!r}: {reason}", flush=True)

            expect("/", (site / "index.html").read_bytes())
            expect("index.html", (site / "index.html").read_bytes())
            expect("/docs/", (site / "docs/index.html").read_bytes())
            expect("/style.css", (site / "style.css").read_bytes())
            expect("/binary.dat", binary)
            for page in sorted((site / "portal").glob("*")):
                if page.is_file():
                    expect("/portal/" + page.name, page.read_bytes())
            reject("/missing.html", "resource not found")
            reject("../private.txt", "invalid resource path")
            reject("/escape.txt", "invalid path")
            reject("/too-big.dat", "file too large")
            expect("/", (site / "index.html").read_bytes())
            print("Desktop-to-mobile ZNP v2 interoperability passed", flush=True)
        finally:
            if node.poll() is None:
                node.terminate()
                try:
                    node.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    node.kill()
                    node.wait(timeout=10)
            reader.join(timeout=2)
