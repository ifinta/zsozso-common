pub trait ScI18n {
    fn rpc_unreachable(&self, error: &str) -> String;
    fn simulation_failed(&self, detail: &str) -> String;
    fn tx_submission_failed(&self, detail: &str) -> String;
    fn tx_pending(&self) -> &'static str;
    fn tx_success(&self) -> &'static str;
    fn tx_failed(&self, detail: &str) -> String;
    fn tx_not_found(&self) -> &'static str;
    fn invalid_response(&self, detail: &str) -> String;
    fn contract_error(&self, detail: &str) -> String;
}

