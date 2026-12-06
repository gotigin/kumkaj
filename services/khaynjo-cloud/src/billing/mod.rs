//! Khaynjo Cloud billing — sandbox first (Paddle + local mock). Stripe removed (India Tax incompatible).
//!
//! Product doctrine: free local forever; cloud subscription never hostages the till.
//! Ops: Paddle dashboard in Chrome profile **MEARAJ (Gotigin)**.

mod config;
mod mock;
mod paddle;
mod webhooks;

pub use config::{BillingConfig, BillingMode, Provider};
pub use webhooks::handle_paddle_webhook;

use chrono::{Duration, Utc};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::db::{self, Account, CheckoutConfig};
use crate::pricing::{self, LiveConfig};

pub struct CreatedCheckout {
    pub external_id: String,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct CheckoutRequest {
    pub plan_id: String,
    pub quota_gb: Option<i32>,
    pub speed_mbps: Option<f64>,
    /// Live cloud attaches to this shop. Required for `live_cloud` so one
    /// account can buy several shops without overwriting a sibling.
    pub books_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct BillingPublicConfig {
    pub enabled: bool,
    pub mode: &'static str,
    pub providers: Vec<&'static str>,
    pub default_provider: &'static str,
    pub paddle_client_token: Option<String>,
    pub paddle_env: Option<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct CheckoutResponse {
    pub checkout_id: String,
    pub provider: &'static str,
    pub mode: &'static str,
    pub url: String,
    pub plan_id: String,
    pub price_inr_paise: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quota_gb: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed_mbps: Option<f64>,
    pub support_credit_paise: i64,
    /// Paddle transaction id (`txn_…`) for Paddle.js overlay — not a page redirect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
}

#[derive(Debug)]
pub enum BillingError {
    BadRequest(String),
    Unavailable(String),
    Upstream(String),
    Db(sqlx::Error),
}

impl BillingError {
    pub fn status(&self) -> axum::http::StatusCode {
        use axum::http::StatusCode;
        match self {
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Unavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Upstream(_) => StatusCode::BAD_GATEWAY,
            Self::Db(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn message(&self) -> String {
        match self {
            Self::BadRequest(m) | Self::Unavailable(m) | Self::Upstream(m) => m.clone(),
            Self::Db(e) => e.to_string(),
        }
    }
}

impl From<sqlx::Error> for BillingError {
    fn from(value: sqlx::Error) -> Self {
        Self::Db(value)
    }
}

pub fn public_config(cfg: &BillingConfig) -> BillingPublicConfig {
    BillingPublicConfig {
        enabled: cfg.enabled,
        mode: cfg.mode.as_str(),
        providers: cfg.enabled_providers(),
        default_provider: cfg.default_provider.as_str(),
        paddle_client_token: cfg.paddle_client_token.clone(),
        paddle_env: if cfg.paddle_ready() {
            Some(cfg.mode.paddle_env())
        } else {
            None
        },
    }
}

pub async fn start_checkout(
    pool: &PgPool,
    cfg: &BillingConfig,
    account: &Account,
    req: &CheckoutRequest,
    provider: Provider,
) -> Result<CheckoutResponse, BillingError> {
    if !cfg.enabled {
        return Err(BillingError::Unavailable(
            "billing is disabled on this API (set BILLING_ENABLED=1)".into(),
        ));
    }
    let plan_id = req.plan_id.as_str();
    if !pricing::is_self_serve_offer(plan_id) {
        return Err(BillingError::BadRequest(format!(
            "offer `{plan_id}` is not sold via self-serve checkout"
        )));
    }
    if !cfg.provider_enabled(provider) {
        return Err(BillingError::BadRequest(format!(
            "provider `{}` is not configured for this API",
            provider.as_str()
        )));
    }

    let plan = db::plan_by_id(pool, plan_id)
        .await?
        .ok_or_else(|| BillingError::BadRequest(format!("unknown offer `{plan_id}`")))?;

    let books_id = parse_checkout_books_id(plan_id, req.books_id.as_deref())?;
    if plan_id == pricing::OFFER_LIVE_CLOUD && books_id.is_none() {
        return Err(BillingError::BadRequest(
            "live_cloud checkout needs books_id (which shop this purchase is for)".into(),
        ));
    }
    if let Some(bid) = books_id {
        require_owned_book(pool, account.account_id, bid).await?;
    }

    let (quota_gb, speed_mbps, list_paise, support_credit) =
        resolve_checkout_price(pool, account.account_id, books_id, req).await?;

    if matches!(provider, Provider::Paddle)
        && plan_id == pricing::OFFER_LIVE_CLOUD
        && cfg
            .paddle_product_id
            .as_ref()
            .map(|s| s.is_empty())
            .unwrap_or(true)
        && plan.paddle_price_id.is_none()
    {
        return Err(BillingError::BadRequest(
            "live_cloud Paddle checkout needs PADDLE_PRODUCT_ID (ad-hoc yearly amount) or a paddle_price_id on the offer row"
                .into(),
        ));
    }

    // The row is written before the gateway is asked: it is what holds a
    // support credit for this checkout (`db::reserve_checkout`).
    let checkout_id = Uuid::new_v4();
    let (list_paise, support_credit) = db::reserve_checkout(
        pool,
        checkout_id,
        account.account_id,
        plan_id,
        provider.as_str(),
        &CheckoutConfig {
            quota_gb,
            speed_mbps,
            price_inr_paise: list_paise,
            support_credit_paise: support_credit,
        },
        books_id,
    )
    .await?;
    let created = match provider {
        Provider::Mock => mock::create_checkout(cfg, checkout_id, account, &plan).await,
        Provider::Paddle => {
            paddle::create_checkout(
                cfg,
                checkout_id,
                account,
                &plan,
                list_paise,
                quota_gb,
                speed_mbps,
                support_credit,
                books_id,
            )
            .await
        }
    };
    let created = match created {
        Ok(created) => created,
        Err(e) => {
            // Free what the row reserved; the customer starts again.
            let _ = db::fail_checkout(pool, checkout_id).await;
            return Err(e);
        }
    };
    db::finish_checkout_start(pool, checkout_id, &created.external_id, &created.url).await?;

    let transaction_id = match provider {
        Provider::Paddle => Some(created.external_id.clone()),
        Provider::Mock => None,
    };

    Ok(CheckoutResponse {
        checkout_id: checkout_id.to_string(),
        provider: provider.as_str(),
        mode: cfg.mode.as_str(),
        url: created.url,
        plan_id: plan_id.to_string(),
        price_inr_paise: list_paise,
        quota_gb,
        speed_mbps,
        support_credit_paise: support_credit,
        transaction_id,
    })
}

async fn require_owned_book(
    pool: &PgPool,
    account_id: Uuid,
    books_id: Uuid,
) -> Result<(), BillingError> {
    match db::book_owner(pool, books_id).await? {
        Some(owner) if owner == account_id => Ok(()),
        Some(_) => Err(BillingError::BadRequest(
            "books_id belongs to another account".into(),
        )),
        None => Err(BillingError::BadRequest(
            "books_id is not registered — open/sync the shop once before buying cloud".into(),
        )),
    }
}

async fn resolve_checkout_price(
    pool: &PgPool,
    account_id: Uuid,
    books_id: Option<Uuid>,
    req: &CheckoutRequest,
) -> Result<(Option<i32>, Option<f64>, i64, i64), BillingError> {
    match req.plan_id.as_str() {
        pricing::OFFER_SUPPORT_ONLY => {
            // Standalone support is per shop when books_id is set. Another
            // shop's live cloud does not block this shop, and this shop's
            // live cloud already includes support.
            if let Some(bid) = books_id {
                if let Some(ent) = db::shop_entitlement_for(pool, bid).await? {
                    if ent.account_id == account_id
                        && ent.status == "active"
                        && ent_still_covering(ent.ends_at, ent.includes_live_cloud)
                    {
                        if ent.plan_id == pricing::OFFER_SUPPORT_ONLY {
                            return Err(BillingError::BadRequest(
                                "dedicated support is already active for this shop".into(),
                            ));
                        }
                        if ent.includes_live_cloud {
                            return Err(BillingError::BadRequest(
                                "dedicated support is already included in this shop's live cloud"
                                    .into(),
                            ));
                        }
                    }
                }
            } else if let Some(sub) = db::subscription_for(pool, account_id).await? {
                // Unscoped support stays an account template. It does not
                // rewrite a sibling shop row (no books_id → no shop write).
                if sub.status == "active" && sub_still_covering(&sub) {
                    if sub.plan_id == pricing::OFFER_SUPPORT_ONLY {
                        return Err(BillingError::BadRequest(
                            "dedicated support is already active — only one standalone support at a time"
                                .into(),
                        ));
                    }
                    if sub.plan_id == pricing::OFFER_LIVE_CLOUD
                        || sub.includes_live_cloud
                        || sub.support_included
                    {
                        return Err(BillingError::BadRequest(
                            "dedicated support is already included in your live cloud plan".into(),
                        ));
                    }
                }
            }
            Ok((None, None, pricing::support_only_paise(), 0))
        }
        pricing::OFFER_LIVE_CLOUD => {
            let live = pricing::normalize_live_config(
                req.quota_gb.unwrap_or(pricing::MIN_QUOTA_GB),
                req.speed_mbps.unwrap_or(pricing::MIN_SPEED_MBPS),
            )
            .map_err(BillingError::BadRequest)?;
            let breakdown = pricing::live_cloud_breakdown(LiveConfig {
                quota_gb: live.quota_gb,
                speed_mbps: live.speed_mbps,
            })
            .map_err(BillingError::BadRequest)?;
            // Credit only this shop's unused support-only year (or an
            // unattached account template when no shop row exists yet).
            let already_paid_support =
                unused_support_already_paid(pool, account_id, books_id).await?;
            let charge = (breakdown.total_paise - already_paid_support).max(0);
            Ok((
                Some(live.quota_gb),
                Some(live.speed_mbps),
                charge,
                already_paid_support,
            ))
        }
        other => Err(BillingError::BadRequest(format!(
            "offer `{other}` is not self-serve"
        ))),
    }
}

fn ent_still_covering(ends_at: Option<chrono::DateTime<Utc>>, includes_live_cloud: bool) -> bool {
    if includes_live_cloud {
        matches!(
            crate::entitlement::coverage(Utc::now(), ends_at),
            crate::entitlement::Coverage::Live
        )
    } else {
        match ends_at {
            None => true,
            Some(ends) => Utc::now() <= ends,
        }
    }
}

fn sub_still_covering(sub: &db::SubscriptionRow) -> bool {
    ent_still_covering(sub.ends_at, sub.includes_live_cloud)
}

/// Unused portion of this shop's standalone support-only year, in paise.
/// Never takes credit from a sibling shop.
async fn unused_support_already_paid(
    pool: &PgPool,
    account_id: Uuid,
    books_id: Option<Uuid>,
) -> Result<i64, BillingError> {
    let shop_rows = db::active_shop_books(pool, account_id).await?;
    let this_plan = match books_id {
        Some(bid) => db::shop_entitlement_for(pool, bid)
            .await?
            .filter(|e| e.account_id == account_id && e.status == "active")
            .map(|e| e.plan_id),
        None => None,
    };
    let account_support = db::subscription_for(pool, account_id)
        .await?
        .is_some_and(|s| {
            s.plan_id == pricing::OFFER_SUPPORT_ONLY
                && s.status == "active"
                && sub_still_covering(&s)
        });
    if !crate::entitlement::support_credit_applies(
        this_plan.as_deref(),
        account_support,
        shop_rows.len(),
    ) {
        return Ok(0);
    }
    let ends = if this_plan.as_deref() == Some(pricing::OFFER_SUPPORT_ONLY) {
        let Some(bid) = books_id else {
            return Ok(0);
        };
        db::shop_entitlement_for(pool, bid)
            .await?
            .and_then(|e| e.ends_at)
    } else {
        db::subscription_for(pool, account_id)
            .await?
            .and_then(|s| s.ends_at)
    };
    let Some(ends) = ends else {
        return Ok(0);
    };
    let days_left = (ends - Utc::now()).num_days();
    Ok(pricing::support_credit_paise(days_left))
}

/// After Paddle.js `checkout.completed`, confirm the paid transaction with
/// Paddle's API and activate. Works without inbound webhooks (no ngrok on LAN).
pub async fn confirm_paddle_transaction(
    pool: &PgPool,
    cfg: &BillingConfig,
    account: &Account,
    transaction_id: &str,
) -> Result<(String, Option<String>, Activation), BillingError> {
    if !cfg.enabled {
        return Err(BillingError::Unavailable("billing is disabled".into()));
    }
    if !cfg.provider_enabled(Provider::Paddle) {
        return Err(BillingError::Unavailable(
            "Paddle is not configured on this API".into(),
        ));
    }
    let data = paddle::fetch_transaction(cfg, transaction_id).await?;
    let status = data
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if status != "completed" && status != "paid" {
        return Err(BillingError::BadRequest(format!(
            "Paddle transaction is `{status}` — not paid yet"
        )));
    }
    let custom = data
        .get("custom_data")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    let account_id = custom
        .get("account_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
        .ok_or_else(|| BillingError::BadRequest("transaction missing account_id".into()))?;
    if account_id != account.account_id {
        return Err(BillingError::BadRequest(
            "transaction belongs to another account".into(),
        ));
    }
    let plan_id = custom
        .get("plan_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if !pricing::is_self_serve_offer(&plan_id) {
        return Err(BillingError::BadRequest(
            "transaction missing a sellable plan_id".into(),
        ));
    }
    let checkout_id = custom
        .get("checkout_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok());
    let sub_id = data
        .get("subscription_id")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let event_id = format!("paddle.confirm.{transaction_id}");
    let outcome = activate_subscription(
        pool,
        account_id,
        &plan_id,
        Provider::Paddle,
        sub_id.as_deref(),
        checkout_id,
        &event_id,
        data.clone(),
    )
    .await?;
    // The end date of the shop this payment was for; the account's template
    // row may by now describe another shop's purchase.
    let shop = match checkout_id {
        Some(cid) => db::checkout_by_id(pool, cid).await?.and_then(|c| c.books_id),
        None => None,
    };
    let shop_end = match shop {
        Some(bid) => db::shop_entitlement_for(pool, bid).await?.and_then(|e| e.ends_at),
        None => None,
    };
    let ends_at = match shop_end {
        Some(end) => Some(end.to_rfc3339()),
        None => db::subscription_for(pool, account_id)
            .await?
            .and_then(|s| s.ends_at.map(|t| t.to_rfc3339())),
    };
    Ok((plan_id, ends_at, outcome))
}

/// Sandbox-only completion for mock checkouts (local E2E without Paddle UI).
pub async fn complete_mock_checkout(
    pool: &PgPool,
    cfg: &BillingConfig,
    account: &Account,
    checkout_id: Uuid,
) -> Result<Activation, BillingError> {
    if !cfg.enabled {
        return Err(BillingError::Unavailable("billing is disabled".into()));
    }
    if !matches!(cfg.mode, BillingMode::Sandbox) {
        return Err(BillingError::BadRequest(
            "sandbox complete is only available when BILLING_MODE=sandbox".into(),
        ));
    }
    if !cfg.allow_mock || !cfg.provider_enabled(Provider::Mock) {
        return Err(BillingError::Unavailable(
            "mock sandbox complete requires BILLING_ALLOW_MOCK=1 (local only)".into(),
        ));
    }
    let checkout = db::checkout_by_id(pool, checkout_id)
        .await?
        .ok_or_else(|| BillingError::BadRequest("unknown checkout_id".into()))?;
    if checkout.account_id != account.account_id {
        return Err(BillingError::BadRequest(
            "checkout belongs to another account".into(),
        ));
    }
    if checkout.provider != Provider::Mock.as_str() {
        return Err(BillingError::BadRequest(
            "sandbox complete only works for mock checkouts; use the real gateway webhook otherwise"
                .into(),
        ));
    }
    if checkout.status == "completed" {
        return Ok(Activation::AlreadyActive);
    }
    // Event id must be unique per checkout — a global id made every later
    // sandbox complete a no-op (plans stayed Free forever).
    let event_id = format!("mock.sandbox.complete.{checkout_id}");
    activate_subscription(
        pool,
        account.account_id,
        &checkout.plan_id,
        Provider::Mock,
        Some(&format!("mock_sub_{checkout_id}")),
        Some(checkout_id),
        &event_id,
        serde_json::json!({ "checkout_id": checkout_id }),
    )
    .await
}

/// What an activation call came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activation {
    /// This call activated the checkout: the entitlement was written.
    Activated,
    /// The checkout (or this very event) was activated before; nothing
    /// changed. One payment arrives several times — the confirm call and a
    /// webhook per event type — and only the first may write.
    AlreadyActive,
    /// A payment for a checkout made before the shop's current entitlement
    /// began: recorded as completed, the entitlement left as it is. A person
    /// has to credit or refund it (see the warning in the log).
    Superseded,
}

/// Turn a paid checkout into the shop's entitlement. Everything is written
/// in one transaction — the event row, the shop row, the account's template
/// row and the checkout row — so a failure leaves nothing behind and the same
/// event can simply be sent again.
pub async fn activate_subscription(
    pool: &PgPool,
    account_id: Uuid,
    plan_id: &str,
    provider: Provider,
    external_subscription_id: Option<&str>,
    checkout_id: Option<Uuid>,
    event_id: &str,
    payload: serde_json::Value,
) -> Result<Activation, BillingError> {
    if !pricing::is_self_serve_offer(plan_id) {
        return Err(BillingError::BadRequest(
            "refusing to activate free/custom via billing event".into(),
        ));
    }
    if event_id.is_empty() || event_id.ends_with("_unknown") {
        return Err(BillingError::BadRequest("missing billing event id".into()));
    }
    if db::billing_event_processed(pool, provider.as_str(), event_id).await? {
        return Ok(Activation::AlreadyActive);
    }

    // Resolve the shop before anything is written. The write, when there is
    // one, names this books_id only.
    let checkout = match checkout_id {
        Some(cid) => db::checkout_by_id(pool, cid).await?,
        None => None,
    };
    let books_id = checkout
        .as_ref()
        .and_then(|c| c.books_id)
        .or_else(|| books_id_from_payload(&payload));
    if plan_id == pricing::OFFER_LIVE_CLOUD && books_id.is_none() {
        return Err(BillingError::BadRequest(
            "live_cloud activation needs books_id on the checkout".into(),
        ));
    }
    if let Some(bid) = books_id {
        require_owned_book(pool, account_id, bid).await?;
        crate::entitlement::assert_shop_write_isolated(bid, &[bid])
            .map_err(|m| BillingError::BadRequest(m.to_string()))?;
    }

    let (quota_gb, speed_mbps, support_included, configured_price) = match plan_id {
        pricing::OFFER_SUPPORT_ONLY => (
            None,
            None,
            true,
            Some(
                checkout
                    .as_ref()
                    .and_then(|c| c.price_inr_paise)
                    .unwrap_or_else(pricing::support_only_paise),
            ),
        ),
        pricing::OFFER_LIVE_CLOUD => {
            let gb = checkout
                .as_ref()
                .and_then(|c| c.quota_gb)
                .or_else(|| {
                    payload_field(&payload, "quota_gb")
                        .and_then(|v| v.as_i64())
                        .map(|v| v as i32)
                })
                .unwrap_or(pricing::MIN_QUOTA_GB);
            let mbps = checkout
                .as_ref()
                .and_then(|c| c.speed_mbps)
                .or_else(|| payload_field(&payload, "speed_mbps").and_then(|v| v.as_f64()))
                .unwrap_or(pricing::MIN_SPEED_MBPS);
            let live = pricing::normalize_live_config(gb, mbps).unwrap_or(LiveConfig {
                quota_gb: pricing::MIN_QUOTA_GB,
                speed_mbps: pricing::MIN_SPEED_MBPS,
            });
            let price = checkout
                .as_ref()
                .and_then(|c| c.price_inr_paise)
                .or_else(|| payload_field(&payload, "price_inr_paise").and_then(|v| v.as_i64()))
                .unwrap_or_else(|| {
                    pricing::live_cloud_breakdown(live)
                        .map(|b| b.total_paise)
                        .unwrap_or_else(|_| pricing::min_live_total_paise())
                });
            (
                Some(live.quota_gb),
                Some(live.speed_mbps),
                true,
                Some(price),
            )
        }
        _ => (None, None, false, None),
    };

    // From here on: together or not at all. An early return or an error
    // drops the transaction, which rolls everything back.
    let mut tx = pool.begin().await?;
    // One activation at a time per checkout.
    let locked = match checkout_id {
        Some(cid) => db::lock_checkout(&mut tx, cid).await?,
        None => None,
    };
    let inserted =
        db::record_billing_event(&mut tx, provider.as_str(), event_id, &payload).await?;
    if !inserted && db::billing_event_done(&mut tx, provider.as_str(), event_id).await? {
        return Ok(Activation::AlreadyActive);
    }
    // (`!inserted` and not processed: an activation an older build left half
    // written. It is finished now instead of being refused for ever.)
    if locked.as_ref().is_some_and(|(status, _)| status == "completed") {
        db::mark_billing_event_processed(&mut tx, provider.as_str(), event_id).await?;
        tx.commit().await?;
        return Ok(Activation::AlreadyActive);
    }
    let made_at = locked.as_ref().map(|(_, created_at)| *created_at);

    // A checkout made before the shop's current entitlement began must not
    // replace it (support-only paid after live cloud turned the shop's row
    // into support-only).
    if let (Some(bid), Some(made_at)) = (books_id, made_at) {
        let origin = db::shop_entitlement_origin(&mut tx, bid).await?;
        if origin.is_some_and(|origin| origin > made_at) {
            if let Some(cid) = checkout_id {
                db::mark_checkout_completed(&mut tx, cid).await?;
            }
            db::mark_billing_event_processed(&mut tx, provider.as_str(), event_id).await?;
            tx.commit().await?;
            tracing::warn!(
                %account_id,
                books_id = %bid,
                checkout_id = ?checkout_id,
                plan_id,
                "payment for a checkout older than the shop's current entitlement: nothing changed — credit or refund it by hand"
            );
            return Ok(Activation::Superseded);
        }
    }

    let now = Utc::now();
    let ends_at = now + Duration::days(365);
    // Shop row first. Account subscription is only the latest checkout
    // template and must not be the thing that moves a sibling's entitlement.
    if let Some(bid) = books_id {
        db::upsert_shop_entitlement(
            &mut tx,
            bid,
            account_id,
            plan_id,
            provider.as_str(),
            external_subscription_id,
            checkout_id,
            now,
            ends_at,
            quota_gb,
            speed_mbps,
            support_included,
            configured_price,
        )
        .await
        .map_err(shop_write_err)?;
    }
    // The template follows the latest checkout made, not the latest paid.
    let template_is_newer = match made_at {
        Some(made_at) => db::template_origin(&mut tx, account_id)
            .await?
            .is_some_and(|origin| origin > made_at),
        None => false,
    };
    if !template_is_newer {
        db::upsert_paid_subscription(
            &mut tx,
            account_id,
            plan_id,
            provider.as_str(),
            external_subscription_id,
            checkout_id,
            now,
            ends_at,
            quota_gb,
            speed_mbps,
            support_included,
            configured_price,
        )
        .await?;
    }
    if let Some(cid) = checkout_id {
        db::mark_checkout_completed(&mut tx, cid).await?;
    }
    db::mark_billing_event_processed(&mut tx, provider.as_str(), event_id).await?;
    tx.commit().await?;
    Ok(Activation::Activated)
}

fn parse_checkout_books_id(
    _plan_id: &str,
    raw: Option<&str>,
) -> Result<Option<Uuid>, BillingError> {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    Uuid::parse_str(s)
        .map(Some)
        .map_err(|_| BillingError::BadRequest("invalid books_id".into()))
}

fn payload_field<'a>(payload: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    let top = format!("/custom_data/{key}");
    let nested = format!("/data/custom_data/{key}");
    payload.pointer(&top).or_else(|| payload.pointer(&nested))
}

fn books_id_from_payload(payload: &serde_json::Value) -> Option<Uuid> {
    payload_field(payload, "books_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
}

fn shop_write_err(err: sqlx::Error) -> BillingError {
    let msg = err.to_string();
    if msg.contains(crate::entitlement::MSG_SIBLING_OVERWRITE)
        || msg.contains("another account")
        || msg.contains("not registered")
    {
        BillingError::BadRequest(msg)
    } else {
        BillingError::Upstream(msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paid_year_is_365_days_from_activation() {
        let start = Utc::now();
        let end = start + Duration::days(365);
        assert!(end > start);
        assert_eq!((end - start).num_days(), 365);
    }

    #[test]
    fn mock_requires_explicit_allow() {
        let cfg =
            BillingConfig::from_env_map([("BILLING_ENABLED", "1"), ("BILLING_MODE", "sandbox")]);
        assert!(cfg.enabled);
        assert!(!cfg.provider_enabled(Provider::Mock));
        let cfg = BillingConfig::from_env_map([
            ("BILLING_ENABLED", "1"),
            ("BILLING_MODE", "sandbox"),
            ("BILLING_ALLOW_MOCK", "1"),
        ]);
        assert!(cfg.provider_enabled(Provider::Mock));
        assert_eq!(cfg.default_provider, Provider::Mock);
    }

    #[test]
    fn paddle_enables_when_keys_present() {
        let cfg = BillingConfig::from_env_map([
            ("BILLING_ENABLED", "1"),
            ("BILLING_MODE", "sandbox"),
            ("PADDLE_API_KEY", "pdl_sdbx_x"),
            ("PADDLE_WEBHOOK_SECRET", "pdl_ntfsec_x"),
            ("PADDLE_CLIENT_TOKEN", "test_x"),
            ("BILLING_DEFAULT_PROVIDER", "paddle"),
        ]);
        assert_eq!(cfg.default_provider, Provider::Paddle);
        assert!(cfg.provider_enabled(Provider::Paddle));
        assert!(!cfg.provider_enabled(Provider::Mock));
        assert!(Provider::parse("stripe").is_none());
    }
}
