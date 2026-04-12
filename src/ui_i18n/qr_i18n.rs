use crate::Language;
use super::I18nLanguage;

#[allow(async_fn_in_trait)]
pub trait QrI18n: I18nLanguage {
    fn btn_scan_qr(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F4F7} Scan QR",
            Language::Hungarian => "\u{1F4F7} QR Szkennelés",
            Language::French => "\u{1F4F7} Scanner QR",
            Language::German => "\u{1F4F7} QR scannen",
            Language::Spanish => "\u{1F4F7} Escanear QR",
            _ => "\u{1F4F7} Scan QR",
        }
    }

    fn scan_scanning(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F4F7} Scanning...",
            Language::Hungarian => "\u{1F4F7} Szkennelés...",
            Language::French => "\u{1F4F7} Scan en cours...",
            Language::German => "\u{1F4F7} Wird gescannt...",
            Language::Spanish => "\u{1F4F7} Escaneando...",
            _ => "\u{1F4F7} Scanning...",
        }
    }

    fn scan_success(&self, key: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("\u{2705} Beolvasva: {}", key),
            Language::French => format!("\u{2705} Scanné : {}", key),
            Language::German => format!("\u{2705} Gescannt: {}", key),
            Language::Spanish => format!("\u{2705} Escaneado: {}", key),
            _ => format!("\u{2705} Scanned: {}", key),
        }
    }

    fn scan_error(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("\u{274C} Szkennelés sikertelen: {}", e),
            Language::French => format!("\u{274C} Échec du scan : {}", e),
            Language::German => format!("\u{274C} Scan fehlgeschlagen: {}", e),
            Language::Spanish => format!("\u{274C} Error al escanear: {}", e),
            _ => format!("\u{274C} Scan failed: {}", e),
        }
    }
}
