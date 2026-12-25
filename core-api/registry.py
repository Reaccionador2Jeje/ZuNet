"""Persistent local name registry and content client for ZNP v1.
Local compatibility service; not a distributed DNS.
"""
import argparse, json, sqlite3, pathlib, sys
sys.path.insert(0,str(pathlib.Path(__file__).resolve().parents[1]))
from zunet import fetch
from urllib.parse import urlsplit
import re
def main():
    p=argparse.ArgumentParser()
    p.add_argument("--db",default=str(pathlib.Path.home()/".local/share/zunet/names.db"))
    s=p.add_subparsers(dest="cmd",required=True)
    r=s.add_parser("register"); r.add_argument("name"); r.add_argument("peer")
    r=s.add_parser("resolve"); r.add_argument("name")
    r=s.add_parser("get"); r.add_argument("url"); r.add_argument("-o","--output")
    s.add_parser("list")
    a=p.parse_args()
    db=pathlib.Path(a.db); db.parent.mkdir(parents=True,exist_ok=True)
    with sqlite3.connect(db) as c:
        c.execute("CREATE TABLE IF NOT EXISTS names(name TEXT PRIMARY KEY,peer TEXT NOT NULL)")
        if a.cmd=="register":
            if not re.fullmatch(r"[a-z0-9-]+\.zu",a.name): p.error("invalid name")
            host,port=a.peer.rsplit(":",1)
            if not host or not 1<=int(port)<=65535: p.error("invalid peer")
            c.execute("INSERT INTO names VALUES (?,?) ON CONFLICT(name) DO UPDATE SET peer=excluded.peer",(a.name,a.peer))
        elif a.cmd=="list":
            print(json.dumps(dict(c.execute("SELECT name,peer FROM names ORDER BY name"))))
        else:
            name=a.name if a.cmd=="resolve" else urlsplit(a.url).hostname
            row=c.execute("SELECT peer FROM names WHERE name=?",(name,)).fetchone()
            if not row: p.error("unknown name")
            if a.cmd=="resolve": print(row[0])
            else:
                b=fetch(row[0],a.url)
                if a.output: pathlib.Path(a.output).write_bytes(b)
                else: sys.stdout.buffer.write(b)
if __name__=="__main__": main()
