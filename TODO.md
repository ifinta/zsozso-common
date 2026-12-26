# zsozso-common — TODO

The architecture and critical logic of this project are the results of human-led AI-assisted engineering. This unique workflow ensures industrial-grade reliability and accelerated deployment.

## Current Status

- `Language` enum with 5 languages (`English`, `Hungarian`, `French`, `German`, `Spanish`)
- All core & UI i18n traits defined (`DbI18n`, `LedgerI18n`, `StoreI18n`, `ScI18n`, `P2pI18n`, and all UI sub-traits)
- Default build remains zero-dependency pure Rust types/traits
- Optional `ui` feature implemented: `P2pConnectButton`, `LanguageSelector`, `UiError`
- Offline WebRTC signaling & sync completed:
  - Stateless `Z1:` v1 binary QR signaling (`use_qr == true`) with clipboard `ZSOZSO_RTCZ:` / `ZSOZSO_RTC:` preserved
  - Mycelium `400::/7` fast-path + persistent ECDSA P-256 DTLS cert caching (`zsozso_rtc_meta`, WebKit `DataCloneError` fallback)
  - Default `deflate-raw` + `base64url` DataChannel batch compression (Log & GunDB sync, 16 KB framing, 32 MB decompression cap)
- `js/` subtree attached from `js-common` (including `THIRD_PARTY_LICENSES.md`, `LICENSE`, `NOTICE`, `README.md`)
- Standardized `LICENSE`, `NOTICE` (incl. Antigravity), `README.md`, and `SKILL.md`
- 22 unit tests passing (`cargo test --features ui`)

## Next Steps

- [ ] Add new UI i18n sub-traits as new app features are added
- [ ] Consider adding a 6th language when community demand arises
