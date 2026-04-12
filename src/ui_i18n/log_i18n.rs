use crate::Language;
use super::I18nLanguage;

#[allow(async_fn_in_trait)]
pub trait LogI18n: I18nLanguage {
    fn tab_log(&self) -> &'static str {
        match self.language() {
            Language::English => "Log",
            Language::Hungarian => "Napló",
            Language::French => "Journal",
            Language::German => "Protokoll",
            Language::Spanish => "Registro",
            _ => "Log",
        }
    }

    fn log_refresh(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F504} Refresh",
            Language::Hungarian => "\u{1F504} Frissítés",
            Language::French => "\u{1F504} Rafraîchir",
            Language::German => "\u{1F504} Aktualisieren",
            Language::Spanish => "\u{1F504} Actualizar",
            _ => "\u{1F504} Refresh",
        }
    }

    fn log_clear(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F5D1} Clear",
            Language::Hungarian => "\u{1F5D1} Törlés",
            Language::French => "\u{1F5D1} Effacer",
            Language::German => "\u{1F5D1} Löschen",
            Language::Spanish => "\u{1F5D1} Limpiar",
            _ => "\u{1F5D1} Clear",
        }
    }

    fn log_save(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F4BE} Save",
            Language::Hungarian => "\u{1F4BE} Mentés",
            Language::French => "\u{1F4BE} Enregistrer",
            Language::German => "\u{1F4BE} Speichern",
            Language::Spanish => "\u{1F4BE} Guardar",
            _ => "\u{1F4BE} Save",
        }
    }

    fn log_saving(&self) -> &'static str {
        match self.language() {
            Language::English => "Saving...",
            Language::Hungarian => "Mentés...",
            Language::French => "Enregistrement...",
            Language::German => "Wird gespeichert...",
            Language::Spanish => "Guardando...",
            _ => "Saving...",
        }
    }

    fn log_save_ok(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{2705} Log saved",
            Language::Hungarian => "\u{2705} Napló mentve",
            Language::French => "\u{2705} Journal enregistré",
            Language::German => "\u{2705} Protokoll gespeichert",
            Language::Spanish => "\u{2705} Registro guardado",
            _ => "\u{2705} Log saved",
        }
    }

    fn log_save_fail(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("\u{274C} Mentés sikertelen: {}", e),
            Language::French => format!("\u{274C} Échec de l'enregistrement\u{00A0}: {}", e),
            Language::German => format!("\u{274C} Speichern fehlgeschlagen: {}", e),
            Language::Spanish => format!("\u{274C} Error al guardar: {}", e),
            _ => format!("\u{274C} Save failed: {}", e),
        }
    }

    fn log_save_empty(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{26A0}\u{FE0F} Log is empty",
            Language::Hungarian => "\u{26A0}\u{FE0F} A napló üres",
            Language::French => "\u{26A0}\u{FE0F} Le journal est vide",
            Language::German => "\u{26A0}\u{FE0F} Protokoll ist leer",
            Language::Spanish => "\u{26A0}\u{FE0F} El registro está vacío",
            _ => "\u{26A0}\u{FE0F} Log is empty",
        }
    }

    fn btn_dump_gun_db(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F4E6} Dump GUN DB",
            Language::Hungarian => "\u{1F4E6} GUN DB mentés",
            Language::French => "\u{1F4E6} Export GUN DB",
            Language::German => "\u{1F4E6} GUN DB exportieren",
            Language::Spanish => "\u{1F4E6} Exportar GUN DB",
            _ => "\u{1F4E6} Dump GUN DB",
        }
    }

    fn log_dumping(&self) -> &'static str {
        match self.language() {
            Language::English => "Dumping GUN DB...",
            Language::Hungarian => "GUN DB mentése...",
            Language::French => "Export GUN DB en cours...",
            Language::German => "GUN DB wird exportiert...",
            Language::Spanish => "Exportando GUN DB...",
            _ => "Dumping GUN DB...",
        }
    }

    fn log_dump_ok(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{2705} GUN DB dump saved",
            Language::Hungarian => "\u{2705} GUN DB mentve",
            Language::French => "\u{2705} GUN DB exportée",
            Language::German => "\u{2705} GUN DB exportiert",
            Language::Spanish => "\u{2705} GUN DB exportada",
            _ => "\u{2705} GUN DB dump saved",
        }
    }
}
