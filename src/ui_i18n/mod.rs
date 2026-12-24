mod core_i18n;
mod auth_i18n;
mod keys_i18n;
mod clipboard_i18n;
mod store_ui_i18n;
mod stellar_ui_i18n;
mod sea_ui_i18n;
mod qr_i18n;
mod sss_i18n;
mod log_i18n;
mod p2p_i18n;
mod mlm_i18n;
mod cyf_i18n;
mod zs_i18n;

pub use core_i18n::CoreI18n;
pub use auth_i18n::AuthI18n;
pub use keys_i18n::KeysI18n;
pub use clipboard_i18n::ClipboardI18n;
pub use store_ui_i18n::StoreUiI18n;
pub use stellar_ui_i18n::StellarUiI18n;
pub use sea_ui_i18n::SeaUiI18n;
pub use qr_i18n::QrI18n;
pub use sss_i18n::SssI18n;
pub use log_i18n::LogI18n;
pub use p2p_i18n::P2pI18n;
pub use mlm_i18n::MlmI18n;
pub use cyf_i18n::CyfI18n;
pub use zs_i18n::ZsI18n;

use crate::Language;

pub trait I18nLanguage {
    fn language(&self) -> Language;
}
