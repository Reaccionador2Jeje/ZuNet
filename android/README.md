# ZuNet Navigator for Android
Native Kotlin browser with Rust/libp2p QUIC transport over JNI, compatible with desktop ZNP v2. No Termux, HTTP gateway, root, or desktop runtime is required on the phone.

## Install
Open the repository's [Actions tab](https://github.com/Reaccionador2Jeje/ZuNet/actions), select **ZuNet Android APK**, then a successful run and download the **ZuNet-Navigator-Android** artifact ZIP. Extract the debug APK and install it on Android 7.0+ (ARM64 or x86_64). Allow the installer to install unknown apps only if you trust this repository. Debug builds are not a store-signed release; independently generated debug keys may prevent upgrading without uninstalling.

## First connection
1. Start a trusted desktop ZuNet node: `cargo run -- example identity.key names.tsv zunet.sock`. Keep it running and allow its UDP port on a trusted LAN. For an unattended node with no stdin, append `--headless` after the socket argument.
2. Copy its complete LAN multiaddress, e.g. `/ip4/192.168.1.10/udp/PORT/quic-v1/p2p/PEER_ID` (substitute the actual port and PeerID; do not use 127.0.0.1 from another device).
3. On Android, open Menu → Add site. Enter a local name such as `atdev.zu` and the multiaddress. Save.
4. Enter `zu://atdev.zu`. The native library authenticates the remote PeerID over QUIC and requests the file using ZNP v2 CBOR. The local name is your own trusted alias, not global DNS.
5. Menu includes site management, bookmarks, identity display and history clearing.

The phone can connect directly to another reachable ZNP v2 node without a particular PC running. At least one node must host the requested content. If using the desktop node, that machine must remain online.

## Build
JDK 17, Gradle 8.9, Android SDK 35, NDK 28.2.13676358, current stable Rust (at least 1.88), cargo-ndk.
From repository root:
```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/28.2.13676358"
export ANDROID_NDK_ROOT="$ANDROID_NDK_HOME"
(cd android/native && cargo ndk -t arm64-v8a -t x86_64 --platform 24 -o ../app/src/main/jniLibs build --release --lib)
gradle -p android :app:assembleDebug :app:lintDebug
```
APK: android/app/build/outputs/apk/debug/app-debug.apk.

## Architecture and limitations
The native Rust library shares the desktop wire definitions from src/wire.rs. Every request authenticates a pinned peer via QUIC, uses a persistent app-private Ed25519 identity, and has a timeout and response size cap. The Kotlin UI runs network calls away from the main thread through WebView request interception. Synthetic HTTPS origins ending in .zunet.invalid exist only internally; no HTTP service or DNS resolution is used for pages. External URL requests, JavaScript, local file access, embedded frames, forms and cookies are disabled; HTML/CSS and supported images are rendered by WebView. Query strings, public signed domain registration, automatic peer discovery, NAT traversal, relays, dynamic hosting, mobile inbound hosting, and background nodes are not implemented. Each resource opens a separate QUIC connection, so large sites may be slow. The desktop protocol limits resources to 1 MiB. Only ARM64 and x86_64 debug builds are configured. No release signing or device certification.

CI runs Rust unit tests, desktop-to-mobile interoperability checks (on Linux), Android compilation/lint, APK signature verification and ABI inspection. These do not substitute for testing on an actual phone.

Directory routes such as `zu://atdev.zu/docs/` resolve to `docs/index.html`. The protocol rejects traversal and oversized resources; the node does not return local filesystem paths in file-read errors.
