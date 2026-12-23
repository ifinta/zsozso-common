use dioxus::prelude::*;

use crate::Language;

const DEFAULT_CLASS: &str = "zsozso-lang-selector";
const DEFAULT_STYLE: &str = ".zsozso-lang-selector { width: 100%; padding: 12px; border: 1px solid #17a2b8; border-radius: 8px; font-weight: bold; cursor: pointer; color: #17a2b8; background: white; font-size: 1em; margin-bottom: 20px; box-sizing: border-box; }";

const LANGUAGES: [(Language, &str, &str); 5] = [
    (Language::English, "en", "English"),
    (Language::Hungarian, "hu", "Magyar"),
    (Language::French, "fr", "Français"),
    (Language::German, "de", "Deutsch"),
    (Language::Spanish, "es", "Español"),
];

fn resolve_selector_style(class: Option<String>) -> (String, bool) {
    match class {
        Some(custom) => (custom, false),
        None => (DEFAULT_CLASS.to_string(), true),
    }
}

fn lang_to_code(lang: Language) -> &'static str {
    match lang {
        Language::Hungarian => "hu",
        Language::French => "fr",
        Language::German => "de",
        Language::Spanish => "es",
        _ => "en",
    }
}

fn code_to_lang(code: &str) -> Language {
    match code {
        "hu" => Language::Hungarian,
        "fr" => Language::French,
        "de" => Language::German,
        "es" => Language::Spanish,
        _ => Language::English,
    }
}

/// Reusable language selector dropdown for all supported `Language` variants.
///
/// When `class` is `None`, applies the default `"zsozso-lang-selector"` class
/// and injects a scoped `<style>` rule matching the standard Zsozso PWA look.
/// When `class` is `Some(custom)`, uses `custom` without injecting default styles.
#[component]
pub fn LanguageSelector(
    mut language: Signal<Language>,
    on_change: Option<EventHandler<Language>>,
    class: Option<String>,
) -> Element {
    let current = *language.read();
    let current_code = lang_to_code(current);
    let (select_class, inject_default_style) = resolve_selector_style(class);

    rsx! {
        if inject_default_style {
            style { "{DEFAULT_STYLE}" }
        }
        select {
            class: "{select_class}",
            value: "{current_code}",
            onchange: move |evt| {
                let next = code_to_lang(&evt.value());
                language.set(next);
                if let Some(handler) = &on_change {
                    handler.call(next);
                }
            },
            for (lang, code, label) in LANGUAGES {
                option {
                    key: "{code}",
                    value: "{code}",
                    selected: current == lang,
                    "{label}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_selector_style_uses_default_when_none() {
        let (class, inject) = resolve_selector_style(None);
        assert_eq!(class, "zsozso-lang-selector");
        assert!(inject);
        assert!(DEFAULT_STYLE.starts_with(".zsozso-lang-selector {"));
        assert!(DEFAULT_STYLE.contains("width: 100%;"));
        assert!(DEFAULT_STYLE.contains("padding: 12px;"));
        assert!(DEFAULT_STYLE.contains("border: 1px solid #17a2b8;"));
        assert!(DEFAULT_STYLE.contains("border-radius: 8px;"));
        assert!(DEFAULT_STYLE.contains("color: #17a2b8;"));
        assert!(DEFAULT_STYLE.contains("background: white;"));
        assert!(DEFAULT_STYLE.contains("font-size: 1em;"));
    }

    #[test]
    fn resolve_selector_style_uses_custom_when_some() {
        let (class, inject) = resolve_selector_style(Some("custom-lang".to_string()));
        assert_eq!(class, "custom-lang");
        assert!(!inject);
    }
}
