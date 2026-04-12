use crate::Language;
use super::I18nLanguage;

#[allow(async_fn_in_trait)]
pub trait MlmI18n: I18nLanguage {
    fn tab_networking(&self) -> &'static str {
        match self.language() {
            Language::English => "Network",
            Language::Hungarian => "Hálózat",
            Language::French => "Réseau",
            Language::German => "Netzwerk",
            Language::Spanish => "Red",
            _ => "Network",
        }
    }

    fn lbl_parents(&self) -> &'static str {
        match self.language() {
            Language::English => "Parents",
            Language::Hungarian => "Szülők",
            Language::French => "Parents",
            Language::German => "Eltern",
            Language::Spanish => "Padres",
            _ => "Parents",
        }
    }

    fn lbl_workers(&self) -> &'static str {
        match self.language() {
            Language::English => "Workers",
            Language::Hungarian => "Munkatársak",
            Language::French => "Travailleurs",
            Language::German => "Arbeiter",
            Language::Spanish => "Trabajadores",
            _ => "Workers",
        }
    }

    fn btn_new_worker(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{2795} New",
            Language::Hungarian => "\u{2795} Új",
            Language::French => "\u{2795} Nouveau",
            Language::German => "\u{2795} Neu",
            Language::Spanish => "\u{2795} Nuevo",
            _ => "\u{2795} New",
        }
    }

    fn network_no_key(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{26A0}\u{FE0F} Load a key first (Settings tab).",
            Language::Hungarian => "\u{26A0}\u{FE0F} Előbb tölts be egy kulcsot (Beállítások fül).",
            Language::French => "\u{26A0}\u{FE0F} Chargez d'abord une clé (onglet Paramètres).",
            Language::German => "\u{26A0}\u{FE0F} Laden Sie zuerst einen Schlüssel (Tab Einstellungen).",
            Language::Spanish => "\u{26A0}\u{FE0F} Cargue una clave primero (pestaña Ajustes).",
            _ => "\u{26A0}\u{FE0F} Load a key first (Settings tab).",
        }
    }

    fn network_add_worker_success(&self, key: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("\u{2705} Munkatárs hozzáadva: {}", key),
            Language::French => format!("\u{2705} Travailleur ajouté\u{00A0}: {}", key),
            Language::German => format!("\u{2705} Arbeiter hinzugefügt: {}", key),
            Language::Spanish => format!("\u{2705} Trabajador añadido: {}", key),
            _ => format!("\u{2705} Worker added: {}", key),
        }
    }

    fn network_add_worker_error(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("\u{274C} Munkatárs hozzáadása sikertelen: {}", e),
            Language::French => format!("\u{274C} Échec de l'ajout du travailleur\u{00A0}: {}", e),
            Language::German => format!("\u{274C} Arbeiter konnte nicht hinzugefügt werden: {}", e),
            Language::Spanish => format!("\u{274C} Error al añadir trabajador: {}", e),
            _ => format!("\u{274C} Failed to add worker: {}", e),
        }
    }

    fn btn_ping(&self) -> &'static str {
        match self.language() {
            _ => "\u{1F3D3} Ping",
        }
    }

    fn ping_calling(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F4E1} Calling contract...",
            Language::Hungarian => "\u{1F4E1} Szerződés hívása...",
            Language::French => "\u{1F4E1} Appel du contrat...",
            Language::German => "\u{1F4E1} Vertrag wird aufgerufen...",
            Language::Spanish => "\u{1F4E1} Llamando al contrato...",
            _ => "\u{1F4E1} Calling contract...",
        }
    }

    fn ping_success(&self, msg: &str) -> String {
        format!("\u{2705} {}", msg)
    }

    fn ping_error(&self, e: &str) -> String {
        format!("\u{274C} {}", e)
    }

    fn ping_no_key(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{26A0}\u{FE0F} Load a key first (Settings tab).",
            Language::Hungarian => "\u{26A0}\u{FE0F} Előbb tölts be egy kulcsot (Beállítások fül).",
            Language::French => "\u{26A0}\u{FE0F} Chargez d'abord une clé (onglet Paramètres).",
            Language::German => "\u{26A0}\u{FE0F} Laden Sie zuerst einen Schlüssel (Tab Einstellungen).",
            Language::Spanish => "\u{26A0}\u{FE0F} Cargue una clave primero (pestaña Ajustes).",
            _ => "\u{26A0}\u{FE0F} Load a key first (Settings tab).",
        }
    }
}
