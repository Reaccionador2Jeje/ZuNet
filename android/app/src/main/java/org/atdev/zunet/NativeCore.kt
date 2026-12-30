package org.atdev.zunet

object NativeCore {
    init { System.loadLibrary("zunet_mobile") }
    external fun fetch(identity: String, address: String, path: String): ByteArray
    external fun validateEndpoint(address: String): ByteArray
    external fun identity(identity: String): ByteArray
}
