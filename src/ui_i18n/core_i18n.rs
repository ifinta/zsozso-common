use crate::Language;
use super::I18nLanguage;

pub trait CoreI18n: I18nLanguage {
    fn waiting(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Várakozás...",
            Language::French => "En attente...",
            Language::German => "Warten...",
            Language::Spanish => "Esperando...",
            _ => "Waiting...",
        }
    }

    fn fmt_success(&self, msg: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("✅ SIKER! {}", msg),
            Language::French => format!("✅ SUCCÈS ! {}", msg),
            Language::German => format!("✅ ERFOLG! {}", msg),
            Language::Spanish => format!("✅ ¡ÉXITO! {}", msg),
            _ => format!("✅ SUCCESS! {}", msg),
        }
    }

    fn fmt_error(&self, e: &str) -> String {
        format!("❌ {}", e)
    }

    fn btn_cancel(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Mégse",
            Language::French => "Annuler",
            Language::German => "Abbrechen",
            Language::Spanish => "Cancelar",
            _ => "Cancel",
        }
    }

    fn btn_close(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Bezárás",
            Language::French => "Fermer",
            Language::German => "Schließen",
            Language::Spanish => "Cerrar",
            _ => "Close",
        }
    }

    fn btn_ok(&self) -> &'static str {
        "OK"
    }

    fn btn_next(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Tovább",
            Language::French => "Suivant",
            Language::German => "Weiter",
            Language::Spanish => "Siguiente",
            _ => "Next",
        }
    }

    fn toast_update_available(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "\u{1F680} A Zsozso új verziója elérhető!",
            Language::French => "\u{1F680} Une nouvelle version de Zsozso est disponible\u{00A0}!",
            Language::German => "\u{1F680} Eine neue Version von Zsozso ist verfügbar!",
            Language::Spanish => "\u{1F680} ¡Una nueva versión de Zsozso está disponible!",
            _ => "\u{1F680} A new version of Zsozso is available!",
        }
    }

    fn btn_update_now(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Frissítés most",
            Language::French => "Mettre à jour",
            Language::German => "Jetzt aktualisieren",
            Language::Spanish => "Actualizar ahora",
            _ => "Update Now",
        }
    }

    fn info_version(&self, ver: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Verzió: {}", ver),
            Language::French => format!("Version\u{00A0}: {}", ver),
            _ => format!("Version: {}", ver),
        }
    }

    fn tab_info(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Infó",
            _ => "Info",
        }
    }

    fn tab_settings(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Beállítások",
            Language::French => "Paramètres",
            Language::German => "Einstellungen",
            Language::Spanish => "Ajustes",
            _ => "Settings",
        }
    }
}
