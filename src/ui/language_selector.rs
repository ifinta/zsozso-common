use dioxus::prelude::*;

use crate::Language;

const LANGUAGES: [(Language, &str, &str); 5] = [
    (Language::English, "en", "English"),
    (Language::Hungarian, "hu", "Magyar"),
    (Language::French, "fr", "Français"),
    (Language::German, "de", "Deutsch"),
    (Language::Spanish, "es", "Español"),
];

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
#[component]
pub fn LanguageSelector(
    mut language: Signal<Language>,
    on_change: Option<EventHandler<Language>>,
    class: Option<String>,
) -> Element {
    let current = *language.read();
    let current_code = lang_to_code(current);

    rsx! {
        select {
            class: class,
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
