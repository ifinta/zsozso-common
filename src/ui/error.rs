use crate::Language;

/// Structured UI error covering common application failures so raw technical
/// diagnostics can be logged while friendly localized messages are shown to users.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiError {
    AuthFailed,
    KeyNotLoaded,
    InvalidInput(String),
    NetworkError(String),
    StorageError(String),
    TransactionFailed(String),
    VaultLocked,
    QrScanError(String),
    Other(String),
}

fn contains_any(haystack: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|p| haystack.contains(p))
}

impl UiError {
    /// Returns concise English diagnostic text suitable for developer logs.
    pub fn technical_log(&self) -> String {
        match self {
            Self::AuthFailed => "Authentication failed".to_string(),
            Self::KeyNotLoaded => "No signing key loaded".to_string(),
            Self::InvalidInput(detail) => format!("Invalid input: {detail}"),
            Self::NetworkError(detail) => format!("Network error: {detail}"),
            Self::StorageError(detail) => format!("Storage error: {detail}"),
            Self::TransactionFailed(detail) => format!("Transaction failed: {detail}"),
            Self::VaultLocked => "Vault is locked".to_string(),
            Self::QrScanError(detail) => format!("QR scan error: {detail}"),
            Self::Other(detail) => format!("Unexpected error: {detail}"),
        }
    }

    /// Returns a friendly, localized user-facing message without leaking raw
    /// technical English strings.
    pub fn to_user_message(&self, lang: Language) -> String {
        let msg = match self {
            Self::AuthFailed => match lang {
                Language::Hungarian => "Sikertelen hitelesítés. Kérjük, próbálja újra.",
                Language::French => "Échec de l'authentification. Veuillez réessayer.",
                Language::German => "Authentifizierung fehlgeschlagen. Bitte versuchen Sie es erneut.",
                Language::Spanish => "Error de autenticación. Por favor, inténtelo de nuevo.",
                _ => "Authentication failed. Please try again.",
            },
            Self::KeyNotLoaded => match lang {
                Language::Hungarian => {
                    "Nincs betöltött kulcs. Kérjük, hozzon létre vagy importáljon egy kulcsot a Beállításokban."
                }
                Language::French => {
                    "Aucune clé chargée. Veuillez importer ou créer une clé dans les Paramètres."
                }
                Language::German => {
                    "Kein Schlüssel geladen. Bitte erstellen oder importieren Sie einen Schlüssel in den Einstellungen."
                }
                Language::Spanish => {
                    "No hay ninguna clave cargada. Importe o cree una clave en Ajustes."
                }
                _ => "No key is loaded. Please import or create a key in Settings.",
            },
            Self::InvalidInput(_) => match lang {
                Language::Hungarian => {
                    "Érvénytelen bevitel. Kérjük, ellenőrizze a megadott adatokat, és próbálja újra."
                }
                Language::French => {
                    "Entrée invalide. Veuillez vérifier les informations saisies et réessayer."
                }
                Language::German => {
                    "Ungültige Eingabe. Bitte überprüfen Sie Ihre Angaben und versuchen Sie es erneut."
                }
                Language::Spanish => {
                    "Entrada no válida. Revise los datos introducidos e inténtelo de nuevo."
                }
                _ => "Invalid input. Please check the entered details and try again.",
            },
            Self::NetworkError(_) => match lang {
                Language::Hungarian => {
                    "Hálózati kapcsolati hiba. Kérjük, ellenőrizze az internetkapcsolatát, és próbálja újra."
                }
                Language::French => {
                    "Erreur de connexion réseau. Veuillez vérifier votre connexion Internet et réessayer."
                }
                Language::German => {
                    "Netzwerkverbindungsfehler. Bitte überprüfen Sie Ihre Internetverbindung und versuchen Sie es erneut."
                }
                Language::Spanish => {
                    "Error de conexión de red. Compruebe su conexión a Internet e inténtelo de nuevo."
                }
                _ => "Network connection error. Please check your internet connection and try again.",
            },
            Self::StorageError(_) => match lang {
                Language::Hungarian => {
                    "Nem sikerült elérni a helyi tárolót. Kérjük, ellenőrizze a böngésző jogosultságait, és próbálja újra."
                }
                Language::French => {
                    "Impossible d'accéder au stockage local. Veuillez vérifier les autorisations du navigateur et réessayer."
                }
                Language::German => {
                    "Zugriff auf den lokalen Speicher fehlgeschlagen. Bitte prüfen Sie die Browserberechtigungen und versuchen Sie es erneut."
                }
                Language::Spanish => {
                    "No se pudo acceder al almacenamiento local. Compruebe los permisos del navegador e inténtelo de nuevo."
                }
                _ => "Could not access local storage. Please check browser permissions and try again.",
            },
            Self::TransactionFailed(_) => match lang {
                Language::Hungarian => {
                    "A tranzakció sikertelen. Kérjük, ellenőrizze az egyenlegét és az adatokat, majd próbálja újra."
                }
                Language::French => {
                    "La transaction a échoué. Veuillez vérifier votre solde et les détails, puis réessayer."
                }
                Language::German => {
                    "Transaktion fehlgeschlagen. Bitte überprüfen Sie Ihr Guthaben und Ihre Angaben und versuchen Sie es erneut."
                }
                Language::Spanish => {
                    "La transacción ha fallado. Verifique su saldo y los datos e inténtelo de nuevo."
                }
                _ => "Transaction failed. Please verify your balance and details, then try again.",
            },
            Self::VaultLocked => match lang {
                Language::Hungarian => "A tárca zárolva van. A folytatáshoz oldja fel.",
                Language::French => "Votre coffre est verrouillé. Veuillez le déverrouiller pour continuer.",
                Language::German => "Ihr Tresor ist gesperrt. Bitte entsperren Sie ihn, um fortzufahren.",
                Language::Spanish => "Su bóveda está bloqueada. Desbloquéela para continuar.",
                _ => "Your vault is locked. Please unlock it to continue.",
            },
            Self::QrScanError(_) => match lang {
                Language::Hungarian => {
                    "Nem sikerült beolvasni a QR-kódot. Kérjük, ellenőrizze a kamera jogosultságait, és próbálja újra."
                }
                Language::French => {
                    "Impossible de scanner le code QR. Veuillez vérifier les autorisations de la caméra et réessayer."
                }
                Language::German => {
                    "QR-Code konnte nicht gescannt werden. Bitte prüfen Sie die Kameraberechtigungen und versuchen Sie es erneut."
                }
                Language::Spanish => {
                    "No se pudo escanear el código QR. Compruebe los permisos de la cámara e inténtelo de nuevo."
                }
                _ => "Unable to scan QR code. Please check camera permissions and try again.",
            },
            Self::Other(_) => match lang {
                Language::Hungarian => "Váratlan hiba történt. Kérjük, próbálja újra.",
                Language::French => "Une erreur inattendue s'est produite. Veuillez réessayer.",
                Language::German => "Ein unerwarteter Fehler ist aufgetreten. Bitte versuchen Sie es erneut.",
                Language::Spanish => "Se ha producido un error inesperado. Por favor, inténtelo de nuevo.",
                _ => "An unexpected error occurred. Please try again.",
            },
        };

        msg.to_string()
    }

    /// Classifies raw error strings from `zsozso-ledger`, `zsozso-db`, or
    /// `zsozso-store` into structured `UiError` variants.
    pub fn from_raw(raw: &str) -> Self {
        let trimmed = raw.trim();
        let lower = trimmed.to_lowercase();

        if contains_any(
            &lower,
            &[
                "vault is locked",
                "vault locked",
                "wallet is locked",
                "wallet locked",
                "unlock required",
                "vault sealed",
                "tárca zárolva",
                "coffre verrouillé",
                "tresor gesperrt",
                "bóveda bloqueada",
            ],
        ) {
            return Self::VaultLocked;
        }

        if contains_any(
            &lower,
            &[
                "qr",
                "camera",
                "webcam",
                "barcode",
                "getusermedia",
                "scan failed",
                "scan error",
                "échec du scan",
                "error al escanear",
            ],
        ) {
            return Self::QrScanError(trimmed.to_string());
        }

        if contains_any(
            &lower,
            &[
                "invalid secret key",
                "invalid contract id",
                "invalid public key",
                "invalid address",
                "invalid amount",
                "invalid input",
                "invalid xdr",
                "invalid format",
                "malformed",
                "must be positive",
                "validation",
                "bad format",
            ],
        ) {
            return Self::InvalidInput(trimmed.to_string());
        }

        if contains_any(
            &lower,
            &[
                "key not loaded",
                "no key loaded",
                "load a key",
                "missing key",
                "no secret found",
                "keypair required",
                "no passkey encryption key",
                "no key",
                "nincs kulcs",
                "nincs betöltött kulcs",
                "aucune clé",
                "kein schlüssel",
                "sin clave",
            ],
        ) {
            return Self::KeyNotLoaded;
        }

        if contains_any(
            &lower,
            &[
                "storage error",
                "save error",
                "load error",
                "indexeddb",
                "localstorage",
                "db read error",
                "db write error",
                "db subscription error",
                "sea crypto error",
                "__gun_bridge",
                "__sea_bridge",
                "store not found",
                "commit failed",
                "read failed",
                "write failed",
                "no window object",
                "quotaexceeded",
                "tároló hiba",
                "mentési hiba",
                "betöltési hiba",
                "erreur de stockage",
                "erreur d'enregistrement",
                "erreur de chargement",
                "speicherfehler",
                "fehler beim speichern",
                "fehler beim laden",
                "error de almacenamiento",
                "error al guardar",
                "error al cargar",
                "db olvasási hiba",
                "db írási hiba",
                "db feliratkozási hiba",
                "erreur de lecture db",
                "erreur d'écriture db",
                "db-lesefehler",
                "db-schreibfehler",
                "error de lectura de bd",
                "error de escritura de bd",
            ],
        ) {
            return Self::StorageError(trimmed.to_string());
        }

        if contains_any(
            &lower,
            &[
                "network error",
                "horizon unreachable",
                "rpc unreachable",
                "soroban rpc unreachable",
                "faucet unavailable",
                "faucet error",
                "connection error",
                "check_relay",
                "unreachable",
                "timed out",
                "timeout",
                "offline",
                "failed to fetch",
                "networkerror",
                "dns",
                "websocket",
                "invalid response",
                "hálózati hiba",
                "nem elérhető",
                "kapcsolódási hiba",
                "erreur réseau",
                "injoignable",
                "erreur de connexion",
                "netzwerkfehler",
                "nicht erreichbar",
                "verbindungsfehler",
                "error de red",
                "inalcanzable",
                "error de conexión",
            ],
        ) {
            return Self::NetworkError(trimmed.to_string());
        }

        if contains_any(
            &lower,
            &[
                "tx_submission_failed",
                "tx submission failed",
                "tx_failed",
                "tx failed",
                "tx_not_found",
                "transaction failed",
                "simulation failed",
                "simulation_failed",
                "contract error",
                "xdr error",
                "xdr serialization error",
                "operations error",
                "operation error",
                "auth entries error",
                "auth xdr parse error",
                "account not found",
                "op_underfunded",
                "tx_bad_seq",
                "tx_bad_auth",
                "tx_insufficient_balance",
                "insufficient balance",
                "horizon error",
                "json error",
            ],
        ) {
            return Self::TransactionFailed(trimmed.to_string());
        }

        if contains_any(
            &lower,
            &[
                "register_only()",
                "init() call error",
                "init() parse error",
                "verify() call error",
                "auth failed",
                "authentication failed",
                "passkey",
                "webauthn",
                "biometric",
                "unauthorized",
                "not authenticated",
                "decrypt() call error",
                "encrypt() call error",
                "hitelesítés",
                "authentification",
                "authentifizierung",
                "autenticación",
            ],
        ) {
            return Self::AuthFailed;
        }

        Self::Other(trimmed.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_LANGS: [Language; 5] = [
        Language::English,
        Language::Hungarian,
        Language::French,
        Language::German,
        Language::Spanish,
    ];

    #[test]
    fn from_raw_classifies_ledger_db_store_and_app_errors() {
        assert_eq!(
            UiError::from_raw("Invalid secret key"),
            UiError::InvalidInput("Invalid secret key".to_string())
        );
        assert_eq!(
            UiError::from_raw("Horizon unreachable: connection refused"),
            UiError::NetworkError("Horizon unreachable: connection refused".to_string())
        );
        assert_eq!(
            UiError::from_raw("DB connection error: \"relay offline\""),
            UiError::NetworkError("DB connection error: \"relay offline\"".to_string())
        );
        assert_eq!(
            UiError::from_raw("Save error: \"Transaction failed\""),
            UiError::StorageError("Save error: \"Transaction failed\"".to_string())
        );
        assert_eq!(
            UiError::from_raw("DB write error: \"permission denied\""),
            UiError::StorageError("DB write error: \"permission denied\"".to_string())
        );
        assert_eq!(
            UiError::from_raw("Load error: \"No secret found in IndexedDB\""),
            UiError::KeyNotLoaded
        );
        assert_eq!(
            UiError::from_raw("SEA keypair required for authenticated writes"),
            UiError::KeyNotLoaded
        );
        assert_eq!(
            UiError::from_raw("XDR serialization error: \"bad envelope\""),
            UiError::TransactionFailed("XDR serialization error: \"bad envelope\"".to_string())
        );
        assert_eq!(
            UiError::from_raw("Auth XDR parse error: invalid entry"),
            UiError::TransactionFailed("Auth XDR parse error: invalid entry".to_string())
        );
        assert_eq!(
            UiError::from_raw("verify() call error: WebAuthn rejected"),
            UiError::AuthFailed
        );
        assert_eq!(UiError::from_raw("Vault is locked"), UiError::VaultLocked);
        assert_eq!(
            UiError::from_raw("QR camera permission denied"),
            UiError::QrScanError("QR camera permission denied".to_string())
        );
        assert_eq!(
            UiError::from_raw("Unknown glitch"),
            UiError::Other("Unknown glitch".to_string())
        );
    }

    #[test]
    fn to_user_message_localizes_all_variants_without_leaking_raw_details() {
        let raw_token = "INTERNAL_RAW_TECH_DETAIL_XYZ";
        let errors = [
            UiError::AuthFailed,
            UiError::KeyNotLoaded,
            UiError::InvalidInput(raw_token.to_string()),
            UiError::NetworkError(raw_token.to_string()),
            UiError::StorageError(raw_token.to_string()),
            UiError::TransactionFailed(raw_token.to_string()),
            UiError::VaultLocked,
            UiError::QrScanError(raw_token.to_string()),
            UiError::Other(raw_token.to_string()),
        ];

        for err in &errors {
            let localized: Vec<String> = ALL_LANGS.iter().map(|&l| err.to_user_message(l)).collect();
            for msg in &localized {
                assert!(!msg.is_empty());
                assert!(
                    !msg.contains(raw_token),
                    "user message leaked raw detail: {msg}"
                );
            }
            // Verify all 5 languages produce distinct translations
            for i in 0..localized.len() {
                for j in (i + 1)..localized.len() {
                    assert_ne!(
                        localized[i], localized[j],
                        "duplicate message across languages for {:?}",
                        err
                    );
                }
            }
        }
    }

    #[test]
    fn technical_log_includes_diagnostic_details() {
        assert_eq!(UiError::AuthFailed.technical_log(), "Authentication failed");
        assert_eq!(UiError::KeyNotLoaded.technical_log(), "No signing key loaded");
        assert_eq!(UiError::VaultLocked.technical_log(), "Vault is locked");
        assert_eq!(
            UiError::NetworkError("timeout".to_string()).technical_log(),
            "Network error: timeout"
        );
        assert_eq!(
            UiError::StorageError("disk full".to_string()).technical_log(),
            "Storage error: disk full"
        );
    }
}
