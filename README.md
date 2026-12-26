# zsozso-common

A **shared Rust library** providing common types, i18n trait definitions, and optional shared Dioxus UI components for the [Iceberg Protocol](https://zsozso.info) ecosystem. Consumed by all Iceberg Protocol apps and sibling libraries (`db`, `ledger`, `store`).

The architecture and critical logic of this project are the results of human-led AI-assisted engineering. This unique workflow ensures industrial-grade reliability and accelerated deployment.

## Purpose & Features

- **Default (zero dependencies):** Pure Rust `Language` enum and i18n trait signatures. Each consuming library/app implements these traits for each supported language.
- **`ui` feature (optional):** Dioxus WebAssembly components (`P2pConnectButton`, `LanguageSelector`, `UiError`) and supporting codecs/helpers (`dioxus`, `web-sys`, `wasm-bindgen`, `js-sys`, `serde`, `serde_json`, `qrcode`, `flate2`, `base64`).

## Core Types

| Type | File | Purpose |
| --- | --- | --- |
| `Language` | `src/i18n.rs` | Enum: English, Hungarian, French, German, Spanish |
| `DbI18n` | `src/db_i18n.rs` | Trait for DB error localization |
| `LedgerI18n` | `src/ledger_i18n.rs` | Trait for ledger error localization |
| `StoreI18n` | `src/store_i18n.rs` | Trait for store error localization |
| `ScI18n` | `src/sc_i18n.rs` | Trait for SC error localization |
| `I18nLanguage` | `src/ui_i18n/mod.rs` | Base trait for all UI i18n |

## UI i18n Sub-traits

`CoreI18n`, `AuthI18n`, `KeysI18n`, `ClipboardI18n`, `StoreUiI18n`, `StellarUiI18n`, `SeaUiI18n`, `QrI18n`, `SssI18n`, `LogI18n`, `P2pI18n`, `MlmI18n`, `CyfI18n`, `ZsI18n`

## Shared UI Components (`--features ui`)

| Export | File | Purpose |
| --- | --- | --- |
| `P2pConnectButton` | `src/ui/p2p_button.rs` | Offline WebRTC P2P clipboard & QR signaling panel with Log Sync and two-way GunDB Sync |
| `LanguageSelector` | `src/ui/language_selector.rs` | Reactive 5-language selector control |
| `UiError` | `src/ui/error.rs` | Localized UI error classification and formatting |

### Offline WebRTC & Sync Protocol Highlights

- **Stateless `Z1:` QR signaling (`use_qr` enabled):** Compact binary v1 payload (`Z1:<base64url>`) embedding the 16-byte UUIDv4 `senderId`, 32-byte raw SHA-256 DTLS fingerprint, ICE credentials, and typed candidates (IPv4, IPv6/Mycelium, mDNS `.local`, TCP `tcptype`, `srflx` `raddr`/`rport`). Clipboard handshakes remain on `ZSOZSO_RTCZ:` / `ZSOZSO_RTC:`.
- **Mycelium IPv6 mode (`preferMyceliumV6`):** Fast-path `400::/7` candidate gathering and persistent ECDSA P-256 `RTCCertificate` caching in IndexedDB (`zsozso_rtc_meta`) with WebKit `DataCloneError` fallback.
- **Compressed DataChannel batches:** Log Sync and GunDB Sync compress full exported JSON payloads with `deflate-raw` + `base64url` before slicing into fixed-budget UTF-8 JSON frames (`seq`, `chunks`), with strict size caps (32 MB decompressed / 16 MB compressed base64) and intact delivery of oversized entries/nodes.

## Shared JS/WASM Subtree (`js/`)

Canonical JavaScript bridges and QR scanner assets are attached at `js/` via `git subtree` from [`js-common`](https://github.com/ifinta/js-common):

- `js/webrtc_bridge.js` (`window.__webrtc_bridge`)
- `js/qr_scanner_bridge.js` (`window.__qr_scanner_bridge`)
- `js/log_bridge.js` (parameterized via `window.__LOG_CONFIG`)
- `js/zxing_reader.js` & `js/zxing_reader.wasm`
- `js/bundle.js` (build-only bundler)

## Conventions

- Core i18n traits define method signatures only — implementations live in consuming crates
- `Language` is `#[non_exhaustive]`
- Method naming: `btn_*()` for buttons, `lbl_*()` for labels, `fmt_*()` for format helpers
- Run tests: `cargo test --features ui`

## Ecosystem

Sibling libraries: [db](https://github.com/ifinta/db), [ledger](https://github.com/ifinta/ledger), [store](https://github.com/ifinta/store), [js-common](https://github.com/ifinta/js-common)
