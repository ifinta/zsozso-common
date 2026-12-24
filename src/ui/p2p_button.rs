//! WebRTC P2P clipboard-signaling control with explicit `Check Request` modal
//! and chunked cross-app IndexedDB log synchronization.
//!
//! Does not read or write the clipboard automatically on mount. Clicking
//! `Check Request` reads the clipboard once, classifies its content into one of
//! 6 states relative to `window.__webrtc_bridge.getSenderId()`, and opens a
//! modal with context-specific actions.

use dioxus::prelude::*;
use js_sys::{Array, Function, JSON, Promise, Reflect};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use crate::Language;
use crate::ui_i18n::{I18nLanguage, P2pI18n};

const SIGNAL_PREFIX: &str = "ZSOZSO_RTC:";
const LOG_CHUNK_SIZE: usize = 100;
const KNOWN_LOG_BRIDGES: [&str; 2] = ["__admin_log", "__gun_connect_log"];

struct LocalP2pI18n(Language);

impl I18nLanguage for LocalP2pI18n {
    fn language(&self) -> Language {
        self.0
    }
}

impl P2pI18n for LocalP2pI18n {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum P2pConnectionState {
    #[default]
    Disconnected,
    Waiting,
    Connected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum P2pRole {
    #[default]
    None,
    Initiator,
    Responder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct P2pStatus {
    pub state: P2pConnectionState,
    pub role: P2pRole,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClipboardKind {
    Empty,
    OwnOffer,
    OwnAnswer,
    ForeignOffer,
    ForeignAnswer,
    Unknown,
}

impl ClipboardKind {
    fn label(self, i18n: &dyn P2pI18n) -> &'static str {
        match self {
            ClipboardKind::Empty => i18n.p2p_clip_empty(),
            ClipboardKind::OwnOffer => i18n.p2p_clip_own_offer(),
            ClipboardKind::OwnAnswer => i18n.p2p_clip_own_answer(),
            ClipboardKind::ForeignOffer => i18n.p2p_clip_foreign_offer(),
            ClipboardKind::ForeignAnswer => i18n.p2p_clip_foreign_answer(),
            ClipboardKind::Unknown => i18n.p2p_clip_unknown(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TxStats {
    total: usize,
    app_name: String,
    cleared: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RxStats {
    imported: usize,
    app_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum StatusMessage {
    Exporting,
    ExportError(String),
    SerializeError(String),
    SendBatchError(String),
    SendDoneError(String),
    SentWaitingAck { total: usize, app: String },
    WaitingPeerLogs,
    Received(String),
    Importing { app: String, count: usize },
    ImportError(String),
    SyncDone { imported: usize, total: usize, app: String },
    AckReceived { imported: usize, total: usize, cleared: bool },
    AnswerCopied(usize),
    AnswerAccepted,
    OfferCopied(usize),
    ClipboardCleared,
    ClearFailed(String),
}

impl StatusMessage {
    fn format(&self, i18n: &dyn P2pI18n) -> String {
        match self {
            StatusMessage::Exporting => i18n.p2p_msg_exporting().to_string(),
            StatusMessage::ExportError(e) => i18n.p2p_fmt_export_error(e),
            StatusMessage::SerializeError(e) => i18n.p2p_fmt_serialize_error(e),
            StatusMessage::SendBatchError(e) => i18n.p2p_fmt_send_batch_error(e),
            StatusMessage::SendDoneError(e) => i18n.p2p_fmt_send_done_error(e),
            StatusMessage::SentWaitingAck { total, app } => i18n.p2p_fmt_sent_waiting_ack(*total, app),
            StatusMessage::WaitingPeerLogs => i18n.p2p_msg_waiting_peer_logs().to_string(),
            StatusMessage::Received(raw) => i18n.p2p_fmt_received(raw),
            StatusMessage::Importing { app, count } => i18n.p2p_fmt_importing(app, *count),
            StatusMessage::ImportError(e) => i18n.p2p_fmt_import_error(e),
            StatusMessage::SyncDone { imported, total, app } => {
                i18n.p2p_fmt_sync_done(*imported, *total, app)
            }
            StatusMessage::AckReceived { imported, total, cleared } => {
                let action = if *cleared {
                    i18n.p2p_action_cleared()
                } else {
                    i18n.p2p_action_kept()
                };
                i18n.p2p_fmt_ack_received(*imported, *total, action)
            }
            StatusMessage::AnswerCopied(len) => i18n.p2p_fmt_answer_copied(*len),
            StatusMessage::AnswerAccepted => i18n.p2p_msg_answer_accepted().to_string(),
            StatusMessage::OfferCopied(len) => i18n.p2p_fmt_offer_copied(*len),
            StatusMessage::ClipboardCleared => i18n.p2p_msg_clipboard_cleared().to_string(),
            StatusMessage::ClearFailed(e) => i18n.p2p_fmt_clear_failed(e),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ModalError {
    ClipboardBlocked(String),
    AnswerError(String),
    ConnectError(String),
    OfferError(String),
    ClearFailed(String),
}

impl ModalError {
    fn format(&self, i18n: &dyn P2pI18n) -> String {
        match self {
            ModalError::ClipboardBlocked(e) => i18n.p2p_fmt_clipboard_blocked(e),
            ModalError::AnswerError(e) => i18n.p2p_fmt_answer_error(e),
            ModalError::ConnectError(e) => i18n.p2p_fmt_connect_error(e),
            ModalError::OfferError(e) => i18n.p2p_fmt_offer_error(e),
            ModalError::ClearFailed(e) => i18n.p2p_fmt_clear_failed(e),
        }
    }
}

#[derive(Deserialize)]
struct RtcSignalPayload {
    #[serde(rename = "type")]
    kind: String,
    #[serde(rename = "senderId")]
    sender_id: String,
    sdp: String,
}

#[derive(Clone, Deserialize, Serialize)]
struct LogEntry {
    #[serde(default, skip_serializing)]
    id: Option<Value>,
    app: String,
    level: String,
    line: String,
    time: f64,
}

#[derive(Deserialize)]
struct ExportedLogs {
    #[serde(rename = "appName")]
    app_name: String,
    entries: Vec<LogEntry>,
}

#[derive(Serialize)]
struct LogBatchMsg<'a> {
    kind: &'static str,
    app: &'a str,
    entries: &'a [LogEntry],
}

#[derive(Serialize)]
struct LogDoneMsg<'a> {
    kind: &'static str,
    app: &'a str,
    total: usize,
}

#[derive(Serialize)]
struct LogAckMsg {
    kind: &'static str,
    imported: usize,
}

#[derive(Deserialize)]
#[serde(tag = "kind")]
enum SyncMessage {
    #[serde(rename = "log_batch")]
    LogBatch {
        app: String,
        entries: Vec<LogEntry>,
    },
    #[serde(rename = "log_done")]
    LogDone {
        app: String,
        total: usize,
    },
    #[serde(rename = "log_ack")]
    LogAck {
        imported: usize,
    },
}

#[derive(Clone, Default)]
struct PendingTx {
    app_name: String,
    total: usize,
    sent_ids: Vec<Value>,
}

fn classify_clipboard(raw: &str, own_id: &str) -> ClipboardKind {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ClipboardKind::Empty;
    }
    let Some(json) = trimmed.strip_prefix(SIGNAL_PREFIX) else {
        return ClipboardKind::Unknown;
    };
    let Ok(parsed) = serde_json::from_str::<RtcSignalPayload>(json) else {
        return ClipboardKind::Unknown;
    };
    if parsed.sender_id.is_empty() || parsed.sdp.is_empty() {
        return ClipboardKind::Unknown;
    }
    let is_own = !own_id.is_empty() && parsed.sender_id == own_id;
    match (parsed.kind.as_str(), is_own) {
        ("offer", true) => ClipboardKind::OwnOffer,
        ("answer", true) => ClipboardKind::OwnAnswer,
        ("offer", false) => ClipboardKind::ForeignOffer,
        ("answer", false) => ClipboardKind::ForeignAnswer,
        _ => ClipboardKind::Unknown,
    }
}

fn global_bridge_method(bridge_name: &str, method: &str) -> Result<(JsValue, Function), String> {
    let window = web_sys::window().ok_or("No window object")?;
    let bridge = Reflect::get(&window, &JsValue::from_str(bridge_name))
        .map_err(|_| format!("Bridge {} not loaded", bridge_name))?;
    if bridge.is_undefined() || bridge.is_null() {
        return Err(format!("Bridge {} not loaded", bridge_name));
    }
    let func = Reflect::get(&bridge, &JsValue::from_str(method))
        .map_err(|_| format!("No bridge method: {}.{}", bridge_name, method))?
        .dyn_into::<Function>()
        .map_err(|_| format!("{}.{} is not a function", bridge_name, method))?;
    Ok((bridge, func))
}

fn bridge_method(name: &str) -> Result<(JsValue, Function), String> {
    global_bridge_method("__webrtc_bridge", name)
}

fn log_bridge_method(preferred: Option<&str>, method: &str) -> Result<(JsValue, Function), String> {
    if let Some(name) = preferred.filter(|s| !s.is_empty()) {
        return global_bridge_method(name, method);
    }
    for candidate in KNOWN_LOG_BRIDGES {
        if let Ok(found) = global_bridge_method(candidate, method) {
            return Ok(found);
        }
    }
    Err(format!("No log bridge with method {} found", method))
}

fn format_js_error(err: JsValue) -> String {
    if let Some(s) = err.as_string() {
        return s;
    }
    if let Ok(msg) = Reflect::get(&err, &JsValue::from_str("message")) {
        if let Some(s) = msg.as_string() {
            return s;
        }
    }
    format!("{:?}", err)
}

fn send_webrtc_message(text: &str) -> Result<(), String> {
    let (bridge, func) = bridge_method("sendMessage")?;
    func.call1(&bridge, &JsValue::from_str(text))
        .map(|_| ())
        .map_err(format_js_error)
}

fn poll_webrtc_messages() -> Vec<String> {
    let Ok((bridge, func)) = bridge_method("pollMessages") else {
        return Vec::new();
    };
    let Ok(val) = func.call0(&bridge) else {
        return Vec::new();
    };
    let Ok(arr) = val.dyn_into::<Array>() else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(arr.length() as usize);
    for item in arr.iter() {
        if let Some(s) = item.as_string() {
            out.push(s);
        }
    }
    out
}

fn read_status() -> P2pStatus {
    let Ok((bridge, func)) = bridge_method("getStatus") else {
        return P2pStatus::default();
    };
    let Ok(obj) = func.call0(&bridge) else {
        return P2pStatus::default();
    };
    let state = Reflect::get(&obj, &JsValue::from_str("state"))
        .ok()
        .and_then(|v| v.as_string())
        .map(|s| match s.as_str() {
            "connected" => P2pConnectionState::Connected,
            "waiting" => P2pConnectionState::Waiting,
            _ => P2pConnectionState::Disconnected,
        })
        .unwrap_or(P2pConnectionState::Disconnected);
    let role = Reflect::get(&obj, &JsValue::from_str("role"))
        .ok()
        .and_then(|v| v.as_string())
        .map(|s| match s.as_str() {
            "initiator" => P2pRole::Initiator,
            "responder" => P2pRole::Responder,
            _ => P2pRole::None,
        })
        .unwrap_or(P2pRole::None);
    P2pStatus { state, role }
}

fn read_sender_id() -> String {
    let Ok((bridge, func)) = bridge_method("getSenderId") else {
        return String::new();
    };
    func.call0(&bridge)
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default()
}

fn close_channel() {
    if let Ok((bridge, func)) = bridge_method("closeChannel") {
        let _ = func.call0(&bridge);
    }
}

async fn call_async_string(name: &str, arg: Option<&str>) -> Result<String, String> {
    let (bridge, func) = bridge_method(name)?;
    let promise_val = match arg {
        Some(a) => func.call1(&bridge, &JsValue::from_str(a)),
        None => func.call0(&bridge),
    }
    .map_err(|e| format!("{}() failed: {}", name, format_js_error(e)))?;
    let promise: Promise = promise_val
        .dyn_into()
        .map_err(|_| format!("{}() did not return a Promise", name))?;
    let result = JsFuture::from(promise).await.map_err(format_js_error)?;
    result
        .as_string()
        .ok_or_else(|| format!("{}() returned non-string", name))
}

async fn call_accept_answer(answer: &str) -> Result<(), String> {
    let (bridge, func) = bridge_method("acceptAnswer")?;
    let promise_val = func
        .call1(&bridge, &JsValue::from_str(answer))
        .map_err(|e| format!("acceptAnswer() failed: {}", format_js_error(e)))?;
    let promise: Promise = promise_val
        .dyn_into()
        .map_err(|_| "acceptAnswer() did not return a Promise".to_string())?;
    JsFuture::from(promise).await.map_err(format_js_error)?;
    Ok(())
}

async fn export_all_logs(preferred_bridge: Option<&str>) -> Result<ExportedLogs, String> {
    let (bridge, func) = log_bridge_method(preferred_bridge, "exportAllLogs")?;
    let promise: Promise = func
        .call0(&bridge)
        .map_err(format_js_error)?
        .dyn_into()
        .map_err(|_| "exportAllLogs() did not return a Promise".to_string())?;
    let val = JsFuture::from(promise).await.map_err(format_js_error)?;
    let json = JSON::stringify(&val)
        .map_err(format_js_error)?
        .as_string()
        .ok_or_else(|| "exportAllLogs() returned non-serializable value".to_string())?;
    serde_json::from_str::<ExportedLogs>(&json)
        .map_err(|e| format!("exportAllLogs() parse error: {}", e))
}

async fn import_logs(preferred_bridge: Option<&str>, entries: &[LogEntry]) -> Result<usize, String> {
    if entries.is_empty() {
        return Ok(0);
    }
    let json = serde_json::to_string(entries)
        .map_err(|e| format!("importLogs() serialize error: {}", e))?;
    let js_entries = JSON::parse(&json).map_err(format_js_error)?;
    let (bridge, func) = log_bridge_method(preferred_bridge, "importLogs")?;
    let promise: Promise = func
        .call1(&bridge, &js_entries)
        .map_err(format_js_error)?
        .dyn_into()
        .map_err(|_| "importLogs() did not return a Promise".to_string())?;
    let val = JsFuture::from(promise).await.map_err(format_js_error)?;
    Ok(val.as_f64().unwrap_or(0.0) as usize)
}

async fn delete_logs_by_ids(preferred_bridge: Option<&str>, ids: &[Value]) -> Result<(), String> {
    if ids.is_empty() {
        return Ok(());
    }
    let json = serde_json::to_string(ids)
        .map_err(|e| format!("deleteLogsByIds() serialize error: {}", e))?;
    let js_ids = JSON::parse(&json).map_err(format_js_error)?;
    let (bridge, func) = log_bridge_method(preferred_bridge, "deleteLogsByIds")?;
    let promise: Promise = func
        .call1(&bridge, &js_ids)
        .map_err(format_js_error)?
        .dyn_into()
        .map_err(|_| "deleteLogsByIds() did not return a Promise".to_string())?;
    JsFuture::from(promise).await.map_err(format_js_error)?;
    Ok(())
}

async fn write_clipboard(text: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or("No window object")?;
    let promise = window.navigator().clipboard().write_text(text);
    JsFuture::from(promise)
        .await
        .map(|_| ())
        .map_err(format_js_error)
}

async fn read_clipboard() -> Result<String, String> {
    let window = web_sys::window().ok_or("No window object")?;
    let promise = window.navigator().clipboard().read_text();
    let val = JsFuture::from(promise).await.map_err(format_js_error)?;
    val.as_string()
        .ok_or_else(|| "Clipboard did not contain text".to_string())
}

fn badge_visuals(state: P2pConnectionState, i18n: &dyn P2pI18n) -> (&'static str, &'static str, &'static str) {
    match state {
        P2pConnectionState::Connected => (i18n.p2p_status_connected(), "#28a745", "#e8f5e9"),
        P2pConnectionState::Waiting => (i18n.p2p_status_waiting(), "#fd7e14", "#fff3e0"),
        P2pConnectionState::Disconnected => (i18n.p2p_status_disconnected(), "#dc3545", "#fdecea"),
    }
}

/// Single-button (`Check Request`) WebRTC clipboard-signaling panel with
/// context-aware modal, chunked cross-app IndexedDB log synchronization, and
/// reactive 5-language i18n driven by `language`.
#[component]
pub fn P2pConnectButton(
    language: Signal<Language>,
    #[props(default)] log_bridge: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(default)] on_status: Option<EventHandler<P2pStatus>>,
) -> Element {
    let mut status = use_signal(read_status);
    let mut status_msg: Signal<Option<StatusMessage>> = use_signal(|| None);
    let mut busy = use_signal(|| false);

    // Modal state
    let mut modal_open = use_signal(|| false);
    let mut modal_kind = use_signal(|| ClipboardKind::Empty);
    let mut modal_clip_text = use_signal(String::new);
    let mut modal_error: Signal<Option<ModalError>> = use_signal(|| None);
    let mut modal_copy_fallback = use_signal(String::new);

    // Persistent transfer stats (never cleared on disconnect)
    let mut last_tx: Signal<Option<TxStats>> = use_signal(|| None);
    let mut last_rx: Signal<Option<RxStats>> = use_signal(|| None);
    let mut pending_tx = use_signal(PendingTx::default);

    // Poll getStatus() and incoming messages every 250ms; drive chunked Log Sync.
    let bridge_for_future = log_bridge.clone();
    use_future(move || {
        let bridge_name = bridge_for_future.clone();
        async move {
            let mut last = read_status();
            let mut sync_started = false;
            let mut rx_imported: usize = 0;
            let mut rx_app = String::new();

            status.set(last);
            if let Some(cb) = on_status {
                cb.call(last);
            }

            loop {
                gloo_timers::future::TimeoutFuture::new(250).await;
                let next = read_status();
                let msgs = poll_webrtc_messages();

                if next != last {
                    last = next;
                    status.set(next);
                    if next.state == P2pConnectionState::Disconnected {
                        sync_started = false;
                        rx_imported = 0;
                        rx_app.clear();
                    }
                    if let Some(cb) = on_status {
                        cb.call(next);
                    }
                }

                // Responder (Provider): export local IndexedDB logs & send in chunks
                if next.state == P2pConnectionState::Connected && !sync_started {
                    sync_started = true;
                    if next.role == P2pRole::Responder {
                        let tx_bridge = bridge_name.clone();
                        status_msg.set(Some(StatusMessage::Exporting));
                        spawn(async move {
                            let exported = match export_all_logs(tx_bridge.as_deref()).await {
                                Ok(e) => e,
                                Err(e) => {
                                    status_msg.set(Some(StatusMessage::ExportError(e)));
                                    close_channel();
                                    return;
                                }
                            };
                            let total = exported.entries.len();
                            let sent_ids: Vec<Value> = exported
                                .entries
                                .iter()
                                .filter_map(|e| e.id.clone())
                                .collect();
                            pending_tx.set(PendingTx {
                                app_name: exported.app_name.clone(),
                                total,
                                sent_ids,
                            });

                            let chunks: Vec<&[LogEntry]> =
                                exported.entries.chunks(LOG_CHUNK_SIZE).collect();
                            for (idx, chunk) in chunks.iter().enumerate() {
                                let batch = LogBatchMsg {
                                    kind: "log_batch",
                                    app: &exported.app_name,
                                    entries: chunk,
                                };
                                let payload = match serde_json::to_string(&batch) {
                                    Ok(s) => s,
                                    Err(e) => {
                                        status_msg.set(Some(StatusMessage::SerializeError(e.to_string())));
                                        close_channel();
                                        return;
                                    }
                                };
                                if let Err(e) = send_webrtc_message(&payload) {
                                    status_msg.set(Some(StatusMessage::SendBatchError(e)));
                                    close_channel();
                                    return;
                                }
                                if idx + 1 < chunks.len() {
                                    gloo_timers::future::TimeoutFuture::new(10).await;
                                }
                            }

                            let done = LogDoneMsg {
                                kind: "log_done",
                                app: &exported.app_name,
                                total,
                            };
                            match serde_json::to_string(&done)
                                .map_err(|e| e.to_string())
                                .and_then(|s| send_webrtc_message(&s))
                            {
                                Ok(()) => {
                                    status_msg.set(Some(StatusMessage::SentWaitingAck {
                                        total,
                                        app: exported.app_name,
                                    }));
                                }
                                Err(e) => {
                                    status_msg.set(Some(StatusMessage::SendDoneError(e)));
                                    close_channel();
                                }
                            }
                            if let Some(cb) = on_status {
                                cb.call(read_status());
                            }
                        });
                    } else if next.role == P2pRole::Initiator {
                        rx_imported = 0;
                        rx_app.clear();
                        status_msg.set(Some(StatusMessage::WaitingPeerLogs));
                    }
                }

                // Process incoming sync messages sequentially to preserve batch -> done ordering
                if !msgs.is_empty() {
                    for raw in msgs {
                        let parsed = match serde_json::from_str::<SyncMessage>(&raw) {
                            Ok(m) => m,
                            Err(_) => {
                                status_msg.set(Some(StatusMessage::Received(raw)));
                                continue;
                            }
                        };

                        match parsed {
                            SyncMessage::LogBatch { app, entries } => {
                                if !app.is_empty() {
                                    rx_app = app;
                                }
                                match import_logs(bridge_name.as_deref(), &entries).await {
                                    Ok(added) => {
                                        rx_imported += added;
                                        status_msg.set(Some(StatusMessage::Importing {
                                            app: rx_app.clone(),
                                            count: rx_imported,
                                        }));
                                    }
                                    Err(e) => {
                                        status_msg.set(Some(StatusMessage::ImportError(e)));
                                    }
                                }
                            }
                            SyncMessage::LogDone { app, total } => {
                                let source_app = if !app.is_empty() { app } else { rx_app.clone() };
                                let ack = LogAckMsg {
                                    kind: "log_ack",
                                    imported: rx_imported,
                                };
                                if let Ok(payload) = serde_json::to_string(&ack) {
                                    let _ = send_webrtc_message(&payload);
                                }
                                last_rx.set(Some(RxStats {
                                    imported: rx_imported,
                                    app_name: source_app.clone(),
                                }));
                                status_msg.set(Some(StatusMessage::SyncDone {
                                    imported: rx_imported,
                                    total,
                                    app: source_app,
                                }));
                                rx_imported = 0;
                                rx_app.clear();
                                if let Some(cb) = on_status {
                                    cb.call(read_status());
                                }
                                spawn(async move {
                                    gloo_timers::future::TimeoutFuture::new(300).await;
                                    close_channel();
                                });
                            }
                            SyncMessage::LogAck { imported } => {
                                let tx_info = pending_tx.read().clone();
                                let cleared = if tx_info.app_name != "admin" {
                                    if !tx_info.sent_ids.is_empty() {
                                        let _ = delete_logs_by_ids(
                                            bridge_name.as_deref(),
                                            &tx_info.sent_ids,
                                        )
                                        .await;
                                    }
                                    true
                                } else {
                                    false
                                };
                                last_tx.set(Some(TxStats {
                                    total: tx_info.total,
                                    app_name: tx_info.app_name,
                                    cleared,
                                }));
                                status_msg.set(Some(StatusMessage::AckReceived {
                                    imported,
                                    total: tx_info.total,
                                    cleared,
                                }));
                                close_channel();
                            }
                        }
                    }
                    if let Some(cb) = on_status {
                        cb.call(read_status());
                    }
                }
            }
        }
    });

    let i18n = LocalP2pI18n(*language.read());
    let current = *status.read();
    let is_busy = *busy.read();
    let (badge_label, badge_color, badge_bg) = badge_visuals(current.state, &i18n);
    let wrapper_class = class.unwrap_or_default();
    let tx_display = last_tx.read().as_ref().map(|tx| {
        let action = if tx.cleared {
            i18n.p2p_action_cleared()
        } else {
            i18n.p2p_action_kept()
        };
        i18n.p2p_fmt_tx_stats(tx.total, &tx.app_name, action)
    });
    let rx_display = last_rx
        .read()
        .as_ref()
        .map(|rx| i18n.p2p_fmt_rx_stats(rx.imported, &rx.app_name));
    let has_sync_stats = tx_display.is_some() || rx_display.is_some();
    let status_text = status_msg.read().as_ref().map(|m| m.format(&i18n));
    let modal_error_text = modal_error.read().as_ref().map(|e| e.format(&i18n));
    let detected_kind = *modal_kind.read();

    rsx! {
        div {
            class: "{wrapper_class}",
            style: "background: #f8f9fa; border: 1px solid #dee2e6; border-radius: 8px; padding: 12px; display: flex; flex-direction: column; gap: 8px; width: 100%; box-sizing: border-box;",

            // Header + live status badge
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 8px;",
                span { style: "font-weight: bold; font-size: 0.92em; color: #333;", "{i18n.p2p_title()}" }
                span {
                    style: "padding: 2px 10px; border-radius: 999px; font-size: 0.74em; font-weight: bold; color: {badge_color}; background: {badge_bg}; border: 1px solid {badge_color};",
                    "{badge_label}"
                }
            }

            // Single primary action button
            button {
                style: "width: 100%; padding: 11px 14px; background: #0d6efd; color: white; border: none; border-radius: 6px; cursor: pointer; font-size: 0.95em; font-weight: bold;",
                disabled: is_busy,
                onclick: move |_| {
                    spawn(async move {
                        busy.set(true);
                        modal_error.set(None);
                        modal_copy_fallback.set(String::new());
                        let own_id = read_sender_id();
                        let clip = read_clipboard().await.unwrap_or_default();
                        let kind = classify_clipboard(&clip, &own_id);
                        modal_clip_text.set(clip);
                        modal_kind.set(kind);
                        modal_open.set(true);
                        busy.set(false);
                    });
                },
                "{i18n.btn_p2p_check_request()}"
            }

            // Persistent Last TX / RX output box (never cleared on disconnect)
            if has_sync_stats {
                div { style: "background: white; border: 1px solid #dee2e6; border-radius: 6px; padding: 6px 10px; font-family: monospace; font-size: 0.78em; color: #212529; display: flex; flex-direction: column; gap: 2px;",
                    if let Some(tx) = tx_display {
                        div {
                            strong { "{i18n.p2p_lbl_tx()}: " }
                            "{tx}"
                        }
                    }
                    if let Some(rx) = rx_display {
                        div {
                            strong { "{i18n.p2p_lbl_rx()}: " }
                            "{rx}"
                        }
                    }
                }
            }

            if let Some(msg) = status_text {
                p { style: "margin: 0; font-size: 0.76em; color: #495057; word-break: break-word;",
                    "{msg}"
                }
            }
        }

        // Context-aware clipboard request modal
        if *modal_open.read() {
            div { style: "position: fixed; inset: 0; background: rgba(0,0,0,0.55); display: flex; align-items: center; justify-content: center; z-index: 2500; padding: 16px; box-sizing: border-box;",
                div { style: "background: white; border-radius: 12px; padding: 24px; max-width: 360px; width: 100%; box-shadow: 0 8px 32px rgba(0,0,0,0.3); text-align: center; display: flex; flex-direction: column; gap: 12px;",
                    h3 { style: "margin: 0; font-size: 1.05em; color: #333;", "{i18n.p2p_modal_title()}" }
                    div { style: "background: #f1f3f5; border: 1px solid #dee2e6; border-radius: 6px; padding: 10px; font-size: 0.95em; font-weight: bold; color: #212529;",
                        "{detected_kind.label(&i18n)}"
                    }

                    if !modal_copy_fallback.read().is_empty() {
                        textarea {
                            style: "width: 100%; height: 64px; font-family: monospace; font-size: 0.72em; padding: 6px; border: 1px solid #ced4da; border-radius: 4px; box-sizing: border-box;",
                            readonly: true,
                            value: "{modal_copy_fallback}",
                        }
                    }

                    if let Some(err) = modal_error_text {
                        p { style: "margin: 0; font-size: 0.78em; color: #dc3545; word-break: break-word;",
                            "{err}"
                        }
                    }

                    div { style: "display: flex; flex-direction: column; gap: 8px;",
                        // Foreign Offer -> Copy Answer + Send Offer + Clear Clipboard + Cancel
                        if detected_kind == ClipboardKind::ForeignOffer {
                            button {
                                style: "width: 100%; padding: 11px 16px; background: #6f42c1; color: white; border: none; border-radius: 6px; font-weight: bold; font-size: 0.95em; cursor: pointer;",
                                disabled: is_busy,
                                onclick: move |_| {
                                    let offer = modal_clip_text.read().clone();
                                    spawn(async move {
                                        busy.set(true);
                                        modal_error.set(None);
                                        modal_copy_fallback.set(String::new());
                                        match call_async_string("acceptOffer", Some(&offer)).await {
                                            Ok(answer) => match write_clipboard(&answer).await {
                                                Ok(()) => {
                                                    modal_open.set(false);
                                                    status_msg.set(Some(StatusMessage::AnswerCopied(answer.len())));
                                                }
                                                Err(e) => {
                                                    modal_copy_fallback.set(answer);
                                                    modal_error.set(Some(ModalError::ClipboardBlocked(e)));
                                                }
                                            },
                                            Err(e) => {
                                                modal_error.set(Some(ModalError::AnswerError(e)));
                                            }
                                        }
                                        let next = read_status();
                                        status.set(next);
                                        if let Some(cb) = on_status {
                                            cb.call(next);
                                        }
                                        busy.set(false);
                                    });
                                },
                                "{i18n.btn_p2p_copy_answer()}"
                            }
                        }

                        // Foreign Answer -> Send DATA + Clear Clipboard + Cancel
                        if detected_kind == ClipboardKind::ForeignAnswer {
                            button {
                                style: "width: 100%; padding: 11px 16px; background: #198754; color: white; border: none; border-radius: 6px; font-weight: bold; font-size: 0.95em; cursor: pointer;",
                                disabled: is_busy,
                                onclick: move |_| {
                                    let answer = modal_clip_text.read().clone();
                                    // Synchronously wipe the single-use Answer inside the click gesture.
                                    let clear_promise = web_sys::window()
                                        .map(|w| w.navigator().clipboard().write_text(""));
                                    spawn(async move {
                                        busy.set(true);
                                        modal_error.set(None);
                                        match call_accept_answer(&answer).await {
                                            Ok(()) => {
                                                modal_open.set(false);
                                                modal_clip_text.set(String::new());
                                                status_msg.set(Some(StatusMessage::AnswerAccepted));
                                            }
                                            Err(e) => {
                                                modal_error.set(Some(ModalError::ConnectError(e)));
                                            }
                                        }
                                        if let Some(p) = clear_promise {
                                            let _ = JsFuture::from(p).await;
                                        }
                                        let next = read_status();
                                        status.set(next);
                                        if let Some(cb) = on_status {
                                            cb.call(next);
                                        }
                                        busy.set(false);
                                    });
                                },
                                "{i18n.btn_p2p_send_data()}"
                            }
                        }

                        // Send Offer shown for Foreign Offer, Empty, Own Offer, Own Answer, Unknown content
                        if detected_kind != ClipboardKind::ForeignAnswer {
                            button {
                                style: "width: 100%; padding: 11px 16px; background: #0d6efd; color: white; border: none; border-radius: 6px; font-weight: bold; font-size: 0.95em; cursor: pointer;",
                                disabled: is_busy,
                                onclick: move |_| {
                                    spawn(async move {
                                        busy.set(true);
                                        modal_error.set(None);
                                        modal_copy_fallback.set(String::new());
                                        match call_async_string("createOffer", None).await {
                                            Ok(offer) => match write_clipboard(&offer).await {
                                                Ok(()) => {
                                                    modal_open.set(false);
                                                    status_msg.set(Some(StatusMessage::OfferCopied(offer.len())));
                                                }
                                                Err(e) => {
                                                    modal_copy_fallback.set(offer);
                                                    modal_error.set(Some(ModalError::ClipboardBlocked(e)));
                                                }
                                            },
                                            Err(e) => {
                                                modal_error.set(Some(ModalError::OfferError(e)));
                                            }
                                        }
                                        let next = read_status();
                                        status.set(next);
                                        if let Some(cb) = on_status {
                                            cb.call(next);
                                        }
                                        busy.set(false);
                                    });
                                },
                                "{i18n.btn_p2p_send_offer()}"
                            }
                        }

                        // Clear Clipboard transitions straight to Empty view inside the modal
                        if detected_kind != ClipboardKind::Empty {
                            button {
                                style: "width: 100%; padding: 10px 16px; background: #dc3545; color: white; border: none; border-radius: 6px; font-weight: bold; font-size: 0.9em; cursor: pointer;",
                                disabled: is_busy,
                                onclick: move |_| {
                                    let promise = web_sys::window()
                                        .map(|w| w.navigator().clipboard().write_text(""));
                                    modal_kind.set(ClipboardKind::Empty);
                                    modal_clip_text.set(String::new());
                                    modal_error.set(None);
                                    modal_copy_fallback.set(String::new());
                                    spawn(async move {
                                        match promise {
                                            Some(p) => match JsFuture::from(p).await {
                                                Ok(_) => status_msg.set(Some(StatusMessage::ClipboardCleared)),
                                                Err(e) => {
                                                    let msg = format_js_error(e);
                                                    modal_error.set(Some(ModalError::ClearFailed(msg.clone())));
                                                    status_msg.set(Some(StatusMessage::ClearFailed(msg)));
                                                }
                                            },
                                            None => {
                                                let msg = "no window object.".to_string();
                                                modal_error.set(Some(ModalError::ClearFailed(msg.clone())));
                                                status_msg.set(Some(StatusMessage::ClearFailed(msg)));
                                            }
                                        }
                                    });
                                },
                                "{i18n.btn_p2p_clear_clipboard()}"
                            }
                        }

                        button {
                            style: "width: 100%; padding: 10px 16px; background: #6c757d; color: white; border: none; border-radius: 6px; font-weight: bold; font-size: 0.9em; cursor: pointer;",
                            disabled: is_busy,
                            onclick: move |_| {
                                modal_open.set(false);
                                modal_error.set(None);
                                modal_copy_fallback.set(String::new());
                            },
                            "{i18n.btn_p2p_cancel()}"
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_clipboard_handles_all_six_states() {
        assert_eq!(classify_clipboard("", "me"), ClipboardKind::Empty);
        assert_eq!(classify_clipboard("   \n\t ", "me"), ClipboardKind::Empty);
        assert_eq!(classify_clipboard("hello", "me"), ClipboardKind::Unknown);
        assert_eq!(
            classify_clipboard(r#"ZSOZSO_RTC:{"type":"offer","senderId":"me","sdp":""}"#, "me"),
            ClipboardKind::Unknown
        );
        assert_eq!(
            classify_clipboard(r#"ZSOZSO_RTC:{"type":"ping","senderId":"me","sdp":"x"}"#, "me"),
            ClipboardKind::Unknown
        );
        assert_eq!(
            classify_clipboard(r#"ZSOZSO_RTC:{"type":"offer","senderId":"me","sdp":"v=0"}"#, "me"),
            ClipboardKind::OwnOffer
        );
        assert_eq!(
            classify_clipboard(r#"ZSOZSO_RTC:{"type":"answer","senderId":"me","sdp":"v=0"}"#, "me"),
            ClipboardKind::OwnAnswer
        );
        assert_eq!(
            classify_clipboard(r#"ZSOZSO_RTC:{"type":"offer","senderId":"peer","sdp":"v=0"}"#, "me"),
            ClipboardKind::ForeignOffer
        );
        assert_eq!(
            classify_clipboard(r#"ZSOZSO_RTC:{"type":"answer","senderId":"peer","sdp":"v=0"}"#, "me"),
            ClipboardKind::ForeignAnswer
        );
        // If own sender id is empty, never classify as Own
        assert_eq!(
            classify_clipboard(r#"ZSOZSO_RTC:{"type":"offer","senderId":"peer","sdp":"v=0"}"#, ""),
            ClipboardKind::ForeignOffer
        );
    }

    #[test]
    fn status_and_modal_labels_follow_language() {
        let en = LocalP2pI18n(Language::English);
        let hu = LocalP2pI18n(Language::Hungarian);
        assert_eq!(ClipboardKind::OwnOffer.label(&en), "Own Offer");
        assert_eq!(ClipboardKind::OwnOffer.label(&hu), "Saját ajánlat");
        assert_eq!(badge_visuals(P2pConnectionState::Connected, &en).0, "Connected");
        assert_eq!(badge_visuals(P2pConnectionState::Connected, &hu).0, "Kapcsolódva");
        assert!(StatusMessage::AckReceived { imported: 3, total: 5, cleared: true }
            .format(&en)
            .contains("cleared"));
        assert!(StatusMessage::AckReceived { imported: 3, total: 5, cleared: true }
            .format(&hu)
            .contains("törölve"));
    }
}
