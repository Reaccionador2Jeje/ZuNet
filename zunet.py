import argparse, socket, socketserver, struct, json, pathlib, base64, hashlib
from urllib.parse import urlsplit
MAX=8*1024*1024
def read(s,n):
    b=bytearray()
    while len(b)<n:
        c=s.recv(n-len(b))
        if not c: raise EOFError("closed")
        b.extend(c)
    return bytes(b)
def recv(s):
    n=struct.unpack("!I",read(s,4))[0]
    if n>MAX: raise ValueError("oversize")
    return json.loads(read(s,n))
def send(s,x):
    b=json.dumps(x).encode()
    s.sendall(struct.pack("!I",len(b))+b)
class Handler(socketserver.BaseRequestHandler):
    def handle(self):
        self.request.settimeout(10)
        try:
            q=recv(self.request)
            if q["version"]!=1 or q["name"]!=self.server.name: raise ValueError("unknown name/version")
            p=(self.server.root/(q["path"].lstrip("/") or "index.html")).resolve()
            if not p.is_relative_to(self.server.root) or not p.is_file(): raise ValueError("not found")
            with p.open("rb") as f: b=f.read(4*1024*1024+1)
            if len(b)>4*1024*1024: raise ValueError("too large")
            send(self.request,{"data":base64.b64encode(b).decode(),"sha256":hashlib.sha256(b).hexdigest()})
        except (ValueError,KeyError,OSError,EOFError,TypeError) as e:
            try: send(self.request,{"error":str(e)})
            except OSError: pass
class Server(socketserver.ThreadingTCPServer):
    allow_reuse_address=True
    daemon_threads=True
def fetch(peer,url):
    u=urlsplit(url)
    if u.scheme!="zu" or not u.hostname: raise ValueError("invalid URL")
    h,p=peer.rsplit(":",1)
    with socket.create_connection((h,int(p)),timeout=10) as s:
        send(s,{"version":1,"name":u.hostname,"path":u.path})
        r=recv(s)
    if "error" in r: raise ValueError(r["error"])
    b=base64.b64decode(r["data"],validate=True)
    if hashlib.sha256(b).hexdigest()!=r["sha256"]: raise ValueError("checksum mismatch")
    return b
def main():
    p=argparse.ArgumentParser(); sub=p.add_subparsers(dest="cmd",required=True)
    s=sub.add_parser("serve"); s.add_argument("directory"); s.add_argument("--name",required=True); s.add_argument("--bind",default="127.0.0.1"); s.add_argument("--port",type=int,default=7070)
    g=sub.add_parser("get"); g.add_argument("url"); g.add_argument("--peer",required=True); g.add_argument("-o","--output")
    a=p.parse_args()
    if a.cmd=="serve":
        with Server((a.bind,a.port),Handler) as srv:
            srv.root=pathlib.Path(a.directory).resolve(strict=True); srv.name=a.name
            srv.serve_forever()
    else:
        b=fetch(a.peer,a.url)
        if a.output: pathlib.Path(a.output).write_bytes(b)
        else:
            import sys
            sys.stdout.buffer.write(b)
if __name__=="__main__": main()
