# Vendored ZXing reader

The QR scanner reads codes with `zxing-wasm`, a WebAssembly build of ZXing-C++. The files are
committed here because Trunk has no npm step and the app must scan with no network. Nothing is
fetched from another site at runtime. The decision and the contract are in
[task 0120](../../../../docs/tasks/0120-scanner-zxing-wasm.md).

| Field | Value |
| --- | --- |
| Package | `zxing-wasm` |
| Version | 3.1.9 |
| License | MIT (see `LICENSE`) |
| Source | <https://registry.npmjs.org/zxing-wasm/-/zxing-wasm-3.1.9.tgz> |
| Build | reader only |

## Files

Each file is copied unchanged from the package. The test in `src/platform/zxing.rs` fails when a
hash does not match.

| File | Package path | SHA-256 |
| --- | --- | --- |
| `zxing_reader.iife.js` | `dist/iife/reader/index.js` | `456a27a109cfc6019695f19de634e8aac9e92b0b984757036de467a3c4f31057` |
| `zxing_reader.wasm` | `dist/reader/zxing_reader.wasm` | `98354cd653ca45dd875673c34ab4b0e995672f3eda758d6ab79a1ed8b77811f1` |
| `LICENSE` | `LICENSE` | `fb506e4ade12d7a9efa67c9d76a9a28c8e15d347ca49a69e48e29b40b34ad2ab` |

The script still names a CDN address as its default wasm location. The adapter always overrides
it with `locateFile`, so that address is never requested.

## Update

Download the new package, copy the same three files, update the version and the hashes in this
file and in the test, and check the gym80 sticker photo again.
