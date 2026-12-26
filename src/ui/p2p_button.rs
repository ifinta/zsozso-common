//! WebRTC P2P clipboard- and QR-signaling control with explicit modal,
//! chunked cross-app IndexedDB log synchronization, and two-way GunDB graph sync.
//!
//! Does not read or write the clipboard automatically on mount. Clicking
//! `Check Request` (default clipboard mode) reads the clipboard once, classifies
//! its content into one of 6 states relative to `window.__webrtc_bridge.getSenderId()`,
//! and opens a modal with context-specific actions. Enabling `Use QR Code` switches
//! to an in-foreground two-device QR handshake using inline SVG QR codes and
//! `window.__qr_scanner_bridge.scan()`.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use dioxus::prelude::*;
use flate2::{Compression, read::DeflateDecoder, write::DeflateEncoder};
use js_sys::{Array, Function, JSON, Promise, Reflect};
use qrcode::{EcLevel, QrCode, render::svg};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use crate::Language;
use crate::ui_i18n::{I18nLanguage, P2pI18n};

const SIGNAL_PREFIX: &str = "ZSOZSO_RTC:";
const COMPRESSED_SIGNAL_PREFIX: &str = "ZSOZSO_RTCZ:";
pub const COMPACT_SIGNAL_PREFIX: &str = "Z1:";
const MAX_DECOMPRESSED_SIGNAL_BYTES: usize = 64 * 1024;
const MAX_DECOMPRESSED_BATCH_BYTES: usize = 32 * 1024 * 1024;
const MAX_COMPRESSED_B64_BYTES: usize = 16 * 1024 * 1024;
const MAX_Z1_BYTES: usize = 16 * 1024;
const Z1_VERSION: u8 = 1;
const Z1_DEFAULT_MID: &str = "0";
const Z1_DEFAULT_SESSION_ID: &str = "0";
const Z1_DEFAULT_M_PORT: u16 = 9;
const Z1_DEFAULT_SCTP_PORT: u16 = 5000;
const Z1_DEFAULT_MAX_MSG_SIZE: u32 = 262_144;
const DEFAULT_MAX_CHUNK_BYTES: usize = 16 * 1024;
const MIN_MAX_CHUNK_BYTES: usize = 1024;
const KNOWN_LOG_BRIDGES: [&str; 3] = ["__admin_log", "__gun_connect_log", "__proof_of_zsozso_log"];
const POLL_ACTIVE_MS: u32 = 20;
const POLL_IDLE_MS: u32 = 250;
const BURST_SW_LOG_TIMEOUT_MS: u32 = 150;
const STORAGE_PROBE_KEY: &str = "__zsozso_log_probe";

fn default_ack_ok() -> bool {
    true
}

fn should_clear_sent_logs(
    app_name: &str,
    total: usize,
    received: Option<usize>,
    ok: bool,
    shared_storage: bool,
) -> bool {
    app_name != "admin" && ok && !shared_storage && received == Some(total)
}

struct LocalP2pI18n(Language);

impl I18nLanguage for LocalP2pI18n {
    fn language(&self) -> Language {
        self.0
    }
}

impl P2pI18n for LocalP2pI18n {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum SyncMode {
    #[default]
    Log,
    GunDb,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum QrModalStep {
    Choose,
    OfferQr,
    AnswerQr,
}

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
    is_gundb: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RxStats {
    imported: usize,
    app_name: String,
    is_gundb: bool,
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
    GunDbExporting,
    GunDbSentWaitingAck { total: usize },
    GunDbWaitingPeer,
    GunDbImporting { count: usize },
    GunDbSyncDone { imported: usize, total: usize },
    GunDbAckReceived { imported: usize, total: usize },
    GunDbAnswerAccepted,
    AnswerCopied(usize),
    AnswerAccepted,
    OfferCopied(usize),
    QrOfferShown,
    QrAnswerShown,
    QrCancelled,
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
            StatusMessage::GunDbExporting => i18n.p2p_msg_gundb_exporting().to_string(),
            StatusMessage::GunDbSentWaitingAck { total } => i18n.p2p_fmt_gundb_sent_waiting_ack(*total),
            StatusMessage::GunDbWaitingPeer => i18n.p2p_msg_gundb_waiting_peer().to_string(),
            StatusMessage::GunDbImporting { count } => i18n.p2p_fmt_gundb_importing(*count),
            StatusMessage::GunDbSyncDone { imported, total } => {
                i18n.p2p_fmt_gundb_sync_done(*imported, *total)
            }
            StatusMessage::GunDbAckReceived { imported, total } => {
                i18n.p2p_fmt_gundb_ack_received(*imported, *total)
            }
            StatusMessage::GunDbAnswerAccepted => i18n.p2p_msg_gundb_answer_accepted().to_string(),
            StatusMessage::AnswerCopied(len) => i18n.p2p_fmt_answer_copied(*len),
            StatusMessage::AnswerAccepted => i18n.p2p_msg_answer_accepted().to_string(),
            StatusMessage::OfferCopied(len) => i18n.p2p_fmt_offer_copied(*len),
            StatusMessage::QrOfferShown => i18n.p2p_msg_qr_offer_shown().to_string(),
            StatusMessage::QrAnswerShown => i18n.p2p_msg_qr_answer_shown().to_string(),
            StatusMessage::QrCancelled => i18n.p2p_msg_qr_cancelled().to_string(),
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
    QrError(String),
    ScanError(String),
    ClearFailed(String),
}

impl ModalError {
    fn format(&self, i18n: &dyn P2pI18n) -> String {
        match self {
            ModalError::ClipboardBlocked(e) => i18n.p2p_fmt_clipboard_blocked(e),
            ModalError::AnswerError(e) => i18n.p2p_fmt_answer_error(e),
            ModalError::ConnectError(e) => i18n.p2p_fmt_connect_error(e),
            ModalError::OfferError(e) => i18n.p2p_fmt_offer_error(e),
            ModalError::QrError(e) => i18n.p2p_fmt_qr_error(e),
            ModalError::ScanError(e) => i18n.p2p_fmt_scan_error(e),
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
    seq: usize,
    data: &'a str,
}

#[derive(Serialize)]
struct LogDoneMsg<'a> {
    kind: &'static str,
    app: &'a str,
    total: usize,
    chunks: usize,
    probe: &'a str,
}

#[derive(Serialize)]
struct LogAckMsg {
    kind: &'static str,
    imported: usize,
    received: usize,
    ok: bool,
    shared_storage: bool,
}

#[derive(Deserialize)]
struct ExportedGunGraph {
    #[serde(default)]
    graph: Map<String, Value>,
    #[serde(default, rename = "nodeCount")]
    node_count: usize,
}

#[derive(Serialize)]
struct GunDbBatchMsg<'a> {
    kind: &'static str,
    seq: usize,
    data: &'a str,
}

#[derive(Serialize)]
struct GunDbDoneMsg {
    kind: &'static str,
    total: usize,
    chunks: usize,
}

#[derive(Serialize)]
struct GunDbAckMsg {
    kind: &'static str,
    imported: usize,
    ok: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind")]
enum SyncMessage {
    #[serde(rename = "log_batch")]
    LogBatch {
        app: String,
        seq: usize,
        data: String,
    },
    #[serde(rename = "log_done")]
    LogDone {
        app: String,
        total: usize,
        chunks: usize,
        #[serde(default)]
        probe: String,
    },
    #[serde(rename = "log_ack")]
    LogAck {
        imported: usize,
        #[serde(default)]
        received: Option<usize>,
        #[serde(default = "default_ack_ok")]
        ok: bool,
        #[serde(default)]
        shared_storage: bool,
    },
    #[serde(rename = "gundb_batch")]
    GunDbBatch {
        seq: usize,
        data: String,
    },
    #[serde(rename = "gundb_done")]
    GunDbDone {
        total: usize,
        chunks: usize,
    },
    #[serde(rename = "gundb_ack")]
    GunDbAck {
        imported: usize,
        #[serde(default = "default_ack_ok")]
        ok: bool,
    },
}

#[derive(Clone, Default)]
struct PendingTx {
    app_name: String,
    total: usize,
    sent_ids: Vec<Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Z1Addr {
    Ipv4([u8; 4]),
    Ipv6([u8; 16]),
    MdnsUuid([u8; 16]),
    Host(Vec<u8>),
}

impl Z1Addr {
    #[allow(dead_code)]
    fn kind(&self) -> u8 {
        match self {
            Z1Addr::Ipv4(_) => 0,
            Z1Addr::Ipv6(_) => 1,
            Z1Addr::MdnsUuid(_) => 2,
            Z1Addr::Host(_) => 3,
        }
    }

    #[allow(dead_code)]
    fn write_to(&self, out: &mut Vec<u8>) {
        match self {
            Z1Addr::Ipv4(b) => out.extend_from_slice(b),
            Z1Addr::Ipv6(b) | Z1Addr::MdnsUuid(b) => out.extend_from_slice(b),
            Z1Addr::Host(b) => {
                out.push(b.len() as u8);
                out.extend_from_slice(b);
            }
        }
    }

    fn format(&self) -> String {
        match self {
            Z1Addr::Ipv4(b) => Ipv4Addr::from(*b).to_string(),
            Z1Addr::Ipv6(b) => Ipv6Addr::from(*b).to_string(),
            Z1Addr::MdnsUuid(b) => format!("{}.local", format_uuid_bytes(b)),
            Z1Addr::Host(b) => String::from_utf8(b.clone()).unwrap_or_default(),
        }
    }
}

#[allow(dead_code)]
struct Z1Candidate {
    foundation: String,
    is_tcp: bool,
    priority: u32,
    addr: Z1Addr,
    port: u16,
    typ_code: u8,
    tcp_type_code: u8,
    related: Option<(Z1Addr, u16)>,
}

fn is_ice_char_str(s: &str, min_len: usize, max_len: usize) -> bool {
    let len = s.len();
    len >= min_len
        && len <= max_len
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/')
}

#[allow(dead_code)]
fn is_compact_ascii(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| (0x21..=0x7e).contains(&b))
}

#[allow(dead_code)]
fn parse_uuid_bytes(s: &str) -> Option<[u8; 16]> {
    if s.len() != 36 {
        return None;
    }
    let b = s.as_bytes();
    if b[8] != b'-' || b[13] != b'-' || b[18] != b'-' || b[23] != b'-' {
        return None;
    }
    let mut hex = [0u8; 32];
    let mut hi = 0usize;
    for (i, &ch) in b.iter().enumerate() {
        if i == 8 || i == 13 || i == 18 || i == 23 {
            continue;
        }
        if !ch.is_ascii_hexdigit() {
            return None;
        }
        hex[hi] = ch;
        hi += 1;
    }
    let mut out = [0u8; 16];
    for i in 0..16 {
        let pair = std::str::from_utf8(&hex[i * 2..i * 2 + 2]).ok()?;
        out[i] = u8::from_str_radix(pair, 16).ok()?;
    }
    Some(out)
}

fn format_uuid_bytes(b: &[u8; 16]) -> String {
    let mut hex = String::with_capacity(32);
    for byte in b {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{:02x}", byte);
    }
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

#[allow(dead_code)]
fn parse_z1_addr(s: &str) -> Option<Z1Addr> {
    if s.is_empty() || s.bytes().any(|b| b.is_ascii_whitespace()) {
        return None;
    }
    if let Ok(v4) = s.parse::<Ipv4Addr>() {
        return Some(Z1Addr::Ipv4(v4.octets()));
    }
    if s.contains(':') {
        if s.contains('%') || s.contains('.') {
            return None;
        }
        let v6 = s.parse::<Ipv6Addr>().ok()?;
        return Some(Z1Addr::Ipv6(v6.octets()));
    }
    if s.len() == 42 && s[36..].eq_ignore_ascii_case(".local") {
        if let Some(uuid) = parse_uuid_bytes(&s[..36]) {
            return Some(Z1Addr::MdnsUuid(uuid));
        }
    }
    let raw = s.as_bytes();
    if raw.is_empty() || raw.len() > 255 {
        return None;
    }
    Some(Z1Addr::Host(raw.to_vec()))
}

#[allow(dead_code)]
fn parse_fingerprint_sha256(s: &str) -> Option<[u8; 32]> {
    let rest = s.strip_prefix("sha-256 ").or_else(|| s.strip_prefix("SHA-256 "))?;
    let parts: Vec<&str> = rest.split(':').collect();
    if parts.len() != 32 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, part) in parts.iter().enumerate() {
        if part.len() != 2 || !part.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        out[i] = u8::from_str_radix(part, 16).ok()?;
    }
    Some(out)
}

fn format_fingerprint_sha256(b: &[u8; 32]) -> String {
    let mut out = String::with_capacity(95);
    for (i, byte) in b.iter().enumerate() {
        if i > 0 {
            out.push(':');
        }
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{:02X}", byte);
    }
    out
}

fn z1_err(reason: &str, byte_len: usize) -> String {
    format!("Z1 decode failed: {} (len={})", reason, byte_len)
}

#[allow(dead_code)]
fn encode_z1(kind: &str, sender_id: &str, sdp: &str) -> Option<String> {
    let is_answer = match kind {
        "offer" => false,
        "answer" => true,
        _ => return None,
    };
    let sender_bytes = parse_uuid_bytes(sender_id)?;
    if sdp.is_empty() {
        return None;
    }

    let mut m_count = 0usize;
    let mut m_port = Z1_DEFAULT_M_PORT;
    let mut session_id = Z1_DEFAULT_SESSION_ID.to_string();
    let mut has_origin = false;
    let mut group_mid: Option<String> = None;
    let mut mid: Option<String> = None;
    let mut emit_ice_trickle = false;
    let mut ufrag: Option<String> = None;
    let mut pwd: Option<String> = None;
    let mut fp_bytes: Option<[u8; 32]> = None;
    let mut setup_code: Option<u8> = None;
    let mut sctp_port: Option<u16> = None;
    let mut max_msg_size: Option<u32> = None;
    let mut candidates: Vec<Z1Candidate> = Vec::new();

    for raw_line in sdp.split('\n') {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("o=") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if parts.len() >= 2
                && !parts[1].is_empty()
                && parts[1].len() <= 255
                && parts[1].bytes().all(|b| b.is_ascii_digit())
            {
                if has_origin && session_id != parts[1] {
                    return None;
                }
                session_id = parts[1].to_string();
                has_origin = true;
            }
        } else if let Some(rest) = line.strip_prefix("a=group:BUNDLE ") {
            let gm = rest.trim();
            if gm.is_empty() || gm.len() > 255 || !is_compact_ascii(gm) {
                return None;
            }
            if group_mid.as_deref().is_some_and(|prev| prev != gm) {
                return None;
            }
            group_mid = Some(gm.to_string());
        } else if line.starts_with("m=") {
            m_count += 1;
            if m_count > 1 {
                return None;
            }
            let rest = line.strip_prefix("m=application ")?;
            let port_str = rest.strip_suffix(" UDP/DTLS/SCTP webrtc-datachannel")?;
            if !port_str.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            m_port = port_str.parse::<u16>().ok()?;
        } else if line.starts_with("a=sctpmap:") {
            return None;
        } else if let Some(uf) = line.strip_prefix("a=ice-ufrag:") {
            if !is_ice_char_str(uf, 4, 255) {
                return None;
            }
            if ufrag.as_deref().is_some_and(|prev| prev != uf) {
                return None;
            }
            ufrag = Some(uf.to_string());
        } else if let Some(pw) = line.strip_prefix("a=ice-pwd:") {
            if !is_ice_char_str(pw, 22, 255) {
                return None;
            }
            if pwd.as_deref().is_some_and(|prev| prev != pw) {
                return None;
            }
            pwd = Some(pw.to_string());
        } else if let Some(opts) = line.strip_prefix("a=ice-options:") {
            if opts.split_whitespace().any(|tok| tok == "trickle") {
                emit_ice_trickle = true;
            }
        } else if let Some(fp) = line.strip_prefix("a=fingerprint:") {
            let parsed = parse_fingerprint_sha256(fp)?;
            if fp_bytes.is_some_and(|prev| prev != parsed) {
                return None;
            }
            fp_bytes = Some(parsed);
        } else if let Some(s_val) = line.strip_prefix("a=setup:") {
            let code = match s_val.trim() {
                "actpass" => 0u8,
                "active" => 1u8,
                "passive" => 2u8,
                _ => return None,
            };
            if setup_code.is_some_and(|prev| prev != code) {
                return None;
            }
            setup_code = Some(code);
        } else if let Some(m_val) = line.strip_prefix("a=mid:") {
            let m_trim = m_val.trim();
            if m_trim.is_empty() || m_trim.len() > 255 || !is_compact_ascii(m_trim) {
                return None;
            }
            if mid.as_deref().is_some_and(|prev| prev != m_trim) {
                return None;
            }
            mid = Some(m_trim.to_string());
        } else if let Some(sp_str) = line.strip_prefix("a=sctp-port:") {
            let sp_trim = sp_str.trim();
            if !sp_trim.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let sp = sp_trim.parse::<u16>().ok()?;
            if sctp_port.is_some_and(|prev| prev != sp) {
                return None;
            }
            sctp_port = Some(sp);
        } else if let Some(mm_str) = line.strip_prefix("a=max-message-size:") {
            let mm_trim = mm_str.trim();
            if !mm_trim.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let mm = mm_trim.parse::<u32>().ok()?;
            if max_msg_size.is_some_and(|prev| prev != mm) {
                return None;
            }
            max_msg_size = Some(mm);
        } else if let Some(cand_str) = line.strip_prefix("a=candidate:") {
            let cp: Vec<&str> = cand_str.split_whitespace().collect();
            if cp.len() < 8 || cp[1] != "1" || cp[6] != "typ" {
                return None;
            }
            let foundation = cp[0];
            if foundation.is_empty() || foundation.len() > 127 || !is_compact_ascii(foundation) {
                return None;
            }
            let is_tcp = if cp[2].eq_ignore_ascii_case("tcp") {
                true
            } else if cp[2].eq_ignore_ascii_case("udp") {
                false
            } else {
                return None;
            };
            if !cp[3].bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let priority = cp[3].parse::<u32>().ok()?;
            let addr = parse_z1_addr(cp[4])?;
            if !cp[5].bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let port = cp[5].parse::<u16>().ok()?;
            let typ_code = match cp[7] {
                "host" => 0u8,
                "srflx" => 1u8,
                "prflx" => 2u8,
                "relay" => 3u8,
                _ => return None,
            };

            let mut tcp_type_code = 0u8;
            let mut has_tcp_type = false;
            let mut raddr: Option<Z1Addr> = None;
            let mut rport: Option<u16> = None;
            let mut idx = 8usize;
            while idx < cp.len() {
                if idx + 1 >= cp.len() {
                    return None;
                }
                let k = cp[idx];
                let v = cp[idx + 1];
                match k {
                    "tcptype" => {
                        tcp_type_code = match v {
                            "active" => 0,
                            "passive" => 1,
                            "so" => 2,
                            _ => return None,
                        };
                        has_tcp_type = true;
                    }
                    "raddr" => {
                        raddr = Some(parse_z1_addr(v)?);
                    }
                    "rport" => {
                        if !v.bytes().all(|b| b.is_ascii_digit()) {
                            return None;
                        }
                        rport = Some(v.parse::<u16>().ok()?);
                    }
                    "generation" => {
                        if v != "0" {
                            return None;
                        }
                    }
                    "network-id" | "network-cost" | "ufrag" => {}
                    _ => return None,
                }
                idx += 2;
            }
            if is_tcp != has_tcp_type {
                return None;
            }
            if raddr.is_some() != rport.is_some() {
                return None;
            }
            let related = match (raddr, rport) {
                (Some(a), Some(p)) => Some((a, p)),
                _ => None,
            };
            candidates.push(Z1Candidate {
                foundation: foundation.to_string(),
                is_tcp,
                priority,
                addr,
                port,
                typ_code,
                tcp_type_code,
                related,
            });
        }
    }

    let ufrag = ufrag?;
    let pwd = pwd?;
    let fp_bytes = fp_bytes?;
    let setup_code = setup_code?;
    if m_count != 1 || candidates.len() > 255 {
        return None;
    }
    if !is_answer && setup_code != 0 {
        return None;
    }
    if is_answer && setup_code != 1 && setup_code != 2 {
        return None;
    }

    let resolved_mid = mid
        .or_else(|| group_mid.clone())
        .unwrap_or_else(|| Z1_DEFAULT_MID.to_string());
    if group_mid.as_deref().is_some_and(|gm| gm != resolved_mid) {
        return None;
    }
    let resolved_sctp_port = sctp_port.unwrap_or(Z1_DEFAULT_SCTP_PORT);
    let resolved_max_msg = max_msg_size.unwrap_or(Z1_DEFAULT_MAX_MSG_SIZE);

    let custom_mid = resolved_mid != Z1_DEFAULT_MID;
    let custom_sess_id = session_id != Z1_DEFAULT_SESSION_ID;
    let custom_m_port = m_port != Z1_DEFAULT_M_PORT;
    let has_ext = custom_mid || custom_sess_id || !emit_ice_trickle || custom_m_port;
    let has_sctp_port = resolved_sctp_port != Z1_DEFAULT_SCTP_PORT;
    let has_max_msg = resolved_max_msg != Z1_DEFAULT_MAX_MSG_SIZE;

    let header = Z1_VERSION
        | if is_answer { 0x04 } else { 0 }
        | ((setup_code & 0x03) << 3)
        | if has_ext { 0x20 } else { 0 }
        | if has_sctp_port { 0x40 } else { 0 }
        | if has_max_msg { 0x80 } else { 0 };

    let mut out = Vec::with_capacity(256);
    out.push(header);
    out.extend_from_slice(&sender_bytes);
    out.extend_from_slice(&fp_bytes);
    if has_sctp_port {
        out.extend_from_slice(&resolved_sctp_port.to_be_bytes());
    }
    if has_max_msg {
        out.extend_from_slice(&resolved_max_msg.to_be_bytes());
    }
    if has_ext {
        let ext_flags = if custom_mid { 0x01 } else { 0 }
            | if custom_sess_id { 0x02 } else { 0 }
            | if emit_ice_trickle { 0x04 } else { 0 }
            | if custom_m_port { 0x08 } else { 0 };
        out.push(ext_flags);
        if custom_mid {
            out.push(resolved_mid.len() as u8);
            out.extend_from_slice(resolved_mid.as_bytes());
        }
        if custom_sess_id {
            out.push(session_id.len() as u8);
            out.extend_from_slice(session_id.as_bytes());
        }
        if custom_m_port {
            out.extend_from_slice(&m_port.to_be_bytes());
        }
    }
    out.push(ufrag.len() as u8);
    out.extend_from_slice(ufrag.as_bytes());
    out.push(pwd.len() as u8);
    out.extend_from_slice(pwd.as_bytes());
    out.push(candidates.len() as u8);

    for c in &candidates {
        let c_flags = (c.addr.kind() & 0x03)
            | if c.is_tcp { 0x04 } else { 0 }
            | ((c.typ_code & 0x03) << 3)
            | ((if c.is_tcp { c.tcp_type_code & 0x03 } else { 0 }) << 5)
            | if c.related.is_some() { 0x80 } else { 0 };
        out.push(c_flags);

        let numeric_foundation = if c.foundation.bytes().all(|b| b.is_ascii_digit())
            && (c.foundation == "0" || !c.foundation.starts_with('0'))
        {
            c.foundation.parse::<u32>().ok()
        } else {
            None
        };
        if let Some(fnum) = numeric_foundation {
            out.push(0x80);
            out.extend_from_slice(&fnum.to_be_bytes());
        } else {
            out.push((c.foundation.len() as u8) & 0x7f);
            out.extend_from_slice(c.foundation.as_bytes());
        }
        out.extend_from_slice(&c.priority.to_be_bytes());
        c.addr.write_to(&mut out);
        out.extend_from_slice(&c.port.to_be_bytes());
        if let Some((ref raddr, rport)) = c.related {
            out.push(raddr.kind() & 0x03);
            raddr.write_to(&mut out);
            out.extend_from_slice(&rport.to_be_bytes());
        }
    }

    if out.len() > MAX_Z1_BYTES {
        return None;
    }
    Some(format!("{}{}", COMPACT_SIGNAL_PREFIX, URL_SAFE_NO_PAD.encode(out)))
}

fn decode_z1(b64: &str) -> Result<String, String> {
    if b64.is_empty()
        || !b64
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(z1_err("bad_base64url", b64.len()));
    }
    let bytes = URL_SAFE_NO_PAD
        .decode(b64.as_bytes())
        .map_err(|_| z1_err("bad_base64url", b64.len()))?;
    let total = bytes.len();
    if !(52..=MAX_Z1_BYTES).contains(&total) {
        return Err(z1_err("bad_length", total));
    }

    let mut offset = 0usize;
    let read_u8 = |off: &mut usize| -> Result<u8, String> {
        if *off + 1 > total {
            return Err(z1_err("truncated", total));
        }
        let v = bytes[*off];
        *off += 1;
        Ok(v)
    };
    let read_u16 = |off: &mut usize| -> Result<u16, String> {
        if *off + 2 > total {
            return Err(z1_err("truncated", total));
        }
        let v = u16::from_be_bytes([bytes[*off], bytes[*off + 1]]);
        *off += 2;
        Ok(v)
    };
    let read_u32 = |off: &mut usize| -> Result<u32, String> {
        if *off + 4 > total {
            return Err(z1_err("truncated", total));
        }
        let v = u32::from_be_bytes([
            bytes[*off],
            bytes[*off + 1],
            bytes[*off + 2],
            bytes[*off + 3],
        ]);
        *off += 4;
        Ok(v)
    };
    let read_ascii = |off: &mut usize, len: usize| -> Result<String, String> {
        if *off + len > total {
            return Err(z1_err("truncated", total));
        }
        let slice = &bytes[*off..*off + len];
        if !slice.iter().all(|&b| (0x21..=0x7e).contains(&b)) {
            return Err(z1_err("bad_ascii", total));
        }
        *off += len;
        std::str::from_utf8(slice)
            .map(|s| s.to_string())
            .map_err(|_| z1_err("bad_ascii", total))
    };
    let read_addr = |off: &mut usize, kind: u8| -> Result<Z1Addr, String> {
        match kind {
            0 => {
                if *off + 4 > total {
                    return Err(z1_err("truncated", total));
                }
                let mut a = [0u8; 4];
                a.copy_from_slice(&bytes[*off..*off + 4]);
                *off += 4;
                Ok(Z1Addr::Ipv4(a))
            }
            1 => {
                if *off + 16 > total {
                    return Err(z1_err("truncated", total));
                }
                let mut a = [0u8; 16];
                a.copy_from_slice(&bytes[*off..*off + 16]);
                *off += 16;
                Ok(Z1Addr::Ipv6(a))
            }
            2 => {
                if *off + 16 > total {
                    return Err(z1_err("truncated", total));
                }
                let mut a = [0u8; 16];
                a.copy_from_slice(&bytes[*off..*off + 16]);
                *off += 16;
                Ok(Z1Addr::MdnsUuid(a))
            }
            3 => {
                let h_len = read_u8(off)? as usize;
                if h_len == 0 {
                    return Err(z1_err("bad_host_len", total));
                }
                if *off + h_len > total {
                    return Err(z1_err("truncated", total));
                }
                let slice = &bytes[*off..*off + h_len];
                let s = std::str::from_utf8(slice).map_err(|_| z1_err("bad_utf8", total))?;
                if s.is_empty() || s.bytes().any(|b| b.is_ascii_whitespace()) {
                    return Err(z1_err("bad_host", total));
                }
                *off += h_len;
                Ok(Z1Addr::Host(slice.to_vec()))
            }
            _ => Err(z1_err("bad_addr_kind", total)),
        }
    };

    let header = read_u8(&mut offset)?;
    if (header & 0x03) != Z1_VERSION {
        return Err(z1_err("bad_version", total));
    }
    let is_answer = (header & 0x04) != 0;
    let setup_code = (header >> 3) & 0x03;
    let setup_str = match setup_code {
        0 => "actpass",
        1 => "active",
        2 => "passive",
        _ => return Err(z1_err("bad_setup", total)),
    };
    if !is_answer && setup_code != 0 {
        return Err(z1_err("offer_requires_actpass", total));
    }
    if is_answer && setup_code != 1 && setup_code != 2 {
        return Err(z1_err("answer_forbids_actpass", total));
    }
    let has_ext = (header & 0x20) != 0;
    let has_sctp_port = (header & 0x40) != 0;
    let has_max_msg = (header & 0x80) != 0;

    if offset + 16 > total {
        return Err(z1_err("truncated", total));
    }
    let mut sender_arr = [0u8; 16];
    sender_arr.copy_from_slice(&bytes[offset..offset + 16]);
    offset += 16;
    let sender_id = format_uuid_bytes(&sender_arr);

    if offset + 32 > total {
        return Err(z1_err("truncated", total));
    }
    let mut fp_arr = [0u8; 32];
    fp_arr.copy_from_slice(&bytes[offset..offset + 32]);
    offset += 32;
    let fingerprint = format_fingerprint_sha256(&fp_arr);

    let sctp_port = if has_sctp_port {
        read_u16(&mut offset)?
    } else {
        Z1_DEFAULT_SCTP_PORT
    };
    let max_msg_size = if has_max_msg {
        read_u32(&mut offset)?
    } else {
        Z1_DEFAULT_MAX_MSG_SIZE
    };

    let mut mid = Z1_DEFAULT_MID.to_string();
    let mut session_id = Z1_DEFAULT_SESSION_ID.to_string();
    let mut emit_ice_trickle = true;
    let mut m_port = Z1_DEFAULT_M_PORT;
    if has_ext {
        let ext_flags = read_u8(&mut offset)?;
        if (ext_flags & 0xf0) != 0 {
            return Err(z1_err("bad_ext_flags", total));
        }
        if (ext_flags & 0x01) != 0 {
            let mid_len = read_u8(&mut offset)? as usize;
            if mid_len == 0 {
                return Err(z1_err("bad_mid_len", total));
            }
            mid = read_ascii(&mut offset, mid_len)?;
        }
        if (ext_flags & 0x02) != 0 {
            let s_len = read_u8(&mut offset)? as usize;
            if s_len == 0 {
                return Err(z1_err("bad_sess_len", total));
            }
            session_id = read_ascii(&mut offset, s_len)?;
            if !session_id.bytes().all(|b| b.is_ascii_digit()) {
                return Err(z1_err("bad_sess_id", total));
            }
        }
        emit_ice_trickle = (ext_flags & 0x04) != 0;
        if (ext_flags & 0x08) != 0 {
            m_port = read_u16(&mut offset)?;
        }
    }

    let ufrag_len = read_u8(&mut offset)? as usize;
    if ufrag_len < 4 {
        return Err(z1_err("bad_ufrag_len", total));
    }
    let ufrag = read_ascii(&mut offset, ufrag_len)?;
    if !is_ice_char_str(&ufrag, 4, 255) {
        return Err(z1_err("bad_ufrag", total));
    }

    let pwd_len = read_u8(&mut offset)? as usize;
    if pwd_len < 22 {
        return Err(z1_err("bad_pwd_len", total));
    }
    let pwd = read_ascii(&mut offset, pwd_len)?;
    if !is_ice_char_str(&pwd, 22, 255) {
        return Err(z1_err("bad_pwd", total));
    }

    let cand_count = read_u8(&mut offset)? as usize;
    let mut cand_lines = Vec::with_capacity(cand_count);
    let mut all_ipv6 = cand_count > 0;
    for _ in 0..cand_count {
        let c_flags = read_u8(&mut offset)?;
        let addr_kind = c_flags & 0x03;
        let is_tcp = (c_flags & 0x04) != 0;
        let typ_str = match (c_flags >> 3) & 0x03 {
            0 => "host",
            1 => "srflx",
            2 => "prflx",
            _ => "relay",
        };
        let tcp_code = (c_flags >> 5) & 0x03;
        let has_rel = (c_flags & 0x80) != 0;
        if is_tcp && tcp_code == 3 {
            return Err(z1_err("bad_tcptype", total));
        }
        if !is_tcp && tcp_code != 0 {
            return Err(z1_err("bad_udp_tcptype", total));
        }
        if addr_kind != 1 {
            all_ipv6 = false;
        }

        let f_tag = read_u8(&mut offset)?;
        let foundation = if (f_tag & 0x80) != 0 {
            if f_tag != 0x80 {
                return Err(z1_err("bad_foundation_tag", total));
            }
            read_u32(&mut offset)?.to_string()
        } else {
            if f_tag == 0 {
                return Err(z1_err("bad_foundation_len", total));
            }
            read_ascii(&mut offset, f_tag as usize)?
        };
        let priority = read_u32(&mut offset)?;
        let addr = read_addr(&mut offset, addr_kind)?;
        let port = read_u16(&mut offset)?;

        let mut line = format!(
            "a=candidate:{} 1 {} {} {} {} typ {}",
            foundation,
            if is_tcp { "tcp" } else { "udp" },
            priority,
            addr.format(),
            port,
            typ_str
        );
        if has_rel {
            let r_kind = read_u8(&mut offset)?;
            let r_addr = read_addr(&mut offset, r_kind)?;
            let r_port = read_u16(&mut offset)?;
            line.push_str(&format!(" raddr {} rport {}", r_addr.format(), r_port));
        }
        if is_tcp {
            let tcp_str = match tcp_code {
                0 => "active",
                1 => "passive",
                _ => "so",
            };
            line.push_str(&format!(" tcptype {}", tcp_str));
        }
        line.push_str(" generation 0");
        cand_lines.push(line);
    }

    if offset != total {
        return Err(z1_err("trailing_bytes", total));
    }

    let c_line = if all_ipv6 {
        "c=IN IP6 ::"
    } else {
        "c=IN IP4 0.0.0.0"
    };
    let mut sdp_lines = vec![
        "v=0".to_string(),
        format!("o=- {} 2 IN IP4 127.0.0.1", session_id),
        "s=-".to_string(),
        "t=0 0".to_string(),
        format!("a=group:BUNDLE {}", mid),
        "a=msid-semantic: WMS".to_string(),
        format!("m=application {} UDP/DTLS/SCTP webrtc-datachannel", m_port),
        c_line.to_string(),
        format!("a=ice-ufrag:{}", ufrag),
        format!("a=ice-pwd:{}", pwd),
    ];
    if emit_ice_trickle {
        sdp_lines.push("a=ice-options:trickle".to_string());
    }
    sdp_lines.push(format!("a=fingerprint:sha-256 {}", fingerprint));
    sdp_lines.push(format!("a=setup:{}", setup_str));
    sdp_lines.push(format!("a=mid:{}", mid));
    sdp_lines.push(format!("a=sctp-port:{}", sctp_port));
    sdp_lines.push(format!("a=max-message-size:{}", max_msg_size));
    sdp_lines.extend(cand_lines);

    let mut sdp = sdp_lines.join("\r\n");
    sdp.push_str("\r\n");

    let payload = serde_json::json!({
        "type": if is_answer { "answer" } else { "offer" },
        "senderId": sender_id,
        "sdp": sdp,
    });
    Ok(format!("{}{}", SIGNAL_PREFIX, payload))
}

fn encode_qr_payload(raw: &str) -> String {
    if raw.starts_with(COMPACT_SIGNAL_PREFIX) || raw.starts_with(COMPRESSED_SIGNAL_PREFIX) {
        return raw.to_string();
    }
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
    if encoder.write_all(raw.as_bytes()).is_err() {
        return raw.to_string();
    }
    let Ok(compressed) = encoder.finish() else {
        return raw.to_string();
    };
    let encoded = format!("{}{}", COMPRESSED_SIGNAL_PREFIX, URL_SAFE_NO_PAD.encode(compressed));
    if encoded.len() < raw.len() {
        encoded
    } else {
        raw.to_string()
    }
}

fn decode_handshake_payload(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if let Some(b64) = trimmed.strip_prefix(COMPACT_SIGNAL_PREFIX) {
        decode_z1(b64)
    } else if let Some(b64) = trimmed.strip_prefix(COMPRESSED_SIGNAL_PREFIX) {
        let compressed = URL_SAFE_NO_PAD
            .decode(b64.as_bytes())
            .map_err(|e| format!("invalid base64url QR payload: {}", e))?;
        let decoder = DeflateDecoder::new(compressed.as_slice());
        let mut limited = decoder.take((MAX_DECOMPRESSED_SIGNAL_BYTES + 1) as u64);
        let mut inflated = Vec::new();
        limited
            .read_to_end(&mut inflated)
            .map_err(|e| format!("invalid deflate QR payload: {}", e))?;
        if inflated.len() > MAX_DECOMPRESSED_SIGNAL_BYTES {
            return Err("decompressed QR payload exceeds 64 KB limit".to_string());
        }
        let decoded = String::from_utf8(inflated)
            .map_err(|e| format!("decompressed QR payload is not valid UTF-8: {}", e))?;
        if !decoded.starts_with(SIGNAL_PREFIX) {
            return Err(format!("decompressed QR payload missing {} prefix", SIGNAL_PREFIX));
        }
        Ok(decoded)
    } else if trimmed.starts_with(SIGNAL_PREFIX) {
        Ok(trimmed.to_string())
    } else {
        Err(format!(
            "missing {}, {}, or {} prefix",
            COMPACT_SIGNAL_PREFIX, SIGNAL_PREFIX, COMPRESSED_SIGNAL_PREFIX
        ))
    }
}

fn classify_clipboard(raw: &str, own_id: &str) -> ClipboardKind {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ClipboardKind::Empty;
    }
    let Ok(decoded) = decode_handshake_payload(trimmed) else {
        return ClipboardKind::Unknown;
    };
    let Some(json) = decoded.strip_prefix(SIGNAL_PREFIX) else {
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

fn compress_and_encode_b64(json: &str) -> Result<String, String> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(json.as_bytes())
        .map_err(|e| format!("deflate write error: {}", e))?;
    let compressed = encoder
        .finish()
        .map_err(|e| format!("deflate finish error: {}", e))?;
    let b64 = URL_SAFE_NO_PAD.encode(&compressed);
    if b64.len() > MAX_COMPRESSED_B64_BYTES {
        return Err(format!(
            "compressed payload exceeds {}B limit ({}B)",
            MAX_COMPRESSED_B64_BYTES,
            b64.len()
        ));
    }
    Ok(b64)
}

fn decode_and_decompress_b64(b64: &str, max_bytes: usize) -> Result<String, String> {
    let compressed = URL_SAFE_NO_PAD
        .decode(b64.as_bytes())
        .map_err(|e| format!("invalid base64url batch payload: {}", e))?;
    let decoder = DeflateDecoder::new(compressed.as_slice());
    let mut limited = decoder.take((max_bytes + 1) as u64);
    let mut inflated = Vec::new();
    limited
        .read_to_end(&mut inflated)
        .map_err(|e| format!("invalid deflate batch payload: {}", e))?;
    if inflated.len() > max_bytes {
        return Err(format!(
            "decompressed batch payload exceeds {}B limit",
            max_bytes
        ));
    }
    String::from_utf8(inflated)
        .map_err(|e| format!("decompressed batch payload is not valid UTF-8: {}", e))
}

fn chunk_b64_payload<F>(b64: &str, max_bytes: usize, mut make_msg: F) -> Result<Vec<String>, String>
where
    F: FnMut(usize, &str) -> Result<String, String>,
{
    if b64.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let mut offset = 0usize;
    let mut seq = 0usize;
    while offset < b64.len() {
        let overhead = make_msg(seq, "")?.len();
        if overhead >= max_bytes {
            return Err("max_chunk_bytes too small for batch envelope".to_string());
        }
        let take = (max_bytes - overhead).min(b64.len() - offset);
        let msg = make_msg(seq, &b64[offset..offset + take])?;
        if msg.len() > max_bytes {
            return Err("compressed chunk exceeded max_chunk_bytes".to_string());
        }
        out.push(msg);
        offset += take;
        seq += 1;
    }
    Ok(out)
}

fn finalize_compressed_batch<T: serde::de::DeserializeOwned>(
    b64: &str,
    rx_chunks: usize,
    expected_chunks: usize,
    seq_error: bool,
    expected_total: usize,
    max_bytes: usize,
    label: &str,
) -> Result<Vec<T>, String> {
    if seq_error {
        return Err(format!(
            "{} burst failed: chunk sequence mismatch or compressed size cap exceeded",
            label
        ));
    }
    if rx_chunks != expected_chunks {
        return Err(format!(
            "incomplete {} burst: received {} of {} chunks",
            label, rx_chunks, expected_chunks
        ));
    }
    if expected_chunks == 0 && expected_total == 0 && b64.is_empty() {
        return Ok(Vec::new());
    }
    if b64.is_empty() {
        return Err(format!(
            "empty {} compressed payload for {} chunks",
            label, expected_chunks
        ));
    }
    let json = decode_and_decompress_b64(b64, max_bytes)?;
    serde_json::from_str::<Vec<T>>(&json).map_err(|e| format!("{} JSON parse error: {}", label, e))
}

fn console_call(method: &str, msg: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(console) = Reflect::get(&window, &JsValue::from_str("console")) else {
        return;
    };
    if let Ok(func) = Reflect::get(&console, &JsValue::from_str(method))
        .and_then(|v| v.dyn_into::<Function>())
    {
        let _ = func.call1(&console, &JsValue::from_str(msg));
    }
}

fn get_max_chunk_bytes() -> usize {
    let Ok((bridge, func)) = bridge_method("getMaxChunkBytes") else {
        return DEFAULT_MAX_CHUNK_BYTES;
    };
    let Ok(val) = func.call0(&bridge) else {
        return DEFAULT_MAX_CHUNK_BYTES;
    };
    val.as_f64()
        .map(|n| (n as usize).clamp(MIN_MAX_CHUNK_BYTES, DEFAULT_MAX_CHUNK_BYTES))
        .unwrap_or(DEFAULT_MAX_CHUNK_BYTES)
}

async fn send_webrtc_message(text: &str) -> Result<(), String> {
    let (bridge, func) = bridge_method("sendMessage")?;
    let val = func
        .call1(&bridge, &JsValue::from_str(text))
        .map_err(format_js_error)?;
    if let Ok(promise) = val.dyn_into::<Promise>() {
        JsFuture::from(promise).await.map_err(format_js_error)?;
    }
    Ok(())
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

fn generate_probe_id() -> String {
    if let Some(window) = web_sys::window() {
        if let Ok(crypto) = Reflect::get(&window, &JsValue::from_str("crypto")) {
            if let Ok(func) = Reflect::get(&crypto, &JsValue::from_str("randomUUID"))
                .and_then(|v| v.dyn_into::<Function>())
            {
                if let Ok(val) = func.call0(&crypto) {
                    if let Some(s) = val.as_string() {
                        return s;
                    }
                }
            }
        }
    }
    let ts = js_sys::Date::now() as u64;
    let r = (js_sys::Math::random() * (u32::MAX as f64)) as u32;
    format!("{:x}-{:08x}", ts, r)
}

fn local_storage_obj() -> Option<JsValue> {
    let window = web_sys::window()?;
    let ls = Reflect::get(&window, &JsValue::from_str("localStorage")).ok()?;
    if ls.is_undefined() || ls.is_null() {
        None
    } else {
        Some(ls)
    }
}

fn set_storage_probe(probe: &str) {
    if let Some(ls) = local_storage_obj() {
        if let Ok(func) = Reflect::get(&ls, &JsValue::from_str("setItem"))
            .and_then(|v| v.dyn_into::<Function>())
        {
            let _ = func.call2(&ls, &JsValue::from_str(STORAGE_PROBE_KEY), &JsValue::from_str(probe));
        }
    }
}

fn check_storage_probe(probe: &str) -> bool {
    if probe.is_empty() {
        return false;
    }
    let Some(ls) = local_storage_obj() else {
        return false;
    };
    let Ok(func) = Reflect::get(&ls, &JsValue::from_str("getItem"))
        .and_then(|v| v.dyn_into::<Function>())
    else {
        return false;
    };
    func.call1(&ls, &JsValue::from_str(STORAGE_PROBE_KEY))
        .ok()
        .and_then(|v| v.as_string())
        .is_some_and(|val| val == probe)
}

fn clear_storage_probe() {
    if let Some(ls) = local_storage_obj() {
        if let Ok(func) = Reflect::get(&ls, &JsValue::from_str("removeItem"))
            .and_then(|v| v.dyn_into::<Function>())
        {
            let _ = func.call1(&ls, &JsValue::from_str(STORAGE_PROBE_KEY));
        }
    }
}

fn read_status_object() -> Option<JsValue> {
    let (bridge, func) = bridge_method("getStatus").ok()?;
    func.call0(&bridge).ok()
}

fn read_conn_id() -> u32 {
    let Some(obj) = read_status_object() else {
        return 0;
    };
    Reflect::get(&obj, &JsValue::from_str("connId"))
        .ok()
        .and_then(|v| v.as_f64())
        .map(|n| n.max(0.0) as u32)
        .unwrap_or(0)
}

fn read_last_teardown_reason() -> Option<String> {
    let obj = read_status_object()?;
    Reflect::get(&obj, &JsValue::from_str("lastTeardownReason"))
        .ok()
        .and_then(|v| v.as_string())
        .filter(|s| !s.is_empty())
}

fn decorate_send_error(err: String) -> String {
    if err.contains("lastTeardown=") {
        return err;
    }
    match read_last_teardown_reason() {
        Some(reason) => format!("{} [lastTeardown={}]", err, reason),
        None => err,
    }
}

fn close_channel(conn_id: u32, reason: &str) {
    if let Ok((bridge, func)) = bridge_method("closeChannel") {
        if conn_id > 0 {
            let _ = func.call2(&bridge, &JsValue::from_f64(conn_id as f64), &JsValue::from_str(reason));
        } else {
            let _ = func.call0(&bridge);
        }
    }
}

fn mark_tx_start() {
    if let Ok((bridge, func)) = bridge_method("markTxStart") {
        let _ = func.call0(&bridge);
    }
}

fn mark_tx_done(label: &str) {
    if let Ok((bridge, func)) = bridge_method("markTxDone") {
        let _ = func.call1(&bridge, &JsValue::from_str(label));
    }
}

async fn wait_for_drain_and_close(conn_id: u32, timeout_ms: u32) {
    if let Ok((bridge, func)) = bridge_method("waitForDrain") {
        let call = if conn_id > 0 {
            func.call2(&bridge, &JsValue::from_f64(conn_id as f64), &JsValue::from_f64(timeout_ms as f64))
        } else {
            func.call1(&bridge, &JsValue::from_f64(timeout_ms as f64))
        };
        if let Ok(promise_val) = call {
            if let Ok(promise) = promise_val.dyn_into::<Promise>() {
                let _ = JsFuture::from(promise).await;
            }
        }
    } else {
        gloo_timers::future::TimeoutFuture::new(timeout_ms).await;
    }
    close_channel(conn_id, "burst complete");
}

async fn call_async_string_with_opt(
    name: &str,
    arg: Option<&str>,
    prefer_mycelium_v6: bool,
    compact_z1: bool,
) -> Result<String, String> {
    let (bridge, func) = bridge_method(name)?;
    let opt = js_sys::Object::new();
    let _ = Reflect::set(
        &opt,
        &JsValue::from_str("preferMyceliumV6"),
        &JsValue::from_bool(prefer_mycelium_v6),
    );
    let _ = Reflect::set(
        &opt,
        &JsValue::from_str("compactZ1"),
        &JsValue::from_bool(compact_z1),
    );
    let opt_val: JsValue = opt.into();
    let promise_val = match arg {
        Some(a) => func.call2(&bridge, &JsValue::from_str(a), &opt_val),
        None => func.call1(&bridge, &opt_val),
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

/// Synchronously initiate `createOfferAndCopy` / `acceptOfferAndCopy` inside the
/// click gesture so iOS Safari preserves user activation for `ClipboardItem` writes.
fn start_and_copy_call(
    name: &str,
    arg: Option<&str>,
    prefer_mycelium_v6: bool,
) -> Result<Promise, String> {
    let (bridge, func) = bridge_method(name)?;
    let opt = JsValue::from_bool(prefer_mycelium_v6);
    let promise_val = match arg {
        Some(a) => func.call2(&bridge, &JsValue::from_str(a), &opt),
        None => func.call1(&bridge, &opt),
    }
    .map_err(|e| format!("{}() failed: {}", name, format_js_error(e)))?;
    promise_val
        .dyn_into()
        .map_err(|_| format!("{}() did not return a Promise", name))
}

async fn await_and_copy_result(promise: Promise) -> Result<(String, bool), String> {
    let val = JsFuture::from(promise).await.map_err(format_js_error)?;
    let text = Reflect::get(&val, &JsValue::from_str("text"))
        .ok()
        .and_then(|v| v.as_string())
        .ok_or_else(|| "Missing text in clipboard copy result".to_string())?;
    let copied = Reflect::get(&val, &JsValue::from_str("copied"))
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    Ok((text, copied))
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

async fn export_all_logs(
    preferred_bridge: Option<&str>,
    sw_timeout_ms: u32,
) -> Result<ExportedLogs, String> {
    let (bridge, func) = log_bridge_method(preferred_bridge, "exportAllLogs")?;
    let promise: Promise = func
        .call1(&bridge, &JsValue::from_f64(sw_timeout_ms as f64))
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

async fn export_gun_graph() -> Result<ExportedGunGraph, String> {
    let (bridge, func) = global_bridge_method("__gun_bridge", "exportGunGraph")?;
    let promise: Promise = func
        .call0(&bridge)
        .map_err(format_js_error)?
        .dyn_into()
        .map_err(|_| "exportGunGraph() did not return a Promise".to_string())?;
    let val = JsFuture::from(promise).await.map_err(format_js_error)?;
    let json = JSON::stringify(&val)
        .map_err(format_js_error)?
        .as_string()
        .ok_or_else(|| "exportGunGraph() returned non-serializable value".to_string())?;
    serde_json::from_str::<ExportedGunGraph>(&json)
        .map_err(|e| format!("exportGunGraph() parse error: {}", e))
}

async fn import_gun_graph(nodes: &[(String, Value)]) -> Result<usize, String> {
    if nodes.is_empty() {
        return Ok(0);
    }
    let mut map = Map::with_capacity(nodes.len());
    for (soul, node) in nodes {
        map.insert(soul.clone(), node.clone());
    }
    let json = serde_json::to_string(&Value::Object(map))
        .map_err(|e| format!("importGunGraph() serialize error: {}", e))?;
    let js_payload = JSON::parse(&json).map_err(format_js_error)?;
    let (bridge, func) = global_bridge_method("__gun_bridge", "importGunGraph")?;
    let promise: Promise = func
        .call1(&bridge, &js_payload)
        .map_err(format_js_error)?
        .dyn_into()
        .map_err(|_| "importGunGraph() did not return a Promise".to_string())?;
    let val = JsFuture::from(promise).await.map_err(format_js_error)?;
    Ok(val.as_f64().unwrap_or(0.0) as usize)
}

fn preload_qr_scanner() {
    if let Ok((bridge, func)) = global_bridge_method("__qr_scanner_bridge", "preload") {
        if let Ok(val) = func.call0(&bridge) {
            if let Ok(promise) = val.dyn_into::<Promise>() {
                spawn(async move {
                    let _ = JsFuture::from(promise).await;
                });
            }
        }
    }
}

async fn scan_qr_code() -> Result<String, String> {
    let (bridge, func) = global_bridge_method("__qr_scanner_bridge", "scan")?;
    let promise: Promise = func
        .call0(&bridge)
        .map_err(format_js_error)?
        .dyn_into()
        .map_err(|_| "scan() did not return a Promise".to_string())?;
    let val = JsFuture::from(promise).await.map_err(format_js_error)?;
    val.as_string()
        .ok_or_else(|| "scan() returned non-string".to_string())
}

fn render_qr_svg(data: &str) -> Result<String, String> {
    let code = QrCode::with_error_correction_level(data.as_bytes(), EcLevel::L)
        .map_err(|e| e.to_string())?;
    let raw_svg = code
        .render::<svg::Color>()
        .min_dimensions(280, 280)
        .max_dimensions(340, 340)
        .quiet_zone(true)
        .build();
    let style_attr = "style=\"width: 100%; max-width: 320px; height: auto; display: block;\" ";
    let attrs = if raw_svg.contains("shape-rendering=") {
        format!("<svg {}", style_attr)
    } else {
        format!("<svg shape-rendering=\"crispEdges\" {}", style_attr)
    };
    let enhanced = raw_svg.replacen("<svg ", &attrs, 1);
    Ok(enhanced)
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

/// WebRTC P2P signaling panel supporting Clipboard (`Check Request`) and
/// in-foreground QR Code handshakes, with selectable `Log Sync` or two-way
/// `GunDB Sync` modes and reactive 5-language i18n driven by `language`.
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

    // Controls: Sync Mode ListBox + QR Handshake + Mycelium IPv6 CheckBoxes
    let mut sync_mode = use_signal(SyncMode::default);
    let mut use_qr = use_signal(|| false);
    let mut prefer_mycelium_v6 = use_signal(|| false);

    // Clipboard modal state
    let mut modal_open = use_signal(|| false);
    let mut modal_kind = use_signal(|| ClipboardKind::Empty);
    let mut modal_clip_text = use_signal(String::new);
    let mut modal_error: Signal<Option<ModalError>> = use_signal(|| None);
    let mut modal_copy_fallback = use_signal(String::new);

    // QR handshake modal state
    let mut qr_modal_open = use_signal(|| false);
    let mut qr_step = use_signal(|| QrModalStep::Choose);
    let mut qr_svg = use_signal(String::new);
    let mut qr_raw = use_signal(String::new);
    let mut qr_error: Signal<Option<ModalError>> = use_signal(|| None);

    // Persistent transfer stats (never cleared on disconnect)
    let mut last_tx: Signal<Option<TxStats>> = use_signal(|| None);
    let mut last_rx: Signal<Option<RxStats>> = use_signal(|| None);
    let mut pending_tx = use_signal(PendingTx::default);

    // Two-way GunDB sync tracking
    let mut gundb_tx_total = use_signal(|| 0usize);
    let mut gundb_rx_imported = use_signal(|| 0usize);
    let mut gundb_tx_acked = use_signal(|| false);
    let mut gundb_rx_done = use_signal(|| false);

    // Adaptive poll (20ms while active/waiting/modal open, 250ms while idle); drive Log Sync or two-way GunDB Sync.
    let bridge_for_future = log_bridge.clone();
    use_future(move || {
        let bridge_name = bridge_for_future.clone();
        async move {
            let mut last = read_status();
            let mut active_conn_id: u32 = read_conn_id();
            let mut sync_started = false;
            let mut rx_log_b64 = String::new();
            let mut rx_log_chunks: usize = 0;
            let mut rx_log_seq_err = false;
            let mut rx_app = String::new();
            let mut rx_gundb_b64 = String::new();
            let mut rx_gundb_chunks: usize = 0;
            let mut rx_gundb_seq_err = false;

            status.set(last);
            if let Some(cb) = on_status {
                cb.call(last);
            }

            loop {
                let poll_ms = if last.state != P2pConnectionState::Disconnected
                    || *modal_open.read()
                    || *qr_modal_open.read()
                {
                    POLL_ACTIVE_MS
                } else {
                    POLL_IDLE_MS
                };
                gloo_timers::future::TimeoutFuture::new(poll_ms).await;
                let next = read_status();
                let next_conn_id = read_conn_id();
                let msgs = poll_webrtc_messages();

                if next != last || next_conn_id != active_conn_id {
                    last = next;
                    active_conn_id = next_conn_id;
                    status.set(next);
                    if next.state == P2pConnectionState::Disconnected {
                        sync_started = false;
                        rx_log_b64.clear();
                        rx_log_chunks = 0;
                        rx_log_seq_err = false;
                        rx_app.clear();
                        rx_gundb_b64.clear();
                        rx_gundb_chunks = 0;
                        rx_gundb_seq_err = false;
                        clear_storage_probe();
                        gundb_tx_total.set(0);
                        gundb_rx_imported.set(0);
                        gundb_tx_acked.set(false);
                        gundb_rx_done.set(false);
                    }
                    if let Some(cb) = on_status {
                        cb.call(next);
                    }
                }

                // Start sync immediately once Connected
                if next.state == P2pConnectionState::Connected && !sync_started {
                    sync_started = true;
                    let tx_conn_id = next_conn_id;
                    // Auto-close QR handshake modal on connect so both peers see live progress
                    if *qr_modal_open.read() {
                        qr_modal_open.set(false);
                        qr_error.set(None);
                    }
                    let active_mode = *sync_mode.read();

                    if active_mode == SyncMode::GunDb {
                        // Two-way GunDB sync: both peers export & send their local graph
                        gundb_tx_total.set(0);
                        gundb_rx_imported.set(0);
                        gundb_tx_acked.set(false);
                        gundb_rx_done.set(false);
                        rx_gundb_b64.clear();
                        rx_gundb_chunks = 0;
                        rx_gundb_seq_err = false;
                        status_msg.set(Some(StatusMessage::GunDbExporting));
                        spawn(async move {
                            mark_tx_start();
                            let exported = match export_gun_graph().await {
                                Ok(e) => e,
                                Err(e) => {
                                    status_msg.set(Some(StatusMessage::ExportError(e)));
                                    close_channel(tx_conn_id, "gundb export error");
                                    return;
                                }
                            };
                            if read_conn_id() != tx_conn_id
                                || read_status().state != P2pConnectionState::Connected
                            {
                                return;
                            }
                            let entries: Vec<(String, Value)> =
                                exported.graph.into_iter().collect();
                            let total = if entries.is_empty() {
                                0
                            } else if exported.node_count > 0 {
                                exported.node_count
                            } else {
                                entries.len()
                            };
                            gundb_tx_total.set(total);

                            let max_chunk_bytes = get_max_chunk_bytes();
                            let (chunks, raw_bytes, b64_bytes) = if entries.is_empty() {
                                (Vec::new(), 0usize, 0usize)
                            } else {
                                let raw_json = match serde_json::to_string(&entries) {
                                    Ok(s) => s,
                                    Err(e) => {
                                        status_msg.set(Some(StatusMessage::SerializeError(e.to_string())));
                                        close_channel(tx_conn_id, "gundb serialize error");
                                        return;
                                    }
                                };
                                let b64 = match compress_and_encode_b64(&raw_json) {
                                    Ok(s) => s,
                                    Err(e) => {
                                        status_msg.set(Some(StatusMessage::SerializeError(e)));
                                        close_channel(tx_conn_id, "gundb compress error");
                                        return;
                                    }
                                };
                                let c = match chunk_b64_payload(&b64, max_chunk_bytes, |seq, data| {
                                    serde_json::to_string(&GunDbBatchMsg {
                                        kind: "gundb_batch",
                                        seq,
                                        data,
                                    })
                                    .map_err(|e| e.to_string())
                                }) {
                                    Ok(v) => v,
                                    Err(e) => {
                                        status_msg.set(Some(StatusMessage::SerializeError(e)));
                                        close_channel(tx_conn_id, "gundb chunk error");
                                        return;
                                    }
                                };
                                (c, raw_json.len(), b64.len())
                            };
                            let chunk_count = chunks.len();
                            console_call(
                                "log",
                                &format!(
                                    "[webrtc] gundb burst: rawBytes={} b64Bytes={} chunks={} maxChunkBytes={}",
                                    raw_bytes,
                                    b64_bytes,
                                    chunk_count,
                                    max_chunk_bytes
                                ),
                            );
                            for (idx, payload) in chunks.iter().enumerate() {
                                if read_conn_id() != tx_conn_id {
                                    return;
                                }
                                if let Err(e) = send_webrtc_message(payload).await {
                                    status_msg.set(Some(StatusMessage::SendBatchError(decorate_send_error(e))));
                                    close_channel(tx_conn_id, "gundb send batch error");
                                    return;
                                }
                                if idx + 1 < chunk_count {
                                    gloo_timers::future::TimeoutFuture::new(10).await;
                                }
                            }

                            if read_conn_id() != tx_conn_id {
                                return;
                            }
                            let done = GunDbDoneMsg {
                                kind: "gundb_done",
                                total,
                                chunks: chunk_count,
                            };
                            let done_res = match serde_json::to_string(&done) {
                                Ok(s) => send_webrtc_message(&s).await,
                                Err(e) => Err(e.to_string()),
                            };
                            match done_res
                            {
                                Ok(()) => {
                                    mark_tx_done("gundb");
                                    if !*gundb_tx_acked.read() {
                                        status_msg.set(Some(StatusMessage::GunDbSentWaitingAck { total }));
                                    }
                                }
                                Err(e) => {
                                    status_msg.set(Some(StatusMessage::SendDoneError(decorate_send_error(e))));
                                    close_channel(tx_conn_id, "gundb send done error");
                                }
                            }
                            if let Some(cb) = on_status {
                                cb.call(read_status());
                            }
                        });
                        status_msg.set(Some(StatusMessage::GunDbWaitingPeer));
                    } else if next.role == P2pRole::Responder {
                        // Log Sync Responder (Provider): export local IndexedDB logs & send in chunks
                        let tx_bridge = bridge_name.clone();
                        status_msg.set(Some(StatusMessage::Exporting));
                        spawn(async move {
                            mark_tx_start();
                            let exported = match export_all_logs(tx_bridge.as_deref(), BURST_SW_LOG_TIMEOUT_MS).await {
                                Ok(e) => e,
                                Err(e) => {
                                    status_msg.set(Some(StatusMessage::ExportError(e)));
                                    close_channel(tx_conn_id, "log export error");
                                    return;
                                }
                            };
                            if read_conn_id() != tx_conn_id
                                || read_status().state != P2pConnectionState::Connected
                            {
                                return;
                            }
                            let total = exported.entries.len();
                            // Scope deletion strictly to this app's own rows in case storage is shared.
                            let sent_ids: Vec<Value> = exported
                                .entries
                                .iter()
                                .filter(|e| e.app == exported.app_name)
                                .filter_map(|e| e.id.clone())
                                .collect();
                            pending_tx.set(PendingTx {
                                app_name: exported.app_name.clone(),
                                total,
                                sent_ids,
                            });

                            let max_chunk_bytes = get_max_chunk_bytes();
                            let (chunks, raw_bytes, b64_bytes) = if exported.entries.is_empty() {
                                (Vec::new(), 0usize, 0usize)
                            } else {
                                let raw_json = match serde_json::to_string(&exported.entries) {
                                    Ok(s) => s,
                                    Err(e) => {
                                        status_msg.set(Some(StatusMessage::SerializeError(e.to_string())));
                                        close_channel(tx_conn_id, "log serialize error");
                                        return;
                                    }
                                };
                                let b64 = match compress_and_encode_b64(&raw_json) {
                                    Ok(s) => s,
                                    Err(e) => {
                                        status_msg.set(Some(StatusMessage::SerializeError(e)));
                                        close_channel(tx_conn_id, "log compress error");
                                        return;
                                    }
                                };
                                let app_name_ref = exported.app_name.as_str();
                                let c = match chunk_b64_payload(&b64, max_chunk_bytes, |seq, data| {
                                    serde_json::to_string(&LogBatchMsg {
                                        kind: "log_batch",
                                        app: app_name_ref,
                                        seq,
                                        data,
                                    })
                                    .map_err(|e| e.to_string())
                                }) {
                                    Ok(v) => v,
                                    Err(e) => {
                                        status_msg.set(Some(StatusMessage::SerializeError(e)));
                                        close_channel(tx_conn_id, "log chunk error");
                                        return;
                                    }
                                };
                                (c, raw_json.len(), b64.len())
                            };
                            let chunk_count = chunks.len();
                            console_call(
                                "log",
                                &format!(
                                    "[webrtc] log burst: rawBytes={} b64Bytes={} chunks={} maxChunkBytes={}",
                                    raw_bytes,
                                    b64_bytes,
                                    chunk_count,
                                    max_chunk_bytes
                                ),
                            );
                            for (idx, payload) in chunks.iter().enumerate() {
                                if read_conn_id() != tx_conn_id {
                                    return;
                                }
                                if let Err(e) = send_webrtc_message(payload).await {
                                    status_msg.set(Some(StatusMessage::SendBatchError(decorate_send_error(e))));
                                    close_channel(tx_conn_id, "log send batch error");
                                    return;
                                }
                                if idx + 1 < chunk_count {
                                    gloo_timers::future::TimeoutFuture::new(10).await;
                                }
                            }

                            if read_conn_id() != tx_conn_id {
                                return;
                            }
                            let probe = generate_probe_id();
                            set_storage_probe(&probe);
                            let done = LogDoneMsg {
                                kind: "log_done",
                                app: &exported.app_name,
                                total,
                                chunks: chunk_count,
                                probe: &probe,
                            };
                            let done_res = match serde_json::to_string(&done) {
                                Ok(s) => send_webrtc_message(&s).await,
                                Err(e) => Err(e.to_string()),
                            };
                            match done_res
                            {
                                Ok(()) => {
                                    mark_tx_done("log");
                                    status_msg.set(Some(StatusMessage::SentWaitingAck {
                                        total,
                                        app: exported.app_name,
                                    }));
                                }
                                Err(e) => {
                                    clear_storage_probe();
                                    status_msg.set(Some(StatusMessage::SendDoneError(decorate_send_error(e))));
                                    close_channel(tx_conn_id, "log send done error");
                                }
                            }
                            if let Some(cb) = on_status {
                                cb.call(read_status());
                            }
                        });
                    } else if next.role == P2pRole::Initiator {
                        rx_log_b64.clear();
                        rx_log_chunks = 0;
                        rx_log_seq_err = false;
                        rx_app.clear();
                        status_msg.set(Some(StatusMessage::WaitingPeerLogs));
                    }
                }

                // Process incoming sync messages; buffer batches in RAM and run a single import pass on *_done.
                if !msgs.is_empty() {
                    let msg_conn_id = active_conn_id;
                    for raw in msgs {
                        let parsed = match serde_json::from_str::<SyncMessage>(&raw) {
                            Ok(m) => m,
                            Err(_) => {
                                status_msg.set(Some(StatusMessage::Received(raw)));
                                continue;
                            }
                        };

                        match parsed {
                            SyncMessage::LogBatch { app, seq, data } => {
                                if !app.is_empty() {
                                    rx_app = app;
                                }
                                if seq != rx_log_chunks
                                    || rx_log_b64.len().saturating_add(data.len()) > MAX_COMPRESSED_B64_BYTES
                                {
                                    rx_log_seq_err = true;
                                } else {
                                    rx_log_b64.push_str(&data);
                                    rx_log_chunks += 1;
                                    status_msg.set(Some(StatusMessage::Importing {
                                        app: rx_app.clone(),
                                        count: rx_log_chunks,
                                    }));
                                }
                            }
                            SyncMessage::LogDone {
                                app,
                                total,
                                chunks,
                                probe,
                            } => {
                                let source_app = if !app.is_empty() { app } else { rx_app.clone() };
                                let shared_storage = !probe.is_empty() && check_storage_probe(&probe);
                                let parsed_entries = finalize_compressed_batch::<LogEntry>(
                                    &rx_log_b64,
                                    rx_log_chunks,
                                    chunks,
                                    rx_log_seq_err,
                                    total,
                                    MAX_DECOMPRESSED_BATCH_BYTES,
                                    "log",
                                );
                                rx_log_b64.clear();
                                rx_log_chunks = 0;
                                rx_log_seq_err = false;
                                let (received, imported, ok) = match parsed_entries {
                                    Err(e) => {
                                        status_msg.set(Some(StatusMessage::ImportError(e)));
                                        (0, 0, false)
                                    }
                                    Ok(entries) => {
                                        let recv = entries.len();
                                        if recv != total {
                                            status_msg.set(Some(StatusMessage::ImportError(format!(
                                                "incomplete log burst: received {} of {}",
                                                recv, total
                                            ))));
                                            (recv, 0, false)
                                        } else {
                                            match import_logs(bridge_name.as_deref(), &entries).await {
                                                Ok(added) => (recv, added, true),
                                                Err(e) => {
                                                    status_msg.set(Some(StatusMessage::ImportError(e)));
                                                    (recv, 0, false)
                                                }
                                            }
                                        }
                                    }
                                };
                                let ack = LogAckMsg {
                                    kind: "log_ack",
                                    imported,
                                    received,
                                    ok,
                                    shared_storage,
                                };
                                if let Ok(payload) = serde_json::to_string(&ack) {
                                    let _ = send_webrtc_message(&payload).await;
                                }
                                last_rx.set(Some(RxStats {
                                    imported,
                                    app_name: source_app.clone(),
                                    is_gundb: false,
                                }));
                                if ok {
                                    status_msg.set(Some(StatusMessage::SyncDone {
                                        imported,
                                        total,
                                        app: source_app,
                                    }));
                                }
                                rx_app.clear();
                                if let Some(cb) = on_status {
                                    cb.call(read_status());
                                }
                                spawn(async move {
                                    wait_for_drain_and_close(msg_conn_id, 300).await;
                                });
                            }
                            SyncMessage::LogAck {
                                imported,
                                received,
                                ok,
                                shared_storage,
                            } => {
                                clear_storage_probe();
                                let tx_info = pending_tx.read().clone();
                                let cleared = should_clear_sent_logs(
                                    &tx_info.app_name,
                                    tx_info.total,
                                    received,
                                    ok,
                                    shared_storage,
                                );
                                if cleared && !tx_info.sent_ids.is_empty() {
                                    let _ = delete_logs_by_ids(
                                        bridge_name.as_deref(),
                                        &tx_info.sent_ids,
                                    )
                                    .await;
                                }
                                last_tx.set(Some(TxStats {
                                    total: tx_info.total,
                                    app_name: tx_info.app_name,
                                    cleared,
                                    is_gundb: false,
                                }));
                                status_msg.set(Some(StatusMessage::AckReceived {
                                    imported,
                                    total: tx_info.total,
                                    cleared,
                                }));
                                close_channel(msg_conn_id, "log ack received");
                            }
                            SyncMessage::GunDbBatch { seq, data } => {
                                if seq != rx_gundb_chunks
                                    || rx_gundb_b64.len().saturating_add(data.len()) > MAX_COMPRESSED_B64_BYTES
                                {
                                    rx_gundb_seq_err = true;
                                } else {
                                    rx_gundb_b64.push_str(&data);
                                    rx_gundb_chunks += 1;
                                    status_msg.set(Some(StatusMessage::GunDbImporting {
                                        count: rx_gundb_chunks,
                                    }));
                                }
                            }
                            SyncMessage::GunDbDone { total, chunks } => {
                                let parsed_nodes = finalize_compressed_batch::<(String, Value)>(
                                    &rx_gundb_b64,
                                    rx_gundb_chunks,
                                    chunks,
                                    rx_gundb_seq_err,
                                    total,
                                    MAX_DECOMPRESSED_BATCH_BYTES,
                                    "gundb",
                                );
                                rx_gundb_b64.clear();
                                rx_gundb_chunks = 0;
                                rx_gundb_seq_err = false;
                                let (imported, ok) = match parsed_nodes {
                                    Err(e) => {
                                        status_msg.set(Some(StatusMessage::ImportError(e)));
                                        (0, false)
                                    }
                                    Ok(nodes) => match import_gun_graph(&nodes).await {
                                        Ok(merged) => (merged, true),
                                        Err(e) => {
                                            status_msg.set(Some(StatusMessage::ImportError(e)));
                                            (0, false)
                                        }
                                    },
                                };
                                gundb_rx_imported.set(imported);
                                let ack = GunDbAckMsg {
                                    kind: "gundb_ack",
                                    imported,
                                    ok,
                                };
                                if let Ok(payload) = serde_json::to_string(&ack) {
                                    let _ = send_webrtc_message(&payload).await;
                                }
                                last_rx.set(Some(RxStats {
                                    imported,
                                    app_name: "gundb".to_string(),
                                    is_gundb: true,
                                }));
                                gundb_rx_done.set(true);
                                if ok {
                                    status_msg.set(Some(StatusMessage::GunDbSyncDone {
                                        imported,
                                        total,
                                    }));
                                }
                                if *gundb_tx_acked.read() {
                                    spawn(async move {
                                        wait_for_drain_and_close(msg_conn_id, 300).await;
                                    });
                                }
                            }
                            SyncMessage::GunDbAck { imported, ok: _ } => {
                                let tx_total = *gundb_tx_total.read();
                                last_tx.set(Some(TxStats {
                                    total: tx_total,
                                    app_name: "gundb".to_string(),
                                    cleared: false,
                                    is_gundb: true,
                                }));
                                gundb_tx_acked.set(true);
                                status_msg.set(Some(StatusMessage::GunDbAckReceived {
                                    imported,
                                    total: tx_total,
                                }));
                                if *gundb_rx_done.read() {
                                    spawn(async move {
                                        wait_for_drain_and_close(msg_conn_id, 300).await;
                                    });
                                }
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
    let active_mode = *sync_mode.read();
    let use_qr_val = *use_qr.read();
    let prefer_mycelium_val = *prefer_mycelium_v6.read();
    let mode_value = match active_mode {
        SyncMode::Log => "log",
        SyncMode::GunDb => "gundb",
    };
    let (badge_label, badge_color, badge_bg) = badge_visuals(current.state, &i18n);
    let wrapper_class = class.unwrap_or_default();
    let tx_display = last_tx.read().as_ref().map(|tx| {
        if tx.is_gundb {
            i18n.p2p_fmt_gundb_tx_stats(tx.total)
        } else {
            let action = if tx.cleared {
                i18n.p2p_action_cleared()
            } else {
                i18n.p2p_action_kept()
            };
            i18n.p2p_fmt_tx_stats(tx.total, &tx.app_name, action)
        }
    });
    let rx_display = last_rx.read().as_ref().map(|rx| {
        if rx.is_gundb {
            i18n.p2p_fmt_gundb_rx_stats(rx.imported)
        } else {
            i18n.p2p_fmt_rx_stats(rx.imported, &rx.app_name)
        }
    });
    let has_sync_stats = tx_display.is_some() || rx_display.is_some();
    let status_text = status_msg.read().as_ref().map(|m| m.format(&i18n));
    let modal_error_text = modal_error.read().as_ref().map(|e| e.format(&i18n));
    let qr_error_text = qr_error.read().as_ref().map(|e| e.format(&i18n));
    let detected_kind = *modal_kind.read();
    let current_qr_step = *qr_step.read();
    let primary_btn_label = if use_qr_val {
        i18n.btn_p2p_qr_handshake()
    } else {
        i18n.btn_p2p_check_request()
    };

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

            // Sync Mode ListBox + QR Handshake CheckBox
            div { style: "display: flex; align-items: center; gap: 10px; flex-wrap: wrap;",
                label { style: "display: flex; align-items: center; gap: 6px; font-size: 0.82em; color: #495057; flex: 1; min-width: 150px;",
                    span { style: "white-space: nowrap; font-weight: bold;", "{i18n.p2p_lbl_sync_mode()}:" }
                    select {
                        style: "flex: 1; padding: 5px 8px; border: 1px solid #ced4da; border-radius: 6px; background: white; font-size: 0.95em; color: #212529;",
                        disabled: is_busy,
                        value: "{mode_value}",
                        onchange: move |evt| {
                            let next = match evt.value().as_str() {
                                "gundb" => SyncMode::GunDb,
                                _ => SyncMode::Log,
                            };
                            sync_mode.set(next);
                        },
                        option { value: "log", "{i18n.p2p_mode_log_sync()}" }
                        option { value: "gundb", "{i18n.p2p_mode_gundb_sync()}" }
                    }
                }
                label { style: "display: flex; align-items: center; gap: 5px; font-size: 0.82em; color: #495057; cursor: pointer; white-space: nowrap;",
                    input {
                        r#type: "checkbox",
                        checked: use_qr_val,
                        disabled: is_busy,
                        onchange: move |evt| {
                            let enabled = evt.checked();
                            use_qr.set(enabled);
                            if enabled {
                                preload_qr_scanner();
                            }
                        }
                    }
                    "{i18n.p2p_chk_use_qr()}"
                }
                label {
                    style: "display: flex; align-items: center; gap: 5px; font-size: 0.82em; color: #495057; cursor: pointer; white-space: nowrap;",
                    title: "{i18n.p2p_chk_ip6_mycelium_title()}",
                    input {
                        r#type: "checkbox",
                        checked: prefer_mycelium_val,
                        disabled: is_busy,
                        onchange: move |evt| {
                            prefer_mycelium_v6.set(evt.checked());
                        }
                    }
                    "{i18n.p2p_chk_ip6_mycelium()}"
                }
            }

            // Single primary action button (Clipboard flow or QR Handshake flow)
            button {
                style: "width: 100%; padding: 11px 14px; background: #0d6efd; color: white; border: none; border-radius: 6px; cursor: pointer; font-size: 0.95em; font-weight: bold;",
                disabled: is_busy,
                onclick: move |_| {
                    if *use_qr.read() {
                        qr_step.set(QrModalStep::Choose);
                        qr_svg.set(String::new());
                        qr_raw.set(String::new());
                        qr_error.set(None);
                        qr_modal_open.set(true);
                        preload_qr_scanner();
                    } else {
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
                    }
                },
                "{primary_btn_label}"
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
                                    let offer_raw = modal_clip_text.read().clone();
                                    let offer = match decode_handshake_payload(&offer_raw) {
                                        Ok(decoded) => decoded,
                                        Err(e) => {
                                            modal_error.set(Some(ModalError::AnswerError(e)));
                                            return;
                                        }
                                    };
                                    let use_mycelium = *prefer_mycelium_v6.read();
                                    // Synchronously invoke ClipboardItem Promise write inside click gesture (iOS Safari fix).
                                    let copy_call = start_and_copy_call(
                                        "acceptOfferAndCopy",
                                        Some(&offer),
                                        use_mycelium,
                                    );
                                    spawn(async move {
                                        busy.set(true);
                                        modal_error.set(None);
                                        modal_copy_fallback.set(String::new());
                                        match copy_call {
                                            Ok(promise) => match await_and_copy_result(promise).await {
                                                Ok((answer, true)) => {
                                                    modal_open.set(false);
                                                    status_msg.set(Some(StatusMessage::AnswerCopied(answer.len())));
                                                }
                                                Ok((answer, false)) => {
                                                    modal_copy_fallback.set(answer);
                                                    modal_error.set(Some(ModalError::ClipboardBlocked(
                                                        "clipboard write blocked".to_string(),
                                                    )));
                                                }
                                                Err(e) => {
                                                    modal_error.set(Some(ModalError::AnswerError(e)));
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
                                    let answer_raw = modal_clip_text.read().clone();
                                    let answer = match decode_handshake_payload(&answer_raw) {
                                        Ok(decoded) => decoded,
                                        Err(e) => {
                                            modal_error.set(Some(ModalError::ConnectError(e)));
                                            return;
                                        }
                                    };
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
                                                let msg = if *sync_mode.read() == SyncMode::GunDb {
                                                    StatusMessage::GunDbAnswerAccepted
                                                } else {
                                                    StatusMessage::AnswerAccepted
                                                };
                                                status_msg.set(Some(msg));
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
                                    let use_mycelium = *prefer_mycelium_v6.read();
                                    // Synchronously invoke ClipboardItem Promise write inside click gesture (iOS Safari fix).
                                    let copy_call =
                                        start_and_copy_call("createOfferAndCopy", None, use_mycelium);
                                    spawn(async move {
                                        busy.set(true);
                                        modal_error.set(None);
                                        modal_copy_fallback.set(String::new());
                                        match copy_call {
                                            Ok(promise) => match await_and_copy_result(promise).await {
                                                Ok((offer, true)) => {
                                                    modal_open.set(false);
                                                    status_msg.set(Some(StatusMessage::OfferCopied(offer.len())));
                                                }
                                                Ok((offer, false)) => {
                                                    modal_copy_fallback.set(offer);
                                                    modal_error.set(Some(ModalError::ClipboardBlocked(
                                                        "clipboard write blocked".to_string(),
                                                    )));
                                                }
                                                Err(e) => {
                                                    modal_error.set(Some(ModalError::OfferError(e)));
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
        // In-foreground QR Code handshake modal (two-device P2P without background freeze)
        if *qr_modal_open.read() {
            div { style: "position: fixed; inset: 0; background: rgba(0,0,0,0.55); display: flex; align-items: center; justify-content: center; z-index: 2550; padding: 16px; box-sizing: border-box;",
                div { style: "background: white; border-radius: 12px; padding: 20px; max-width: 380px; width: 100%; box-shadow: 0 8px 32px rgba(0,0,0,0.3); text-align: center; display: flex; flex-direction: column; gap: 12px; color-scheme: light;",
                    h3 { style: "margin: 0; font-size: 1.05em; color: #333;", "{i18n.p2p_qr_modal_title()}" }

                    if current_qr_step == QrModalStep::OfferQr {
                        p { style: "margin: 0; font-size: 0.84em; color: #495057;",
                            "{i18n.p2p_qr_offer_ready()}"
                        }
                    } else if current_qr_step == QrModalStep::AnswerQr {
                        p { style: "margin: 0; font-size: 0.84em; color: #495057;",
                            "{i18n.p2p_qr_answer_ready()}"
                        }
                    }

                    if !qr_svg.read().is_empty() {
                        div {
                            style: "width: 100%; max-width: 348px; margin: 0 auto; display: flex; justify-content: center; padding: 14px; background: #ffffff; border: 1px solid #dee2e6; border-radius: 10px; box-sizing: border-box; color-scheme: light;",
                            dangerous_inner_html: "{qr_svg}",
                        }
                    } else if !qr_raw.read().is_empty() {
                        textarea {
                            style: "width: 100%; height: 64px; font-family: monospace; font-size: 0.72em; padding: 6px; border: 1px solid #ced4da; border-radius: 4px; box-sizing: border-box;",
                            readonly: true,
                            value: "{qr_raw}",
                        }
                    }

                    if let Some(err) = qr_error_text {
                        p { style: "margin: 0; font-size: 0.78em; color: #dc3545; word-break: break-word;",
                            "{err}"
                        }
                    }

                    div { style: "display: flex; flex-direction: column; gap: 8px;",
                        if current_qr_step == QrModalStep::Choose {
                            button {
                                style: "width: 100%; padding: 11px 16px; background: #0d6efd; color: white; border: none; border-radius: 6px; font-weight: bold; font-size: 0.95em; cursor: pointer;",
                                disabled: is_busy,
                                onclick: move |_| {
                                    let use_mycelium = *prefer_mycelium_v6.read();
                                    spawn(async move {
                                        busy.set(true);
                                        qr_error.set(None);
                                        qr_svg.set(String::new());
                                        qr_raw.set(String::new());
                                        match call_async_string_with_opt("createOffer", None, use_mycelium, true).await {
                                            Ok(offer) => {
                                                let qr_payload = encode_qr_payload(&offer);
                                                match render_qr_svg(&qr_payload) {
                                                    Ok(svg_markup) => qr_svg.set(svg_markup),
                                                    Err(e) => {
                                                        qr_raw.set(offer);
                                                        qr_error.set(Some(ModalError::QrError(e)));
                                                    }
                                                }
                                                qr_step.set(QrModalStep::OfferQr);
                                                status_msg.set(Some(StatusMessage::QrOfferShown));
                                            }
                                            Err(e) => {
                                                qr_error.set(Some(ModalError::OfferError(e)));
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
                                "{i18n.btn_p2p_qr_create_offer()}"
                            }
                            button {
                                style: "width: 100%; padding: 11px 16px; background: #6f42c1; color: white; border: none; border-radius: 6px; font-weight: bold; font-size: 0.95em; cursor: pointer;",
                                disabled: is_busy,
                                onclick: move |_| {
                                    let use_mycelium = *prefer_mycelium_v6.read();
                                    spawn(async move {
                                        busy.set(true);
                                        qr_error.set(None);
                                        qr_svg.set(String::new());
                                        qr_raw.set(String::new());
                                        match scan_qr_code().await {
                                            Ok(scanned) => {
                                                let own_id = read_sender_id();
                                                match decode_handshake_payload(&scanned) {
                                                    Err(e) => {
                                                        qr_error.set(Some(ModalError::ScanError(e)));
                                                    }
                                                    Ok(decoded) => {
                                                        if classify_clipboard(&decoded, &own_id) != ClipboardKind::ForeignOffer {
                                                            qr_error.set(Some(ModalError::ScanError("expected peer Offer QR".to_string())));
                                                        } else {
                                                            match call_async_string_with_opt("acceptOffer", Some(&decoded), use_mycelium, true).await {
                                                                Ok(answer) => {
                                                                    let qr_payload = encode_qr_payload(&answer);
                                                                    match render_qr_svg(&qr_payload) {
                                                                        Ok(svg_markup) => qr_svg.set(svg_markup),
                                                                        Err(e) => {
                                                                            qr_raw.set(answer);
                                                                            qr_error.set(Some(ModalError::QrError(e)));
                                                                        }
                                                                    }
                                                                    qr_step.set(QrModalStep::AnswerQr);
                                                                    status_msg.set(Some(StatusMessage::QrAnswerShown));
                                                                }
                                                                Err(e) => {
                                                                    qr_error.set(Some(ModalError::AnswerError(e)));
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            Err(e) if e == "cancelled" => {
                                                status_msg.set(Some(StatusMessage::QrCancelled));
                                            }
                                            Err(e) => {
                                                qr_error.set(Some(ModalError::ScanError(e)));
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
                                "{i18n.btn_p2p_qr_scan_offer()}"
                            }
                        }

                        if current_qr_step == QrModalStep::OfferQr {
                            button {
                                style: "width: 100%; padding: 11px 16px; background: #198754; color: white; border: none; border-radius: 6px; font-weight: bold; font-size: 0.95em; cursor: pointer;",
                                disabled: is_busy,
                                onclick: move |_| {
                                    spawn(async move {
                                        busy.set(true);
                                        qr_error.set(None);
                                        match scan_qr_code().await {
                                            Ok(scanned) => {
                                                let own_id = read_sender_id();
                                                match decode_handshake_payload(&scanned) {
                                                    Err(e) => {
                                                        qr_error.set(Some(ModalError::ScanError(e)));
                                                    }
                                                    Ok(decoded) => {
                                                        if classify_clipboard(&decoded, &own_id) != ClipboardKind::ForeignAnswer {
                                                            qr_error.set(Some(ModalError::ScanError("expected peer Answer QR".to_string())));
                                                        } else {
                                                            match call_accept_answer(&decoded).await {
                                                                Ok(()) => {
                                                                    qr_modal_open.set(false);
                                                                    let msg = if *sync_mode.read() == SyncMode::GunDb {
                                                                        StatusMessage::GunDbAnswerAccepted
                                                                    } else {
                                                                        StatusMessage::AnswerAccepted
                                                                    };
                                                                    status_msg.set(Some(msg));
                                                                }
                                                                Err(e) => {
                                                                    qr_error.set(Some(ModalError::ConnectError(e)));
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            Err(e) if e == "cancelled" => {
                                                status_msg.set(Some(StatusMessage::QrCancelled));
                                            }
                                            Err(e) => {
                                                qr_error.set(Some(ModalError::ScanError(e)));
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
                                "{i18n.btn_p2p_qr_scan_answer()}"
                            }
                        }

                        button {
                            style: "width: 100%; padding: 10px 16px; background: #6c757d; color: white; border: none; border-radius: 6px; font-weight: bold; font-size: 0.9em; cursor: pointer;",
                            disabled: is_busy,
                            onclick: move |_| {
                                qr_modal_open.set(false);
                                qr_error.set(None);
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
        assert!(StatusMessage::GunDbSyncDone { imported: 2, total: 4 }
            .format(&en)
            .contains("GunDB"));
        assert!(StatusMessage::GunDbAckReceived { imported: 2, total: 4 }
            .format(&hu)
            .contains("GunDB"));
    }

    #[test]
    fn render_qr_svg_produces_valid_svg_and_handles_oversize() {
        let sample = r#"ZSOZSO_RTC:{"type":"offer","senderId":"abc-123","sdp":"v=0\r\no=- 1 1 IN IP4 127.0.0.1"}"#;
        let svg = render_qr_svg(sample).expect("valid offer should encode as SVG QR");
        assert!(svg.contains("<svg") && svg.contains("</svg>"));
        assert_eq!(
            svg.matches("shape-rendering=").count(),
            1,
            "SVG must not contain duplicate shape-rendering attributes: {}",
            svg
        );
        assert!(svg.contains("max-width: 320px"));
        let oversize = "x".repeat(4000);
        assert!(render_qr_svg(&oversize).is_err());
    }

    fn realistic_sdp_offer() -> String {
        let sdp = concat!(
            "v=0\r\n",
            "o=- 4611731400430051336 2 IN IP4 127.0.0.1\r\n",
            "s=-\r\n",
            "t=0 0\r\n",
            "a=group:BUNDLE 0\r\n",
            "a=extmap-allow-mixed\r\n",
            "a=msid-semantic: WMS\r\n",
            "m=application 56789 UDP/DTLS/SCTP webrtc-datachannel\r\n",
            "c=IN IP4 192.168.1.42\r\n",
            "a=candidate:2837465190 1 udp 2122260223 192.168.1.42 56789 typ host generation 0 network-id 1 network-cost 10\r\n",
            "a=candidate:1928374650 1 udp 2122194687 fd00::abcd:1234:5678:90ef 56790 typ host generation 0 network-id 2 network-cost 10\r\n",
            "a=candidate:3847561920 1 udp 2122129151 412:ab34:cd56:ef78:1234:5678:9abc:def0 56791 typ host generation 0 network-id 3 network-cost 50\r\n",
            "a=candidate:1122334455 1 tcp 1518280447 192.168.1.42 9 typ host tcptype active generation 0 network-id 1 network-cost 10\r\n",
            "a=candidate:2233445566 1 tcp 1518214911 fd00::abcd:1234:5678:90ef 9 typ host tcptype active generation 0 network-id 2 network-cost 10\r\n",
            "a=candidate:3344556677 1 udp 2122063615 a1b2c3d4-e5f6-4789-a012-3456789abcde.local 56792 typ host generation 0 network-id 1 network-cost 10\r\n",
            "a=candidate:4455667788 1 udp 2121998079 10.0.0.15 56793 typ host generation 0 network-id 4 network-cost 50\r\n",
            "a=ice-ufrag:AbCdEfGhIjKl\r\n",
            "a=ice-pwd:0123456789abcdefghijklmnopqrstuvwxyzABCD\r\n",
            "a=ice-options:trickle\r\n",
            "a=fingerprint:sha-256 12:34:56:78:9A:BC:DE:F0:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:13:57:9B:DF:24:68:AC:E0\r\n",
            "a=setup:actpass\r\n",
            "a=mid:0\r\n",
            "a=sctp-port:5000\r\n",
            "a=max-message-size:262144\r\n",
            "a=candidate:5566778899 1 tcp 1518149375 412:ab34:cd56:ef78:1234:5678:9abc:def0 9 typ host tcptype active generation 0 network-id 3 network-cost 50\r\n",
            "a=candidate:6677889900 1 tcp 1518083839 a1b2c3d4-e5f6-4789-a012-3456789abcde.local 9 typ host tcptype active generation 0 network-id 1 network-cost 10\r\n",
        );
        format!(
            "ZSOZSO_RTC:{}",
            serde_json::json!({
                "type": "offer",
                "senderId": "550e8400-e29b-41d4-a716-446655440000",
                "sdp": sdp
            })
        )
    }

    #[test]
    fn qr_payload_compression_roundtrip_and_version_reduction() {
        let raw = realistic_sdp_offer();
        assert!(raw.len() >= 1500 && raw.len() <= 2200, "unexpected sample len: {}", raw.len());

        let compressed = encode_qr_payload(&raw);
        assert!(compressed.starts_with(COMPRESSED_SIGNAL_PREFIX));
        assert!(compressed.len() < raw.len());
        // Idempotent when JS already compressed the signal payload.
        assert_eq!(encode_qr_payload(&compressed), compressed);

        let decoded = decode_handshake_payload(&compressed).expect("should inflate cleanly");
        assert_eq!(decoded, raw);
        assert_eq!(
            classify_clipboard(&compressed, "other-peer"),
            ClipboardKind::ForeignOffer
        );

        let raw_qr = QrCode::with_error_correction_level(raw.as_bytes(), EcLevel::L).unwrap();
        let cmp_qr = QrCode::with_error_correction_level(compressed.as_bytes(), EcLevel::L).unwrap();
        let raw_modules = raw_qr.width();
        let cmp_modules = cmp_qr.width();
        println!(
            "QR comparison: raw={}B ({:?}, {}x{}) -> compressed={}B ({:?}, {}x{})",
            raw.len(),
            raw_qr.version(),
            raw_modules,
            raw_modules,
            compressed.len(),
            cmp_qr.version(),
            cmp_modules,
            cmp_modules
        );
        assert!(cmp_modules < raw_modules);
    }

    #[test]
    fn qr_payload_falls_back_when_compression_does_not_shrink() {
        let tiny = r#"ZSOZSO_RTC:{"type":"offer","senderId":"a","sdp":"v=0"}"#;
        let encoded = encode_qr_payload(tiny);
        assert_eq!(encoded, tiny);
        assert_eq!(decode_handshake_payload(&encoded).unwrap(), tiny);
    }

    #[test]
    fn decode_handshake_payload_accepts_legacy_uncompressed_and_rejects_bad_compressed() {
        let legacy = r#"ZSOZSO_RTC:{"type":"answer","senderId":"peer","sdp":"v=0"}"#;
        assert_eq!(decode_handshake_payload(legacy).unwrap(), legacy);
        assert_eq!(
            classify_clipboard(legacy, "me"),
            ClipboardKind::ForeignAnswer
        );

        // Invalid base64
        assert!(decode_handshake_payload("ZSOZSO_RTCZ:!!!not-base64!!!").is_err());

        // Valid base64, invalid deflate stream
        let bad_deflate = format!("{}{}", COMPRESSED_SIGNAL_PREFIX, URL_SAFE_NO_PAD.encode(b"not deflate"));
        assert!(decode_handshake_payload(&bad_deflate).is_err());

        // Valid deflate, missing ZSOZSO_RTC: prefix
        let mut enc = DeflateEncoder::new(Vec::new(), Compression::best());
        enc.write_all(b"HELLO:world").unwrap();
        let wrong_prefix = format!("{}{}", COMPRESSED_SIGNAL_PREFIX, URL_SAFE_NO_PAD.encode(enc.finish().unwrap()));
        assert!(decode_handshake_payload(&wrong_prefix).is_err());

        // Valid deflate exceeding 64 KB cap
        let mut big_enc = DeflateEncoder::new(Vec::new(), Compression::best());
        big_enc.write_all(SIGNAL_PREFIX.as_bytes()).unwrap();
        big_enc.write_all(&vec![b'A'; MAX_DECOMPRESSED_SIGNAL_BYTES + 10]).unwrap();
        let too_big = format!("{}{}", COMPRESSED_SIGNAL_PREFIX, URL_SAFE_NO_PAD.encode(big_enc.finish().unwrap()));
        assert!(decode_handshake_payload(&too_big).is_err());
    }

    #[test]
    fn gundb_sync_messages_roundtrip_serde() {
        let batch_json = serde_json::to_string(&SyncMessage::GunDbBatch {
            seq: 0,
            data: "abc123_-XYZ".to_string(),
        })
        .unwrap();
        let parsed: SyncMessage = serde_json::from_str(&batch_json).unwrap();
        match parsed {
            SyncMessage::GunDbBatch { seq, data } => {
                assert_eq!(seq, 0);
                assert_eq!(data, "abc123_-XYZ");
            }
            _ => panic!("expected GunDbBatch"),
        }

        let done_json =
            serde_json::to_string(&SyncMessage::GunDbDone { total: 5, chunks: 2 }).unwrap();
        assert!(matches!(
            serde_json::from_str::<SyncMessage>(&done_json).unwrap(),
            SyncMessage::GunDbDone { total: 5, chunks: 2 }
        ));

        let ack_json = serde_json::to_string(&SyncMessage::GunDbAck { imported: 3, ok: true }).unwrap();
        assert!(matches!(
            serde_json::from_str::<SyncMessage>(&ack_json).unwrap(),
            SyncMessage::GunDbAck { imported: 3, ok: true }
        ));

        // Backward compat on ack messages: omitted `ok` defaults to true.
        let legacy_gundb_ack = r#"{"kind":"gundb_ack","imported":2}"#;
        assert!(matches!(
            serde_json::from_str::<SyncMessage>(legacy_gundb_ack).unwrap(),
            SyncMessage::GunDbAck { imported: 2, ok: true }
        ));
        let legacy_log_ack = r#"{"kind":"log_ack","imported":4}"#;
        assert!(matches!(
            serde_json::from_str::<SyncMessage>(legacy_log_ack).unwrap(),
            SyncMessage::LogAck { imported: 4, received: None, ok: true, shared_storage: false }
        ));
        let failed_log_ack = r#"{"kind":"log_ack","imported":0,"received":10,"ok":false,"shared_storage":false}"#;
        assert!(matches!(
            serde_json::from_str::<SyncMessage>(failed_log_ack).unwrap(),
            SyncMessage::LogAck { imported: 0, received: Some(10), ok: false, shared_storage: false }
        ));
        let log_done_no_probe = r#"{"kind":"log_done","app":"gun-connect","total":7,"chunks":1}"#;
        assert!(matches!(
            serde_json::from_str::<SyncMessage>(log_done_no_probe).unwrap(),
            SyncMessage::LogDone { ref app, total: 7, chunks: 1, ref probe } if app == "gun-connect" && probe.is_empty()
        ));
        let full_log_ack = r#"{"kind":"log_ack","imported":0,"received":10,"ok":true,"shared_storage":true}"#;
        assert!(matches!(
            serde_json::from_str::<SyncMessage>(full_log_ack).unwrap(),
            SyncMessage::LogAck { imported: 0, received: Some(10), ok: true, shared_storage: true }
        ));
    }

    #[test]
    fn should_clear_sent_logs_enforces_ack_safety_gate() {
        // admin never clears
        assert!(!should_clear_sent_logs("admin", 10, Some(10), true, false));
        // non-admin clears only when ok, NOT shared storage, and received == total
        assert!(should_clear_sent_logs("gun-connect", 10, Some(10), true, false));
        assert!(should_clear_sent_logs("proof-of-zsozso", 0, Some(0), true, false));
        // Android shared IndexedDB: never delete even if ok=true and imported=0 or 10
        assert!(!should_clear_sent_logs("gun-connect", 10, Some(10), true, true));
        // Failed / aborted / partial bursts: never delete
        assert!(!should_clear_sent_logs("gun-connect", 10, Some(10), false, false));
        assert!(!should_clear_sent_logs("gun-connect", 10, Some(9), true, false));
        // Legacy peer omitting `received`: never delete
        assert!(!should_clear_sent_logs("gun-connect", 10, None, true, false));
    }

    #[test]
    fn compressed_log_batch_roundtrip_and_oversized_entry_preserved_intact() {
        let mut entries: Vec<LogEntry> = (0..40)
            .map(|i| LogEntry {
                id: Some(serde_json::json!(i)),
                app: "gun-connect".to_string(),
                level: "LOG".to_string(),
                line: format!("line {} — árvíztűrő tükörfúrógép \"quoted\" \\path {}", i, "x".repeat(300)),
                time: 1_700_000_000_000.0 + i as f64,
            })
            .collect();
        let giant_line = "é".repeat(25_000);
        entries.push(LogEntry {
            id: Some(serde_json::json!(99)),
            app: "gun-connect".to_string(),
            level: "ERR".to_string(),
            line: giant_line.clone(),
            time: 1_700_000_000_099.0,
        });

        let raw_json = serde_json::to_string(&entries).unwrap();
        let b64 = compress_and_encode_b64(&raw_json).unwrap();
        assert!(b64.len() < raw_json.len(), "expected compressed b64 ({}) < raw ({})", b64.len(), raw_json.len());

        let max_bytes = 256;
        let chunks = chunk_b64_payload(&b64, max_bytes, |seq, data| {
            serde_json::to_string(&LogBatchMsg {
                kind: "log_batch",
                app: "gun-connect",
                seq,
                data,
            })
            .map_err(|e| e.to_string())
        })
        .unwrap();
        assert!(chunks.len() > 1);

        let mut rx_b64 = String::new();
        let mut rx_chunks = 0usize;
        for c in &chunks {
            assert!(c.len() <= max_bytes, "chunk exceeded {}B: {}B", max_bytes, c.len());
            match serde_json::from_str::<SyncMessage>(c).unwrap() {
                SyncMessage::LogBatch { app, seq, data } => {
                    assert_eq!(app, "gun-connect");
                    assert_eq!(seq, rx_chunks);
                    rx_b64.push_str(&data);
                    rx_chunks += 1;
                }
                _ => panic!("expected LogBatch"),
            }
        }

        let decoded: Vec<LogEntry> = finalize_compressed_batch(
            &rx_b64,
            rx_chunks,
            chunks.len(),
            false,
            entries.len(),
            MAX_DECOMPRESSED_BATCH_BYTES,
            "log",
        )
        .unwrap();
        assert_eq!(decoded.len(), entries.len());
        assert_eq!(decoded.last().unwrap().line, giant_line);
        assert_eq!(decoded[0].line, entries[0].line);
    }

    #[test]
    fn compressed_gundb_batch_roundtrip_and_oversized_node_intact() {
        let mut entries: Vec<(String, Value)> = (0..10)
            .map(|i| {
                (
                    format!("node/{}", i),
                    serde_json::json!({ "val": "a".repeat(200) }),
                )
            })
            .collect();
        // High-entropy payload ensures multi-chunk splitting even after deflate-raw.
        let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
        let big_blob: String = (0..1_200)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_"
                    [(x & 63) as usize] as char
            })
            .collect();
        entries.push((
            "node/big".to_string(),
            serde_json::json!({ "blob": big_blob }),
        ));

        let raw_json = serde_json::to_string(&entries).unwrap();
        let b64 = compress_and_encode_b64(&raw_json).unwrap();
        let max_bytes = 300;
        let chunks = chunk_b64_payload(&b64, max_bytes, |seq, data| {
            serde_json::to_string(&GunDbBatchMsg {
                kind: "gundb_batch",
                seq,
                data,
            })
            .map_err(|e| e.to_string())
        })
        .unwrap();
        assert!(chunks.len() > 1);

        let mut rx_b64 = String::new();
        let mut rx_chunks = 0usize;
        for c in &chunks {
            assert!(c.len() <= max_bytes, "chunk exceeded {}B: {}B", max_bytes, c.len());
            match serde_json::from_str::<SyncMessage>(c).unwrap() {
                SyncMessage::GunDbBatch { seq, data } => {
                    assert_eq!(seq, rx_chunks);
                    rx_b64.push_str(&data);
                    rx_chunks += 1;
                }
                _ => panic!("expected GunDbBatch"),
            }
        }

        let decoded: Vec<(String, Value)> = finalize_compressed_batch(
            &rx_b64,
            rx_chunks,
            chunks.len(),
            false,
            entries.len(),
            MAX_DECOMPRESSED_BATCH_BYTES,
            "gundb",
        )
        .unwrap();
        assert_eq!(decoded.len(), entries.len());
        assert_eq!(decoded.last().unwrap().0, "node/big");
        assert_eq!(decoded.last().unwrap().1["blob"].as_str().unwrap(), big_blob);
    }

    #[test]
    fn compressed_batch_handles_empty_mismatches_corrupt_and_size_cap() {
        // Empty burst (total=0, chunks=0) skips decompression
        let empty_chunks = chunk_b64_payload("", 1024, |seq, data| {
            serde_json::to_string(&GunDbBatchMsg { kind: "gundb_batch", seq, data })
                .map_err(|e| e.to_string())
        })
        .unwrap();
        assert!(empty_chunks.is_empty());
        let empty_decoded: Vec<LogEntry> =
            finalize_compressed_batch("", 0, 0, false, 0, MAX_DECOMPRESSED_BATCH_BYTES, "log")
                .unwrap();
        assert!(empty_decoded.is_empty());

        // Sequence mismatch / cap flag
        assert!(
            finalize_compressed_batch::<LogEntry>("abc", 1, 1, true, 1, MAX_DECOMPRESSED_BATCH_BYTES, "log")
                .err()
                .unwrap()
                .contains("sequence mismatch")
        );
        // Chunk count mismatch
        assert!(
            finalize_compressed_batch::<LogEntry>("abc", 1, 2, false, 1, MAX_DECOMPRESSED_BATCH_BYTES, "log")
                .err()
                .unwrap()
                .contains("received 1 of 2 chunks")
        );
        // Corrupt base64url / corrupt deflate
        assert!(decode_and_decompress_b64("!!!not-b64!!!", MAX_DECOMPRESSED_BATCH_BYTES).is_err());
        let bad_deflate = URL_SAFE_NO_PAD.encode(b"not a deflate stream");
        assert!(decode_and_decompress_b64(&bad_deflate, MAX_DECOMPRESSED_BATCH_BYTES).is_err());

        // Max decompressed size cap enforcement
        let big = "Z".repeat(2048);
        let big_b64 = compress_and_encode_b64(&big).unwrap();
        assert!(
            decode_and_decompress_b64(&big_b64, 1024)
                .unwrap_err()
                .contains("exceeds 1024B limit")
        );
        assert_eq!(decode_and_decompress_b64(&big_b64, 2048).unwrap(), big);
    }

    #[test]
    fn z1_roundtrip_realistic_offer_passthrough_and_qr_classification() {
        let raw = realistic_sdp_offer();
        let json = raw.strip_prefix(SIGNAL_PREFIX).unwrap();
        let parsed: RtcSignalPayload = serde_json::from_str(json).unwrap();
        let z1 = encode_z1(&parsed.kind, &parsed.sender_id, &parsed.sdp)
            .expect("realistic offer should encode as Z1");
        assert!(z1.starts_with(COMPACT_SIGNAL_PREFIX));
        // encode_qr_payload must pass Z1: through verbatim (no RTCZ wrapping).
        assert_eq!(encode_qr_payload(&z1), z1);

        let rtcz = encode_qr_payload(&raw);
        assert!(
            z1.len() < rtcz.len(),
            "expected Z1 ({}) < RTCZ ({})",
            z1.len(),
            rtcz.len()
        );
        // Foreign vs Own classification works directly on Z1:
        assert_eq!(
            classify_clipboard(&z1, "00000000-0000-4000-8000-000000000001"),
            ClipboardKind::ForeignOffer
        );
        assert_eq!(
            classify_clipboard(&z1, &parsed.sender_id),
            ClipboardKind::OwnOffer
        );

        let decoded_str = decode_handshake_payload(&z1).expect("Z1 should decode");
        let decoded_json = decoded_str.strip_prefix(SIGNAL_PREFIX).unwrap();
        let decoded: RtcSignalPayload = serde_json::from_str(decoded_json).unwrap();
        assert_eq!(decoded.kind, "offer");
        assert_eq!(decoded.sender_id, parsed.sender_id);
        assert!(decoded.sdp.ends_with("\r\n"));
        assert!(!decoded.sdp.replace("\r\n", "").contains('\n'));
        assert!(decoded.sdp.contains("c=IN IP4 0.0.0.0\r\n"));
        assert!(decoded.sdp.contains("a=setup:actpass\r\n"));
        assert!(decoded.sdp.contains("a=mid:0\r\n"));
        assert!(decoded.sdp.contains("a=sctp-port:5000\r\n"));
        assert!(decoded.sdp.contains("a=max-message-size:262144\r\n"));
        assert!(decoded.sdp.contains("412:ab34:cd56:ef78:1234:5678:9abc:def0 56791 typ host"));
        assert!(decoded.sdp.contains("a1b2c3d4-e5f6-4789-a012-3456789abcde.local 56792 typ host"));
        assert!(decoded.sdp.contains("tcptype active"));

        // Re-encoding decoded SDP yields the exact same Z1 string (canonical).
        let z1_again = encode_z1(&decoded.kind, &decoded.sender_id, &decoded.sdp).unwrap();
        assert_eq!(z1_again, z1);
    }

    #[test]
    fn z1_supports_custom_ext_fields_srflx_tcp_passive_and_ipv6_only_c_line() {
        let sender = "12345678-1234-4234-8234-123456789abc";
        let fp = "AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:10:20:30:40:50:60:70:80:90:A0:B0:C0:D0:E0:F0:01";
        let answer_sdp = format!(
            concat!(
                "v=0\r\n",
                "o=- 987654321012345 2 IN IP4 127.0.0.1\r\n",
                "s=-\r\n",
                "t=0 0\r\n",
                "a=group:BUNDLE data\r\n",
                "m=application 50123 UDP/DTLS/SCTP webrtc-datachannel\r\n",
                "c=IN IP4 192.0.2.1\r\n",
                "a=ice-ufrag:UvWx\r\n",
                "a=ice-pwd:abcdefghijklmnopqrstuvWX\r\n",
                "a=fingerprint:sha-256 {fp}\r\n",
                "a=setup:passive\r\n",
                "a=mid:data\r\n",
                "a=sctp-port:5005\r\n",
                "a=max-message-size:65536\r\n",
                "a=candidate:fndA 1 udp 1686052607 198.51.100.7 41234 typ srflx raddr 192.168.1.5 rport 54321 generation 0\r\n",
                "a=candidate:2001 1 tcp 1518280447 192.168.1.5 9 typ host tcptype passive generation 0\r\n",
            ),
            fp = fp
        );
        let z1 = encode_z1("answer", sender, &answer_sdp).expect("custom answer should encode");
        assert_eq!(classify_clipboard(&z1, "other"), ClipboardKind::ForeignAnswer);
        let decoded: RtcSignalPayload = serde_json::from_str(
            decode_handshake_payload(&z1)
                .unwrap()
                .strip_prefix(SIGNAL_PREFIX)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(decoded.kind, "answer");
        assert!(decoded.sdp.contains("o=- 987654321012345 2 IN IP4 127.0.0.1\r\n"));
        assert!(decoded.sdp.contains("a=group:BUNDLE data\r\n"));
        assert!(decoded.sdp.contains("m=application 50123 UDP/DTLS/SCTP webrtc-datachannel\r\n"));
        assert!(!decoded.sdp.contains("a=ice-options:trickle"));
        assert!(decoded.sdp.contains("a=setup:passive\r\n"));
        assert!(decoded.sdp.contains("a=mid:data\r\n"));
        assert!(decoded.sdp.contains("a=sctp-port:5005\r\n"));
        assert!(decoded.sdp.contains("a=max-message-size:65536\r\n"));
        assert!(decoded.sdp.contains("raddr 192.168.1.5 rport 54321"));
        assert!(decoded.sdp.contains("tcptype passive"));

        // IPv6-only candidate list must emit c=IN IP6 ::
        let v6_only_sdp = format!(
            concat!(
                "v=0\r\n",
                "o=- 0 2 IN IP4 127.0.0.1\r\n",
                "s=-\r\n",
                "t=0 0\r\n",
                "a=group:BUNDLE 0\r\n",
                "m=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\n",
                "c=IN IP6 ::\r\n",
                "a=ice-ufrag:Ab12\r\n",
                "a=ice-pwd:0123456789abcdefghijkl\r\n",
                "a=ice-options:trickle\r\n",
                "a=fingerprint:sha-256 {fp}\r\n",
                "a=setup:active\r\n",
                "a=mid:0\r\n",
                "a=sctp-port:5000\r\n",
                "a=max-message-size:262144\r\n",
                "a=candidate:42 1 udp 2122194687 400:abcd::1 51000 typ host generation 0\r\n",
            ),
            fp = fp
        );
        let z1_v6 = encode_z1("answer", sender, &v6_only_sdp).expect("IPv6-only answer");
        let dec_v6: RtcSignalPayload = serde_json::from_str(
            decode_handshake_payload(&z1_v6)
                .unwrap()
                .strip_prefix(SIGNAL_PREFIX)
                .unwrap(),
        )
        .unwrap();
        assert!(dec_v6.sdp.contains("c=IN IP6 ::\r\n"));
        assert!(dec_v6.sdp.contains("400:abcd::1 51000 typ host"));
        assert!(dec_v6.sdp.ends_with("\r\n"));
    }

    #[test]
    fn z1_enforces_setup_roles_rejects_corrupt_inputs_and_falls_back() {
        let sender = "550e8400-e29b-41d4-a716-446655440000";
        let fp = "12:34:56:78:9A:BC:DE:F0:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:13:57:9B:DF:24:68:AC:E0";
        let base_sdp = |setup: &str, ufrag: &str, pwd: &str, extra: &str| {
            format!(
                "v=0\r\no=- 0 2 IN IP4 127.0.0.1\r\ns=-\r\nt=0 0\r\na=group:BUNDLE 0\r\nm=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\na=ice-ufrag:{ufrag}\r\na=ice-pwd:{pwd}\r\na=ice-options:trickle\r\na=fingerprint:sha-256 {fp}\r\na=setup:{setup}\r\na=mid:0\r\na=sctp-port:5000\r\na=max-message-size:262144\r\n{extra}"
            )
        };

        // Role enforcement on encode
        assert!(encode_z1("offer", sender, &base_sdp("active", "abcd", "0123456789abcdefghijkl", "")).is_none());
        assert!(encode_z1("answer", sender, &base_sdp("actpass", "abcd", "0123456789abcdefghijkl", "")).is_none());
        // Short ufrag/pwd & oversized pwd
        assert!(encode_z1("offer", sender, &base_sdp("actpass", "abc", "0123456789abcdefghijkl", "")).is_none());
        assert!(encode_z1("offer", sender, &base_sdp("actpass", "abcd", "shortpwd", "")).is_none());
        assert!(encode_z1("offer", sender, &base_sdp("actpass", "abcd", &"a".repeat(256), "")).is_none());
        // Non-UUID senderId, legacy sctpmap, multiple m= sections
        assert!(encode_z1("offer", "not-a-uuid", &base_sdp("actpass", "abcd", "0123456789abcdefghijkl", "")).is_none());
        assert!(encode_z1("offer", sender, &base_sdp("actpass", "abcd", "0123456789abcdefghijkl", "a=sctpmap:5000 webrtc-datachannel\r\n")).is_none());
        assert!(encode_z1("offer", sender, &base_sdp("actpass", "abcd", "0123456789abcdefghijkl", "m=audio 9 UDP/TLS/RTP/SAVPF 111\r\n")).is_none());
        // Non-sha-256 fingerprint
        let sha1_sdp = base_sdp("actpass", "abcd", "0123456789abcdefghijkl", "").replace("sha-256", "sha-1");
        assert!(encode_z1("offer", sender, &sha1_sdp).is_none());

        // Corrupt/truncated/trailing/role-flipped Z1 strings on decode
        let valid_z1 = encode_z1("offer", sender, &base_sdp("actpass", "abcd", "0123456789abcdefghijkl", "")).unwrap();
        let valid_b64 = valid_z1.strip_prefix(COMPACT_SIGNAL_PREFIX).unwrap();
        assert!(decode_handshake_payload("Z1:!!!bad!!!").is_err());
        assert!(decode_handshake_payload(&format!("Z1:{}", &valid_b64[..valid_b64.len() - 4])).is_err());

        let mut raw_bytes = URL_SAFE_NO_PAD.decode(valid_b64.as_bytes()).unwrap();
        // Trailing byte
        let mut with_extra = raw_bytes.clone();
        with_extra.push(0);
        let extra_err = decode_handshake_payload(&format!("Z1:{}", URL_SAFE_NO_PAD.encode(&with_extra))).unwrap_err();
        assert!(extra_err.contains("trailing_bytes"));
        // Wrong version
        let mut bad_ver = raw_bytes.clone();
        bad_ver[0] = (bad_ver[0] & !0x03) | 0x02;
        assert!(decode_handshake_payload(&format!("Z1:{}", URL_SAFE_NO_PAD.encode(&bad_ver))).unwrap_err().contains("bad_version"));
        // Answer with actpass
        raw_bytes[0] = (raw_bytes[0] & !0x1c) | 0x04; // isAnswer=1, setup=0 (actpass)
        assert!(decode_handshake_payload(&format!("Z1:{}", URL_SAFE_NO_PAD.encode(&raw_bytes))).unwrap_err().contains("answer_forbids_actpass"));
    }

    #[test]
    fn z1_matches_js_webrtc_bridge_vector_byte_for_byte() {
        // Exact Z1 string emitted by zsozso-common/js/webrtc_bridge.js createOffer({ compactZ1: true })
        // for realistic_sdp_offer().
        let js_vec = "Z1:IVUOhADim0HUpxZEZlVEAAASNFZ4mrze8BEiM0RVZneImaq7zN3u_wATV5vfJGis4A4TNDYxMTczMTQwMDQzMDA1MTMzNt3VDEFiQ2RFZkdoSWpLbCgwMTIzNDU2Nzg5YWJjZGVmZ2hpamtsbW5vcHFyc3R1dnd4eXpBQkNECQCAqSBIZn5_Hv_AqAEq3dUBgHLwqXp-fh7__QAAAAAAAACrzRI0VniQ793WAYDlVSLAfn0e_wQSqzTNVu94EjRWeJq83vDd1wSAQuV291p_Hv_AqAEqAAkFgIUfrL5afh7__QAAAAAAAACrzRI0VniQ7wAJAoDHWeKFfnwe_6Gyw9Tl9keJoBI0VniavN7d2AAKNDQ1NTY2Nzc4OH57Hv8KAAAP3dkFCjU1NjY3Nzg4OTlafR7_BBKrNM1W73gSNFZ4mrze8AAJBgo2Njc3ODg5OTAwWnwe_6Gyw9Tl9keJoBI0VniavN4ACQ";

        let raw = realistic_sdp_offer();
        let parsed: RtcSignalPayload =
            serde_json::from_str(raw.strip_prefix(SIGNAL_PREFIX).unwrap()).unwrap();
        let rust_z1 = encode_z1(&parsed.kind, &parsed.sender_id, &parsed.sdp).unwrap();
        assert_eq!(rust_z1, js_vec, "Rust and JS Z1 encoders must match byte-for-byte");

        let decoded: RtcSignalPayload = serde_json::from_str(
            decode_handshake_payload(js_vec)
                .unwrap()
                .strip_prefix(SIGNAL_PREFIX)
                .unwrap(),
        )
        .unwrap();
        let reencoded = encode_z1(&decoded.kind, &decoded.sender_id, &decoded.sdp).unwrap();
        assert_eq!(reencoded, js_vec);

        let qr_z1 = QrCode::with_error_correction_level(js_vec.as_bytes(), EcLevel::L).unwrap();
        let qr_rtcz = QrCode::with_error_correction_level(
            encode_qr_payload(&raw).as_bytes(),
            EcLevel::L,
        )
        .unwrap();
        assert!(qr_z1.width() < qr_rtcz.width());
        println!(
            "Z1 9-cand QR: Z1={}B ({:?}, {}x{}) vs RTCZ={}B ({:?}, {}x{})",
            js_vec.len(),
            qr_z1.version(),
            qr_z1.width(),
            qr_z1.width(),
            encode_qr_payload(&raw).len(),
            qr_rtcz.version(),
            qr_rtcz.width(),
            qr_rtcz.width()
        );
    }
}
