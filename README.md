# zsozso-common

A **shared Rust library** providing common types and i18n trait definitions for the [Iceberg Protocol](https://zsozso.info) ecosystem. Consumed by all Iceberg Protocol apps and sibling libraries (db, ledger, store).

The architecture and critical logic of this project are the results of human-led AI-assisted engineering. This unique workflow ensures industrial-grade reliability and accelerated deployment.

## Purpose

Defines the `Language` enum and all i18n trait signatures. Each consuming library/app implements these traits for each supported language.

**Zero dependencies** — pure Rust types and traits only.

## Core Types

| Type | File | Purpose |
|------|------|---------|
| `Language` | `src/i18n.rs` | Enum: English, Hungarian, French, German, Spanish |
| `DbI18n` | `src/db_i18n.rs` | Trait for DB error localization |
| `LedgerI18n` | `src/ledger_i18n.rs` | Trait for ledger error localization |
| `StoreI18n` | `src/store_i18n.rs` | Trait for store error localization |
| `ScI18n` | `src/sc_i18n.rs` | Trait for SC error localization |
| `I18nLanguage` | `src/ui_i18n/mod.rs` | Composite trait for all UI i18n |

## UI i18n Sub-traits

`CoreI18n`, `AuthI18n`, `KeysI18n`, `ClipboardI18n`, `StoreUiI18n`, `StellarUiI18n`, `SeaUiI18n`, `QrI18n`, `SssI18n`, `LogI18n`, `MlmI18n`, `CyfI18n`, `ZsI18n`

## Conventions

- Traits define method signatures only — implementations live in consuming crates
- `Language` is `#[non_exhaustive]`
- Method naming: `btn_*()` for buttons, `lbl_*()` for labels, `fmt_*()` for format helpers

## Ecosystem

Sibling libraries: [db](https://github.com/ifinta/db), [ledger](https://github.com/ifinta/ledger), [store](https://github.com/ifinta/store)
