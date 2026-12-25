# Release gates
Do not label ZuNet production-ready until all gates pass:
- Rust build and two-node encrypted integration test.
- Signed distributed name records with explicit ownership and expiry.
- Local authenticated IPC shared by Navigator and Ruby, using Rust only.
- Browser isolation, bounded resources, safe content handling.
- Bootstrap and NAT traversal across independent networks.
- Reproducible packages, upgrades, rollback, documented threat model.
The compatibility registry is local only and uses ZNP v1. It is not a security boundary or a replacement for the signed distributed registry.
