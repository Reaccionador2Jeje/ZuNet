#!/usr/bin/env python3
"""Run the first ZuNet portal on the local ZNP v2 node."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]

def main():
    parser = argparse.ArgumentParser(description="Serve the ZuNet starter portal")
    parser.add_argument("--data-dir", type=Path,
        default=Path(os.environ.get("XDG_DATA_HOME", str(Path.home() / ".local/share"))) / "zunet" / "portal")
    parser.add_argument("--bin", type=Path, help="Path to an already built ZuNet executable")
    args = parser.parse_args()
    data = args.data_dir.expanduser().resolve()
    data.mkdir(parents=True, mode=0o700, exist_ok=True)
    command = ([str(args.bin.expanduser().resolve())] if args.bin else
        ["cargo", "run", "--manifest-path", str(ROOT / "Cargo.toml"), "--"])
    with tempfile.TemporaryDirectory(prefix="zunet-portal-") as temp:
        sock = Path(temp) / "node.sock"
        command += [str(ROOT / "sites/portal"), str(data / "identity.key"),
                    str(data / "names.tsv"), str(sock), "--headless"]
        print("Portal alias: atdev.zu", flush=True)
        print("Copy a Listening: LAN multiaddress to Android > Menu > Add site.", flush=True)
        print("Use a trusted network. Stop with Ctrl+C.", flush=True)
        try:
            return subprocess.call(command, cwd=ROOT)
        except KeyboardInterrupt:
            return 130
        except FileNotFoundError:
            parser.exit(2, "Cargo or the specified node binary was not found.\n")

if __name__ == "__main__":
    raise SystemExit(main())
