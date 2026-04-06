### How Each Problem is Solved

| Problem | Solution |
|---------|----------|
| Language duplicated in every app + submodule | `Language` lives only in `zsozso-common` |
| i18n text changes bleed across apps | `Cargo.lock` pins exact commit; apps update when ready |
| Root files untracked by submodule | Cargo deps are versioned; libraries can declare `BRIDGE_VERSION` |
| Adding a language touches app + submodule | Add to `zsozso-common` + library i18n; apps get it via `_ =>` fallback |
| Frequent submodule updates | Normal `cargo update` / tag pinning instead |

---

## 4. Full Implementation Plan

### Decided approach
- **Scope**: Common + libraries + one reference app (proof-of-zsozso) first. Other apps later.
- **GitHub**: Create local folders only, push to GitHub manually.
- **Crate names**: `zsozso-common`, `zsozso-db`, `zsozso-ledger`, `zsozso-store`

### Files that need `crate::i18n::Language` → `zsozso_common::Language`

- **db**: `gundb/gundb.rs`, `gundb/sea.rs`, `gundb/i18n/mod.rs`, `network.rs`
- **ledger**: `stellar.rs`, `i18n/mod.rs`, `sc/mod.rs`, `sc/zsozso_sc.rs`, `sc/proof_of_zsozso_sc.rs`, `sc/i18n/mod.rs`
- **store**: `indexed_db.rs`, `local_storage.rs`, `i18n/mod.rs`

### Implementation order
1. Create `zsozso-common/`
2. Convert `db/` to lib crate
3. Convert `ledger/` to lib crate
4. Convert `store/` to lib crate
5. Update `proof-of-zsozso` as reference app
6. Update remaining 5 apps + `zsozso-dioxus`

---

## 5. Step-by-Step Code

### Step 1: Create `zsozso-common`

```bash
mkdir -p /home/ifinta/src/zsozso-common/src
cd /home/ifinta/src/zsozso-common
git init
```

#### `zsozso-common/Cargo.toml`

```toml
[package]
name = "zsozso-common"
version = "0.1.0"
edition = "2024"

[dependencies]
```

#### `zsozso-common/src/lib.rs`

```rust
mod i18n;
mod db_i18n;
mod ledger_i18n;
mod store_i18n;
mod sc_i18n;

pub use i18n::Language;
pub use db_i18n::DbI18n;
pub use ledger_i18n::LedgerI18n;
pub use store_i18n::StoreI18n;
pub use sc_i18n::ScI18n;
```

#### `zsozso-common/src/i18n.rs`

```rust
#[derive(Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub enum Language {
    #[default]
    English,
    Hungarian,
    French,
    German,
    Spanish,
}
```

#### `zsozso-common/src/db_i18n.rs`

```rust
pub trait DbI18n {
    fn read_error(&self, error: &str) -> String;
    fn write_error(&self, error: &str) -> String;
    fn subscribe_error(&self, error: &str) -> String;
    fn connection_error(&self, error: &str) -> String;
    fn sea_error(&self, error: &str) -> String;
}
```

#### `zsozso-common/src/ledger_i18n.rs`

```rust
pub trait LedgerI18n {
    fn faucet_unavailable(&self) -> &'static str;
    fn account_activated(&self) -> &'static str;
    fn faucet_error(&self, status: &str) -> String;
    fn network_error(&self, error: &str) -> String;
    fn invalid_secret_key(&self) -> &'static str;
    fn horizon_unreachable(&self, error: &str) -> String;
    fn account_not_found(&self) -> &'static str;
    fn json_error(&self, error: &str) -> String;
    fn xdr_serial_error(&self, error: &str) -> String;
    fn xdr_error(&self, error: &str) -> String;
    fn tx_accepted(&self) -> &'static str;
    fn error(&self, status: &str) -> String;
}
```

#### `zsozso-common/src/store_i18n.rs`

```rust
pub trait StoreI18n {
    fn storage_error(&self, error: &str) -> String;
    fn save_error(&self, error: &str) -> String;
    fn load_error(&self, error: &str) -> String;
}
```

#### `zsozso-common/src/sc_i18n.rs`

```rust
pub trait ScI18n {
    fn rpc_unreachable(&self, error: &str) -> String;
    fn simulation_failed(&self, detail: &str) -> String;
    fn tx_submission_failed(&self, detail: &str) -> String;
    fn tx_pending(&self) -> &'static str;
    fn tx_success(&self) -> &'static str;
    fn tx_failed(&self, detail: &str) -> String;
    fn tx_not_found(&self) -> &'static str;
    fn invalid_response(&self, detail: &str) -> String;
    fn contract_error(&self, detail: &str) -> String;
}
```

---

### Step 2: Convert `db` to library crate (`zsozso-db`)

#### `db/Cargo.toml` (NEW)

```toml
[package]
name = "zsozso-db"
version = "0.1.0"
edition = "2024"

[dependencies]
zsozso-common = { git = "git@github.com:ifinta/zsozso-common.git" }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
web-sys = { version = "0.3", features = ["Window", "Console"] }
wasm-bindgen = "0.2"
wasm-bindgen-futures = "0.4"
js-sys = "0.3"
```

#### Restructure files

```bash
cd /home/ifinta/src/db
mkdir -p src
mv mod.rs src/lib.rs
mv gundb src/gundb
mv network.rs src/network.rs
```

#### `db/src/lib.rs` (renamed from `mod.rs`, same content)

```rust
pub mod gundb;
pub mod network;

pub use gundb::*;
pub use network::*;
```

#### `db/src/gundb/i18n/mod.rs` — updated

```rust
mod english;
mod french;
mod german;
mod hungarian;
mod spanish;

use zsozso_common::Language;
pub use zsozso_common::DbI18n;
use english::EnglishDb;
use french::FrenchDb;
use german::GermanDb;
use hungarian::HungarianDb;
use spanish::SpanishDb;

/// Factory function to get the appropriate DbI18n implementation
pub fn db_i18n(lang: Language) -> Box<dyn DbI18n> {
    match lang {
        Language::English => Box::new(EnglishDb),
        Language::French => Box::new(FrenchDb),
        Language::German => Box::new(GermanDb),
        Language::Hungarian => Box::new(HungarianDb),
        Language::Spanish => Box::new(SpanishDb),
        _ => Box::new(EnglishDb), // fallback for future languages
    }
}
```

#### Each `db/src/gundb/i18n/{english,hungarian,french,german,spanish}.rs`

Change: `use super::DbI18n;` → `use zsozso_common::DbI18n;`

#### `db/src/gundb/gundb.rs`

Change: `use crate::i18n::Language;` → `use zsozso_common::Language;`

#### `db/src/gundb/sea.rs`

Change: `use crate::i18n::Language;` → `use zsozso_common::Language;`

#### `db/src/network.rs`

Change: `use crate::i18n::Language;` → `use zsozso_common::Language;`

---

### Step 3: Convert `ledger` to library crate (`zsozso-ledger`)

#### `ledger/Cargo.toml` (NEW)

```toml
[package]
name = "zsozso-ledger"
version = "0.1.0"
edition = "2024"

[dependencies]
zsozso-common = { git = "git@github.com:ifinta/zsozso-common.git" }
ed25519-dalek = "2.1"
sha2 = "0.10"
base64 = "0.22"
stellar-xdr = { version = "25.0.0", features = ["curr", "base64", "std"] }
stellar-strkey = "0.0.13"
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
rand = "0.9"
zeroize = { version = "1.8", features = ["derive"] }
web-sys = { version = "0.3", features = ["Window", "Console"] }
wasm-bindgen = "0.2"
wasm-bindgen-futures = "0.4"
js-sys = "0.3"
```

#### Restructure files

```bash
cd /home/ifinta/src/ledger
mkdir -p src
mv mod.rs src/lib.rs
mv stellar.rs src/stellar.rs
mv cyf.rs src/cyf.rs
mv i18n src/i18n
mv sc src/sc
```

#### `ledger/src/lib.rs` — same content as old `mod.rs`

```rust
mod stellar;
pub mod i18n;
pub mod sc;
pub mod cyf;

pub use stellar::StellarLedger;

/// Key pair: public address (G...) and secret key (S...)
pub struct KeyPair {
    pub public_key: String,
    pub secret_key: String,
}

/// Network selector
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NetworkEnvironment {
    Production,
    Test,
}

/// Network description for the UI
pub struct NetworkInfo {
    pub name: &'static str,
    pub has_faucet: bool,
}

/// Abstract interface for the ledger system.
#[allow(async_fn_in_trait)]
pub trait Ledger {
    fn network_info(&self) -> NetworkInfo;
    fn generate_keypair(&self) -> KeyPair;
    fn public_key_from_secret(&self, secret: &str) -> Option<String>;
    async fn activate_test_account(&self, public_key: &str) -> Result<String, String>;
    async fn build_self_payment(
        &self,
        secret_key: &str,
        amount: i64,
    ) -> Result<(String, i64), String>;
    async fn submit_transaction(&self, xdr: &str) -> Result<String, String>;
}
```

#### `ledger/src/i18n/mod.rs` — updated

```rust
mod english;
mod french;
mod german;
mod hungarian;
mod spanish;

use zsozso_common::Language;
pub use zsozso_common::LedgerI18n;
use english::EnglishLedger;
use french::FrenchLedger;
use german::GermanLedger;
use hungarian::HungarianLedger;
use spanish::SpanishLedger;

pub fn ledger_i18n(lang: Language) -> Box<dyn LedgerI18n> {
    match lang {
        Language::English => Box::new(EnglishLedger),
        Language::French => Box::new(FrenchLedger),
        Language::German => Box::new(GermanLedger),
        Language::Hungarian => Box::new(HungarianLedger),
        Language::Spanish => Box::new(SpanishLedger),
        _ => Box::new(EnglishLedger),
    }
}
```

#### Each `ledger/src/i18n/{english,...}.rs`

Change: `use super::LedgerI18n;` → `use zsozso_common::LedgerI18n;`

#### `ledger/src/sc/i18n/mod.rs` — updated

```rust
mod english;
mod french;
mod german;
mod hungarian;
mod spanish;

use zsozso_common::Language;
pub use zsozso_common::ScI18n;
use english::EnglishSc;
use french::FrenchSc;
use german::GermanSc;
use hungarian::HungarianSc;
use spanish::SpanishSc;

pub fn sc_i18n(lang: Language) -> Box<dyn ScI18n> {
    match lang {
        Language::English => Box::new(EnglishSc),
        Language::French => Box::new(FrenchSc),
        Language::German => Box::new(GermanSc),
        Language::Hungarian => Box::new(HungarianSc),
        Language::Spanish => Box::new(SpanishSc),
        _ => Box::new(EnglishSc),
    }
}
```

#### Each `ledger/src/sc/i18n/{english,...}.rs`

Change: `use super::ScI18n;` → `use zsozso_common::ScI18n;`

#### `ledger/src/stellar.rs`

Change: `use crate::i18n::Language;` → `use zsozso_common::Language;`

#### `ledger/src/sc/mod.rs`

Change:
- `use crate::i18n::Language;` → `use zsozso_common::Language;`
- `use super::NetworkEnvironment;` stays (or use `use crate::NetworkEnvironment;`)

#### `ledger/src/sc/zsozso_sc.rs`

Change:
- `use crate::i18n::Language;` → `use zsozso_common::Language;`
- `use crate::ledger::NetworkEnvironment;` → `use crate::NetworkEnvironment;`

#### `ledger/src/sc/proof_of_zsozso_sc.rs`

Same changes as `zsozso_sc.rs`.

---

### Step 4: Convert `store` to library crate (`zsozso-store`)

#### `store/Cargo.toml` (NEW)

```toml
[package]
name = "zsozso-store"
version = "0.1.0"
edition = "2024"

[dependencies]
zsozso-common = { git = "git@github.com:ifinta/zsozso-common.git" }
rexie = "0.6"
base64 = "0.22"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
web-sys = { version = "0.3", features = ["Window", "Storage", "Console"] }
wasm-bindgen = "0.2"
wasm-bindgen-futures = "0.4"
js-sys = "0.3"
```

#### Restructure files

```bash
cd /home/ifinta/src/store
mkdir -p src
mv mod.rs src/lib.rs
mv indexed_db.rs src/indexed_db.rs
mv local_storage.rs src/local_storage.rs
mv passkey.rs src/passkey.rs
mv i18n src/i18n
```

#### `store/src/lib.rs` (renamed from `mod.rs`, same content)

```rust
mod local_storage;
mod indexed_db;
pub mod passkey;
pub mod i18n;

pub use self::local_storage::LocalStorageStore;
pub use self::indexed_db::IndexedDbStore;

/// Abstract interface for secure secret key storage.
pub trait Store {
    async fn save(&self, secret: &str) -> Result<(), String>;
    async fn load(&self) -> Result<String, String>;
}
```

#### `store/src/i18n/mod.rs` — updated

```rust
mod english;
mod french;
mod german;
mod hungarian;
mod spanish;

use zsozso_common::Language;
pub use zsozso_common::StoreI18n;
use english::EnglishStore;
use french::FrenchStore;
use german::GermanStore;
use hungarian::HungarianStore;
use spanish::SpanishStore;

pub fn store_i18n(lang: Language) -> Box<dyn StoreI18n> {
    match lang {
        Language::English => Box::new(EnglishStore),
        Language::French => Box::new(FrenchStore),
        Language::German => Box::new(GermanStore),
        Language::Hungarian => Box::new(HungarianStore),
        Language::Spanish => Box::new(SpanishStore),
        _ => Box::new(EnglishStore),
    }
}
```

#### Each `store/src/i18n/{english,...}.rs`

Change: `use super::StoreI18n;` → `use zsozso_common::StoreI18n;`

#### `store/src/indexed_db.rs`

Change: `use crate::i18n::Language;` → `use zsozso_common::Language;`

#### `store/src/local_storage.rs`

Change: `use crate::i18n::Language;` → `use zsozso_common::Language;`

---

### Step 5: Update `proof-of-zsozso` (reference app)

#### Remove submodules

```bash
cd /home/ifinta/src/proof-of-zsozso
git submodule deinit -f src/db src/ledger src/store
git rm -f src/db src/ledger src/store
rm -rf .git/modules/src
rm .gitmodules
```

#### Update `Cargo.toml` — add git dependencies

Add to `[dependencies]`:

```toml
zsozso-common = { git = "git@github.com:ifinta/zsozso-common.git" }
zsozso-db = { git = "git@github.com:ifinta/db.git" }
zsozso-ledger = { git = "git@github.com:ifinta/ledger.git" }
zsozso-store = { git = "git@github.com:ifinta/store.git" }
```

#### Update `src/main.rs`

Replace:
```rust
mod db;
mod i18n;
mod ledger;
pub mod sss;
mod ui;
mod store;
```
With:
```rust
pub use zsozso_db as db;
pub use zsozso_ledger as ledger;
pub use zsozso_store as store;
mod i18n;
pub mod sss;
mod ui;
```

#### Update `src/i18n.rs`

Replace the `Language` enum definition with a re-export:

```rust
pub use zsozso_common::Language;
```

This is the critical line — all existing `crate::i18n::Language` references in
the app's own UI code continue to work because they resolve through this re-export.

---

## 6. Current i18n Implementations (for reference)

### DbI18n implementations (in `db/src/gundb/i18n/`)

**english.rs:**
```rust
use zsozso_common::DbI18n;

pub struct EnglishDb;

impl DbI18n for EnglishDb {
    fn read_error(&self, error: &str) -> String { format!("DB read error: {:?}", error) }
    fn write_error(&self, error: &str) -> String { format!("DB write error: {:?}", error) }
    fn subscribe_error(&self, error: &str) -> String { format!("DB subscription error: {:?}", error) }
    fn connection_error(&self, error: &str) -> String { format!("DB connection error: {:?}", error) }
    fn sea_error(&self, error: &str) -> String { format!("SEA crypto error: {:?}", error) }
}
```

**hungarian.rs:**
```rust
use zsozso_common::DbI18n;

pub struct HungarianDb;

impl DbI18n for HungarianDb {
    fn read_error(&self, error: &str) -> String { format!("DB olvasási hiba: {:?}", error) }
    fn write_error(&self, error: &str) -> String { format!("DB írási hiba: {:?}", error) }
    fn subscribe_error(&self, error: &str) -> String { format!("DB feliratkozási hiba: {:?}", error) }
    fn connection_error(&self, error: &str) -> String { format!("DB kapcsolódási hiba: {:?}", error) }
    fn sea_error(&self, error: &str) -> String { format!("SEA kriptográfiai hiba: {:?}", error) }
}
```

**french.rs:**
```rust
use zsozso_common::DbI18n;

pub struct FrenchDb;

impl DbI18n for FrenchDb {
    fn read_error(&self, error: &str) -> String { format!("Erreur de lecture DB : {:?}", error) }
    fn write_error(&self, error: &str) -> String { format!("Erreur d'écriture DB : {:?}", error) }
    fn subscribe_error(&self, error: &str) -> String { format!("Erreur d'abonnement DB : {:?}", error) }
    fn connection_error(&self, error: &str) -> String { format!("Erreur de connexion DB : {:?}", error) }
    fn sea_error(&self, error: &str) -> String { format!("Erreur cryptographique SEA : {:?}", error) }
}
```

**german.rs:**
```rust
use zsozso_common::DbI18n;

pub struct GermanDb;

impl DbI18n for GermanDb {
    fn read_error(&self, error: &str) -> String { format!("DB-Lesefehler: {:?}", error) }
    fn write_error(&self, error: &str) -> String { format!("DB-Schreibfehler: {:?}", error) }
    fn subscribe_error(&self, error: &str) -> String { format!("DB-Abonnementfehler: {:?}", error) }
    fn connection_error(&self, error: &str) -> String { format!("DB-Verbindungsfehler: {:?}", error) }
    fn sea_error(&self, error: &str) -> String { format!("SEA-Kryptographiefehler: {:?}", error) }
}
```

**spanish.rs:**
```rust
use zsozso_common::DbI18n;

pub struct SpanishDb;

impl DbI18n for SpanishDb {
    fn read_error(&self, error: &str) -> String { format!("Error de lectura de BD: {:?}", error) }
    fn write_error(&self, error: &str) -> String { format!("Error de escritura de BD: {:?}", error) }
    fn subscribe_error(&self, error: &str) -> String { format!("Error de suscripción de BD: {:?}", error) }
    fn connection_error(&self, error: &str) -> String { format!("Error de conexión de BD: {:?}", error) }
    fn sea_error(&self, error: &str) -> String { format!("Error criptográfico SEA: {:?}", error) }
}
```

### LedgerI18n implementations (in `ledger/src/i18n/`)

**english.rs:**
```rust
use zsozso_common::LedgerI18n;

pub struct EnglishLedger;

impl LedgerI18n for EnglishLedger {
    fn faucet_unavailable(&self) -> &'static str { "Faucet not available on this network." }
    fn account_activated(&self) -> &'static str { "Account activated!" }
    fn faucet_error(&self, status: &str) -> String { format!("Faucet error: {}", status) }
    fn network_error(&self, error: &str) -> String { format!("Network error: {}", error) }
    fn invalid_secret_key(&self) -> &'static str { "Invalid secret key." }
    fn horizon_unreachable(&self, error: &str) -> String { format!("Horizon unreachable: {}", error) }
    fn account_not_found(&self) -> &'static str { "Account not found! Activate it first!" }
    fn json_error(&self, error: &str) -> String { format!("JSON error: {}", error) }
    fn xdr_serial_error(&self, error: &str) -> String { format!("XDR serialization error: {:?}", error) }
    fn xdr_error(&self, error: &str) -> String { format!("XDR error: {:?}", error) }
    fn tx_accepted(&self) -> &'static str { "Transaction accepted." }
    fn error(&self, status: &str) -> String { format!("Error: {}", status) }
}
```

**hungarian.rs:**
```rust
use zsozso_common::LedgerI18n;

pub struct HungarianLedger;

impl LedgerI18n for HungarianLedger {
    fn faucet_unavailable(&self) -> &'static str { "Faucet nem elérhető ezen a hálózaton." }
    fn account_activated(&self) -> &'static str { "Fiók aktiválva!" }
    fn faucet_error(&self, status: &str) -> String { format!("Faucet hiba: {}", status) }
    fn network_error(&self, error: &str) -> String { format!("Hálózati hiba: {}", error) }
    fn invalid_secret_key(&self) -> &'static str { "Érvénytelen titkos kulcs." }
    fn horizon_unreachable(&self, error: &str) -> String { format!("Horizon nem elérhető: {}", error) }
    fn account_not_found(&self) -> &'static str { "Fiók nem található! Előbb aktiváld!" }
    fn json_error(&self, error: &str) -> String { format!("JSON hiba: {}", error) }
    fn xdr_serial_error(&self, error: &str) -> String { format!("XDR szerializálási hiba: {:?}", error) }
    fn xdr_error(&self, error: &str) -> String { format!("XDR hiba: {:?}", error) }
    fn tx_accepted(&self) -> &'static str { "Tranzakció elfogadva." }
    fn error(&self, status: &str) -> String { format!("Hiba: {}", status) }
}
```

**french.rs:**
```rust
use zsozso_common::LedgerI18n;

pub struct FrenchLedger;

impl LedgerI18n for FrenchLedger {
    fn faucet_unavailable(&self) -> &'static str { "Faucet indisponible sur ce réseau." }
    fn account_activated(&self) -> &'static str { "Compte activé !" }
    fn faucet_error(&self, status: &str) -> String { format!("Erreur Faucet : {}", status) }
    fn network_error(&self, error: &str) -> String { format!("Erreur réseau : {}", error) }
    fn invalid_secret_key(&self) -> &'static str { "Clé secrète invalide." }
    fn horizon_unreachable(&self, error: &str) -> String { format!("Horizon injoignable : {}", error) }
    fn account_not_found(&self) -> &'static str { "Compte introuvable ! Activez-le d'abord !" }
    fn json_error(&self, error: &str) -> String { format!("Erreur JSON : {}", error) }
    fn xdr_serial_error(&self, error: &str) -> String { format!("Erreur de sérialisation XDR : {:?}", error) }
    fn xdr_error(&self, error: &str) -> String { format!("Erreur XDR : {:?}", error) }
    fn tx_accepted(&self) -> &'static str { "Transaction acceptée." }
    fn error(&self, status: &str) -> String { format!("Erreur : {}", status) }
}
```

**german.rs:**
```rust
use zsozso_common::LedgerI18n;

pub struct GermanLedger;

impl LedgerI18n for GermanLedger {
    fn faucet_unavailable(&self) -> &'static str { "Faucet in diesem Netzwerk nicht verfügbar." }
    fn account_activated(&self) -> &'static str { "Konto aktiviert!" }
    fn faucet_error(&self, status: &str) -> String { format!("Faucet-Fehler: {}", status) }
    fn network_error(&self, error: &str) -> String { format!("Netzwerkfehler: {}", error) }
    fn invalid_secret_key(&self) -> &'static str { "Ungültiger geheimer Schlüssel." }
    fn horizon_unreachable(&self, error: &str) -> String { format!("Horizon nicht erreichbar: {}", error) }
    fn account_not_found(&self) -> &'static str { "Konto nicht gefunden! Zuerst aktivieren!" }
    fn json_error(&self, error: &str) -> String { format!("JSON-Fehler: {}", error) }
    fn xdr_serial_error(&self, error: &str) -> String { format!("XDR-Serialisierungsfehler: {:?}", error) }
    fn xdr_error(&self, error: &str) -> String { format!("XDR-Fehler: {:?}", error) }
    fn tx_accepted(&self) -> &'static str { "Transaktion akzeptiert." }
    fn error(&self, status: &str) -> String { format!("Fehler: {}", status) }
}
```

**spanish.rs:**
```rust
use zsozso_common::LedgerI18n;

pub struct SpanishLedger;

impl LedgerI18n for SpanishLedger {
    fn faucet_unavailable(&self) -> &'static str { "Faucet no disponible en esta red." }
    fn account_activated(&self) -> &'static str { "¡Cuenta activada!" }
    fn faucet_error(&self, status: &str) -> String { format!("Error del faucet: {}", status) }
    fn network_error(&self, error: &str) -> String { format!("Error de red: {}", error) }
    fn invalid_secret_key(&self) -> &'static str { "Clave secreta inválida." }
    fn horizon_unreachable(&self, error: &str) -> String { format!("Horizon inalcanzable: {}", error) }
    fn account_not_found(&self) -> &'static str { "¡Cuenta no encontrada! ¡Actívela primero!" }
    fn json_error(&self, error: &str) -> String { format!("Error JSON: {}", error) }
    fn xdr_serial_error(&self, error: &str) -> String { format!("Error de serialización XDR: {:?}", error) }
    fn xdr_error(&self, error: &str) -> String { format!("Error XDR: {:?}", error) }
    fn tx_accepted(&self) -> &'static str { "Transacción aceptada." }
    fn error(&self, status: &str) -> String { format!("Error: {}", status) }
}
```

### ScI18n implementations (in `ledger/src/sc/i18n/`)

**english.rs:**
```rust
use zsozso_common::ScI18n;

pub struct EnglishSc;

impl ScI18n for EnglishSc {
    fn rpc_unreachable(&self, error: &str) -> String { format!("Soroban RPC unreachable: {}", error) }
    fn simulation_failed(&self, detail: &str) -> String { format!("Transaction simulation failed: {}", detail) }
    fn tx_submission_failed(&self, detail: &str) -> String { format!("Transaction submission failed: {}", detail) }
    fn tx_pending(&self) -> &'static str { "Transaction pending..." }
    fn tx_success(&self) -> &'static str { "Transaction succeeded." }
    fn tx_failed(&self, detail: &str) -> String { format!("Transaction failed: {}", detail) }
    fn tx_not_found(&self) -> &'static str { "Transaction not found." }
    fn invalid_response(&self, detail: &str) -> String { format!("Invalid RPC response: {}", detail) }
    fn contract_error(&self, detail: &str) -> String { format!("Contract error: {}", detail) }
}
```

**hungarian.rs:**
```rust
use zsozso_common::ScI18n;

pub struct HungarianSc;

impl ScI18n for HungarianSc {
    fn rpc_unreachable(&self, error: &str) -> String { format!("Soroban RPC nem elérhető: {}", error) }
    fn simulation_failed(&self, detail: &str) -> String { format!("Tranzakció szimuláció sikertelen: {}", detail) }
    fn tx_submission_failed(&self, detail: &str) -> String { format!("Tranzakció beküldése sikertelen: {}", detail) }
    fn tx_pending(&self) -> &'static str { "Tranzakció függőben..." }
    fn tx_success(&self) -> &'static str { "Tranzakció sikeres." }
    fn tx_failed(&self, detail: &str) -> String { format!("Tranzakció sikertelen: {}", detail) }
    fn tx_not_found(&self) -> &'static str { "Tranzakció nem található." }
    fn invalid_response(&self, detail: &str) -> String { format!("Érvénytelen RPC válasz: {}", detail) }
    fn contract_error(&self, detail: &str) -> String { format!("Szerződés hiba: {}", detail) }
}
```

**french.rs:**
```rust
use zsozso_common::ScI18n;

pub struct FrenchSc;

impl ScI18n for FrenchSc {
    fn rpc_unreachable(&self, error: &str) -> String { format!("RPC Soroban injoignable : {}", error) }
    fn simulation_failed(&self, detail: &str) -> String { format!("Échec de la simulation de transaction : {}", detail) }
    fn tx_submission_failed(&self, detail: &str) -> String { format!("Échec de l'envoi de la transaction : {}", detail) }
    fn tx_pending(&self) -> &'static str { "Transaction en attente..." }
    fn tx_success(&self) -> &'static str { "Transaction réussie." }
    fn tx_failed(&self, detail: &str) -> String { format!("Transaction échouée : {}", detail) }
    fn tx_not_found(&self) -> &'static str { "Transaction introuvable." }
    fn invalid_response(&self, detail: &str) -> String { format!("Réponse RPC invalide : {}", detail) }
    fn contract_error(&self, detail: &str) -> String { format!("Erreur du contrat : {}", detail) }
}
```

**german.rs:**
```rust
use zsozso_common::ScI18n;

pub struct GermanSc;

impl ScI18n for GermanSc {
    fn rpc_unreachable(&self, error: &str) -> String { format!("Soroban-RPC nicht erreichbar: {}", error) }
    fn simulation_failed(&self, detail: &str) -> String { format!("Transaktionssimulation fehlgeschlagen: {}", detail) }
    fn tx_submission_failed(&self, detail: &str) -> String { format!("Transaktionsübermittlung fehlgeschlagen: {}", detail) }
    fn tx_pending(&self) -> &'static str { "Transaktion ausstehend..." }
    fn tx_success(&self) -> &'static str { "Transaktion erfolgreich." }
    fn tx_failed(&self, detail: &str) -> String { format!("Transaktion fehlgeschlagen: {}", detail) }
    fn tx_not_found(&self) -> &'static str { "Transaktion nicht gefunden." }
    fn invalid_response(&self, detail: &str) -> String { format!("Ungültige RPC-Antwort: {}", detail) }
    fn contract_error(&self, detail: &str) -> String { format!("Vertragsfehler: {}", detail) }
}
```

**spanish.rs:**
```rust
use zsozso_common::ScI18n;

pub struct SpanishSc;

impl ScI18n for SpanishSc {
    fn rpc_unreachable(&self, error: &str) -> String { format!("Soroban RPC inalcanzable: {}", error) }
    fn simulation_failed(&self, detail: &str) -> String { format!("Simulación de transacción fallida: {}", detail) }
    fn tx_submission_failed(&self, detail: &str) -> String { format!("Envío de transacción fallido: {}", detail) }
    fn tx_pending(&self) -> &'static str { "Transacción pendiente..." }
    fn tx_success(&self) -> &'static str { "Transacción exitosa." }
    fn tx_failed(&self, detail: &str) -> String { format!("Transacción fallida: {}", detail) }
    fn tx_not_found(&self) -> &'static str { "Transacción no encontrada." }
    fn invalid_response(&self, detail: &str) -> String { format!("Respuesta RPC inválida: {}", detail) }
    fn contract_error(&self, detail: &str) -> String { format!("Error de contrato: {}", detail) }
}
```

### StoreI18n implementations (in `store/src/i18n/`)

**english.rs:**
```rust
use zsozso_common::StoreI18n;

pub struct EnglishStore;

impl StoreI18n for EnglishStore {
    fn storage_error(&self, error: &str) -> String { format!("Storage error: {:?}", error) }
    fn save_error(&self, error: &str) -> String { format!("Save error: {:?}", error) }
    fn load_error(&self, error: &str) -> String { format!("Load error: {:?}", error) }
}
```

**hungarian.rs:**
```rust
use zsozso_common::StoreI18n;

pub struct HungarianStore;

impl StoreI18n for HungarianStore {
    fn storage_error(&self, error: &str) -> String { format!("Tároló hiba: {:?}", error) }
    fn save_error(&self, error: &str) -> String { format!("Mentési hiba: {:?}", error) }
    fn load_error(&self, error: &str) -> String { format!("Betöltési hiba: {:?}", error) }
}
```

**french.rs:**
```rust
use zsozso_common::StoreI18n;

pub struct FrenchStore;

impl StoreI18n for FrenchStore {
    fn storage_error(&self, error: &str) -> String { format!("Erreur de stockage : {:?}", error) }
    fn save_error(&self, error: &str) -> String { format!("Erreur d'enregistrement : {:?}", error) }
    fn load_error(&self, error: &str) -> String { format!("Erreur de chargement : {:?}", error) }
}
```

**german.rs:**
```rust
use zsozso_common::StoreI18n;

pub struct GermanStore;

impl StoreI18n for GermanStore {
    fn storage_error(&self, error: &str) -> String { format!("Speicherfehler: {:?}", error) }
    fn save_error(&self, error: &str) -> String { format!("Fehler beim Speichern: {:?}", error) }
    fn load_error(&self, error: &str) -> String { format!("Fehler beim Laden: {:?}", error) }
}
```

**spanish.rs:**
```rust
use zsozso_common::StoreI18n;

pub struct SpanishStore;

impl StoreI18n for SpanishStore {
    fn storage_error(&self, error: &str) -> String { format!("Error de almacenamiento: {:?}", error) }
    fn save_error(&self, error: &str) -> String { format!("Error al guardar: {:?}", error) }
    fn load_error(&self, error: &str) -> String { format!("Error al cargar: {:?}", error) }
}
```

---

## 7. Notes

- The `db/src/` subfolder (old git experiment at `db/src/db/`) should be cleaned up
- `passkey.rs` in store has no `Language` dependency — no changes needed
- `cyf.rs` in ledger has no `Language` dependency — no changes needed
- After proof-of-zsozso works, same pattern applies to: gun-connect, mlm, merlin, cyf, admin, zsozso-dioxus
- Consider adding `BRIDGE_VERSION` constants to library crates for JS bridge compatibility tracking
