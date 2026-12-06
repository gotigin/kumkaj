//! Local SMS Gateway (shop SIM on Wi-Fi) — queue first.
//!
//! Pairing stores the phone's base URL and app token in `sms_gateway.json`
//! beside the open shop's books (one file per shop; not inside the SQLite
//! backup). The counter never waits on discover, pair, or send: a missing
//! gateway leaves `notify_outbox` rows `queued`.
//!
//! See `docs/SMS_MESSAGING.md` and Wadhu `docs/LOCAL_SMS.md`.

use crate::notify::NotifyOutboxRow;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use wadhu_sms_client::{AcceptRequest, Client, ClientError};

/// Label sent to SMS Gateway → Allow a new app.
pub const APP_LABEL: &str = "Moklanjo";

/// Sidecar beside `<shop>.sqlite3`. Mode `0600` on Unix. Never copied by
/// `VACUUM INTO` backups.
pub const PAIR_FILE: &str = "sms_gateway.json";

const WAKE_SLICE: Duration = Duration::from_secs(1);
const WAKE_SLICES: u32 = 8;

/// Saved Allow-pair for this shop.
#[derive(Clone, PartialEq, Eq)]
pub struct GatewayPair {
    pub base_url: String,
    pub token: String,
}

/// What Settings may show. The token stays in the sidecar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmsGatewayView {
    pub paired: bool,
    pub base_url: String,
}

#[derive(Serialize, Deserialize)]
struct PairFile {
    base_url: String,
    token: String,
}

/// One gateway message, after accept or a status poll.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GatewayMessage {
    pub id: String,
    pub status: String,
    pub error: Option<String>,
}

/// Why a send or poll did not settle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SmsSendError {
    /// Wi-Fi / gateway down / auth. The row stays queued (or in its last
    /// handed-off status) and is tried again later.
    Transient(String),
    /// The gateway rejected this message. The row is `failed` and is not
    /// sent again.
    Rejected(String),
}

impl SmsSendError {
    pub fn message(&self) -> &str {
        match self {
            Self::Transient(s) | Self::Rejected(s) => s,
        }
    }
}

/// What the drain should do with one outbox row. No I/O.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    /// Not an SMS row, or already settled.
    Skip,
    /// Cannot send (no phone or no text). Mark `failed`.
    LocalFail(String),
    /// `POST /v1/messages` with this idempotency key (the outbox row id).
    Accept { to: String, body: String, key: String },
    /// `GET /v1/messages/{id}` — already handed to the gateway.
    Poll { gateway_id: String },
}

/// Fields written back onto `notify_outbox`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutboxWrite {
    pub status: String,
    pub last_error: String,
    pub payload_json: String,
}

/// Counts from one drain pass (a test / log aid; the counter does not wait
/// on them).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrainSummary {
    pub accepted: u32,
    pub polled: u32,
    pub left_queued: u32,
    pub failed: u32,
    pub delivered: u32,
}

/// Gateway calls used by the drain. The live LAN client implements this;
/// tests supply a fake.
pub trait SmsTransport {
    fn accept(&self, to: &str, body: &str, idempotency_key: &str) -> Result<GatewayMessage, SmsSendError>;
    fn poll(&self, id: &str) -> Result<GatewayMessage, SmsSendError>;
}

/// Live phone on the shop Wi-Fi.
pub struct LanGateway {
    client: Client,
}

impl LanGateway {
    /// Discover + 6-digit Allow code. Blocks on the network — call off the UI thread.
    ///
    /// A failure comes back as a text key (`pair_error_key`) for the screen to
    /// translate; the client's own English detail goes to the diagnostics log.
    pub fn pair_with_code(code: &str) -> Result<Self, String> {
        let client = wadhu_sms_client::discover::discover(Duration::from_secs(2))
            .and_then(|found| {
                let bases: Vec<String> = found.into_iter().map(|g| g.base_url).collect();
                pair_first_accepting(&bases, |base| Client::pair(base, code, APP_LABEL))
            })
            .map_err(|e| {
                crate::diag::warn(crate::diag::Cat::Lan, "sms_pair", &e.user_message());
                pair_error_key(&e).to_string()
            })?;
        Ok(Self { client })
    }

    pub fn from_saved(pair: &GatewayPair) -> Self {
        Self {
            client: Client::new(&pair.base_url, &pair.token),
        }
    }

    pub fn saved_pair(&self) -> GatewayPair {
        GatewayPair {
            base_url: self.client.base_url().to_string(),
            token: self.client.token().to_string(),
        }
    }
}

impl SmsTransport for LanGateway {
    fn accept(&self, to: &str, body: &str, idempotency_key: &str) -> Result<GatewayMessage, SmsSendError> {
        match self.client.accept(&AcceptRequest {
            to: to.to_string(),
            body: body.to_string(),
            idempotency_key: Some(idempotency_key.to_string()),
        }) {
            Ok(m) => Ok(GatewayMessage {
                id: m.id,
                status: m.status,
                error: m.error,
            }),
            Err(e) => Err(send_error_from_client(&e)),
        }
    }

    fn poll(&self, id: &str) -> Result<GatewayMessage, SmsSendError> {
        match self.client.get_message(id) {
            Ok(m) => Ok(GatewayMessage {
                id: m.id,
                status: m.status,
                error: m.error,
            }),
            Err(e) => Err(send_error_from_client(&e)),
        }
    }
}

/// Try the Allow code on every gateway that answered. One phone shows the
/// code, so the code picks the phone — the person is not asked to switch the
/// others off (the client crate's `connect_on_lan` gives up when more than one
/// answers; a gateway on this same computer answers on both its addresses and
/// could never be paired). The first that accepts wins. If none does, a
/// refusal from a phone outranks one that could not be reached.
pub fn pair_first_accepting<T>(
    bases: &[String],
    mut try_pair: impl FnMut(&str) -> Result<T, ClientError>,
) -> Result<T, ClientError> {
    let mut reason: Option<ClientError> = None;
    for base in bases {
        match try_pair(base) {
            Ok(paired) => return Ok(paired),
            Err(e) => {
                let refused = matches!(e, ClientError::Api { .. });
                if refused || !matches!(reason, Some(ClientError::Api { .. })) {
                    reason = Some(e);
                }
            }
        }
    }
    Err(reason.unwrap_or_else(|| ClientError::Io("no SMS Gateway answered".into())))
}

/// Why pairing failed, as a text key every language pack has — the client
/// crate words its errors in English only, and that line reached the screen
/// ("Network error — No SMS Gateway found on this Wi‑Fi …").
pub fn pair_error_key(err: &ClientError) -> &'static str {
    match err {
        // The phone answered and said no: a wrong or expired Allow code.
        ClientError::Api { .. } => "sms_local_bad_code",
        // Nothing answered on this Wi-Fi: still no phone paired.
        ClientError::Io(_) | ClientError::BadUrl(_) | ClientError::Unsupported(_) => {
            "sms_local_unpaired"
        }
    }
}

/// Map a Wadhu client error. `400` rejects this message; everything else
/// (including `401`) stays retryable so a down phone does not fail the queue.
pub fn send_error_from_client(err: &ClientError) -> SmsSendError {
    match err {
        ClientError::Api { status, .. } if *status == 400 => SmsSendError::Rejected(err.user_message()),
        _ => SmsSendError::Transient(err.user_message()),
    }
}

/// Digits only, exactly six. Spaces around a code from the phone are fine.
pub fn normalize_allow_code(raw: &str) -> Option<String> {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    (digits.len() == 6).then_some(digits)
}

pub fn pair_path(db_path: &Path) -> PathBuf {
    db_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(PAIR_FILE)
}

pub fn load_pair(db_path: &Path) -> Option<GatewayPair> {
    let raw = fs::read_to_string(pair_path(db_path)).ok()?;
    let file: PairFile = serde_json::from_str(&raw).ok()?;
    let base_url = file.base_url.trim().trim_end_matches('/').to_string();
    let token = file.token.trim().to_string();
    if base_url.is_empty() || token.is_empty() {
        return None;
    }
    Some(GatewayPair { base_url, token })
}

pub fn view(db_path: &Path) -> SmsGatewayView {
    match load_pair(db_path) {
        Some(p) => SmsGatewayView {
            paired: true,
            base_url: p.base_url,
        },
        None => SmsGatewayView {
            paired: false,
            base_url: String::new(),
        },
    }
}

pub fn save_pair(db_path: &Path, pair: &GatewayPair) -> Result<(), String> {
    let base_url = pair.base_url.trim().trim_end_matches('/').to_string();
    let token = pair.token.trim().to_string();
    if base_url.is_empty() || token.is_empty() {
        return Err("Gateway address or token is empty".into());
    }
    let path = pair_path(db_path);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let raw = serde_json::to_string(&PairFile { base_url, token }).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, &raw).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    }
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn clear_pair(db_path: &Path) {
    let _ = fs::remove_file(pair_path(db_path));
}

pub fn is_sms_channel(channel: &str) -> bool {
    matches!(channel, "sms" | "whatsapp_or_sms")
}

pub fn is_open_status(status: &str) -> bool {
    matches!(
        norm_status(status).as_str(),
        "" | "queued" | "submitting" | "submitted" | "indeterminate"
    )
}

pub fn is_terminal_status(status: &str) -> bool {
    matches!(
        norm_status(status).as_str(),
        "delivered" | "failed" | "expired" | "cancelled"
    )
}

fn norm_status(status: &str) -> String {
    status.trim().to_ascii_lowercase()
}

/// Human text from an outbox payload. JSON `message` wins; a bare string is
/// kept; a JSON object with no message is empty (do not SMS the raw JSON).
pub fn message_text(payload: &str) -> String {
    match serde_json::from_str::<serde_json::Value>(payload) {
        Ok(v) => v
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("")
            .trim()
            .to_string(),
        Err(_) => {
            let t = payload.trim();
            if t.starts_with('{') {
                String::new()
            } else {
                t.to_string()
            }
        }
    }
}

pub fn gateway_id(payload: &str) -> Option<String> {
    let v = serde_json::from_str::<serde_json::Value>(payload).ok()?;
    let id = v.get("sms_gateway_id")?.as_str()?.trim().to_string();
    (!id.is_empty()).then_some(id)
}

pub fn with_gateway_id(payload: &str, id: &str) -> String {
    let mut v = serde_json::from_str::<serde_json::Value>(payload).unwrap_or_else(|_| serde_json::json!({}));
    if !v.is_object() {
        v = serde_json::json!({ "message": payload });
    }
    if let Some(obj) = v.as_object_mut() {
        obj.insert("sms_gateway_id".into(), serde_json::Value::String(id.to_string()));
    }
    v.to_string()
}

pub fn plan(row: &NotifyOutboxRow) -> Plan {
    if !is_sms_channel(&row.channel) || !is_open_status(&row.status) {
        return Plan::Skip;
    }
    if let Some(id) = gateway_id(&row.payload_json) {
        return Plan::Poll { gateway_id: id };
    }
    let to = row.to_addr.trim().to_string();
    let body = message_text(&row.payload_json);
    if to.is_empty() || body.is_empty() {
        return Plan::LocalFail("Missing phone or message".into());
    }
    Plan::Accept {
        to,
        body,
        key: row.id.clone(),
    }
}

pub fn after_accept(row: &NotifyOutboxRow, result: Result<GatewayMessage, SmsSendError>) -> OutboxWrite {
    match result {
        Ok(msg) => {
            let id = msg.id.trim();
            if id.is_empty() {
                return OutboxWrite {
                    status: "queued".into(),
                    last_error: "Gateway did not return a message id".into(),
                    payload_json: row.payload_json.clone(),
                };
            }
            let mut status = norm_status(&msg.status);
            if status.is_empty() {
                status = "queued".into();
            }
            OutboxWrite {
                status,
                last_error: msg.error.unwrap_or_default(),
                payload_json: with_gateway_id(&row.payload_json, id),
            }
        }
        Err(SmsSendError::Transient(e)) => OutboxWrite {
            status: open_or_queued(&row.status),
            last_error: e,
            payload_json: row.payload_json.clone(),
        },
        Err(SmsSendError::Rejected(e)) => OutboxWrite {
            status: "failed".into(),
            last_error: e,
            payload_json: row.payload_json.clone(),
        },
    }
}

pub fn after_poll(row: &NotifyOutboxRow, result: Result<GatewayMessage, SmsSendError>) -> OutboxWrite {
    match result {
        Ok(msg) => {
            let mut status = norm_status(&msg.status);
            if status.is_empty() {
                status = open_or_queued(&row.status);
            }
            OutboxWrite {
                status,
                last_error: msg.error.unwrap_or_default(),
                payload_json: row.payload_json.clone(),
            }
        }
        Err(SmsSendError::Transient(e)) => OutboxWrite {
            status: open_or_queued(&row.status),
            last_error: e,
            payload_json: row.payload_json.clone(),
        },
        Err(SmsSendError::Rejected(e)) => OutboxWrite {
            status: "failed".into(),
            last_error: e,
            payload_json: row.payload_json.clone(),
        },
    }
}

fn open_or_queued(status: &str) -> String {
    let s = norm_status(status);
    if s.is_empty() {
        "queued".into()
    } else {
        s
    }
}

pub fn note_outcome(summary: &mut DrainSummary, status: &str, via_poll: bool) {
    if via_poll {
        summary.polled += 1;
    } else {
        summary.accepted += 1;
    }
    match norm_status(status).as_str() {
        "delivered" => summary.delivered += 1,
        "failed" | "expired" | "cancelled" => summary.failed += 1,
        _ => summary.left_queued += 1,
    }
}

/// Drain the open shop if a phone is paired. No pair → `Ok` and no network.
/// Network and SQLite run on the caller thread; the UI calls this from the
/// watch thread only.
pub fn drain_path(path: &Path) -> Result<DrainSummary, String> {
    let Some(pair) = load_pair(path) else {
        return Ok(DrainSummary::default());
    };
    let store = crate::store::Store::open_path(path)?;
    let gw = LanGateway::from_saved(&pair);
    store.drain_sms_outbox(&gw)
}

fn target_slot() -> &'static Mutex<Option<PathBuf>> {
    static SLOT: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

fn wake_flag() -> &'static AtomicBool {
    static FLAG: AtomicBool = AtomicBool::new(false);
    &FLAG
}

fn pair_busy() -> &'static AtomicBool {
    static FLAG: AtomicBool = AtomicBool::new(false);
    &FLAG
}

fn pair_slot() -> &'static Mutex<Option<Result<String, String>>> {
    static SLOT: OnceLock<Mutex<Option<Result<String, String>>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

fn notify_hook() -> &'static Mutex<Option<fn()>> {
    static HOOK: OnceLock<Mutex<Option<fn()>>> = OnceLock::new();
    HOOK.get_or_init(|| Mutex::new(None))
}

fn notify_ui() {
    if let Some(hook) = *notify_hook().lock().unwrap() {
        hook();
    }
}

/// UI thread registers a wake (Makepad `SignalToUI`) once at startup.
pub fn set_notify(hook: fn()) {
    *notify_hook().lock().unwrap() = Some(hook);
}

/// Point the drain loop at the open shop, or stop it (`None` on Remove /
/// switch away). Does not block.
pub fn watch(db_path: Option<PathBuf>) {
    *target_slot().lock().unwrap() = db_path;
    wake_flag().store(true, Ordering::SeqCst);
    ensure_watch_thread();
}

/// Ask the drain loop to run soon for this books file. Ignored when the
/// loop is aimed at a different shop. Does not block and does not open a
/// socket on this thread.
pub fn poke(path: &Path) {
    {
        let mut slot = target_slot().lock().unwrap();
        match slot.as_ref() {
            Some(cur) if cur != path => return,
            _ => *slot = Some(path.to_path_buf()),
        }
    }
    wake_flag().store(true, Ordering::SeqCst);
    ensure_watch_thread();
}

fn ensure_watch_thread() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("moklanjo-sms".into())
        .spawn(|| {
            loop {
                let woke = wake_flag().swap(false, Ordering::SeqCst);
                if !woke {
                    for _ in 0..WAKE_SLICES {
                        if wake_flag().swap(false, Ordering::SeqCst) {
                            break;
                        }
                        std::thread::sleep(WAKE_SLICE);
                    }
                }
                let path = target_slot().lock().unwrap().clone();
                let Some(path) = path else { continue };
                if load_pair(&path).is_none() {
                    continue;
                }
                let _ = drain_path(&path);
            }
        });
    if spawned.is_err() {
        STARTED.store(false, Ordering::SeqCst);
    }
}

/// Discover + Allow code off the UI thread, then save beside `db_path`.
/// Returns false when a pair is already running.
pub fn begin_pair(db_path: PathBuf, code: String) -> bool {
    if pair_busy().swap(true, Ordering::SeqCst) {
        return false;
    }
    let spawned = std::thread::Builder::new()
        .name("moklanjo-sms-pair".into())
        .spawn(move || {
            let result = (|| {
                let gw = LanGateway::pair_with_code(&code)?;
                let pair = gw.saved_pair();
                let url = pair.base_url.clone();
                save_pair(&db_path, &pair)?;
                poke(&db_path);
                Ok(url)
            })();
            *pair_slot().lock().unwrap() = Some(result);
            pair_busy().store(false, Ordering::SeqCst);
            notify_ui();
        });
    if spawned.is_err() {
        pair_busy().store(false, Ordering::SeqCst);
        return false;
    }
    true
}

/// Pair result for the UI signal. `Ok` is the gateway base URL (no token).
pub fn take_pair_result() -> Option<Result<String, String>> {
    pair_slot().lock().unwrap().take()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(channel: &str, status: &str, to: &str, payload: &str) -> NotifyOutboxRow {
        NotifyOutboxRow {
            id: "row-1".into(),
            created_at: "2026-12-05T00:00:00+05:30".into(),
            channel: channel.into(),
            to_addr: to.into(),
            template_key: "e_bill".into(),
            payload_json: payload.into(),
            status: status.into(),
            last_error: String::new(),
        }
    }

    /// Several gateways answered: the code decides. The one that accepts is
    /// paired whatever its place in the list; with none accepting, a phone's
    /// refusal is the reason shown, not a neighbour that could not be reached.
    #[test]
    fn allow_code_picks_the_phone_when_several_answer() {
        let bases = vec!["http://127.0.0.1:18765".to_string(), "http://192.168.1.40:18765".to_string()];
        let refused = || ClientError::Api { status: 403, body: "bad code".into() };
        let down = || ClientError::Io("connection refused".into());

        let mut tried = Vec::new();
        let got = pair_first_accepting(&bases, |b| {
            tried.push(b.to_string());
            if b.contains("192.168") { Ok(b.to_string()) } else { Err(refused()) }
        });
        assert_eq!(got, Ok("http://192.168.1.40:18765".to_string()));
        assert_eq!(tried, bases);

        let mut calls = 0;
        let first = pair_first_accepting(&bases, |b| {
            calls += 1;
            Ok::<_, ClientError>(b.to_string())
        });
        assert_eq!(first, Ok("http://127.0.0.1:18765".to_string()));
        assert_eq!(calls, 1, "stops at the first phone that accepts");

        let none: Result<String, _> =
            pair_first_accepting(&bases, |b| if b.contains("127.") { Err(refused()) } else { Err(down()) });
        assert_eq!(none, Err(refused()));
        let none: Result<String, _> =
            pair_first_accepting(&bases, |b| if b.contains("127.") { Err(down()) } else { Err(refused()) });
        assert_eq!(none, Err(refused()));
        let nobody: Result<String, _> = pair_first_accepting(&[], |_| Err(down()));
        assert!(matches!(nobody, Err(ClientError::Io(_))));
    }

    /// The screen never shows the client crate's English wording: a failed
    /// pairing is one of two texts every language pack carries.
    #[test]
    fn pairing_failures_are_translatable_text_keys() {
        let no_phone = ClientError::Io("No SMS Gateway found on this Wi‑Fi".into());
        let refused = ClientError::Api {
            status: 403,
            body: "{\"error\":\"bad code\"}".into(),
        };
        assert_eq!(pair_error_key(&no_phone), "sms_local_unpaired");
        assert_eq!(pair_error_key(&refused), "sms_local_bad_code");
        for key in [pair_error_key(&no_phone), pair_error_key(&refused)] {
            assert_ne!(crate::locale::t("en", key), key, "{key} has no text");
            assert_ne!(crate::locale::t("hi", key), crate::locale::t("en", key), "{key} is not translated");
        }
    }

    #[test]
    fn allow_code_is_six_digits() {
        assert_eq!(normalize_allow_code("123456").as_deref(), Some("123456"));
        assert_eq!(normalize_allow_code(" 12 34 56 ").as_deref(), Some("123456"));
        assert!(normalize_allow_code("12345").is_none());
        assert!(normalize_allow_code("1234567").is_none());
        assert!(normalize_allow_code("12ab56").is_none());
    }

    #[test]
    fn plan_accepts_sms_and_leaves_whatsapp() {
        let sms = row("sms", "queued", "9198", r#"{"message":"Bill 1","intent":"sms_send"}"#);
        assert_eq!(
            plan(&sms),
            Plan::Accept {
                to: "9198".into(),
                body: "Bill 1".into(),
                key: "row-1".into(),
            }
        );
        let wa = row("whatsapp", "queued", "9198", r#"{"message":"hi"}"#);
        assert_eq!(plan(&wa), Plan::Skip);
        let handed = row(
            "whatsapp_or_sms",
            "submitted",
            "9198",
            r#"{"message":"ready","sms_gateway_id":"msg-9"}"#,
        );
        assert_eq!(plan(&handed), Plan::Poll { gateway_id: "msg-9".into() });
        let empty = row("sms", "queued", "  ", r#"{"message":""}"#);
        assert_eq!(plan(&empty), Plan::LocalFail("Missing phone or message".into()));
        let done = row("sms", "delivered", "9198", r#"{"message":"Bill 1","sms_gateway_id":"m"}"#);
        assert_eq!(plan(&done), Plan::Skip);
    }

    #[test]
    fn accept_stores_id_and_keeps_queue_on_transient_error() {
        let sms = row("sms", "queued", "9198", r#"{"message":"Bill 1"}"#);
        let wrote = after_accept(
            &sms,
            Ok(GatewayMessage {
                id: "msg-1".into(),
                status: "Submitted".into(),
                error: None,
            }),
        );
        assert_eq!(wrote.status, "submitted");
        assert_eq!(gateway_id(&wrote.payload_json).as_deref(), Some("msg-1"));
        assert!(wrote.payload_json.contains("Bill 1"));
        let stayed = after_accept(&sms, Err(SmsSendError::Transient("down".into())));
        assert_eq!(stayed.status, "queued");
        assert_eq!(stayed.last_error, "down");
        assert!(gateway_id(&stayed.payload_json).is_none());
        let failed = after_accept(&sms, Err(SmsSendError::Rejected("bad number".into())));
        assert_eq!(failed.status, "failed");
    }

    #[test]
    fn poll_updates_status_without_dropping_the_id() {
        let sms = row(
            "sms",
            "submitted",
            "9198",
            r#"{"message":"Bill 1","sms_gateway_id":"msg-1"}"#,
        );
        let wrote = after_poll(
            &sms,
            Ok(GatewayMessage {
                id: "msg-1".into(),
                status: "delivered".into(),
                error: None,
            }),
        );
        assert_eq!(wrote.status, "delivered");
        assert_eq!(gateway_id(&wrote.payload_json).as_deref(), Some("msg-1"));
        let stayed = after_poll(&sms, Err(SmsSendError::Transient("timeout".into())));
        assert_eq!(stayed.status, "submitted");
        assert_eq!(stayed.last_error, "timeout");
    }

    #[test]
    fn client_400_is_rejected_and_io_is_transient() {
        let bad = send_error_from_client(&ClientError::Api {
            status: 400,
            body: "no".into(),
        });
        assert!(matches!(bad, SmsSendError::Rejected(_)));
        let down = send_error_from_client(&ClientError::Io("connection refused".into()));
        assert!(matches!(down, SmsSendError::Transient(_)));
        let auth = send_error_from_client(&ClientError::Api {
            status: 401,
            body: "nope".into(),
        });
        assert!(matches!(auth, SmsSendError::Transient(_)));
    }

    #[test]
    fn pair_file_round_trip_beside_books() {
        let dir = crate::test_dirs::run_root().join(format!(
            "sms-pair-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let db = dir.join("moklanjo.sqlite3");
        fs::write(&db, b"").unwrap();
        assert!(!view(&db).paired);
        save_pair(
            &db,
            &GatewayPair {
                base_url: "http://192.168.1.40:18765/".into(),
                token: "app-token".into(),
            },
        )
        .unwrap();
        let loaded = load_pair(&db).unwrap();
        assert_eq!(loaded.base_url, "http://192.168.1.40:18765");
        assert_eq!(loaded.token, "app-token");
        assert!(pair_path(&db).ends_with(PAIR_FILE));
        assert_eq!(view(&db).base_url, loaded.base_url);
        clear_pair(&db);
        assert!(load_pair(&db).is_none());
    }
}
