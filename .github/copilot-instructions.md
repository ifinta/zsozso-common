# Copilot Instructions — zsozso-common (shared library)

## Overview

This is a **shared Rust library** (Cargo git dependency) providing common types and i18n trait definitions for the Iceberg Protocol ecosystem. It is consumed as a Cargo git dependency by every Iceberg Protocol app (cyf, proof-of-zsozso, mlm, gun-connect, admin, merlin) and by the sibling libraries (db, ledger, store).

**This is NOT a standalone app.** It is a library crate — no `main.rs`, no `Dioxus.toml`, no PWA assets. It has **zero dependencies** beyond Rust's standard library.

## Purpose

Provides the `Language` enum and all i18n trait definitions used across the ecosystem. Each consuming library/app implements these traits for each supported language.

## Module Layout

- **`src/lib.rs`** — Re-exports all public items
- **`src/i18n.rs`** — `Language` enum (English, Hungarian, French, German, Spanish)
- **`src/db_i18n.rs`** — `DbI18n` trait: error messages for database operations
- **`src/ledger_i18n.rs`** — `LedgerI18n` trait: error messages for blockchain operations
- **`src/store_i18n.rs`** — `StoreI18n` trait: error messages for secret persistence
- **`src/sc_i18n.rs`** — `ScI18n` trait: error messages for smart contract operations
- **`src/ui_i18n/mod.rs`** — `I18nLanguage` trait + UI-layer i18n sub-traits:
  - `core_i18n.rs` — Core UI labels and buttons
  - `auth_i18n.rs` — Authentication/biometric UI
  - `keys_i18n.rs` — Key management UI
  - `clipboard_i18n.rs` — Clipboard operation messages
  - `qr_i18n.rs` — QR code scanner UI
  - `log_i18n.rs` — Log tab UI
  - `mlm_i18n.rs` — MLM/networking tab UI
  - `cyf_i18n.rs` — CYF tab UI
  - `zs_i18n.rs` — Zsozso/lock tab UI
  - `sss_i18n.rs` — Shamir's Secret Sharing UI
  - `sea_ui_i18n.rs` — SEA/GUN DB settings UI
  - `stellar_ui_i18n.rs` — Stellar blockchain UI
  - `store_ui_i18n.rs` — Store/persistence UI

## Core Types

| Type | File | Purpose |
|------|------|---------|
| `Language` | `src/i18n.rs` | Enum of supported languages (default: English) |
| `DbI18n` | `src/db_i18n.rs` | Trait for DB error localization |
| `LedgerI18n` | `src/ledger_i18n.rs` | Trait for ledger error localization |
| `StoreI18n` | `src/store_i18n.rs` | Trait for store error localization |
| `ScI18n` | `src/sc_i18n.rs` | Trait for smart contract error localization |
| `I18nLanguage` | `src/ui_i18n/mod.rs` | Composite trait for all UI i18n |

## Key Conventions

- Traits define method signatures only — implementations live in the consuming libraries/apps
- `Language` is `#[non_exhaustive]` to allow adding languages without breaking downstream
- Method naming: `btn_*()` for buttons, `lbl_*()` for labels, `fmt_*()` for format helpers
- No dependencies — pure Rust types and traits only

## Ecosystem

Part of the [Iceberg Protocol](https://zsozso.info) — a decentralized hierarchical MLM infrastructure on the Stellar blockchain.

Sibling shared libraries: `db`, `ledger`, `store`
