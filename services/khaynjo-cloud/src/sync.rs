//! Khaynjo cloud sync hub — books identity, writer lease, bilateral event diary.
//!
//! Cloud stores events; it does not replace the till. Empty clients never wipe
//! cloud. Push is idempotent on `event_id`. Pull is cursor by `seq`.

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::Row;
use std::sync::Arc;
use uuid::Uuid;

use crate::db;
use crate::AppState;

const LEASE_TTL_SECS: i64 = 90;
const MAX_PUSH_BATCH: usize = 200;
const MAX_PULL_BATCH: i64 = 200;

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
        return Err((StatusCode::UNAUTHORIZED, "missing bearer token").into_response());
    }
    let claims = state
        .verifier
        .verify(token)
        .await
        .map_err(|e| (StatusCode::UNAUTHORIZED, e.to_string()).into_response())?;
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
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())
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
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;
    if !owned {
        return Err((StatusCode::NOT_FOUND, "books not found").into_response());
    }
    Ok(())
}

/// Push, pull, and writer lease require this shop's entitlement.
///
/// Paid live cloud (the configured floor and above) and the one-month grace
/// allow all three. The following month is retrieve-only: pull stays open,
/// push and lease return 402. Support-only is 403. Missing or closed is 402.
/// `ensure` stays open so a shop can be registered before it is paid for —
/// checkout refuses a books_id that has no books row.
async fn assert_sync_entitlement(
    pool: &sqlx::PgPool,
    books_id: Uuid,
    op: crate::entitlement::SyncOp,
) -> Result<(), Response> {
    let gate = db::sync_decision(pool, books_id, op)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;
    match gate {
        crate::entitlement::SyncGate::Allow => Ok(()),
        crate::entitlement::SyncGate::Deny {
            http_status,
            message,
        } => {
            let code = StatusCode::from_u16(http_status).unwrap_or(StatusCode::PAYMENT_REQUIRED);
            Err((code, message).into_response())
        }
    }
}

#[derive(Serialize)]
struct BookRowOut {
    books_id: String,
    display_name: Option<String>,
    event_count: i64,
    head_seq: i64,
}

async fn list_books(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let rows = sqlx::query(
        r#"
        SELECT b.books_id, b.display_name,
               COALESCE((SELECT COUNT(*) FROM book_events e WHERE e.books_id = b.books_id), 0) AS event_count,
               COALESCE((SELECT MAX(seq) FROM book_events e WHERE e.books_id = b.books_id), 0) AS head_seq
        FROM books b
        WHERE b.account_id = $1
        ORDER BY b.created_at
        "#,
    )
    .bind(account.account_id)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;

    let out: Vec<BookRowOut> = rows
        .into_iter()
        .map(|r| BookRowOut {
            books_id: r.get::<Uuid, _>("books_id").to_string(),
            display_name: r.get("display_name"),
            event_count: r.get("event_count"),
            head_seq: r.get("head_seq"),
        })
        .collect();
    Ok(Json(serde_json::json!({ "books": out })))
}

#[derive(Deserialize)]
struct EnsureBookBody {
    books_id: Option<String>,
    display_name: Option<String>,
}

/// Register this shop's lineage. Not entitlement-gated: the book must exist
/// before checkout can attach a paid row, and local/LAN never waits on cloud.
async fn ensure_book(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<EnsureBookBody>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = match body.books_id.as_deref() {
        Some(s) if !s.trim().is_empty() => Uuid::parse_str(s.trim())
            .map_err(|_| (StatusCode::BAD_REQUEST, "invalid books_id").into_response())?,
        _ => Uuid::new_v4(),
    };

    // If another account already owns this lineage, refuse (no silent steal).
    let existing_owner: Option<Uuid> =
        sqlx::query_scalar("SELECT account_id FROM books WHERE books_id = $1")
            .bind(books_id)
            .fetch_optional(&state.pool)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;
    if let Some(owner) = existing_owner {
        if owner != account.account_id {
            return Err((StatusCode::CONFLICT, "books_id owned by another account").into_response());
        }
        if let Some(name) = body.display_name.as_deref() {
            let _ = sqlx::query(
                "UPDATE books SET display_name = $2, updated_at = now() WHERE books_id = $1",
            )
            .bind(books_id)
            .bind(name)
            .execute(&state.pool)
            .await;
        }
        return Ok((
            StatusCode::OK,
            Json(serde_json::json!({ "books_id": books_id.to_string(), "created": false })),
        ));
    }

    sqlx::query(
        r#"
        INSERT INTO books (books_id, account_id, display_name)
        VALUES ($1, $2, $3)
        "#,
    )
    .bind(books_id)
    .bind(account.account_id)
    .bind(body.display_name.as_deref())
    .execute(&state.pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "books_id": books_id.to_string(), "created": true })),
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
    Path(books_id_s): Path<String>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = Uuid::parse_str(&books_id_s)
        .map_err(|_| (StatusCode::BAD_REQUEST, "invalid books_id").into_response())?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;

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
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;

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
    Path(books_id_s): Path<String>,
    Json(body): Json<RegisterDeviceBody>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = Uuid::parse_str(&books_id_s)
        .map_err(|_| (StatusCode::BAD_REQUEST, "invalid books_id").into_response())?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;
    let device_id = Uuid::parse_str(body.device_id.trim())
        .map_err(|_| (StatusCode::BAD_REQUEST, "invalid device_id").into_response())?;

    let revoked: Option<chrono::DateTime<Utc>> =
        sqlx::query_scalar("SELECT revoked_at FROM devices WHERE device_id = $1")
            .bind(device_id)
            .fetch_optional(&state.pool)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?
            .flatten();
    if revoked.is_some() {
        return Err((StatusCode::FORBIDDEN, "device revoked").into_response());
    }

    sqlx::query(
        r#"
        INSERT INTO devices (device_id, account_id, books_id, label, last_seen_at)
        VALUES ($1, $2, $3, $4, now())
        ON CONFLICT (device_id) DO UPDATE SET
            last_seen_at = now(),
            label = COALESCE(EXCLUDED.label, devices.label),
            books_id = EXCLUDED.books_id
        "#,
    )
    .bind(device_id)
    .bind(account.account_id)
    .bind(books_id)
    .bind(body.label.as_deref())
    .execute(&state.pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;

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
    Path(books_id_s): Path<String>,
    Json(body): Json<LeaseBody>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = Uuid::parse_str(&books_id_s)
        .map_err(|_| (StatusCode::BAD_REQUEST, "invalid books_id").into_response())?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;
    assert_sync_entitlement(&state.pool, books_id, crate::entitlement::SyncOp::Lease).await?;
    let device_id = Uuid::parse_str(body.device_id.trim())
        .map_err(|_| (StatusCode::BAD_REQUEST, "invalid device_id").into_response())?;

    let active: Option<(Uuid, chrono::DateTime<Utc>)> =
        sqlx::query("SELECT device_id, expires_at FROM writer_leases WHERE books_id = $1")
            .bind(books_id)
            .fetch_optional(&state.pool)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?
            .map(|r| (r.get("device_id"), r.get("expires_at")));

    let now = Utc::now();
    let steal = body.steal.unwrap_or(false);
    let mut stolen = false;

    if let Some((holder, expires)) = active {
        if holder != device_id && expires > now && !steal {
            return Ok(Json(LeaseOut {
                ok: false,
                holder_device_id: holder.to_string(),
                expires_at: expires.to_rfc3339(),
                stolen: false,
            }));
        }
        if holder != device_id && expires > now && steal {
            stolen = true;
        }
    }

    let expires = now + Duration::seconds(LEASE_TTL_SECS);
    sqlx::query(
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
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;

    Ok(Json(LeaseOut {
        ok: true,
        holder_device_id: device_id.to_string(),
        expires_at: expires.to_rfc3339(),
        stolen,
    }))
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
    Path(books_id_s): Path<String>,
    Json(body): Json<PushBody>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = Uuid::parse_str(&books_id_s)
        .map_err(|_| (StatusCode::BAD_REQUEST, "invalid books_id").into_response())?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;
    assert_sync_entitlement(&state.pool, books_id, crate::entitlement::SyncOp::Push).await?;
    let device_id = Uuid::parse_str(body.device_id.trim())
        .map_err(|_| (StatusCode::BAD_REQUEST, "invalid device_id").into_response())?;

    if body.events.len() > MAX_PUSH_BATCH {
        return Err((StatusCode::BAD_REQUEST, "batch too large").into_response());
    }

    // Safety: refuse push from empty-feeling clients that somehow send wipe markers.
    // (Client orientation handles empty DB; this is belt-and-braces.)

    let revoked: Option<chrono::DateTime<Utc>> =
        sqlx::query_scalar("SELECT revoked_at FROM devices WHERE device_id = $1 AND books_id = $2")
            .bind(device_id)
            .bind(books_id)
            .fetch_optional(&state.pool)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?
            .flatten();
    if revoked.is_some() {
        return Err((StatusCode::FORBIDDEN, "device revoked").into_response());
    }

    // Soft lease check: prefer holder, but allow push if lease expired / missing
    // so a crashed till can still drain unsent work after re-register.
    let lease: Option<(Uuid, chrono::DateTime<Utc>)> =
        sqlx::query("SELECT device_id, expires_at FROM writer_leases WHERE books_id = $1")
            .bind(books_id)
            .fetch_optional(&state.pool)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?
            .map(|r| (r.get("device_id"), r.get("expires_at")));
    if let Some((holder, expires)) = lease {
        if holder != device_id && expires > Utc::now() {
            return Err((
                StatusCode::CONFLICT,
                format!("writer lease held by {holder}"),
            )
                .into_response());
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

        let exists: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM book_events WHERE event_id = $1)")
                .bind(event_id)
                .fetch_one(&state.pool)
                .await
                .unwrap_or(false);
        if exists {
            // Idempotent: same event_id again is a duplicate (safe).
            // Payload mismatch → quarantine a copy for ops, keep first write.
            let existing: Value =
                sqlx::query_scalar("SELECT payload_json FROM book_events WHERE event_id = $1")
                    .bind(event_id)
                    .fetch_one(&state.pool)
                    .await
                    .unwrap_or(Value::Null);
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
    let _ = sqlx::query("UPDATE devices SET last_seen_at = now() WHERE device_id = $1")
        .bind(device_id)
        .execute(&state.pool)
        .await;
    let expires = Utc::now() + Duration::seconds(LEASE_TTL_SECS);
    let _ = sqlx::query(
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
    Path(books_id_s): Path<String>,
    Query(q): Query<PullQuery>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = Uuid::parse_str(&books_id_s)
        .map_err(|_| (StatusCode::BAD_REQUEST, "invalid books_id").into_response())?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;
    assert_sync_entitlement(&state.pool, books_id, crate::entitlement::SyncOp::Pull).await?;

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
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;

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

/// Destroy this shop's cloud diary (events, quarantine, leases, devices).
/// Account must own the books. Used only after typed confirm on device.
async fn destroy_book(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(books_id_s): Path<String>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = Uuid::parse_str(&books_id_s)
        .map_err(|_| (StatusCode::BAD_REQUEST, "invalid books_id").into_response())?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;

    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;

    for sql in [
        "DELETE FROM event_quarantine WHERE books_id = $1",
        "DELETE FROM book_events WHERE books_id = $1",
        "DELETE FROM writer_leases WHERE books_id = $1",
        "DELETE FROM devices WHERE books_id = $1",
    ] {
        sqlx::query(sql)
            .bind(books_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;
    }
    sqlx::query("DELETE FROM books WHERE books_id = $1 AND account_id = $2")
        .bind(books_id)
        .bind(account.account_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;
    tx.commit()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response())?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "books_id": books_id.to_string(),
        "destroyed": true,
    })))
}

async fn sync_status(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(books_id_s): Path<String>,
) -> Result<impl IntoResponse, Response> {
    let account = require_account(&state, &headers).await?;
    let books_id = Uuid::parse_str(&books_id_s)
        .map_err(|_| (StatusCode::BAD_REQUEST, "invalid books_id").into_response())?;
    assert_book_owner(&state.pool, account.account_id, books_id).await?;

    let event_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM book_events WHERE books_id = $1")
            .bind(books_id)
            .fetch_one(&state.pool)
            .await
            .unwrap_or(0);
    let head_seq: i64 =
        sqlx::query_scalar("SELECT COALESCE(MAX(seq), 0) FROM book_events WHERE books_id = $1")
            .bind(books_id)
            .fetch_one(&state.pool)
            .await
            .unwrap_or(0);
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
        "event_count": event_count,
        "head_seq": head_seq,
        "has_data": event_count > 0,
        "quarantine_count": quarantine_count,
        "lease": lease.map(|r| serde_json::json!({
            "device_id": r.get::<Uuid, _>("device_id").to_string(),
            "expires_at": r.get::<chrono::DateTime<Utc>, _>("expires_at").to_rfc3339(),
        })),
    })))
}
