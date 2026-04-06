pub trait DbI18n {
    fn read_error(&self, error: &str) -> String;
    fn write_error(&self, error: &str) -> String;
    fn subscribe_error(&self, error: &str) -> String;
    fn connection_error(&self, error: &str) -> String;
    fn sea_error(&self, error: &str) -> String;
}

