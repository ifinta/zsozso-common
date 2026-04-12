use crate::Language;
use super::I18nLanguage;

#[allow(async_fn_in_trait)]
pub trait ClipboardI18n: I18nLanguage {
    fn copy_label(&self) -> &'static str {
        match self.language() {
            Language::English => "Copy",
            Language::Hungarian => "Másolás",
            Language::French => "Copier",
            Language::German => "Kopieren",
            Language::Spanish => "Copiar",
            _ => "Copy",
        }
    }

    fn copied(&self) -> &'static str {
        match self.language() {
            Language::English => "COPIED!",
            Language::Hungarian => "MÁSOLVA!",
            Language::French => "COPIÉ !",
            Language::German => "KOPIERT!",
            Language::Spanish => "¡COPIADO!",
            _ => "COPIED!",
        }
    }

    fn clipboard_cleared(&self) -> &'static str {
        match self.language() {
            Language::English => "🔐 Clipboard cleared for security.",
            Language::Hungarian => "🔐 Vágólap törölve a biztonság érdekében.",
            Language::French => "🔐 Presse-papiers vidé par mesure de sécurité.",
            Language::German => "🔐 Zwischenablage aus Sicherheitsgründen geleert.",
            Language::Spanish => "🔐 Portapapeles limpiado por seguridad.",
            _ => "🔐 Clipboard cleared for security.",
        }
    }

    fn clipboard_modal_text(&self) -> &'static str {
        match self.language() {
            Language::English => "The content has been copied to the clipboard. When you close this dialog, the clipboard will be cleared for security.",
            Language::Hungarian => "A tartalom a vágólapra került. Amikor bezárod ezt az ablakot, a vágólap tartalma biztonsági okokból törlődik.",
            Language::French => "Le contenu a été copié dans le presse-papiers. Lorsque vous fermerez cette fenêtre, le presse-papiers sera vidé par mesure de sécurité.",
            Language::German => "Der Inhalt wurde in die Zwischenablage kopiert. Beim Schließen dieses Fensters wird die Zwischenablage aus Sicherheitsgründen geleert.",
            Language::Spanish => "El contenido se ha copiado al portapapeles. Al cerrar este diálogo, el portapapeles se limpiará por seguridad.",
            _ => "The content has been copied to the clipboard. When you close this dialog, the clipboard will be cleared for security.",
        }
    }

    fn btn_clear_clipboard(&self) -> &'static str {
        match self.language() {
            Language::English => "🗑️ Clear clipboard content",
            Language::Hungarian => "🗑️ Törlöm a vágólap tartalmát",
            Language::French => "🗑️ Vider le presse-papiers",
            Language::German => "🗑️ Zwischenablage leeren",
            Language::Spanish => "🗑️ Limpiar portapapeles",
            _ => "🗑️ Clear clipboard content",
        }
    }
}
