use crate::Language;
use super::I18nLanguage;

#[allow(async_fn_in_trait)]
pub trait SssI18n: I18nLanguage {
    fn sss_modal_title(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F512} Recovery Shares",
            Language::Hungarian => "\u{1F512} Visszaállítási részletek",
            Language::French => "\u{1F512} Parts de récupération",
            Language::German => "\u{1F512} Wiederherstellungsanteile",
            Language::Spanish => "\u{1F512} Partes de recuperación",
            _ => "\u{1F512} Recovery Shares",
        }
    }

    fn sss_modal_description(&self) -> &'static str {
        match self.language() {
            Language::English => "Distribute these shares to your trusted nodes. Any 3 of 7 can reconstruct your brain-secret.",
            Language::Hungarian => "Oszd el ezeket a részleteket a megbízható csomópontjaid között. Bármely 3 a 7-ből elegendő az agy-titok visszaállításához.",
            Language::French => "Distribuez ces parts à vos nœuds de confiance. 3 parts sur 7 suffisent pour reconstituer votre secret.",
            Language::German => "Verteile diese Anteile an deine vertrauenswürdigen Knoten. 3 von 7 genügen zur Wiederherstellung deines Geheimnisses.",
            Language::Spanish => "Distribuye estas partes a tus nodos de confianza. 3 de 7 son suficientes para reconstruir tu secreto.",
            _ => "Distribute these shares to your trusted nodes. Any 3 of 7 can reconstruct your brain-secret.",
        }
    }

    fn sss_share_label(&self, n: usize) -> String {
        match self.language() {
            Language::Hungarian => format!("{}. részlet", n),
            Language::French => format!("Part {}", n),
            Language::German => format!("Anteil {}", n),
            Language::Spanish => format!("Parte {}", n),
            _ => format!("Share {}", n),
        }
    }

    fn btn_copy_share(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F4CB} Copy",
            Language::Hungarian => "\u{1F4CB} Másolás",
            Language::French => "\u{1F4CB} Copier",
            Language::German => "\u{1F4CB} Kopieren",
            Language::Spanish => "\u{1F4CB} Copiar",
            _ => "\u{1F4CB} Copy",
        }
    }

    fn sss_share_copied(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{2705} Copied!",
            Language::Hungarian => "\u{2705} Másolva!",
            Language::French => "\u{2705} Copié !",
            Language::German => "\u{2705} Kopiert!",
            Language::Spanish => "\u{2705} ¡Copiado!",
            _ => "\u{2705} Copied!",
        }
    }
}
