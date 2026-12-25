#!/usr/bin/env python3
import argparse, socket, struct, os, sys
def read(s,n):
    b=bytearray()
    while len(b)<n:
        c=s.recv(n-len(b))
        if not c: raise EOFError("incomplete response")
        b.extend(c)
    return bytes(b)
def main():
    p=argparse.ArgumentParser()
    p.add_argument("--socket",default=os.getenv("ZUNET_SOCKET","zunet.sock"))
    sub=p.add_subparsers(dest="op",required=True)
    g=sub.add_parser("get");g.add_argument("url")
    r=sub.add_parser("register");r.add_argument("name");r.add_argument("peer")
    a=p.parse_args()
    cmd=("GET "+a.url if a.op=="get" else "REGISTER "+a.name+" "+a.peer).encode()
    if len(cmd)>4096:p.error("command too long")
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(30);s.connect(a.socket);s.sendall(struct.pack("!I",len(cmd))+cmd)
        status,n=struct.unpack("!BI",read(s,5))
        if n>1024*1024:raise ValueError("oversize")
        data=read(s,n)
    if status:sys.exit(data.decode(errors="replace"))
    sys.stdout.buffer.write(data)
if __name__=="__main__":main()
