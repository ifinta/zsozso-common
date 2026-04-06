pub trait StoreI18n {
    fn storage_error(&self, error: &str) -> String;
    fn save_error(&self, error: &str) -> String;
    fn load_error(&self, error: &str) -> String;
}

