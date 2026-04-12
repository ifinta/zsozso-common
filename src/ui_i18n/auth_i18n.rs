use crate::Language;
use super::I18nLanguage;

#[allow(async_fn_in_trait)]
pub trait AuthI18n: I18nLanguage {
    fn gate_title(&self) -> &'static str {
        match self.language() {
            Language::English => "Welcome to Zsozso",
            Language::Hungarian => "Üdvözöl a Zsozso",
            Language::French => "Bienvenue sur Zsozso",
            Language::German => "Willkommen bei Zsozso",
            Language::Spanish => "Bienvenido a Zsozso",
            _ => "Welcome to Zsozso",
        }
    }

    fn authenticating(&self) -> &'static str {
        match self.language() {
            Language::English => "Authenticating...",
            Language::Hungarian => "Hitelesítés...",
            Language::French => "Authentification...",
            Language::German => "Authentifizierung...",
            Language::Spanish => "Autenticando...",
            _ => "Authenticating...",
        }
    }

    fn auth_failed(&self) -> &'static str {
        match self.language() {
            Language::English => "Authentication failed",
            Language::Hungarian => "A hitelesítés sikertelen",
            Language::French => "Échec de l'authentification",
            Language::German => "Authentifizierung fehlgeschlagen",
            Language::Spanish => "Autenticación fallida",
            _ => "Authentication failed",
        }
    }

    fn btn_exit(&self) -> &'static str {
        match self.language() {
            Language::English => "Exit now",
            Language::Hungarian => "Kilépés",
            Language::French => "Quitter",
            Language::German => "Beenden",
            Language::Spanish => "Salir ahora",
            _ => "Exit now",
        }
    }

    fn no_prf_key(&self) -> &'static str {
        match self.language() {
            Language::English => "No passkey encryption key available. Re-authenticate first.",
            Language::Hungarian => "Nincs passkey titkosítási kulcs. Először hitelesítsd magad újra.",
            Language::French => "Aucune clé de chiffrement passkey disponible. Réauthentifiez-vous d'abord.",
            Language::German => "Kein Passkey-Verschlüsselungsschlüssel verfügbar. Bitte zuerst erneut authentifizieren.",
            Language::Spanish => "No hay clave de cifrado de passkey disponible. Vuelva a autenticarse.",
            _ => "No passkey encryption key available. Re-authenticate first.",
        }
    }

    fn lbl_biometric(&self) -> &'static str {
        match self.language() {
            Language::English => "Biometric Identification",
            Language::Hungarian => "Biometrikus azonosítás",
            Language::French => "Identification biométrique",
            Language::German => "Biometrische Identifikation",
            Language::Spanish => "Identificación biométrica",
            _ => "Biometric Identification",
        }
    }

    fn lbl_biometric_desc(&self) -> &'static str {
        match self.language() {
            Language::English => "Use biometric authentication to protect your wallet",
            Language::Hungarian => "Biometrikus hitelesítés használata a tárca védelméhez",
            Language::French => "Utiliser l'authentification biométrique pour protéger votre portefeuille",
            Language::German => "Biometrische Authentifizierung zum Schutz Ihrer Wallet verwenden",
            Language::Spanish => "Usar autenticación biométrica para proteger su billetera",
            _ => "Use biometric authentication to protect your wallet",
        }
    }

    fn biometric_required_to_save(&self) -> &'static str {
        match self.language() {
            Language::English => "Please enable Biometric Identification in Settings before saving your secret.",
            Language::Hungarian => "Kérjük, először kapcsold be a Biometrikus azonosítást a Beállításokban a titok mentése előtt.",
            Language::French => "Veuillez activer l'Identification biométrique dans les Paramètres avant de sauvegarder votre secret.",
            Language::German => "Bitte aktivieren Sie die Biometrische Identifikation in den Einstellungen, bevor Sie Ihr Geheimnis speichern.",
            Language::Spanish => "Por favor, active la Identificación biométrica en Ajustes antes de guardar su secreto.",
            _ => "Please enable Biometric Identification in Settings before saving your secret.",
        }
    }

    fn lbl_pin_code(&self) -> &'static str {
        match self.language() {
            Language::English => "PIN Code",
            Language::Hungarian => "PIN Kód",
            Language::French => "Code PIN",
            Language::German => "PIN-Code",
            Language::Spanish => "Código PIN",
            _ => "PIN Code",
        }
    }

    fn lbl_pin_code_desc(&self) -> &'static str {
        match self.language() {
            Language::English => "Set a PIN code to protect your wallet (localhost only)",
            Language::Hungarian => "Állítson be PIN kódot a tárca védelméhez (csak localhost)",
            Language::French => "Définissez un code PIN pour protéger votre portefeuille (localhost uniquement)",
            Language::German => "Legen Sie einen PIN-Code fest, um Ihre Wallet zu schützen (nur localhost)",
            Language::Spanish => "Establezca un código PIN para proteger su billetera (solo localhost)",
            _ => "Set a PIN code to protect your wallet (localhost only)",
        }
    }

    fn lbl_pin_code_ph(&self) -> &'static str {
        match self.language() {
            Language::English => "Enter PIN...",
            Language::Hungarian => "PIN megadása...",
            Language::French => "Entrez le PIN...",
            Language::German => "PIN eingeben...",
            Language::Spanish => "Ingrese PIN...",
            _ => "Enter PIN...",
        }
    }

    fn btn_set_pin(&self) -> &'static str {
        match self.language() {
            Language::English => "Set PIN",
            Language::Hungarian => "PIN Beállítása",
            Language::French => "Définir le PIN",
            Language::German => "PIN festlegen",
            Language::Spanish => "Establecer PIN",
            _ => "Set PIN",
        }
    }
}
