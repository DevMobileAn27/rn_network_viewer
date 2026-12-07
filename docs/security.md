# Connection policy

The Rust Viewer defaults to `ws://127.0.0.1:38940/rnv/network`. The SDK and Viewer share the public development pairing token `rnv_default_pairing_token_for_local_dev_001`. Set a custom 43-character token in **SDK connection → SDK setup & connection options**, save the listener, then copy fresh SDK setup and reload the React Native app.

The listener validates the Authorization bearer token, Host and Origin before accepting an SDK connection. Browser origins are rejected. Android emulator Host `10.0.2.2` is accepted for the loopback listener. LAN binds require a specific assigned RFC1918 IPv4 and an explicit private CIDR containing it; peers outside that subnet are rejected. Wildcard/public binds and IPv6 LAN are unsupported.

TLS is optional. Configure a PEM certificate chain and matching PKCS#8 key through the connection options and use a `wss` listener URL. The device must trust the certificate. Invalid certificate configuration fails startup. LAN `ws` traffic is plaintext; token authentication does not encrypt it.

Connection options are saved in local JSON preferences. Captures remain in memory until exported. Copying SDK setup copies the pairing token as well. The Viewer has no cloud upload or analytics. SDK redaction is best effort and runs in the React Native app; changing the Viewer redaction switch requires copying the new boot configuration and reloading the app.

With capture limits enabled, per-socket limits are 1 MiB per message/frame, 100 events per envelope, depth 32 / 20,000 JSON values, 30 messages/s and 4 MiB/s. Metadata and session IDs are bounded. Three malformed payloads or a session change disconnect the socket. The shared store retains at most 5,000 records / approximately 64 MiB of serialized record data. Turning off Limit capture removes payload/rate/retention budgets; the 8-connection cap and authentication remain. The socket worker queue has 64 slots and backpressures producers. These budgets do not measure total process heap usage.

MCP matches the Flutter Rust implementation: off by default, loopback-only HTTP, no bearer authentication, Host/Origin checks and five read-only tools. It allows a local client to read capture data; a model client may send that data to its provider. Use the configuration copied from Settings and treat captured content as untrusted data.

Updates preserve the original Ed25519 (macOS) / DSA (Windows) trust anchors. CI signs appcast payloads using existing repository secrets. Developer ID notarization, Windows Authenticode and real installed-app update acceptance need platform-specific release validation; ad-hoc packaging is not publisher authentication.
