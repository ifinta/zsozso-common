use crate::Language;
use super::I18nLanguage;

#[allow(async_fn_in_trait)]
pub trait ZsI18n: I18nLanguage {
    fn tab_zsozso(&self) -> &'static str {
        match self.language() {
            _ => "ZS",
        }
    }

    fn lbl_xlm_balance(&self) -> &'static str {
        match self.language() {
            _ => "XLM",
        }
    }

    fn lbl_zsozso_balance(&self) -> &'static str {
        match self.language() {
            _ => "ZSOZSO",
        }
    }

    fn lbl_locked_zsozso(&self) -> &'static str {
        match self.language() {
            Language::English => "Locked ZSOZSO",
            Language::Hungarian => "Zárolt ZSOZSO",
            Language::French => "ZSOZSO verrouillé",
            Language::German => "Gesperrtes ZSOZSO",
            Language::Spanish => "ZSOZSO bloqueado",
            _ => "Locked ZSOZSO",
        }
    }

    fn btn_lock(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F512} Lock",
            Language::Hungarian => "\u{1F512} Zárolás",
            Language::French => "\u{1F512} Verrouiller",
            Language::German => "\u{1F512} Sperren",
            Language::Spanish => "\u{1F512} Bloquear",
            _ => "\u{1F512} Lock",
        }
    }

    fn btn_unlock(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F513} Unlock",
            Language::Hungarian => "\u{1F513} Feloldás",
            Language::French => "\u{1F513} Déverrouiller",
            Language::German => "\u{1F513} Entsperren",
            Language::Spanish => "\u{1F513} Desbloquear",
            _ => "\u{1F513} Unlock",
        }
    }

    fn btn_refresh_balances(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F504} Refresh",
            Language::Hungarian => "\u{1F504} Frissítés",
            Language::French => "\u{1F504} Rafraîchir",
            Language::German => "\u{1F504} Aktualisieren",
            Language::Spanish => "\u{1F504} Actualizar",
            _ => "\u{1F504} Refresh",
        }
    }

    fn zs_fetching_balances(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F504} Fetching balances...",
            Language::Hungarian => "\u{1F504} Egyenlegek lekérése...",
            Language::French => "\u{1F504} Récupération des soldes...",
            Language::German => "\u{1F504} Salden werden abgerufen...",
            Language::Spanish => "\u{1F504} Obteniendo saldos...",
            _ => "\u{1F504} Fetching balances...",
        }
    }

    fn zs_mainnet_only(&self) -> &'static str {
        match self.language() {
            Language::English => "ZSOZSO is only available on Mainnet. Switch to Mainnet in Settings.",
            Language::Hungarian => "A ZSOZSO csak Mainnet-en elérhető. Válts Mainnet-re a Beállításokban.",
            Language::French => "ZSOZSO n'est disponible que sur Mainnet. Basculez vers Mainnet dans les Paramètres.",
            Language::German => "ZSOZSO ist nur auf Mainnet verfügbar. Wechseln Sie zu Mainnet in den Einstellungen.",
            Language::Spanish => "ZSOZSO solo está disponible en Mainnet. Cambie a Mainnet en Ajustes.",
            _ => "ZSOZSO is only available on Mainnet. Switch to Mainnet in Settings.",
        }
    }

    fn zs_no_key(&self) -> &'static str {
        match self.language() {
            Language::English => "Load a key first in Settings.",
            Language::Hungarian => "Előbb tölts be egy kulcsot a Beállításokban.",
            Language::French => "Chargez d'abord une clé dans les Paramètres.",
            Language::German => "Laden Sie zuerst einen Schlüssel in den Einstellungen.",
            Language::Spanish => "Cargue una clave primero en Ajustes.",
            _ => "Load a key first in Settings.",
        }
    }

    fn zs_locking(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F512} Locking ZSOZSO...",
            Language::Hungarian => "\u{1F512} ZSOZSO zárolása...",
            Language::French => "\u{1F512} Verrouillage de ZSOZSO...",
            Language::German => "\u{1F512} ZSOZSO wird gesperrt...",
            Language::Spanish => "\u{1F512} Bloqueando ZSOZSO...",
            _ => "\u{1F512} Locking ZSOZSO...",
        }
    }

    fn zs_unlocking(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F513} Unlocking ZSOZSO...",
            Language::Hungarian => "\u{1F513} ZSOZSO feloldása...",
            Language::French => "\u{1F513} Déverrouillage de ZSOZSO...",
            Language::German => "\u{1F513} ZSOZSO wird entsperrt...",
            Language::Spanish => "\u{1F513} Desbloqueando ZSOZSO...",
            _ => "\u{1F513} Unlocking ZSOZSO...",
        }
    }

    fn fmt_zs_lock_success(&self, amount: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("\u{2705} {} ZSOZSO zárolva", amount),
            Language::French => format!("\u{2705} {} ZSOZSO verrouillé", amount),
            Language::German => format!("\u{2705} {} ZSOZSO gesperrt", amount),
            Language::Spanish => format!("\u{2705} {} ZSOZSO bloqueado", amount),
            _ => format!("\u{2705} Locked {} ZSOZSO", amount),
        }
    }

    fn fmt_zs_unlock_success(&self, amount: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("\u{2705} {} ZSOZSO feloldva", amount),
            Language::French => format!("\u{2705} {} ZSOZSO déverrouillé", amount),
            Language::German => format!("\u{2705} {} ZSOZSO entsperrt", amount),
            Language::Spanish => format!("\u{2705} {} ZSOZSO desbloqueado", amount),
            _ => format!("\u{2705} Unlocked {} ZSOZSO", amount),
        }
    }

    fn fmt_zs_lock_error(&self, err: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("\u{274C} Zárolás sikertelen: {}", err),
            Language::French => format!("\u{274C} Échec du verrouillage : {}", err),
            Language::German => format!("\u{274C} Sperrung fehlgeschlagen: {}", err),
            Language::Spanish => format!("\u{274C} Bloqueo fallido: {}", err),
            _ => format!("\u{274C} Lock failed: {}", err),
        }
    }

    fn fmt_zs_unlock_error(&self, err: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("\u{274C} Feloldás sikertelen: {}", err),
            Language::French => format!("\u{274C} Échec du déverrouillage : {}", err),
            Language::German => format!("\u{274C} Entsperrung fehlgeschlagen: {}", err),
            Language::Spanish => format!("\u{274C} Desbloqueo fallido: {}", err),
            _ => format!("\u{274C} Unlock failed: {}", err),
        }
    }

    fn zs_invalid_amount(&self) -> &'static str {
        match self.language() {
            Language::English => "Please enter a valid amount.",
            Language::Hungarian => "Kérlek, adj meg egy érvényes összeget.",
            Language::French => "Veuillez entrer un montant valide.",
            Language::German => "Bitte geben Sie einen gültigen Betrag ein.",
            Language::Spanish => "Por favor, ingrese un monto válido.",
            _ => "Please enter a valid amount.",
        }
    }

    fn lbl_amount(&self) -> &'static str {
        match self.language() {
            Language::English => "Amount",
            Language::Hungarian => "Összeg",
            Language::French => "Montant",
            Language::German => "Betrag",
            Language::Spanish => "Monto",
            _ => "Amount",
        }
    }
}
