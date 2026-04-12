use crate::Language;
use super::I18nLanguage;

#[allow(async_fn_in_trait)]
pub trait KeysI18n: I18nLanguage {
    fn no_key_loaded(&self) -> &'static str {
        match self.language() {
            Language::English => "No key loaded",
            Language::Hungarian => "Nincs kulcs betöltve",
            Language::French => "Aucune clé chargée",
            Language::German => "Kein Schlüssel geladen",
            Language::Spanish => "Ninguna clave cargada",
            _ => "No key loaded",
        }
    }

    fn btn_new_key(&self) -> &'static str {
        match self.language() {
            Language::English => "✨ New Key",
            Language::Hungarian => "✨ Új Kulcs",
            Language::French => "✨ Nouvelle Clé",
            Language::German => "✨ Neuer Schlüssel",
            Language::Spanish => "✨ Nueva clave",
            _ => "✨ New Key",
        }
    }

    fn btn_import(&self) -> &'static str {
        match self.language() {
            Language::English => "📥 Import",
            Language::Hungarian => "📥 Import",
            Language::French => "📥 Importer",
            Language::German => "📥 Importieren",
            Language::Spanish => "📥 Importar",
            _ => "📥 Import",
        }
    }

    fn btn_hide_secret(&self) -> &'static str {
        match self.language() {
            Language::English => "🙈 Hide",
            Language::Hungarian => "🙈 Elrejtés",
            Language::French => "🙈 Masquer",
            Language::German => "🙈 Verbergen",
            Language::Spanish => "🙈 Ocultar",
            _ => "🙈 Hide",
        }
    }

    fn btn_reveal_secret(&self) -> &'static str {
        match self.language() {
            Language::English => "👁 Reveal",
            Language::Hungarian => "👁 Felfedés",
            Language::French => "👁 Révéler",
            Language::German => "👁 Anzeigen",
            Language::Spanish => "👁 Revelar",
            _ => "👁 Reveal",
        }
    }

    fn lbl_active_address(&self) -> &'static str {
        match self.language() {
            Language::English => "Active Address (Public Key):",
            Language::Hungarian => "Aktív Cím (Public Key):",
            Language::French => "Adresse Active (Clé Publique) :",
            Language::German => "Aktive Adresse (Öffentlicher Schlüssel):",
            Language::Spanish => "Dirección activa (clave pública):",
            _ => "Active Address (Public Key):",
        }
    }

    fn lbl_import_ph(&self) -> &'static str {
        match self.language() {
            Language::English => "Import (S...)",
            Language::Hungarian => "Importálás (S...)",
            Language::French => "Importer (S...)",
            Language::German => "Importieren (S...)",
            Language::Spanish => "Importar (S...)",
            _ => "Import (S...)",
        }
    }

    fn net_testnet_label(&self) -> &'static str {
        match self.language() {
            _ => "🧪 Testnet ⚠️",
        }
    }

    fn net_mainnet_label(&self) -> &'static str {
        match self.language() {
            _ => "Mainnet",
        }
    }

    fn info_public_key_label(&self) -> &'static str {
        match self.language() {
            Language::English => "Your Public Key",
            Language::Hungarian => "Publikus Kulcsod",
            Language::French => "Votre Clé Publique",
            Language::German => "Ihr öffentlicher Schlüssel",
            Language::Spanish => "Tu clave pública",
            _ => "Your Public Key",
        }
    }

    fn info_no_key(&self) -> &'static str {
        match self.language() {
            Language::English => "No key loaded. Generate or import one in Settings.",
            Language::Hungarian => "Nincs betöltött kulcs. Generálj vagy importálj egyet a Beállításokban.",
            Language::French => "Aucune clé chargée. Générez ou importez-en une dans les Paramètres.",
            Language::German => "Kein Schlüssel geladen. Generieren oder importieren Sie einen unter Einstellungen.",
            Language::Spanish => "No hay clave cargada. Genera o importa una en Ajustes.",
            _ => "No key loaded. Generate or import one in Settings.",
        }
    }

    fn lbl_mainnet_keys(&self) -> &'static str {
        match self.language() {
            Language::English => "Mainnet Key",
            Language::Hungarian => "Mainnet Kulcs",
            Language::French => "Clé Mainnet",
            Language::German => "Mainnet-Schlüssel",
            Language::Spanish => "Clave Mainnet",
            _ => "Mainnet Key",
        }
    }

    fn lbl_testnet_keys(&self) -> &'static str {
        match self.language() {
            Language::English => "Testnet Key",
            Language::Hungarian => "Testnet Kulcs",
            Language::French => "Clé Testnet",
            Language::German => "Testnet-Schlüssel",
            Language::Spanish => "Clave Testnet",
            _ => "Testnet Key",
        }
    }
}
