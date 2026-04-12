use crate::Language;
use super::I18nLanguage;

#[allow(async_fn_in_trait)]
pub trait CyfI18n: I18nLanguage {
    fn tab_cyf(&self) -> &'static str {
        match self.language() {
            _ => "CYF",
        }
    }

    fn btn_burn(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1F525} Burn",
            Language::Hungarian => "\u{1F525} Égetés",
            Language::French => "\u{1F525} Brûler",
            Language::German => "\u{1F525} Verbrennen",
            Language::Spanish => "\u{1F525} Quemar",
            _ => "\u{1F525} Burn",
        }
    }

    fn btn_mint(&self) -> &'static str {
        match self.language() {
            Language::English => "\u{1FA99} Mint",
            Language::Hungarian => "\u{1FA99} Kibocsátás",
            Language::French => "\u{1FA99} Émettre",
            Language::German => "\u{1FA99} Prägen",
            Language::Spanish => "\u{1FA99} Acuñar",
            _ => "\u{1FA99} Mint",
        }
    }

    fn cyf_not_implemented(&self, fn_name: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("A(z) {} funkció még nincs implementálva.", fn_name),
            Language::French => format!("La fonction {} n'est pas encore implémentée.", fn_name),
            Language::German => format!("Die Funktion {} ist noch nicht implementiert.", fn_name),
            Language::Spanish => format!("La función {} aún no está implementada.", fn_name),
            _ => format!("The {} function is not yet implemented.", fn_name),
        }
    }
}
