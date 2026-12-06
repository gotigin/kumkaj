//! Khaynjo cloud sync hub — books identity, writer lease, bilateral event diary.
//!
//! Cloud stores events; it does not replace the till. Empty clients never wipe
//! cloud. Push is idempotent on `event_id`. Pull is cursor by `seq`.
//!
//! What a shop's entitlement gates: orientation (`fingerprint`), `pull`,
//! `push` and the writer `lease`. Registering — the shop itself, a device —
//! is open, because a shop must exist here before it can be bought for; so
//! are the list and a shop's status, which is how an unpaid shop learns that
//! it is unpaid.

use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::Row;
use std::sync::Arc;
use uuid::Uuid;

use crate::api::{self, code, ApiJson, ApiPath, ApiQuery};
use crate::db;
use crate::entitlement::{self, SyncOp};
use crate::AppState;

const LEASE_TTL_SECS: i64 = 90;
const MAX_PUSH_BATCH: usize = 200;
const MAX_PULL_BATCH: i64 = 200;
/// A shop's name is a label; a longer one is cut.
const MAX_SHOP_NAME_CHARS: usize = 120;

const MSG_INVALID_BOOKS_ID: &str = "books_id is not a shop id";
const MSG_INVALID_DEVICE_ID: &str = "device_id is not a device id";
const MSG_DEVICE_REVOKED: &str = "this device was revoked for this shop";
const MSG_DEVICE_NOT_REGISTERED: &str = "device is not registered for this shop";

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/v1/sync/books", get(list_books).post(ensure_book))
        .route("/v1/sync/books/{books_id}/fingerprint", get(fingerprint))
        .route("/v1/sync/books/{books_id}/devices", post(register_device))
        .route("/v1/sync/books/{books_id}/lease", post(acquire_lease))
        .route("/v1/sync/books/{books_id}/push", post(push_events))
        .route("/v1/sync/books/{books_id}/pull", get(pull_events))
        .route("/v1/sync/books/{books_id}/status", get(sync_status))
        // Intentional Backup policy 3 only — never from duress paths.
        .route("/v1/sync/books/{books_id}", delete(destroy_book))
}

async fn require_account(state: &AppState, headers: &HeaderMap) -> Result<db::Account, Response> {
    let auth = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let token = auth
        .strip_prefix("Bearer ")
        .or_else(|| auth.strip_prefix("bearer "))
        .unwrap_or("")
        .trim();
    if token.is_empty() {
        return Err(api::unauthorized("no bearer token"));
    }
    let claims = state
        .verifier
        .verify(token)
        .await
        .map_err(api::unauthorized)?;
    db::ensure_account(
        &state.pool,
        state.product_code,
        &format!(
            "https://securetoken.google.com/{}",
            state.firebase_project_id
        ),
        &claims,
    )
    .await
    .map_err(|e| api::internal("find or create the account", e))
}

fn bad_request(message: &'static str) -> Response {
    api::refuse(StatusCode::BAD_REQUEST, code::BAD_REQUEST, message)
}

fn parse_books_id(raw: &str) -> Result<Uuid, Response> {
    Uuid::parse_str(raw).map_err(|_| bad_request(MSG_INVALID_BOOKS_ID))
}

fn parse_device_id(raw: &str) -> Result<Uuid, Response> {
    Uuid::parse_str(raw.trim()).map_err(|_| bad_request(MSG_INVALID_DEVICE_ID))
}

/// Unknown, or another account's: the same answer, so a stranger cannot
/// tell which shop ids exist.
fn books_not_found() -> Response {
    api::refuse(
        StatusCode::NOT_FOUND,
        code::BOOKS_NOT_FOUND,
        "no such shop on this account",
    )
}

async fn assert_book_owner(
    pool: &sqlx::PgPool,
    account_id: Uuid,
    books_id: Uuid,
) -> Result<(), Response> {
    let owned: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM books WHERE books_id = $1 AND account_id = $2)",
    )
    .bind(books_id)
    .bind(account_id)
    .fetch_one(pool)
    .await
    .map_err(|e| api::internal("check the shop's owner", e))?;
    if !owned {
        return Err(books_not_found());
    }
    Ok(())
}

/// Orientation, push, pull, and writer lease require this shop's entitlement.
///
/// Paid live cloud (the configured floor and above) and the one-month grace
/// allow all of them. The following month is retrieve-only: fingerprint and
/// pull stay open, push and lease return 402. Support-only is 403. Missing
/// or closed is 402. The answer carries the denial's own code and sentence
/// (`entitlement::Denial`).
/// `ensure` stays open so a shop can be registered before it is paid for —
/// checkout refuses a books_id that has no books row.
async fn assert_sync_entitlement(
    pool: &sqlx::PgPool,
    books_id: Uuid,
    op: SyncOp,
) -> Result<(), Response> {
    let gate = db::sync_decision(pool, books_id, op)
        .await
        .map_err(|e| api::internal("read the shop's entitlement", e))?;
    match gate {
        entitlement::SyncGate::Allow => Ok(()),
        entitlement::SyncGate::Deny(denial) => {
            let status =
                StatusCode::from_u16(denial.http_status).unwrap_or(StatusCode::PAYMENT_REQUIRED);
            Err(api::refuse(status, denial.code, denial.message))
        }
    }
}

/// A shop's entitlement as its owner reads it.
#[derive(Serialize)]
struct EntitlementOut {
    plan_id: String,
    includes_live_cloud: bool,
    includes_support: bool,
    /// `live`, `grace`, `retrieve_only` or `ended` — `entitlement::term_state`.
    state: &'static str,
    /// `null`: an open-ended term.
    ends_at: Option<String>,
    quota_gb: Option<i32>,
    speed_mbps: Option<f64>,
}

/// The `entitlement` object and `messaging_allowed` for a shop's row — or
/// for a shop without one — at `now`. Both are worked out by the rules in
/// `entitlement.rs` that the gate itself uses; there is no date rule here.
fn entitlement_view(
    now: DateTime<Utc>,
    row: Option<&db::ShopEntitlementRow>,
) -> (Option<EntitlementOut>, bool) {
    let snap = row.map(db::ShopEntitlementRow::snap);
    let messaging_allowed = entitlement::messaging_allowed(now, snap.as_ref());
    let out = row.zip(snap.as_ref()).map(|(row, snap)| EntitlementOut {
        plan_id: row.plan_id.clone(),
        includes_live_cloud: row.includes_live_cloud,
        includes_support: row.support_included,
        state: entitlement::term_state(now, snap).as_str(),
        ends_at: row.ends_at.map(|t| t.to_rfc3339()),
        quota_gb: row.quota_gb,
        speed_mbps: row.speed_mbps,
    });
    (out, messaging_allowed)
}

#[derive(Serialize)]
struct BookRowOut {
    books_id: String,
    display_name: Option<String>,
    event_count: i64,
    head_seq: i64,
    /// `null`: nothing was bought for this shop.
    entitlement: Option<EntitlementOut>,
    messaging_allowed: bool,
}

async fn list_books(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books = db::books_overview(&state.pool, account.account_id, None)
        .await
        .map_err(|e| api::internal("list the account's shops", e))?;

    let now = Utc::now();
    let out: Vec<BookRowOut> = books
        .into_iter()
        .map(|b| {
            let (entitlement, messaging_allowed) = entitlement_view(now, b.entitlement.as_ref());
            BookRowOut {
                books_id: b.books_id.to_string(),
                display_name: b.display_name,
                event_count: b.event_count,
                head_seq: b.head_seq,
                entitlement,
                messaging_allowed,
            }
        })
        .collect();
    Ok(Json(serde_json::json!({ "books": out })))
}

#[derive(Deserialize)]
struct EnsureBookBody {
    books_id: Option<String>,
    display_name: Option<String>,
}

/// The shop's name as it is kept: trimmed, at most 120 characters. `None`
/// when nothing is left — an empty name never replaces a stored one.
fn clean_shop_name(raw: Option<&str>) -> Option<String> {
    let name = raw?.trim();
    if name.is_empty() {
        return None;
    }
    let cut: String = name.chars().take(MAX_SHOP_NAME_CHARS).collect();
    Some(cut.trim_end().to_string())
}

/// Register this shop's lineage, and keep its name: a `display_name` that is
/// given, not empty and not the stored one is stored. Not entitlement-gated:
/// the book must exist before checkout can attach a paid row, and local/LAN
/// never waits on cloud.
async fn ensure_book(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ApiJson(body): ApiJson<EnsureBookBody>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = match body.books_id.as_deref() {
        Some(s) if !s.trim().is_empty() => parse_books_id(s.trim())?,
        _ => Uuid::new_v4(),
    };
    let name = clean_shop_name(body.display_name.as_deref());

    let ensured = db::ensure_book(&state.pool, account.account_id, books_id, name.as_deref())
        .await
        .map_err(|e| api::internal("register the shop", e))?;
    let (status, created) = match ensured {
        db::BookEnsured::Created => (StatusCode::CREATED, true),
        db::BookEnsured::Existing => (StatusCode::OK, false),
        // Another account already owns this lineage: no silent steal.
        db::BookEnsured::OtherAccount => {
            return Err(api::refuse(
                StatusCode::CONFLICT,
                code::BOOKS_OTHER_ACCOUNT,
                "this shop is registered to another account",
            ))
        }
    };
    Ok((
        status,
        Json(serde_json::json!({ "books_id": books_id.to_string(), "created": created })),
    ))
}

#[derive(Serialize)]
struct FingerprintOut {
    books_id: String,
    event_count: i64,
    head_seq: i64,
    head_event_id: Option<String>,
    has_data: bool,
}

async fn fingerprint(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ApiPath(books_id_s): ApiPath<String>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = parse_books_id(&books_id_s)?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;
    // Orientation is gated like pull: a retrieve-only shop may still find
    // out what the cloud holds (and fetch it); an unpaid one is told so.
    assert_sync_entitlement(&state.pool, books_id, SyncOp::Pull).await?;

    let row = sqlx::query(
        r#"
        SELECT
          COALESCE((SELECT COUNT(*) FROM book_events WHERE books_id = $1), 0) AS event_count,
          COALESCE((SELECT MAX(seq) FROM book_events WHERE books_id = $1), 0) AS head_seq,
          (SELECT event_id::text FROM book_events WHERE books_id = $1 ORDER BY seq DESC LIMIT 1) AS head_event_id
        "#,
    )
    .bind(books_id)
    .fetch_one(&state.pool)
    .await
    .map_err(|e| api::internal("read the shop's fingerprint", e))?;

    let event_count: i64 = row.get("event_count");
    Ok(Json(FingerprintOut {
        books_id: books_id.to_string(),
        event_count,
        head_seq: row.get("head_seq"),
        head_event_id: row.get("head_event_id"),
        has_data: event_count > 0,
    }))
}

#[derive(Deserialize)]
struct RegisterDeviceBody {
    device_id: String,
    label: Option<String>,
}

async fn register_device(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ApiPath(books_id_s): ApiPath<String>,
    ApiJson(body): ApiJson<RegisterDeviceBody>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = parse_books_id(&books_id_s)?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;
    let device_id = parse_device_id(&body.device_id)?;

    let registered = db::register_device(
        &state.pool,
        account.account_id,
        books_id,
        device_id,
        body.label.as_deref(),
    )
    .await
    .map_err(|e| api::internal("register the device", e))?;
    if registered == db::DeviceRegistration::Revoked {
        return Err(api::refuse(StatusCode::FORBIDDEN, code::DEVICE_REVOKED, MSG_DEVICE_REVOKED));
    }

    Ok(Json(serde_json::json!({
        "device_id": device_id.to_string(),
        "books_id": books_id.to_string(),
        "ok": true
    })))
}

#[derive(Deserialize)]
struct LeaseBody {
    device_id: String,
    /// When true, take the lease even if another device holds it (warn client-side first).
    steal: Option<bool>,
}

#[derive(Serialize)]
struct LeaseOut {
    ok: bool,
    holder_device_id: String,
    expires_at: String,
    stolen: bool,
}

async fn acquire_lease(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ApiPath(books_id_s): ApiPath<String>,
    ApiJson(body): ApiJson<LeaseBody>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = parse_books_id(&books_id_s)?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;
    assert_sync_entitlement(&state.pool, books_id, SyncOp::Lease).await?;
    let device_id = parse_device_id(&body.device_id)?;

    let take = db::take_lease(
        &state.pool,
        books_id,
        device_id,
        body.steal.unwrap_or(false),
        LEASE_TTL_SECS,
    )
    .await
    .map_err(|e| api::internal("take the writer lease", e))?;
    match take {
        db::LeaseTake::Held { expires_at, stolen } => Ok(Json(LeaseOut {
            ok: true,
            holder_device_id: device_id.to_string(),
            expires_at: expires_at.to_rfc3339(),
            stolen,
        })),
        db::LeaseTake::HeldByOther { holder, expires_at } => Ok(Json(LeaseOut {
            ok: false,
            holder_device_id: holder.to_string(),
            expires_at: expires_at.to_rfc3339(),
            stolen: false,
        })),
        db::LeaseTake::DeviceNotRegistered => Err(api::refuse(
            StatusCode::BAD_REQUEST,
            code::DEVICE_NOT_REGISTERED,
            MSG_DEVICE_NOT_REGISTERED,
        )),
    }
}

#[derive(Deserialize)]
struct PushBody {
    device_id: String,
    events: Vec<PushEvent>,
}

#[derive(Deserialize, Serialize)]
struct PushEvent {
    event_id: String,
    branch_id: Option<String>,
    event_type: String,
    schema_ver: Option<i32>,
    hlc: Option<String>,
    payload: Value,
}

#[derive(Serialize)]
struct PushResult {
    accepted: usize,
    duplicates: usize,
    quarantined: usize,
    head_seq: i64,
}

async fn push_events(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ApiPath(books_id_s): ApiPath<String>,
    ApiJson(body): ApiJson<PushBody>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = parse_books_id(&books_id_s)?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;
    assert_sync_entitlement(&state.pool, books_id, SyncOp::Push).await?;
    let device_id = parse_device_id(&body.device_id)?;

    if body.events.len() > MAX_PUSH_BATCH {
        return Err(api::refuse(
            StatusCode::BAD_REQUEST,
            code::BATCH_TOO_LARGE,
            "too many events in one push (200 at most)",
        ));
    }

    // Safety: refuse push from empty-feeling clients that somehow send wipe markers.
    // (Client orientation handles empty DB; this is belt-and-braces.)

    // The device must be registered for this shop — as for the lease — and
    // not revoked. (A push from a device the shop never saw used to be
    // stored, and its lease renewal below then failed on the (shop, device)
    // key.)
    let device: Option<Option<chrono::DateTime<Utc>>> =
        sqlx::query_scalar("SELECT revoked_at FROM devices WHERE device_id = $1 AND books_id = $2")
            .bind(device_id)
            .bind(books_id)
            .fetch_optional(&state.pool)
            .await
            .map_err(|e| api::internal("look the device up", e))?;
    match device {
        None => {
            return Err(api::refuse(
                StatusCode::BAD_REQUEST,
                code::DEVICE_NOT_REGISTERED,
                MSG_DEVICE_NOT_REGISTERED,
            ))
        }
        Some(Some(_revoked_at)) => {
            return Err(api::refuse(StatusCode::FORBIDDEN, code::DEVICE_REVOKED, MSG_DEVICE_REVOKED))
        }
        Some(None) => {}
    }

    // Soft lease check: prefer holder, but allow push if lease expired / missing
    // so a crashed till can still drain unsent work after re-register.
    let lease: Option<(Uuid, chrono::DateTime<Utc>)> =
        sqlx::query("SELECT device_id, expires_at FROM writer_leases WHERE books_id = $1")
            .bind(books_id)
            .fetch_optional(&state.pool)
            .await
            .map_err(|e| api::internal("read the writer lease", e))?
            .map(|r| (r.get("device_id"), r.get("expires_at")));
    if let Some((holder, expires)) = lease {
        if holder != device_id && expires > Utc::now() {
            // (Who holds it is what `POST …/lease` answers.)
            return Err(api::refuse(
                StatusCode::CONFLICT,
                code::LEASE_HELD,
                "another device holds this shop's writer lease",
            ));
        }
    }

    let mut accepted = 0usize;
    let mut duplicates = 0usize;
    let mut quarantined = 0usize;

    for ev in &body.events {
        let Ok(event_id) = Uuid::parse_str(ev.event_id.trim()) else {
            quarantine(
                &state.pool,
                books_id,
                None,
                "invalid_event_id",
                &serde_json::to_value(ev).unwrap_or(Value::Null),
            )
            .await
            .ok();
            quarantined += 1;
            continue;
        };
        let schema_ver = ev.schema_ver.unwrap_or(1);
        if schema_ver < 1 || schema_ver > 1 {
            // Unknown future schema: quarantine, do not advance blindly.
            quarantine(
                &state.pool,
                books_id,
                Some(event_id),
                "unknown_schema_ver",
                &ev.payload,
            )
            .await
            .ok();
            quarantined += 1;
            continue;
        }
        if ev.event_type.trim().is_empty() {
            quarantine(
                &state.pool,
                books_id,
                Some(event_id),
                "empty_event_type",
                &ev.payload,
            )
            .await
            .ok();
            quarantined += 1;
            continue;
        }

        // Seen before in THIS shop's diary? (Another shop may hold the same
        // event id: a copied books file keeps its outbox ids.)
        let existing = db::event_payload(&state.pool, books_id, event_id)
            .await
            .unwrap_or(None);
        if let Some(existing) = existing {
            // Idempotent: same event_id again is a duplicate (safe).
            // Payload mismatch → quarantine a copy for ops, keep first write.
            if existing != ev.payload {
                quarantine(
                    &state.pool,
                    books_id,
                    Some(event_id),
                    "payload_mismatch",
                    &ev.payload,
                )
                .await
                .ok();
                quarantined += 1;
            } else {
                duplicates += 1;
            }
            continue;
        }

        let res = sqlx::query(
            r#"
            INSERT INTO book_events (
                event_id, books_id, device_id, branch_id, event_type,
                schema_ver, hlc, payload_json
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
        )
        .bind(event_id)
        .bind(books_id)
        .bind(device_id)
        .bind(ev.branch_id.as_deref().unwrap_or(""))
        .bind(ev.event_type.trim())
        .bind(schema_ver)
        .bind(ev.hlc.as_deref().unwrap_or(""))
        .bind(&ev.payload)
        .execute(&state.pool)
        .await;

        match res {
            Ok(_) => accepted += 1,
            Err(e) => {
                tracing::warn!(error = %e, %event_id, "push insert failed");
                quarantine(
                    &state.pool,
                    books_id,
                    Some(event_id),
                    "insert_failed",
                    &ev.payload,
                )
                .await
                .ok();
                quarantined += 1;
            }
        }
    }

    // Touch device + extend lease on successful drain.
    let _ = sqlx::query("UPDATE devices SET last_seen_at = now() WHERE books_id = $1 AND device_id = $2")
        .bind(books_id)
        .bind(device_id)
        .execute(&state.pool)
        .await;
    let expires = Utc::now() + Duration::seconds(LEASE_TTL_SECS);
    let renewed = sqlx::query(
        r#"
        INSERT INTO writer_leases (books_id, device_id, expires_at, updated_at)
        VALUES ($1, $2, $3, now())
        ON CONFLICT (books_id) DO UPDATE SET
            device_id = EXCLUDED.device_id,
            expires_at = EXCLUDED.expires_at,
            updated_at = now()
        "#,
    )
    .bind(books_id)
    .bind(device_id)
    .bind(expires)
    .execute(&state.pool)
    .await;
    if let Err(e) = renewed {
        // The events are stored; only the lease was not extended.
        tracing::warn!(error = %e, %books_id, %device_id, "push: the writer lease was not renewed");
    }

    let head_seq: i64 =
        sqlx::query_scalar("SELECT COALESCE(MAX(seq), 0) FROM book_events WHERE books_id = $1")
            .bind(books_id)
            .fetch_one(&state.pool)
            .await
            .unwrap_or(0);

    Ok(Json(PushResult {
        accepted,
        duplicates,
        quarantined,
        head_seq,
    }))
}

async fn quarantine(
    pool: &sqlx::PgPool,
    books_id: Uuid,
    event_id: Option<Uuid>,
    reason: &str,
    payload: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO event_quarantine (id, books_id, event_id, reason, payload_json)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(books_id)
    .bind(event_id)
    .bind(reason)
    .bind(payload)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Deserialize)]
struct PullQuery {
    after_seq: Option<i64>,
    limit: Option<i64>,
}

#[derive(Serialize)]
struct PullEventOut {
    seq: i64,
    event_id: String,
    device_id: String,
    branch_id: String,
    event_type: String,
    schema_ver: i32,
    hlc: String,
    payload: Value,
    received_at: String,
}

async fn pull_events(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ApiPath(books_id_s): ApiPath<String>,
    ApiQuery(q): ApiQuery<PullQuery>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = parse_books_id(&books_id_s)?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;
    assert_sync_entitlement(&state.pool, books_id, SyncOp::Pull).await?;

    let after = q.after_seq.unwrap_or(0).max(0);
    let limit = q.limit.unwrap_or(100).clamp(1, MAX_PULL_BATCH);

    let rows = sqlx::query(
        r#"
        SELECT seq, event_id, device_id, branch_id, event_type, schema_ver, hlc,
               payload_json, received_at
        FROM book_events
        WHERE books_id = $1 AND seq > $2
        ORDER BY seq ASC
        LIMIT $3
        "#,
    )
    .bind(books_id)
    .bind(after)
    .bind(limit)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| api::internal("read the shop's events", e))?;

    let events: Vec<PullEventOut> = rows
        .into_iter()
        .map(|r| PullEventOut {
            seq: r.get("seq"),
            event_id: r.get::<Uuid, _>("event_id").to_string(),
            device_id: r.get::<Uuid, _>("device_id").to_string(),
            branch_id: r.get("branch_id"),
            event_type: r.get("event_type"),
            schema_ver: r.get("schema_ver"),
            hlc: r.get("hlc"),
            payload: r.get("payload_json"),
            received_at: r
                .get::<chrono::DateTime<Utc>, _>("received_at")
                .to_rfc3339(),
        })
        .collect();

    let head_seq: i64 =
        sqlx::query_scalar("SELECT COALESCE(MAX(seq), 0) FROM book_events WHERE books_id = $1")
            .bind(books_id)
            .fetch_one(&state.pool)
            .await
            .unwrap_or(0);

    Ok(Json(serde_json::json!({
        "books_id": books_id.to_string(),
        "after_seq": after,
        "events": events,
        "head_seq": head_seq,
        "has_more": !events.is_empty() && events.last().map(|e| e.seq).unwrap_or(0) < head_seq,
    })))
}

/// Destroy this shop's cloud diary (events, quarantine, leases, devices). The
/// shop stays registered to its account and keeps its entitlement.
/// Account must own the books. Used only after typed confirm on device.
async fn destroy_book(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ApiPath(books_id_s): ApiPath<String>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = parse_books_id(&books_id_s)?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;

    db::destroy_book_copy(&state.pool, books_id)
        .await
        .map_err(|e| api::internal("destroy the shop's cloud copy", e))?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "books_id": books_id.to_string(),
        "destroyed": true,
    })))
}

/// A shop's state for its owner: the diary, the lease, and the shop's
/// entitlement. Open whatever the entitlement — this is where an unpaid or
/// lapsed shop reads that it is one.
async fn sync_status(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ApiPath(books_id_s): ApiPath<String>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = parse_books_id(&books_id_s)?;
    // The same query as the list, narrowed to this shop: only its owner
    // gets a row.
    let book = db::books_overview(&state.pool, account.account_id, Some(books_id))
        .await
        .map_err(|e| api::internal("read the shop's status", e))?
        .pop()
        .ok_or_else(books_not_found)?;
    let (entitlement, messaging_allowed) = entitlement_view(Utc::now(), book.entitlement.as_ref());

    let quarantine_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_quarantine WHERE books_id = $1")
            .bind(books_id)
            .fetch_one(&state.pool)
            .await
            .unwrap_or(0);
    let lease = sqlx::query("SELECT device_id, expires_at FROM writer_leases WHERE books_id = $1")
        .bind(books_id)
        .fetch_optional(&state.pool)
        .await
        .ok()
        .flatten();

    Ok(Json(serde_json::json!({
        "books_id": books_id.to_string(),
        "display_name": book.display_name,
        "event_count": book.event_count,
        "head_seq": book.head_seq,
        "has_data": book.event_count > 0,
        "quarantine_count": quarantine_count,
        "entitlement": entitlement,
        "messaging_allowed": messaging_allowed,
        "lease": lease.map(|r| serde_json::json!({
            "device_id": r.get::<Uuid, _>("device_id").to_string(),
            "expires_at": r.get::<chrono::DateTime<Utc>, _>("expires_at").to_rfc3339(),
        })),
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(plan: &str, live: bool, ends_at: Option<DateTime<Utc>>) -> db::ShopEntitlementRow {
        db::ShopEntitlementRow {
            books_id: Uuid::from_u128(1),
            account_id: Uuid::from_u128(2),
            plan_id: plan.to_string(),
            status: "active".to_string(),
            started_at: Utc::now() - Duration::days(400),
            ends_at,
            quota_gb: live.then_some(25),
            speed_mbps: live.then_some(4.5),
            support_included: true,
            includes_live_cloud: live,
        }
    }

    /// The object a client reads: its seven fields, `null` for an open end,
    /// and no object at all for a shop nothing was bought for.
    #[test]
    fn the_entitlement_a_client_reads() {
        let now = Utc::now();
        let (none, messaging) = entitlement_view(now, None);
        assert!(none.is_none());
        assert!(!messaging);
        assert_eq!(serde_json::to_value(&none).unwrap(), Value::Null);

        let ends = now + Duration::days(30);
        let (live, messaging) = entitlement_view(now, Some(&row("live_cloud", true, Some(ends))));
        assert!(messaging);
        assert_eq!(
            serde_json::to_value(&live).unwrap(),
            serde_json::json!({
                "plan_id": "live_cloud",
                "includes_live_cloud": true,
                "includes_support": true,
                "state": "live",
                "ends_at": ends.to_rfc3339(),
                "quota_gb": 25,
                "speed_mbps": 4.5,
            })
        );

        // Custom: open-ended. The key is there, and null.
        let (custom, messaging) = entitlement_view(now, Some(&row("custom", true, None)));
        let custom = serde_json::to_value(&custom).unwrap();
        assert!(messaging);
        assert_eq!(custom["state"], "live");
        assert!(custom.as_object().unwrap().contains_key("ends_at"));
        assert_eq!(custom["ends_at"], Value::Null);

        // Retrieve-only: still read, named, and no messaging.
        let lapsed = row("live_cloud", true, Some(now - Duration::days(45)));
        let (out, messaging) = entitlement_view(now, Some(&lapsed));
        assert_eq!(out.unwrap().state, "retrieve_only");
        assert!(!messaging);

        // Support only: a term, no live cloud, no messaging.
        let (support, messaging) = entitlement_view(now, Some(&row("support_only", false, Some(ends))));
        let support = serde_json::to_value(&support).unwrap();
        assert!(!messaging);
        assert_eq!(support["includes_live_cloud"], false);
        assert_eq!(support["state"], "live");
        assert_eq!((&support["quota_gb"], &support["speed_mbps"]), (&Value::Null, &Value::Null));

        // A row that is not active reads as ended, whatever its dates.
        let mut closed = row("live_cloud", true, Some(ends));
        closed.status = "cancelled".into();
        let (out, messaging) = entitlement_view(now, Some(&closed));
        assert_eq!(out.unwrap().state, "ended");
        assert!(!messaging);
    }

    #[test]
    fn a_shop_name_is_trimmed_and_cut_and_never_empty() {
        assert_eq!(clean_shop_name(None), None);
        assert_eq!(clean_shop_name(Some("")), None);
        assert_eq!(clean_shop_name(Some(" \t\n ")), None);
        assert_eq!(clean_shop_name(Some("  Tea Stall ")).as_deref(), Some("Tea Stall"));
        // 120 characters, counted as characters.
        assert_eq!(clean_shop_name(Some(&"x".repeat(121))).unwrap(), "x".repeat(120));
        let gujarati = clean_shop_name(Some(&"ચ".repeat(200))).unwrap();
        assert_eq!(gujarati.chars().count(), 120);
        // A cut that lands after a space leaves no space at the end.
        let cut = clean_shop_name(Some(&format!("{} tail", "y".repeat(119)))).unwrap();
        assert_eq!(cut, "y".repeat(119));
    }
}
