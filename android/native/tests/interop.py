"""Exercises the actual desktop ZNP v2 server with mobile Rust transport."""
import pathlib, subprocess, tempfile, time, threading, queue
root=pathlib.Path(__file__).resolve().parents[3]
with tempfile.TemporaryDirectory() as d:
    tmp=pathlib.Path(d)
    with subprocess.Popen([str(root/"target/debug/zunet"),str(root/"example"),str(tmp/"server.key"),str(tmp/"names"),str(tmp/"node.sock")], stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True) as node:
        lines=queue.Queue()
        threading.Thread(target=lambda: [lines.put(line) for line in node.stdout],daemon=True).start()
        try:
            deadline=time.monotonic()+20
            endpoint=None
            while time.monotonic()<deadline:
                try: line=lines.get(timeout=1)
                except queue.Empty:
                    if node.poll() is not None: raise RuntimeError("desktop node exited")
                    continue
                print(line.rstrip(),flush=True)
                if line.startswith("Listening: /ip4/127.0.0.1/"):
                    endpoint=line.strip().removeprefix("Listening: ")
                    break
            assert endpoint, "No loopback QUIC listener"
            cli=root/"android/native/target/debug/check_peer"
            actual=subprocess.check_output([str(cli),str(tmp/"mobile.key"),endpoint,"index.html"],timeout=35)
            assert actual==(root/"example/index.html").read_bytes()
            assert subprocess.run([str(cli),str(tmp/"mobile.key"),endpoint,"../secret"],timeout=35,capture_output=True).returncode!=0
            print("Desktop-to-mobile ZNP v2 interoperability passed")
        finally:
            node.terminate()
            try: node.wait(timeout=10)
            except subprocess.TimeoutExpired: node.kill()
