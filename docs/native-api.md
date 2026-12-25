# Native local API (Linux)
Run cargo run -- example identity.key names.tsv zunet.sock in a private working directory. Keep stdin open. The socket is mode 0600; the directory must also be private. Remove a stale socket only after confirming the node has stopped.
Register a trusted peer ID: python3 tools/zunetctl.py register atdev.zu PEER_ID
Fetch: python3 tools/zunetctl.py get zu://atdev.zu
Ruby: require "zunet_native"; ZuNet::NativeClient.new.get("zu://atdev.zu")
Aliases are local, not signed distributed DNS. Remote peers must be reachable through libp2p. Requests are length-prefixed UTF-8 commands, responses are status byte, big-endian u32 length and bytes. Navigator still uses legacy transport.
