use crate::Language;
use super::I18nLanguage;

#[allow(async_fn_in_trait)]
pub trait StoreUiI18n: I18nLanguage {
    fn save_success(&self) -> &'static str {
        match self.language() {
            Language::English => "✅ Successfully saved to system wallet!",
            Language::Hungarian => "✅ Sikeres mentés a rendszer-tárcába!",
            Language::French => "✅ Sauvegarde réussie dans le portefeuille système !",
            Language::German => "✅ Erfolgreich in der System-Wallet gespeichert!",
            Language::Spanish => "✅ ¡Guardado exitosamente en la billetera del sistema!",
            _ => "✅ Successfully saved to system wallet!",
        }
    }

    fn nothing_to_save(&self) -> &'static str {
        match self.language() {
            Language::English => "⚠️ Nothing to save (key is empty)!",
            Language::Hungarian => "⚠️ Nincs mit menteni (üres a kulcs)!",
            Language::French => "⚠️ Rien à sauvegarder (la clé est vide) !",
            Language::German => "⚠️ Nichts zu speichern (Schlüssel ist leer)!",
            Language::Spanish => "⚠️ ¡Nada que guardar (la clave está vacía)!",
            _ => "⚠️ Nothing to save (key is empty)!",
        }
    }

    fn loading_started(&self) -> &'static str {
        match self.language() {
            Language::English => "🔍 Loading started...",
            Language::Hungarian => "🔍 Betöltés megkezdése...",
            Language::French => "🔍 Chargement en cours...",
            Language::German => "🔍 Laden gestartet...",
            Language::Spanish => "🔍 Carga iniciada...",
            _ => "🔍 Loading started...",
        }
    }

    fn key_loaded_len(&self, len: usize) -> String {
        match self.language() {
            Language::Hungarian => format!("📥 Kulcs betöltve, hossza: {}", len),
            Language::French => format!("📥 Clé chargée, longueur : {}", len),
            Language::German => format!("📥 Schlüssel geladen, Länge: {}", len),
            Language::Spanish => format!("📥 Clave cargada, longitud: {}", len),
            _ => format!("📥 Key loaded, length: {}", len),
        }
    }

    fn ui_updated_with_key(&self) -> &'static str {
        match self.language() {
            Language::English => "✨ UI successfully updated with loaded key.",
            Language::Hungarian => "✨ UI sikeresen frissítve a betöltött kulccsal.",
            Language::French => "✨ Interface mise à jour avec la clé chargée.",
            Language::German => "✨ Oberfläche erfolgreich mit geladenem Schlüssel aktualisiert.",
            Language::Spanish => "✨ Interfaz actualizada con la clave cargada.",
            _ => "✨ UI successfully updated with loaded key.",
        }
    }

    fn btn_save_to_os(&self) -> &'static str {
        match self.language() {
            Language::English => "💾 Save to OS Wallet",
            Language::Hungarian => "💾 Mentés az OS tárcába",
            Language::French => "💾 Sauvegarder dans le portefeuille OS",
            Language::German => "💾 In OS-Wallet speichern",
            Language::Spanish => "💾 Guardar en billetera del SO",
            _ => "💾 Save to OS Wallet",
        }
    }

    fn btn_load(&self) -> &'static str {
        match self.language() {
            Language::English => "🔓 Load",
            Language::Hungarian => "🔓 Betöltés",
            Language::French => "🔓 Charger",
            Language::German => "🔓 Laden",
            Language::Spanish => "🔓 Cargar",
            _ => "🔓 Load",
        }
    }
}
