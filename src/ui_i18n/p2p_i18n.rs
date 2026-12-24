use crate::Language;
use super::I18nLanguage;

pub trait P2pI18n: I18nLanguage {
    fn p2p_title(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Offline P2P (WebRTC)",
            Language::French => "P2P hors ligne (WebRTC)",
            Language::German => "Offline-P2P (WebRTC)",
            Language::Spanish => "P2P sin conexión (WebRTC)",
            _ => "Offline P2P (WebRTC)",
        }
    }

    fn btn_p2p_check_request(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Kérés ellenőrzése",
            Language::French => "Vérifier la demande",
            Language::German => "Anfrage prüfen",
            Language::Spanish => "Comprobar solicitud",
            _ => "Check Request",
        }
    }

    fn p2p_status_connected(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Kapcsolódva",
            Language::French => "Connecté",
            Language::German => "Verbunden",
            Language::Spanish => "Conectado",
            _ => "Connected",
        }
    }

    fn p2p_status_waiting(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Várakozás...",
            Language::French => "En attente...",
            Language::German => "Warten...",
            Language::Spanish => "Esperando...",
            _ => "Waiting...",
        }
    }

    fn p2p_status_disconnected(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Nincs kapcsolat",
            Language::French => "Déconnecté",
            Language::German => "Getrennt",
            Language::Spanish => "Desconectado",
            _ => "Disconnected",
        }
    }

    fn p2p_modal_title(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "P2P vágólap állapota",
            Language::French => "État du presse-papiers P2P",
            Language::German => "P2P-Zwischenablage-Status",
            Language::Spanish => "Estado del portapapeles P2P",
            _ => "P2P Clipboard Status",
        }
    }

    fn p2p_clip_empty(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Üres",
            Language::French => "Vide",
            Language::German => "Leer",
            Language::Spanish => "Vacío",
            _ => "Empty",
        }
    }

    fn p2p_clip_own_offer(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Saját ajánlat",
            Language::French => "Propre offre",
            Language::German => "Eigenes Angebot",
            Language::Spanish => "Oferta propia",
            _ => "Own Offer",
        }
    }

    fn p2p_clip_own_answer(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Saját válasz",
            Language::French => "Propre réponse",
            Language::German => "Eigene Antwort",
            Language::Spanish => "Respuesta propia",
            _ => "Own Answer",
        }
    }

    fn p2p_clip_foreign_offer(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Idegen ajánlat",
            Language::French => "Offre externe",
            Language::German => "Fremdes Angebot",
            Language::Spanish => "Oferta externa",
            _ => "Foreign Offer",
        }
    }

    fn p2p_clip_foreign_answer(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Idegen válasz",
            Language::French => "Réponse externe",
            Language::German => "Fremde Antwort",
            Language::Spanish => "Respuesta externa",
            _ => "Foreign Answer",
        }
    }

    fn p2p_clip_unknown(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Ismeretlen tartalom",
            Language::French => "Contenu inconnu",
            Language::German => "Unbekannter Inhalt",
            Language::Spanish => "Contenido desconocido",
            _ => "Unknown content",
        }
    }

    fn btn_p2p_copy_answer(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Válasz másolása",
            Language::French => "Copier la réponse",
            Language::German => "Antwort kopieren",
            Language::Spanish => "Copiar respuesta",
            _ => "Copy Answer",
        }
    }

    fn btn_p2p_send_offer(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Ajánlat küldése",
            Language::French => "Envoyer l'offre",
            Language::German => "Angebot senden",
            Language::Spanish => "Enviar oferta",
            _ => "Send Offer",
        }
    }

    fn btn_p2p_send_data(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "ADAT küldése",
            Language::French => "Envoyer DONNÉES",
            Language::German => "DATEN senden",
            Language::Spanish => "Enviar DATOS",
            _ => "Send DATA",
        }
    }

    fn btn_p2p_clear_clipboard(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Vágólap törlése",
            Language::French => "Vider le presse-papiers",
            Language::German => "Zwischenablage leeren",
            Language::Spanish => "Limpiar portapapeles",
            _ => "Clear Clipboard",
        }
    }

    fn btn_p2p_cancel(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Mégse",
            Language::French => "Annuler",
            Language::German => "Abbrechen",
            Language::Spanish => "Cancelar",
            _ => "Cancel",
        }
    }

    fn p2p_lbl_tx(&self) -> &'static str {
        "TX"
    }

    fn p2p_lbl_rx(&self) -> &'static str {
        "RX"
    }

    fn p2p_action_cleared(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "törölve",
            Language::French => "effacés",
            Language::German => "gelöscht",
            Language::Spanish => "eliminados",
            _ => "cleared",
        }
    }

    fn p2p_action_kept(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "megtartva",
            Language::French => "conservés",
            Language::German => "behalten",
            Language::Spanish => "conservados",
            _ => "kept",
        }
    }

    fn p2p_fmt_tx_stats(&self, total: usize, app: &str, action: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("{} napló innen: {} ({})", total, app, action),
            Language::French => format!("{} journaux de {} ({})", total, app, action),
            Language::German => format!("{} Protokolle von {} ({})", total, app, action),
            Language::Spanish => format!("{} registros de {} ({})", total, app, action),
            _ => format!("{} logs from {} ({})", total, app, action),
        }
    }

    fn p2p_fmt_rx_stats(&self, imported: usize, app: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("{} új napló innen: {}", imported, app),
            Language::French => format!("{} nouveaux journaux de {}", imported, app),
            Language::German => format!("{} neue Protokolle von {}", imported, app),
            Language::Spanish => format!("{} nuevos registros de {}", imported, app),
            _ => format!("{} new logs from {}", imported, app),
        }
    }

    fn p2p_msg_exporting(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Naplók exportálása szinkronizáláshoz...",
            Language::French => "Exportation des journaux pour synchronisation...",
            Language::German => "Protokolle werden für Synchronisierung exportiert...",
            Language::Spanish => "Exportando registros para sincronización...",
            _ => "Exporting logs for sync...",
        }
    }

    fn p2p_fmt_export_error(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Exportálási hiba: {}", e),
            Language::French => format!("Erreur d'exportation : {}", e),
            Language::German => format!("Exportfehler: {}", e),
            Language::Spanish => format!("Error de exportación: {}", e),
            _ => format!("Export error: {}", e),
        }
    }

    fn p2p_fmt_serialize_error(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Szerializálási hiba: {}", e),
            Language::French => format!("Erreur de sérialisation : {}", e),
            Language::German => format!("Serialisierungsfehler: {}", e),
            Language::Spanish => format!("Error de serialización: {}", e),
            _ => format!("Serialize error: {}", e),
        }
    }

    fn p2p_fmt_send_batch_error(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Kötegküldési hiba: {}", e),
            Language::French => format!("Erreur d'envoi du lot : {}", e),
            Language::German => format!("Fehler beim Senden des Blocks: {}", e),
            Language::Spanish => format!("Error al enviar lote: {}", e),
            _ => format!("Send batch error: {}", e),
        }
    }

    fn p2p_fmt_send_done_error(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Lezárási hiba: {}", e),
            Language::French => format!("Erreur de fin d'envoi : {}", e),
            Language::German => format!("Fehler beim Abschließen: {}", e),
            Language::Spanish => format!("Error al finalizar envío: {}", e),
            _ => format!("Send done error: {}", e),
        }
    }

    fn p2p_fmt_sent_waiting_ack(&self, total: usize, app: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("{} napló elküldve innen: {} — várakozás nyugtára...", total, app),
            Language::French => format!("{} journaux envoyés depuis {} — en attente d'accusé...", total, app),
            Language::German => format!("{} Protokolle von {} gesendet — warte auf Bestätigung...", total, app),
            Language::Spanish => format!("{} registros enviados desde {} — esperando confirmación...", total, app),
            _ => format!("Sent {} logs from {} — waiting for ack...", total, app),
        }
    }

    fn p2p_msg_waiting_peer_logs(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Kapcsolódva — várakozás a másik fél naplóira...",
            Language::French => "Connecté — en attente des journaux du pair...",
            Language::German => "Verbunden — warte auf Protokolle der Gegenstelle...",
            Language::Spanish => "Conectado — esperando registros del par...",
            _ => "Connected — waiting for peer logs...",
        }
    }

    fn p2p_fmt_received(&self, raw: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Fogadva: {}", raw),
            Language::French => format!("Reçu : {}", raw),
            Language::German => format!("Empfangen: {}", raw),
            Language::Spanish => format!("Recibido: {}", raw),
            _ => format!("Received: {}", raw),
        }
    }

    fn p2p_fmt_importing(&self, app: &str, count: usize) -> String {
        match self.language() {
            Language::Hungarian => format!("Naplók importálása innen: {} ({} új)...", app, count),
            Language::French => format!("Importation des journaux de {} ({} nouveaux)...", app, count),
            Language::German => format!("Protokolle von {} werden importiert ({} neu)...", app, count),
            Language::Spanish => format!("Importando registros de {} ({} nuevos)...", app, count),
            _ => format!("Importing logs from {} ({} new)...", app, count),
        }
    }

    fn p2p_fmt_import_error(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Importálási hiba: {}", e),
            Language::French => format!("Erreur d'importation : {}", e),
            Language::German => format!("Importfehler: {}", e),
            Language::Spanish => format!("Error de importación: {}", e),
            _ => format!("Import error: {}", e),
        }
    }

    fn p2p_fmt_sync_done(&self, imported: usize, total: usize, app: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Szinkronizálás kész: {} új / {} napló innen: {}.", imported, total, app),
            Language::French => format!("Synchronisation terminée : {} nouveaux sur {} journaux de {}.", imported, total, app),
            Language::German => format!("Synchronisierung fertig: {} neu von {} Protokollen aus {}.", imported, total, app),
            Language::Spanish => format!("Sincronización completada: {} nuevos de {} registros de {}.", imported, total, app),
            _ => format!("Sync done: {} new of {} logs from {}.", imported, total, app),
        }
    }

    fn p2p_fmt_ack_received(&self, imported: usize, total: usize, action: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Nyugta fogadva ({} új) — {} napló {}.", imported, total, action),
            Language::French => format!("Accusé reçu ({} nouveaux) — {} journaux {}.", imported, total, action),
            Language::German => format!("Bestätigung erhalten ({} neu) — {} Protokolle {}.", imported, total, action),
            Language::Spanish => format!("Confirmación recibida ({} nuevos) — {} registros {}.", imported, total, action),
            _ => format!("Ack received ({} new) — {} logs {}.", imported, total, action),
        }
    }

    fn p2p_fmt_answer_copied(&self, len: usize) -> String {
        match self.language() {
            Language::Hungarian => format!("Válasz másolva ({} karakter) — várakozás a kezdeményezőre.", len),
            Language::French => format!("Réponse copiée ({} caractères) — en attente de l'initiateur.", len),
            Language::German => format!("Antwort kopiert ({} Zeichen) — warte auf Initiator.", len),
            Language::Spanish => format!("Respuesta copiada ({} caracteres) — esperando al iniciador.", len),
            _ => format!("Answer copied ({} chars) — waiting for initiator.", len),
        }
    }

    fn p2p_fmt_answer_error(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Válasz hiba: {}", e),
            Language::French => format!("Erreur de réponse : {}", e),
            Language::German => format!("Antwortfehler: {}", e),
            Language::Spanish => format!("Error de respuesta: {}", e),
            _ => format!("Answer error: {}", e),
        }
    }

    fn p2p_msg_answer_accepted(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Válasz elfogadva — naplók szinkronizálása...",
            Language::French => "Réponse acceptée — synchronisation des journaux...",
            Language::German => "Antwort akzeptiert — Protokolle werden synchronisiert...",
            Language::Spanish => "Respuesta aceptada — sincronizando registros...",
            _ => "Answer accepted — syncing logs...",
        }
    }

    fn p2p_fmt_connect_error(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Kapcsolódási hiba: {}", e),
            Language::French => format!("Erreur de connexion : {}", e),
            Language::German => format!("Verbindungsfehler: {}", e),
            Language::Spanish => format!("Error de conexión: {}", e),
            _ => format!("Connect error: {}", e),
        }
    }

    fn p2p_fmt_offer_copied(&self, len: usize) -> String {
        match self.language() {
            Language::Hungarian => format!("Ajánlat másolva ({} karakter).", len),
            Language::French => format!("Offre copiée ({} caractères).", len),
            Language::German => format!("Angebot kopiert ({} Zeichen).", len),
            Language::Spanish => format!("Oferta copiada ({} caracteres).", len),
            _ => format!("Offer copied ({} chars).", len),
        }
    }

    fn p2p_fmt_offer_error(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Ajánlat hiba: {}", e),
            Language::French => format!("Erreur d'offre : {}", e),
            Language::German => format!("Angebotsfehler: {}", e),
            Language::Spanish => format!("Error de oferta: {}", e),
            _ => format!("Offer error: {}", e),
        }
    }

    fn p2p_fmt_clipboard_blocked(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Vágólap írása blokkolva ({}). Másold ki fent manuálisan.", e),
            Language::French => format!("Écriture dans le presse-papiers bloquée ({}). Copiez ci-dessus manuellement.", e),
            Language::German => format!("Zwischenablage blockiert ({}). Bitte oben manuell kopieren.", e),
            Language::Spanish => format!("Escritura en el portapapeles bloqueada ({}). Copie arriba manualmente.", e),
            _ => format!("Clipboard write blocked ({}). Copy above manually.", e),
        }
    }

    fn p2p_msg_clipboard_cleared(&self) -> &'static str {
        match self.language() {
            Language::Hungarian => "Vágólap törölve.",
            Language::French => "Presse-papiers vidé.",
            Language::German => "Zwischenablage geleert.",
            Language::Spanish => "Portapapeles limpiado.",
            _ => "Clipboard cleared.",
        }
    }

    fn p2p_fmt_clear_failed(&self, e: &str) -> String {
        match self.language() {
            Language::Hungarian => format!("Törlés sikertelen: {}", e),
            Language::French => format!("Échec du vidage : {}", e),
            Language::German => format!("Leeren fehlgeschlagen: {}", e),
            Language::Spanish => format!("Error al limpiar: {}", e),
            _ => format!("Clear failed: {}", e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestI18n(Language);
    impl I18nLanguage for TestI18n {
        fn language(&self) -> Language {
            self.0
        }
    }
    impl P2pI18n for TestI18n {}

    const ALL_LANGS: [Language; 5] = [
        Language::English,
        Language::Hungarian,
        Language::French,
        Language::German,
        Language::Spanish,
    ];

    #[test]
    fn all_languages_provide_non_empty_distinct_p2p_labels() {
        for check in [
            P2pI18n::btn_p2p_check_request,
            P2pI18n::p2p_status_connected,
            P2pI18n::p2p_status_waiting,
            P2pI18n::p2p_status_disconnected,
            P2pI18n::p2p_modal_title,
            P2pI18n::p2p_clip_empty,
            P2pI18n::p2p_clip_own_offer,
            P2pI18n::p2p_clip_own_answer,
            P2pI18n::p2p_clip_foreign_offer,
            P2pI18n::p2p_clip_foreign_answer,
            P2pI18n::p2p_clip_unknown,
            P2pI18n::btn_p2p_copy_answer,
            P2pI18n::btn_p2p_send_offer,
            P2pI18n::btn_p2p_send_data,
            P2pI18n::btn_p2p_clear_clipboard,
            P2pI18n::btn_p2p_cancel,
        ] {
            let vals: Vec<&str> = ALL_LANGS.iter().map(|&l| check(&TestI18n(l))).collect();
            for v in &vals {
                assert!(!v.is_empty());
            }
            for i in 0..vals.len() {
                for j in (i + 1)..vals.len() {
                    assert_ne!(vals[i], vals[j], "duplicate translation: {:?}", vals);
                }
            }
        }
    }

    #[test]
    fn tx_rx_stats_format_in_all_languages() {
        for lang in ALL_LANGS {
            let i18n = TestI18n(lang);
            let tx = i18n.p2p_fmt_tx_stats(12, "gun-connect", i18n.p2p_action_cleared());
            let rx = i18n.p2p_fmt_rx_stats(7, "admin");
            assert!(tx.contains("12") && tx.contains("gun-connect"));
            assert!(rx.contains("7") && rx.contains("admin"));
        }
    }
}
