use crate::Language;
use super::I18nLanguage;

#[allow(async_fn_in_trait)]
pub trait SeaUiI18n: I18nLanguage {
    fn btn_generate_db_secret(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F511} Generate DB Secret",
            Language::Hungarian => "\u{1F511} DB Titok Generálása",
            Language::French => "\u{1F511} Générer un secret DB",
            Language::German => "\u{1F511} DB-Geheimnis generieren",
            Language::Spanish => "\u{1F511} Generar secreto DB",
            _ => "\u{1F511} Generate DB Secret",
        }
    }

    fn sea_modal_title(&self) -> &'static str {
        match self.language() {
            Language::English => "Generate GunDB SEA Keys",
            Language::Hungarian => "GunDB SEA Kulcsok Generálása",
            Language::French => "Générer des clés GunDB SEA",
            Language::German => "GunDB SEA-Schlüssel generieren",
            Language::Spanish => "Generar claves GunDB SEA",
            _ => "Generate GunDB SEA Keys",
        }
    }

    fn sea_modal_placeholder(&self) -> &'static str {
        match self.language() {
            Language::English => "Enter secret passphrase...",
            Language::Hungarian => "Írd be a titkos jelszót...",
            Language::French => "Entrez la phrase secrète...",
            Language::German => "Geheime Passphrase eingeben...",
            Language::Spanish => "Ingrese la frase secreta...",
            _ => "Enter secret passphrase...",
        }
    }

    fn btn_generate_db_keys(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F511} Generate DB Keys",
            Language::Hungarian => "\u{1F511} DB Kulcsok Generálása",
            Language::French => "\u{1F511} Générer les clés DB",
            Language::German => "\u{1F511} DB-Schlüssel generieren",
            Language::Spanish => "\u{1F511} Generar claves DB",
            _ => "\u{1F511} Generate DB Keys",
        }
    }

    fn sea_generating(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F504} Generating keys...",
            Language::Hungarian => "\u{1F504} Kulcsok generálása...",
            Language::French => "\u{1F504} Génération des clés...",
            Language::German => "\u{1F504} Schlüssel werden generiert...",
            Language::Spanish => "\u{1F504} Generando claves...",
            _ => "\u{1F504} Generating keys...",
        }
    }

    fn sea_keys_generated(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{2705} SEA keys generated and loaded into memory.",
            Language::Hungarian => "\u{2705} SEA kulcsok generálva és betöltve a memóriába.",
            Language::French => "\u{2705} Clés SEA générées et chargées en mémoire.",
            Language::German => "\u{2705} SEA-Schlüssel generiert und im Speicher geladen.",
            Language::Spanish => "\u{2705} Claves SEA generadas y cargadas en memoria.",
            _ => "\u{2705} SEA keys generated and loaded into memory.",
        }
    }

    fn sea_generation_error(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("\u{274C} Kulcsgenerálás sikertelen: {}", e),
            Language::French => format!("\u{274C} Échec de la génération\u{00A0}: {}", e),
            Language::German => format!("\u{274C} Schlüsselgenerierung fehlgeschlagen: {}", e),
            Language::Spanish => format!("\u{274C} Error al generar claves: {}", e),
            _ => format!("\u{274C} Key generation failed: {}", e),
        }
    }

    fn lbl_gun_address(&self) -> &'static str {
        match self.language() {
            Language::English => "GUN Node Address",
            Language::Hungarian => "GUN csomópont cím",
            Language::French => "Adresse du nœud GUN",
            Language::German => "GUN-Knotenadresse",
            Language::Spanish => "Dirección del nodo GUN",
            _ => "GUN Node Address",
        }
    }

    fn lbl_gun_relay_url(&self) -> &'static str {
        match self.language() {
            Language::English => "GUN Relay URL",
            Language::Hungarian => "GUN Relay URL",
            Language::French => "URL du relais GUN",
            Language::German => "GUN Relay-URL",
            Language::Spanish => "URL del relé GUN",
            _ => "GUN Relay URL",
        }
    }

    fn lbl_gun_relay_ph(&self) -> &'static str {
        match self.language() {
            _ => "https://your-server.com/gun",
        }
    }

    fn btn_save_gun_relay(&self) -> &'static str {
        match self.language() {
            Language::English => "Save",
            Language::Hungarian => "Mentés",
            Language::French => "Sauvegarder",
            Language::German => "Speichern",
            Language::Spanish => "Guardar",
            _ => "Save",
        }
    }

    fn lbl_nickname(&self) -> &'static str {
        match self.language() {
            Language::English => "Nickname",
            Language::Hungarian => "Becenév",
            Language::French => "Surnom",
            Language::German => "Spitzname",
            Language::Spanish => "Apodo",
            _ => "Nickname",
        }
    }

    fn lbl_nickname_ph(&self) -> &'static str {
        match self.language() {
            Language::English => "Enter your nickname...",
            Language::Hungarian => "Írd be a beceneved...",
            Language::French => "Entrez votre surnom...",
            Language::German => "Spitzname eingeben...",
            Language::Spanish => "Ingrese su apodo...",
            _ => "Enter your nickname...",
        }
    }

    fn btn_save_nickname(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F4BE} Save",
            Language::Hungarian => "\u{1F4BE} Mentés",
            Language::French => "\u{1F4BE} Enregistrer",
            Language::German => "\u{1F4BE} Speichern",
            Language::Spanish => "\u{1F4BE} Guardar",
            _ => "\u{1F4BE} Save",
        }
    }

    fn nickname_saved(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{2705} Nickname saved!",
            Language::Hungarian => "\u{2705} Becenév mentve!",
            Language::French => "\u{2705} Surnom enregistré\u{00A0}!",
            Language::German => "\u{2705} Spitzname gespeichert!",
            Language::Spanish => "\u{2705} ¡Apodo guardado!",
            _ => "\u{2705} Nickname saved!",
        }
    }

    fn nickname_save_error(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("\u{274C} Becenév mentése sikertelen: {}", e),
            Language::French => format!("\u{274C} Échec de l'enregistrement du surnom\u{00A0}: {}", e),
            Language::German => format!("\u{274C} Spitzname konnte nicht gespeichert werden: {}", e),
            Language::Spanish => format!("\u{274C} Error al guardar el apodo: {}", e),
            _ => format!("\u{274C} Failed to save nickname: {}", e),
        }
    }
}
