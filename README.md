# ZuNet

**An independent network for a more personal Internet.**  
Developed by AtDev.

ZuNet is an experimental alternative to the conventional Web. It aims to let people publish websites, discover services and exchange information directly between independent computers, using its own application protocol and address scheme.

Instead of requiring every website to rely on a conventional HTTP server and DNS name, ZuNet explores peer-to-peer hosting, cryptographic identities and distributed discovery. It runs over existing IP networks; it is not a replacement for physical Internet connectivity.

> **Development status:** Early development. The Rust core, desktop navigator and Ruby SDK are not yet fully integrated. Do not expose experimental services to untrusted networks.

## What is ZuNet?

- **ZuNet Core:** a Rust peer-to-peer node built with libp2p, QUIC, Ed25519, mDNS and Kademlia.
- **ZNP:** ZuNet's application protocol for exchanging resources.
- **ZuNet Navigator:** a native C++/Qt desktop browser with a traditional toolbar, address field and navigation history.
- **ZuNet Ruby SDK:** a Ruby client, route-based static site builder and ERB template support.
- **ZuNet Names:** an early SQLite-backed local name registry; distributed signed names are planned.

Addresses use the `zu://` scheme, for example `zu://atdev.zu`. The .zu suffix is an internal naming convention, not a public DNS top-level domain.

## Quick start

### Debian / Ubuntu

Install the development dependencies:

```sh
sudo apt update
sudo apt install git python3 build-essential cmake qt6-base-dev ruby ruby-dev
```

For the Rust core, install a recent stable Rust toolchain following [rustup.rs](https://rustup.rs/).

```sh
git clone https://github.com/Reaccionador2Jeje/ZuNet.git
cd ZuNet
```

### Try a website

Start the legacy ZNP v1 server:

```sh
python3 zunet.py serve example --name atdev.zu
```

In another terminal, from the repository directory:

```sh
python3 zunet.py get zu://atdev.zu --peer 127.0.0.1:7070
```

### Build Navigator

```sh
cmake -S navigator -B navigator/build
cmake --build navigator/build
./navigator/build/zunet-navigator
```

With the legacy server running, enter `zu://atdev.zu` and use peer `127.0.0.1:7070`. Navigator currently renders a limited HTML subset, without JavaScript.

### Run the Rust peer-to-peer core

```sh
cargo run -- example identity.key
```

To run without an interactive shell, use `cargo run -- example identity.key names.tsv zunet.sock --headless`. The node serves directory indexes and rejects unsafe resource paths. Keep the process running while serving.

Run a second node with a different identity file. The node prints its peer ID and listening addresses. On a compatible local network, mDNS can discover peers automatically.

| Command | Description |
| --- | --- |
| `peers` | List connected peers |
| `dial MULTIADDR` | Connect to a peer |
| `find PEER` | Query Kademlia for nearby peer IDs |
| `get PEER index.html` | Request a published resource |
| `quit` | Stop the node |

The Rust core uses ZNP v2 and is not wire-compatible with the legacy Python implementation. Keep identity keys private and publish only files intended for other peers.

### Build a website with Ruby

```ruby
require "zunet"

app = ZuNet::Application.new
app.domain "atdev.zu"
app.get("/") { "<h1>Hello, ZuNet!</h1>" }
app.get("/status.json") { json(status: "online") }
app.build "public"
```

Try the bundled example without installing the gem:

```sh
ruby sdk/ruby/examples/app.rb public
python3 zunet.py serve public --name atdev.zu
```

The Ruby framework currently builds static files. Its network client supports ZNP v1 only.

## Repository layout

```text
ZuNet/
├── src/              Rust P2P core
├── Cargo.toml        Rust package configuration
├── zunet.py          Legacy ZNP v1 implementation
├── navigator/        Native Qt desktop browser
├── sdk/ruby/         Ruby SDK, examples and tests
├── core-api/         Local name registry
├── example/          Example website
├── installer/        Local installation script
├── tests/            Python integration tests
├── docs/             Protocol and architecture notes
└── .github/workflows/ Continuous integration
```

## Installation

After installing the build dependencies and Rust:

```sh
sh installer/install.sh
```

The installer builds the Rust core and Navigator and installs them under `$HOME/.local/bin` by default. Set PREFIX to change the destination. This is a source installer, not a prebuilt distribution package.

## Roadmap

- [x] Direct resource transfer over ZNP v1
- [x] Initial Rust/libp2p implementation
- [x] Native Navigator source code
- [x] Ruby SDK and static site builder
- [x] Persistent local name registry
- [ ] Verified encrypted multi-node integration tests
- [ ] Unified Rust API for Navigator and Ruby
- [ ] Signed distributed domain records
- [ ] Public bootstrap nodes and NAT traversal
- [ ] Full browser rendering and content isolation
- [ ] Dynamic application hosting
- [ ] Distributed search, messaging and community services
- [ ] Signed release packages and automatic updates

Checked items indicate source implementations, not certification of production readiness.

## Testing and documentation

```sh
python3 -m unittest discover -s tests -v
cargo test
ruby sdk/ruby/test/test_zunet.rb
```

- [Continuous integration](https://github.com/Reaccionador2Jeje/ZuNet/actions)
- [Legacy protocol specification](docs/protocol.md)
- [Rust core documentation](docs/rust-core.md)
- [Navigator documentation](navigator/README.md)
- [Ruby SDK documentation](sdk/ruby/README.md)
- [Production release requirements](docs/production-roadmap.md)

## Contributing

Bug reports, protocol proposals, documentation and code contributions are welcome. Open an [issue](https://github.com/Reaccionador2Jeje/ZuNet/issues) to discuss substantial changes before submitting a pull request.

## License

No license has been selected in this README. Consult the repository owner before redistributing or reusing the code.

---

**ZuNet by AtDev** — Another way to be connected.

## Android Navigator

The native Android client uses Kotlin, WebView and Rust JNI over ZNP v2. See [Android setup and limitations](android/README.md) and [APK builds](https://github.com/Reaccionador2Jeje/ZuNet/actions). The Android client uses explicitly configured peer addresses and local aliases; it does not implement global DNS or mobile hosting yet.


## First ZuNet portal

The first AtDev portal contains ten linked HTML pages: a directory, project news, learning exercises, publishing guide, glossary and a branching text adventure. No JavaScript or HTTP bridge is required.

From the updated source tree (with the Android transport fix):
```sh
python3 tools/serve_portal.py
```

Keep the node running. On ZuNet Navigator Android, select Menu → Add site, enter the alias `atdev.zu`, and copy the complete LAN QUIC multiaddress printed under Listening (not 127.0.0.1 when using a different device). Then open `zu://atdev.zu`.

This is a real self-hosted ZNP v2 site, **not a globally hosted service**. The laptop and phone must be on a reachable trusted network. There are ten pages on the same node, not ten global domains. The portal stores its persistent node identity under the user's local data directory. Stop with Ctrl+C.

For the legacy desktop navigator use `python3 zunet.py serve sites/portal --name atdev.zu` and connect to `127.0.0.1:7070` instead; it uses a different protocol.
