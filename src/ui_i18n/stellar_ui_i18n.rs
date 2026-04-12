use crate::Language;
use super::I18nLanguage;

#[allow(async_fn_in_trait)]
pub trait StellarUiI18n: I18nLanguage {
    fn copy_xdr_label(&self) -> &'static str {
        match self.language() {
            Language::English => "Copy XDR",
            Language::Hungarian => "XDR Másolása",
            Language::French => "Copier XDR",
            Language::German => "XDR kopieren",
            Language::Spanish => "Copiar XDR",
            _ => "Copy XDR",
        }
    }

    fn err_no_generated_xdr(&self) -> &'static str {
        match self.language() {
            Language::English => "Error: No generated XDR!",
            Language::Hungarian => "Hiba: Nincs generált XDR!",
            Language::French => "Erreur : Aucun XDR généré !",
            Language::German => "Fehler: Kein generiertes XDR!",
            Language::Spanish => "Error: ¡No hay XDR generado!",
            _ => "Error: No generated XDR!",
        }
    }

    fn submitting(&self) -> &'static str {
        match self.language() {
            Language::English => "Submitting...",
            Language::Hungarian => "Beküldés folyamatban...",
            Language::French => "Envoi en cours...",
            Language::German => "Wird gesendet...",
            Language::Spanish => "Enviando...",
            _ => "Submitting...",
        }
    }

    fn calling_faucet(&self) -> &'static str {
        match self.language() {
            Language::English => "🚀 Calling faucet...",
            Language::Hungarian => "🚀 Faucet hívása...",
            Language::French => "🚀 Appel du faucet...",
            Language::German => "🚀 Faucet wird aufgerufen...",
            Language::Spanish => "🚀 Llamando al faucet...",
            _ => "🚀 Calling faucet...",
        }
    }

    fn no_loaded_key(&self) -> &'static str {
        match self.language() {
            Language::English => "⚠️ No loaded key!",
            Language::Hungarian => "⚠️ Nincs betöltött kulcs!",
            Language::French => "⚠️ Aucune clé chargée !",
            Language::German => "⚠️ Kein Schlüssel geladen!",
            Language::Spanish => "⚠️ ¡No hay clave cargada!",
            _ => "⚠️ No loaded key!",
        }
    }

    fn fetching_sequence(&self) -> &'static str {
        match self.language() {
            Language::English => "🔍 Fetching sequence number...",
            Language::Hungarian => "🔍 Szekvenciaszám lekérése...",
            Language::French => "🔍 Récupération du numéro de séquence...",
            Language::German => "🔍 Sequenznummer wird abgerufen...",
            Language::Spanish => "🔍 Obteniendo número de secuencia...",
            _ => "🔍 Fetching sequence number...",
        }
    }

    fn fmt_xdr_ready(&self, net: &str, seq: i64) -> String {
        match self.language() {
            Language::Hungarian => format!("✅ XDR Kész! [{}] (Seq: {})", net, seq),
            Language::French => format!("✅ XDR Prêt ! [{}] (Séq : {})", net, seq),
            Language::German => format!("✅ XDR bereit! [{}] (Seq: {})", net, seq),
            Language::Spanish => format!("✅ ¡XDR listo! [{}] (Sec: {})", net, seq),
            _ => format!("✅ XDR Ready! [{}] (Seq: {})", net, seq),
        }
    }

    fn btn_activate_faucet(&self) -> &'static str {
        match self.language() {
            Language::English => "🚀 Activate (Faucet)",
            Language::Hungarian => "🚀 Aktiválás (Faucet)",
            Language::French => "🚀 Activer (Faucet)",
            Language::German => "🚀 Aktivieren (Faucet)",
            Language::Spanish => "🚀 Activar (Faucet)",
            _ => "🚀 Activate (Faucet)",
        }
    }

    fn btn_generate_xdr(&self) -> &'static str {
        match self.language() {
            Language::English => "🛠 Generate Transaction XDR",
            Language::Hungarian => "🛠 Tranzakció XDR Generálása",
            Language::French => "🛠 Générer le XDR de transaction",
            Language::German => "🛠 Transaktions-XDR generieren",
            Language::Spanish => "🛠 Generar transacción XDR",
            _ => "🛠 Generate Transaction XDR",
        }
    }

    fn btn_submit_tx(&self) -> &'static str {
        match self.language() {
            Language::English => "🚀 SUBMIT Transaction",
            Language::Hungarian => "🚀 Tranzakció BEKÜLDÉSE",
            Language::French => "🚀 ENVOYER la Transaction",
            Language::German => "🚀 Transaktion SENDEN",
            Language::Spanish => "🚀 ENVIAR Transacción",
            _ => "🚀 SUBMIT Transaction",
        }
    }

    fn lbl_signed_xdr(&self) -> &'static str {
        match self.language() {
            Language::English => "SIGNED XDR:",
            Language::Hungarian => "ALÁÍRT XDR:",
            Language::French => "XDR SIGNÉ :",
            Language::German => "SIGNIERTES XDR:",
            Language::Spanish => "XDR FIRMADO:",
            _ => "SIGNED XDR:",
        }
    }

    fn network_switch_save_prompt(&self) -> &'static str {
        match self.language() {
            Language::English => "You have a secret key loaded. Would you like to save it before switching networks?",
            Language::Hungarian => "Van betöltött titkos kulcsod. Szeretnéd elmenteni a hálózatváltás előtt?",
            Language::French => "Vous avez une cl\u{00E9} secr\u{00E8}te charg\u{00E9}e. Voulez-vous la sauvegarder avant de changer de r\u{00E9}seau\u{00A0}?",
            Language::German => "Sie haben einen geheimen Schl\u{00FC}ssel geladen. M\u{00F6}chten Sie ihn vor dem Netzwerkwechsel speichern?",
            Language::Spanish => "\u{00BF}Tiene una clave secreta cargada. Desea guardarla antes de cambiar de red?",
            _ => "You have a secret key loaded. Would you like to save it before switching networks?",
        }
    }

    fn btn_save_and_switch(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F4BE} Save & Switch",
            Language::Hungarian => "\u{1F4BE} Mentés és váltás",
            Language::French => "\u{1F4BE} Sauvegarder et changer",
            Language::German => "\u{1F4BE} Speichern und wechseln",
            Language::Spanish => "\u{1F4BE} Guardar y cambiar",
            _ => "\u{1F4BE} Save & Switch",
        }
    }

    fn btn_switch_and_save(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F504} Switch & Save",
            Language::Hungarian => "\u{1F504} Váltás és mentés",
            Language::French => "\u{1F504} Changer et sauvegarder",
            Language::German => "\u{1F504} Wechseln und speichern",
            Language::Spanish => "\u{1F504} Cambiar y guardar",
            _ => "\u{1F504} Switch & Save",
        }
    }

    fn btn_switch_without_saving(&self) -> &'static str {
        match self.language() {
            Language::English => "Switch without saving",
            Language::Hungarian => "Váltás mentés nélkül",
            Language::French => "Changer sans sauvegarder",
            Language::German => "Wechseln ohne zu speichern",
            Language::Spanish => "Cambiar sin guardar",
            _ => "Switch without saving",
        }
    }

    fn lbl_mainnet_account(&self) -> &'static str {
        match self.language() {
            Language::English => "Mainnet Account",
            Language::Hungarian => "Mainnet Fiók",
            Language::French => "Compte Mainnet",
            Language::German => "Mainnet-Konto",
            Language::Spanish => "Cuenta Mainnet",
            _ => "Mainnet Account",
        }
    }

    fn lbl_testnet_account(&self) -> &'static str {
        match self.language() {
            Language::English => "Testnet Account",
            Language::Hungarian => "Testnet Fiók",
            Language::French => "Compte Testnet",
            Language::German => "Testnet-Konto",
            Language::Spanish => "Cuenta Testnet",
            _ => "Testnet Account",
        }
    }

    fn lbl_no_account(&self) -> &'static str {
        match self.language() {
            Language::English => "No account",
            Language::Hungarian => "Nincs fiók",
            Language::French => "Aucun compte",
            Language::German => "Kein Konto",
            Language::Spanish => "Sin cuenta",
            _ => "No account",
        }
    }
}
