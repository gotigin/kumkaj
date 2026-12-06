//! The wire contract, asked over HTTP: the whole router on a loopback port,
//! a real Postgres behind it, mock billing, no provider and no mail.
//!
//! Not part of a plain `cargo test` (they need an empty local database):
//!
//! ```text
//! KHAYNJO_TEST_DATABASE_URL=postgres://… cargo test -- --ignored pg_ --test-threads=1
//! ```

use std::sync::{Arc, Once};

use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, Mac};
use serde_json::{json, Value};
use sha2::Sha256;
use sqlx::PgPool;
use uuid::Uuid;

use crate::billing::BillingConfig;
use crate::mail::MailConfig;
use crate::{db, AppState};

const MOCK_BILLING: &[(&str, &str)] = &[
    ("BILLING_ENABLED", "1"),
    ("BILLING_MODE", "sandbox"),
    ("BILLING_ALLOW_MOCK", "1"),
];

struct Api {
    base: String,
    pool: PgPool,
    http: reqwest::Client,
}

/// What came back: the status and the body as sent.
type Got = (u16, String);

impl Api {
    /// Serve the router on a free loopback port. `billing` is the service's
    /// billing configuration, given as pairs so nothing is read from (or
    /// written to) the environment.
    async fn start(billing: &[(&str, &str)]) -> Api {
        // Sign-in for these tests is the debug-build dev token
        // (`Bearer dev:<uid>:<email>`); no Firebase, no network.
        static DEV_TOKENS: Once = Once::new();
        DEV_TOKENS.call_once(|| std::env::set_var("DEV_AUTH_BYPASS", "1"));

        let url = std::env::var("KHAYNJO_TEST_DATABASE_URL")
            .expect("set KHAYNJO_TEST_DATABASE_URL to an empty local Postgres database");
        let pool = db::connect_and_migrate(&url).await.expect("connect + migrate");
        let state = Arc::new(AppState {
            pool: pool.clone(),
            product_code: "khaynjo",
            firebase_project_id: "test-project".into(),
            verifier: crate::auth::FirebaseVerifier::new("test-project".into()),
            billing: Some(BillingConfig::from_env_map(billing.iter().copied())),
            mail: MailConfig {
                enabled: false,
                from: "noreply@example.test".into(),
                company_name: "Company".into(),
                brand_name: "Brand".into(),
                product_name: "Product".into(),
                account_url: "http://127.0.0.1/account".into(),
                smtp_url: None,
            },
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move {
            axum::serve(listener, crate::app(state)).await.unwrap();
        });
        Api {
            base,
            pool,
            http: reqwest::Client::builder().no_proxy().build().unwrap(),
        }
    }

    async fn send(&self, method: &str, path: &str, who: Option<&str>, body: Option<Value>) -> Got {
        let mut req = self
            .http
            .request(method.parse().unwrap(), format!("{}{path}", self.base));
        if let Some(who) = who {
            req = req.header("Authorization", format!("Bearer dev:{who}:{who}@example.test"));
        }
        if let Some(body) = body {
            req = req.json(&body);
        }
        let res = req.send().await.unwrap();
        (res.status().as_u16(), res.text().await.unwrap())
    }

    /// A request whose headers and body are given as they go on the wire.
    async fn send_raw(&self, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> Got {
        let mut req = self
            .http
            .request(method.parse().unwrap(), format!("{}{path}", self.base))
            .body(body.to_string());
        for (name, value) in headers {
            req = req.header(*name, *value);
        }
        let res = req.send().await.unwrap();
        (res.status().as_u16(), res.text().await.unwrap())
    }

    /// A 2xx answer, as JSON.
    async fn ok(&self, method: &str, path: &str, who: &str, body: Option<Value>) -> Value {
        let (status, text) = self.send(method, path, Some(who), body).await;
        assert!((200..300).contains(&status), "{method} {path}: {status} {text}");
        serde_json::from_str(&text).unwrap_or_else(|_| panic!("{method} {path}: not JSON: {text}"))
    }

    async fn account_id(&self, who: &str) -> Uuid {
        let me = self.ok("GET", "/v1/me", who, None).await;
        Uuid::parse_str(me["account_id"].as_str().unwrap()).unwrap()
    }

    /// `POST /v1/sync/books` for `shop`, with a name or `null`.
    async fn ensure(&self, who: &str, shop: Uuid, name: Value) -> Got {
        let body = json!({ "books_id": shop, "display_name": name });
        self.send("POST", "/v1/sync/books", Some(who), Some(body)).await
    }

    /// Register a new shop for `who`.
    async fn shop(&self, who: &str, name: Option<&str>) -> Uuid {
        let id = Uuid::new_v4();
        let (status, text) = self.ensure(who, id, json!(name)).await;
        assert_eq!(status, 201, "{text}");
        id
    }

    /// A shop's stored name and when its row last changed.
    async fn shop_row(&self, shop: Uuid) -> (Option<String>, DateTime<Utc>) {
        sqlx::query_as("SELECT display_name, updated_at FROM books WHERE books_id = $1")
            .bind(shop)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn device(&self, who: &str, shop: Uuid) -> Uuid {
        let id = Uuid::new_v4();
        self.ok("POST", &format!("/v1/sync/books/{shop}/devices"), who, Some(json!({ "device_id": id })))
            .await;
        id
    }

    /// Give `shop` an entitlement row that ends at `ends_at`.
    async fn entitle(&self, who: &str, shop: Uuid, plan: &str, ends_at: DateTime<Utc>) {
        let account = self.account_id(who).await;
        let mut conn = self.pool.acquire().await.unwrap();
        db::upsert_shop_entitlement(
            &mut conn,
            shop,
            account,
            plan,
            "mock",
            None,
            None,
            Utc::now() - Duration::days(400),
            ends_at,
            (plan == "live_cloud").then_some(10),
            (plan == "live_cloud").then_some(2.5),
            true,
            None,
        )
        .await
        .unwrap();
    }

    /// Buy through the API itself: mock checkout, then sandbox complete.
    async fn buy(&self, who: &str, body: Value) -> Value {
        let checkout = self.ok("POST", "/v1/billing/checkout", who, Some(body)).await;
        self.ok(
            "POST",
            "/v1/billing/sandbox/complete",
            who,
            Some(json!({ "checkout_id": checkout["checkout_id"] })),
        )
        .await
    }

    /// A Paddle webhook call, signed with `secret`.
    async fn webhook(&self, secret: &str, body: &str) -> Got {
        let ts = Utc::now().timestamp();
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(format!("{ts}:{body}").as_bytes());
        let signature = format!("ts={ts};h1={}", hex::encode(mac.finalize().into_bytes()));
        self.send_raw("POST", "/v1/billing/webhooks/paddle", &[("Paddle-Signature", signature.as_str())], body)
            .await
    }

    async fn sql(&self, statement: &str) {
        sqlx::query(statement).execute(&self.pool).await.unwrap();
    }
}

fn someone(role: &str) -> String {
    format!("{role}-{}", Uuid::new_v4().simple())
}

fn days_ago(days: i64) -> DateTime<Utc> {
    Utc::now() - Duration::days(days)
}

/// The contract for every refusal: a JSON object of exactly `error` (a
/// sentence) and `code` (stable, snake_case). Gives back the code.
fn refusal_code(what: &str, got: &Got) -> String {
    let (status, text) = got;
    assert!(!(200..300).contains(status), "{what}: was not refused ({status} {text})");
    let body: Value = serde_json::from_str(text)
        .unwrap_or_else(|_| panic!("{what}: {status} with a body that is not JSON: {text:?}"));
    let object = body
        .as_object()
        .unwrap_or_else(|| panic!("{what}: {status} body is not an object: {text}"));
    let error = object.get("error").and_then(Value::as_str).unwrap_or("");
    let code = object.get("code").and_then(Value::as_str).unwrap_or("");
    assert!(!error.trim().is_empty(), "{what}: {status} without an \"error\" sentence: {text}");
    assert!(!code.is_empty(), "{what}: {status} without a \"code\": {text}");
    assert!(
        code.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'),
        "{what}: code {code:?} is not snake_case"
    );
    assert_eq!(object.len(), 2, "{what}: the refusal carries more than error + code: {text}");
    code.to_string()
}

#[track_caller]
fn refused(what: &str, got: Got, status: u16, code: &str) {
    let got_code = refusal_code(what, &got);
    assert_eq!((got.0, got_code.as_str()), (status, code), "{what}: {}", got.1);
}

/// Every refusal of every route is `{"error", "code"}`. The sync routes used
/// to answer plain text (the app could only show "Cloud HTTP 402"), billing
/// answered without a code, and a database failure sent the database's own
/// words to the client.
#[tokio::test]
#[ignore = "needs Postgres: KHAYNJO_TEST_DATABASE_URL"]
async fn pg_every_refusal_is_json_with_a_code() {
    let api = &Api::start(MOCK_BILLING).await;
    let (owner, stranger) = (someone("owner"), someone("stranger"));
    let (owner, stranger) = (owner.as_str(), stranger.as_str());
    let unpaid = api.shop(owner, Some("Unpaid")).await;
    let theirs = api.shop(stranger, Some("Theirs")).await;
    let nowhere = Uuid::new_v4();
    let any_device = json!({ "device_id": Uuid::new_v4() });
    let push_nothing = json!({ "device_id": Uuid::new_v4(), "events": [] });

    // --- Not signed in: every route but /healthz.
    let b = format!("/v1/sync/books/{unpaid}");
    let routes: Vec<(&str, String, Option<Value>)> = vec![
        ("GET", "/v1/me".into(), None),
        ("GET", "/v1/plans".into(), None),
        ("GET", "/v1/pricing".into(), None),
        ("GET", "/v1/me/subscription".into(), None),
        ("GET", "/v1/billing/config".into(), None),
        ("POST", "/v1/billing/checkout".into(), Some(json!({ "plan_id": "live_cloud" }))),
        ("POST", "/v1/billing/confirm".into(), Some(json!({ "transaction_id": "txn_x" }))),
        ("POST", "/v1/billing/sandbox/complete".into(), Some(json!({ "checkout_id": nowhere }))),
        ("GET", "/v1/sync/books".into(), None),
        ("POST", "/v1/sync/books".into(), Some(json!({}))),
        ("GET", format!("{b}/fingerprint"), None),
        ("POST", format!("{b}/devices"), Some(any_device.clone())),
        ("POST", format!("{b}/lease"), Some(any_device.clone())),
        ("POST", format!("{b}/push"), Some(push_nothing.clone())),
        ("GET", format!("{b}/pull"), None),
        ("GET", format!("{b}/status"), None),
        ("DELETE", b.clone(), None),
    ];
    let as_json = ("Content-Type", "application/json");
    for (method, path, body) in &routes {
        let what = format!("{method} {path} without a token");
        refused(&what, api.send(method, path, None, body.clone()).await, 401, "unauthorized");
        let raw = body.clone().unwrap_or(Value::Null).to_string();
        let got = api
            .send_raw(method, path, &[("Authorization", "Bearer nonsense"), as_json], &raw)
            .await;
        assert!(
            !got.1.contains("header"),
            "{method} {path}: the token library's words reached the client: {}",
            got.1
        );
        refused(&format!("{method} {path} with a bad token"), got, 401, "unauthorized");
    }
    assert_eq!(api.send("GET", "/healthz", None, None).await.0, 200);

    // --- No such route, wrong method.
    refused("unknown route", api.send("GET", "/v1/nothing", Some(owner), None).await, 404, "not_found");
    refused("wrong method", api.send("DELETE", "/v1/me", Some(owner), None).await, 405, "method_not_allowed");

    // --- A body or query the route cannot read (statuses as axum gives them).
    let devices = format!("{b}/devices");
    let token = format!("Bearer dev:{owner}:{owner}@example.test");
    let auth = ("Authorization", token.as_str());
    refused("broken JSON", api.send_raw("POST", &devices, &[auth, as_json], "{not json").await, 400, "bad_request");
    refused("a field missing", api.send_raw("POST", &devices, &[auth, as_json], "{}").await, 422, "bad_request");
    refused("no content type", api.send_raw("POST", &devices, &[auth], "{}").await, 415, "bad_request");
    refused(
        "a query that is not a number",
        api.send("GET", &format!("{b}/pull?after_seq=abc"), Some(owner), None).await,
        400,
        "bad_request",
    );

    refused(
        "a path that is not text",
        api.send("GET", "/v1/sync/books/%FF/status", Some(owner), None).await,
        400,
        "bad_request",
    );

    // --- Sync: ids, ownership.
    for (method, tail, body) in [
        ("GET", "/fingerprint", None),
        ("POST", "/devices", Some(any_device.clone())),
        ("POST", "/lease", Some(any_device.clone())),
        ("POST", "/push", Some(push_nothing.clone())),
        ("GET", "/pull", None),
        ("GET", "/status", None),
        ("DELETE", "", None),
    ] {
        for (shop, status, code) in [
            ("not-an-id".to_string(), 400, "bad_request"),
            (nowhere.to_string(), 404, "books_not_found"),
            // another account's shop is "not found", never "exists, not yours"
            (theirs.to_string(), 404, "books_not_found"),
        ] {
            let got = api
                .send(method, &format!("/v1/sync/books/{shop}{tail}"), Some(owner), body.clone())
                .await;
            refused(&format!("{method} …{tail} for {shop}"), got, status, code);
        }
    }
    let ensure = |body: Value| api.send("POST", "/v1/sync/books", Some(owner), Some(body));
    refused("ensure: not an id", ensure(json!({ "books_id": "not-an-id" })).await, 400, "bad_request");
    refused("ensure: another account's shop", ensure(json!({ "books_id": theirs })).await, 409, "books_other_account");
    let post = |path: String, body: Value| async move { api.send("POST", &path, Some(owner), Some(body)).await };
    refused(
        "register: not a device id",
        post(devices.clone(), json!({ "device_id": "till-1" })).await,
        400,
        "bad_request",
    );

    // --- Sync: the entitlement gate.
    refused("unpaid lease", post(format!("{b}/lease"), any_device.clone()).await, 402, "no_entitlement");
    refused("unpaid push", post(format!("{b}/push"), push_nothing.clone()).await, 402, "no_entitlement");
    refused("unpaid pull", api.send("GET", &format!("{b}/pull"), Some(owner), None).await, 402, "no_entitlement");
    let support = api.shop(owner, Some("Support only")).await;
    api.entitle(owner, support, "support_only", Utc::now() + Duration::days(200)).await;
    refused(
        "support-only pull",
        api.send("GET", &format!("/v1/sync/books/{support}/pull"), Some(owner), None).await,
        403,
        "no_live_sync",
    );
    let lapsing = api.shop(owner, Some("Lapsing")).await;
    let l = format!("/v1/sync/books/{lapsing}");
    api.entitle(owner, lapsing, "live_cloud", days_ago(45)).await;
    refused("retrieve-only push", post(format!("{l}/push"), push_nothing.clone()).await, 402, "retrieve_only");
    refused("retrieve-only lease", post(format!("{l}/lease"), any_device.clone()).await, 402, "retrieve_only");
    assert_eq!(
        api.send("GET", &format!("{l}/pull"), Some(owner), None).await.0,
        200,
        "retrieve-only: pull stays open"
    );
    api.entitle(owner, lapsing, "live_cloud", days_ago(70)).await;
    refused("ended pull", api.send("GET", &format!("{l}/pull"), Some(owner), None).await, 402, "ended");
    refused("ended push", post(format!("{l}/push"), push_nothing.clone()).await, 402, "ended");

    // --- Sync: devices, lease, batch — on a paid shop.
    let live = api.shop(owner, Some("Live")).await;
    let v = format!("/v1/sync/books/{live}");
    api.entitle(owner, live, "live_cloud", Utc::now() + Duration::days(300)).await;
    refused(
        "lease for a device never registered",
        post(format!("{v}/lease"), any_device.clone()).await,
        400,
        "device_not_registered",
    );
    refused("lease: not a device id", post(format!("{v}/lease"), json!({ "device_id": "till-1" })).await, 400, "bad_request");
    refused(
        "push: not a device id",
        post(format!("{v}/push"), json!({ "device_id": "till-1", "events": [] })).await,
        400,
        "bad_request",
    );
    let till = api.device(owner, live).await;
    let other = api.device(owner, live).await;
    let gone = api.device(owner, live).await;
    let held = api.ok("POST", &format!("{v}/lease"), owner, Some(json!({ "device_id": till }))).await;
    assert_eq!(held["ok"], json!(true));
    refused(
        "push while another device holds the lease",
        post(format!("{v}/push"), json!({ "device_id": other, "events": [] })).await,
        409,
        "lease_held",
    );
    let too_many: Vec<Value> = (0..201)
        .map(|n| json!({ "event_id": Uuid::new_v4(), "event_type": "sale.finalize", "payload": { "n": n } }))
        .collect();
    refused(
        "201 events in one push",
        post(format!("{v}/push"), json!({ "device_id": till, "events": too_many })).await,
        400,
        "batch_too_large",
    );
    api.sql(&format!("UPDATE devices SET revoked_at = now() WHERE books_id = '{live}' AND device_id = '{gone}'"))
        .await;
    refused("register a revoked device", post(format!("{v}/devices"), json!({ "device_id": gone })).await, 403, "device_revoked");
    refused(
        "push from a revoked device",
        post(format!("{v}/push"), json!({ "device_id": gone, "events": [] })).await,
        403,
        "device_revoked",
    );

    // --- A database failure: logged, never sent.
    let tag = live.simple().to_string();
    api.sql(&format!(
        "CREATE FUNCTION fail_{tag}() RETURNS trigger AS $$ BEGIN RAISE EXCEPTION 'disk full'; END $$ LANGUAGE plpgsql"
    ))
    .await;
    api.sql(&format!(
        "CREATE TRIGGER fail_{tag} BEFORE INSERT ON devices FOR EACH ROW WHEN (NEW.books_id = '{live}') EXECUTE FUNCTION fail_{tag}()"
    ))
    .await;
    let got = post(format!("{v}/devices"), any_device.clone()).await;
    api.sql(&format!("DROP TRIGGER fail_{tag} ON devices")).await;
    assert!(!got.1.contains("disk full"), "the database's words reached the client: {}", got.1);
    refused("a database failure in a sync route", got, 500, "internal");

    // --- Billing: checkout.
    let checkout = |body: Value| api.send("POST", "/v1/billing/checkout", Some(owner), Some(body));
    refused("an offer that is not sold", checkout(json!({ "plan_id": "steady" })).await, 400, "unknown_offer");
    refused("free through checkout", checkout(json!({ "plan_id": "free" })).await, 400, "unknown_offer");
    refused(
        "a provider that does not exist",
        checkout(json!({ "plan_id": "live_cloud", "books_id": unpaid, "provider": "stripe" })).await,
        400,
        "bad_request",
    );
    refused(
        "a provider that is not set up",
        checkout(json!({ "plan_id": "live_cloud", "books_id": unpaid, "provider": "paddle" })).await,
        400,
        "provider_unavailable",
    );
    refused("live cloud without a shop", checkout(json!({ "plan_id": "live_cloud" })).await, 400, "books_id_required");
    refused(
        "a shop id that is not an id",
        checkout(json!({ "plan_id": "live_cloud", "books_id": "my shop" })).await,
        400,
        "invalid_books_id",
    );
    refused(
        "a shop the cloud has never seen",
        checkout(json!({ "plan_id": "live_cloud", "books_id": nowhere })).await,
        400,
        "books_not_registered",
    );
    refused(
        "another account's shop",
        checkout(json!({ "plan_id": "live_cloud", "books_id": theirs })).await,
        400,
        "books_other_account",
    );
    refused(
        "an absurd speed",
        checkout(json!({ "plan_id": "live_cloud", "books_id": unpaid, "speed_mbps": 1e19 })).await,
        400,
        "price_out_of_range",
    );
    refused(
        "a quota under the minimum",
        checkout(json!({ "plan_id": "live_cloud", "books_id": unpaid, "quota_gb": 1 })).await,
        400,
        "price_out_of_range",
    );
    refused(
        "support for a shop whose live cloud includes it",
        checkout(json!({ "plan_id": "support_only", "books_id": live })).await,
        400,
        "support_included",
    );
    refused(
        "support for a shop that has it",
        checkout(json!({ "plan_id": "support_only", "books_id": support })).await,
        400,
        "support_already_active",
    );

    // --- Billing: sandbox complete, confirm, webhook.
    let complete = |who: &'static str, id: Value| {
        let who = if who == "owner" { owner } else { stranger };
        api.send("POST", "/v1/billing/sandbox/complete", Some(who), Some(json!({ "checkout_id": id })))
    };
    refused("complete: not an id", complete("owner", json!("c1")).await, 400, "bad_request");
    refused("complete: unknown checkout", complete("owner", json!(nowhere)).await, 400, "checkout_not_found");
    let pending = api
        .ok("POST", "/v1/billing/checkout", owner, Some(json!({ "plan_id": "live_cloud", "books_id": unpaid })))
        .await["checkout_id"]
        .clone();
    refused(
        "complete: another account's checkout",
        complete("stranger", pending.clone()).await,
        400,
        "checkout_other_account",
    );
    refused(
        "confirm without Paddle",
        post("/v1/billing/confirm".into(), json!({ "transaction_id": "txn_01hv8gq3318ktkfengj2r75gfx" })).await,
        503,
        "provider_unavailable",
    );
    refused(
        "the Paddle webhook without Paddle",
        api.send("POST", "/v1/billing/webhooks/paddle", None, Some(json!({}))).await,
        503,
        "provider_unavailable",
    );

    // --- A database failure while a payment is activated (502 as before).
    api.sql(&format!(
        "CREATE TRIGGER fail_{tag} BEFORE INSERT ON shop_entitlements FOR EACH ROW WHEN (NEW.books_id = '{unpaid}') EXECUTE FUNCTION fail_{tag}()"
    ))
    .await;
    let got = complete("owner", pending.clone()).await;
    api.sql(&format!("DROP TRIGGER fail_{tag} ON shop_entitlements")).await;
    api.sql(&format!("DROP FUNCTION fail_{tag}()")).await;
    assert!(!got.1.contains("disk full"), "the database's words reached the client: {}", got.1);
    refused("a database failure while activating", got, 502, "gateway");
    // Nothing was left behind: the same call now activates.
    let done = complete("owner", pending.clone()).await;
    assert_eq!(done.0, 200, "{}", done.1);
    assert_eq!(serde_json::from_str::<Value>(&done.1).unwrap()["plan_id"], json!("live_cloud"));

    // --- Billing switched off.
    let off = Api::start(&[("BILLING_ENABLED", "0")]).await;
    let off_post = |path: &'static str, who: Option<&'static str>, body: Value| {
        let who = who.map(|_| owner);
        off.send("POST", path, who, Some(body))
    };
    refused(
        "checkout, billing off",
        off_post("/v1/billing/checkout", Some("owner"), json!({ "plan_id": "live_cloud", "books_id": unpaid })).await,
        503,
        "billing_disabled",
    );
    refused(
        "confirm, billing off",
        off_post("/v1/billing/confirm", Some("owner"), json!({ "transaction_id": "txn_x" })).await,
        503,
        "billing_disabled",
    );
    refused(
        "complete, billing off",
        off_post("/v1/billing/sandbox/complete", Some("owner"), json!({ "checkout_id": nowhere })).await,
        503,
        "billing_disabled",
    );
    refused("webhook, billing off", off_post("/v1/billing/webhooks/paddle", None, json!({})).await, 503, "billing_disabled");

    // --- The Paddle webhook, with a signing secret only (no API key: nothing
    // here can reach Paddle).
    let secret = "pdl_ntfsec_test";
    let hooked = Api::start(&[
        ("BILLING_ENABLED", "1"),
        ("BILLING_MODE", "sandbox"),
        ("PADDLE_WEBHOOK_SECRET", secret),
    ])
    .await;
    let hook = "/v1/billing/webhooks/paddle";
    refused("webhook without a signature", hooked.send_raw("POST", hook, &[], "{}").await, 400, "bad_request");
    let got = hooked
        .send_raw("POST", hook, &[("Paddle-Signature", "ts=1700000000;h1=00")], "{}")
        .await;
    assert!(!got.1.contains("tolerance"), "why a signature failed is for the log: {}", got.1);
    refused("webhook with a stale signature", got, 400, "bad_request");
    refused("a signed body that is not JSON", hooked.webhook(secret, "not json").await, 400, "bad_request");
    let event = |plan: &str, shop: Uuid| {
        json!({
            "event_id": format!("evt_{}", Uuid::new_v4().simple()),
            "event_type": "transaction.completed",
            "data": { "custom_data": { "account_id": Uuid::new_v4(), "plan_id": plan, "books_id": shop } }
        })
        .to_string()
    };
    refused(
        "a webhook for an offer that is not sold",
        hooked.webhook(secret, &event("custom", unpaid)).await,
        400,
        "unknown_offer",
    );
    refused(
        "a webhook for a shop the cloud has never seen",
        hooked.webhook(secret, &event("live_cloud", nowhere)).await,
        400,
        "books_not_registered",
    );
}

/// A shop's entitlement is readable — by its owner, whatever its state, and
/// by no one else. Nothing returned it before: `/v1/me/subscription` is the
/// account's last checkout, not a shop.
#[tokio::test]
#[ignore = "needs Postgres: KHAYNJO_TEST_DATABASE_URL"]
async fn pg_a_shop_reads_its_own_entitlement() {
    let api = &Api::start(MOCK_BILLING).await;
    let (owner, stranger) = (someone("owner"), someone("stranger"));
    let (owner, stranger) = (owner.as_str(), stranger.as_str());
    let paid = api.shop(owner, Some("Paid")).await;
    let unpaid = api.shop(owner, Some("Unpaid")).await;
    api.buy(owner, json!({ "plan_id": "live_cloud", "books_id": paid, "quota_gb": 20, "speed_mbps": 3.0 }))
        .await;

    let find = |list: &Value, shop: Uuid| -> Value {
        list["books"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["books_id"] == json!(shop))
            .cloned()
            .unwrap_or(Value::Null)
    };
    let list = api.ok("GET", "/v1/sync/books", owner, None).await;
    assert_eq!(list["books"].as_array().unwrap().len(), 2);
    let book = find(&list, paid);
    assert_eq!(book["display_name"], json!("Paid"));
    let ent = &book["entitlement"];
    assert_eq!(ent["plan_id"], json!("live_cloud"), "the list does not carry the shop's entitlement: {book}");
    assert_eq!(ent["includes_live_cloud"], json!(true));
    assert_eq!(ent["includes_support"], json!(true));
    assert_eq!(ent["state"], json!("live"));
    assert_eq!(ent["quota_gb"], json!(20));
    assert_eq!(ent["speed_mbps"], json!(3.0));
    let ends = DateTime::parse_from_rfc3339(ent["ends_at"].as_str().expect("ends_at")).unwrap();
    assert!(ends.with_timezone(&Utc) > Utc::now() + Duration::days(360));
    assert_eq!(ent.as_object().unwrap().len(), 7, "{ent}");
    assert_eq!(book["messaging_allowed"], json!(true));
    // The shop nothing was bought for: null, and it says so.
    let book = find(&list, unpaid);
    assert!(book.as_object().unwrap().contains_key("entitlement"), "{book}");
    assert_eq!(book["entitlement"], Value::Null);
    assert_eq!(book["messaging_allowed"], json!(false));

    // Status carries the same, and the shop's name.
    let status = api.ok("GET", &format!("/v1/sync/books/{paid}/status"), owner, None).await;
    assert_eq!(status["entitlement"], find(&list, paid)["entitlement"]);
    assert_eq!(status["messaging_allowed"], json!(true));
    assert_eq!(status["display_name"], json!("Paid"));
    assert_eq!(status["books_id"], json!(paid));
    for kept in ["event_count", "head_seq", "has_data", "quarantine_count", "lease"] {
        assert!(status.as_object().unwrap().contains_key(kept), "status lost {kept}: {status}");
    }
    let status = api.ok("GET", &format!("/v1/sync/books/{unpaid}/status"), owner, None).await;
    assert_eq!(status["entitlement"], Value::Null);
    assert_eq!(status["messaging_allowed"], json!(false));
    assert_eq!(status["display_name"], json!("Unpaid"));

    // Another account sees neither shop, and cannot ask about one.
    let theirs = api.ok("GET", "/v1/sync/books", stranger, None).await;
    assert_eq!(theirs["books"], json!([]));
    for shop in [paid, unpaid] {
        refused(
            "status of another account's shop",
            api.send("GET", &format!("/v1/sync/books/{shop}/status"), Some(stranger), None).await,
            404,
            "books_not_found",
        );
    }

    // After the term: each window is named, and reading stays open.
    for (ended_days_ago, state, messaging) in [(20, "grace", true), (45, "retrieve_only", false), (70, "ended", false)] {
        api.entitle(owner, paid, "live_cloud", days_ago(ended_days_ago)).await;
        let book = find(&api.ok("GET", "/v1/sync/books", owner, None).await, paid);
        assert_eq!(book["entitlement"]["state"], json!(state), "{ended_days_ago} days after the end");
        assert_eq!(book["messaging_allowed"], json!(messaging), "{state}");
        let status = api.ok("GET", &format!("/v1/sync/books/{paid}/status"), owner, None).await;
        assert_eq!(status["entitlement"]["state"], json!(state));
        assert_eq!(status["messaging_allowed"], json!(messaging));
    }

    // Support only: a live term, no live cloud, no messaging.
    api.buy(owner, json!({ "plan_id": "support_only", "books_id": unpaid })).await;
    let book = find(&api.ok("GET", "/v1/sync/books", owner, None).await, unpaid);
    let ent = &book["entitlement"];
    assert_eq!(
        (&ent["plan_id"], &ent["includes_live_cloud"], &ent["includes_support"], &ent["state"]),
        (&json!("support_only"), &json!(false), &json!(true), &json!("live"))
    );
    assert_eq!((&ent["quota_gb"], &ent["speed_mbps"]), (&Value::Null, &Value::Null));
    assert_eq!(book["messaging_allowed"], json!(false));
}

/// `POST /v1/sync/books` keeps the shop's name: stored when given, real and
/// different; never blanked, never longer than 120 characters, never by
/// another account.
#[tokio::test]
#[ignore = "needs Postgres: KHAYNJO_TEST_DATABASE_URL"]
async fn pg_ensure_stores_a_changed_shop_name() {
    let api = &Api::start(MOCK_BILLING).await;
    let (owner, stranger) = (someone("owner"), someone("stranger"));
    let (owner, stranger) = (owner.as_str(), stranger.as_str());

    // A new shop: the name as a person would read it.
    let shop = api.shop(owner, Some("  Tea Stall  ")).await;
    assert_eq!(api.shop_row(shop).await.0.as_deref(), Some("Tea Stall"));
    // A new shop with no real name has none.
    let blank = api.shop(owner, Some("   ")).await;
    assert_eq!(api.shop_row(blank).await.0, None);

    // No name, an empty one, spaces, the same one: nothing changes.
    let before = api.shop_row(shop).await;
    for name in [Value::Null, json!(""), json!("   "), json!("Tea Stall"), json!(" Tea Stall ")] {
        let got = api.ensure(owner, shop, name.clone()).await;
        assert_eq!(got.0, 200, "{}", got.1);
        assert_eq!(serde_json::from_str::<Value>(&got.1).unwrap()["created"], json!(false));
        assert_eq!(api.shop_row(shop).await, before, "ensure with name {name} changed the shop's row");
    }

    // A different name is stored.
    assert_eq!(api.ensure(owner, shop, json!("Tea Stall & Snacks")).await.0, 200);
    let after = api.shop_row(shop).await;
    assert_eq!(after.0.as_deref(), Some("Tea Stall & Snacks"));
    assert!(after.1 > before.1);
    let list = api.ok("GET", "/v1/sync/books", owner, None).await;
    let names: Vec<&Value> = list["books"].as_array().unwrap().iter().map(|b| &b["display_name"]).collect();
    assert!(names.contains(&&json!("Tea Stall & Snacks")), "{names:?}");

    // 120 characters at most — characters, not bytes.
    assert_eq!(api.ensure(owner, shop, json!("x".repeat(200))).await.0, 200);
    assert_eq!(api.shop_row(shop).await.0.unwrap(), "x".repeat(120));
    assert_eq!(api.ensure(owner, shop, json!("ચ".repeat(130))).await.0, 200);
    assert_eq!(api.shop_row(shop).await.0.unwrap(), "ચ".repeat(120));

    // Another account changes nothing.
    refused(
        "ensure by another account",
        api.ensure(stranger, shop, json!("Mine now")).await,
        409,
        "books_other_account",
    );
    assert_eq!(api.shop_row(shop).await.0.unwrap(), "ચ".repeat(120));
}

/// Orientation is gated on the shop's entitlement: `fingerprint` like pull.
/// Registering (ensure, device) and reading the state (list, status) stay
/// open — a shop registers before it can buy, and has to learn it is unpaid.
#[tokio::test]
#[ignore = "needs Postgres: KHAYNJO_TEST_DATABASE_URL"]
async fn pg_fingerprint_is_gated_like_pull() {
    let api = &Api::start(MOCK_BILLING).await;
    let owner = someone("owner");
    let owner = owner.as_str();
    let shop = api.shop(owner, Some("Shop")).await;
    let b = format!("/v1/sync/books/{shop}");
    let path = format!("{b}/fingerprint");
    let fingerprint = || api.send("GET", &path, Some(owner), None);

    // Unpaid: registering and reading are open, orientation is not.
    api.device(owner, shop).await;
    api.ok("GET", "/v1/sync/books", owner, None).await;
    api.ok("GET", &format!("{b}/status"), owner, None).await;
    refused("fingerprint of an unpaid shop", fingerprint().await, 402, "no_entitlement");

    api.entitle(owner, shop, "support_only", Utc::now() + Duration::days(100)).await;
    refused("fingerprint of a support-only shop", fingerprint().await, 403, "no_live_sync");

    api.entitle(owner, shop, "live_cloud", Utc::now() + Duration::days(100)).await;
    let got = fingerprint().await;
    assert_eq!(got.0, 200, "{}", got.1);
    assert_eq!(serde_json::from_str::<Value>(&got.1).unwrap()["has_data"], json!(false));
    api.entitle(owner, shop, "live_cloud", days_ago(20)).await;
    assert_eq!(fingerprint().await.0, 200, "grace");
    // Retrieve-only: the shop may still orient (and pull).
    api.entitle(owner, shop, "live_cloud", days_ago(45)).await;
    assert_eq!(fingerprint().await.0, 200, "retrieve-only");
    api.entitle(owner, shop, "live_cloud", days_ago(70)).await;
    refused("fingerprint after the end", fingerprint().await, 402, "ended");
    // Still open after the end.
    api.ok("GET", &format!("{b}/status"), owner, None).await;
    api.device(owner, shop).await;
}

/// A push is the device's work, so the device must be registered for **this**
/// shop (the lease already asks that). A push from a device id the shop has
/// never seen used to be stored, and its lease renewal then failed silently
/// on the (shop, device) key.
#[tokio::test]
#[ignore = "needs Postgres: KHAYNJO_TEST_DATABASE_URL"]
async fn pg_a_push_from_an_unregistered_device_is_refused() {
    let api = &Api::start(MOCK_BILLING).await;
    let owner = someone("owner");
    let owner = owner.as_str();
    let shop = api.shop(owner, Some("Shop")).await;
    let other_shop = api.shop(owner, Some("Other shop")).await;
    api.entitle(owner, shop, "live_cloud", Utc::now() + Duration::days(300)).await;
    api.entitle(owner, other_shop, "live_cloud", Utc::now() + Duration::days(300)).await;
    let push = format!("/v1/sync/books/{shop}/push");
    let one_event = |device: Uuid| {
        json!({ "device_id": device, "events": [
            { "event_id": Uuid::new_v4(), "event_type": "sale.finalize", "payload": { "n": 1 } }
        ] })
    };
    let events_held = || async {
        let fp = api.ok("GET", &format!("/v1/sync/books/{shop}/fingerprint"), owner, None).await;
        fp["event_count"].as_i64().unwrap()
    };

    // Never registered anywhere.
    let stranger = Uuid::new_v4();
    refused(
        "push from a device never registered",
        api.send("POST", &push, Some(owner), Some(one_event(stranger))).await,
        400,
        "device_not_registered",
    );
    // Registered for another shop of the same account only.
    let elsewhere = api.device(owner, other_shop).await;
    refused(
        "push from a device registered for another shop",
        api.send("POST", &push, Some(owner), Some(one_event(elsewhere))).await,
        400,
        "device_not_registered",
    );
    assert_eq!(events_held().await, 0, "a refused push stored nothing");

    // Registered here: stored, and the push renews this device's lease.
    let till = api.device(owner, shop).await;
    let pushed = api.ok("POST", &push, owner, Some(one_event(till))).await;
    assert_eq!(pushed["accepted"], json!(1));
    assert_eq!(events_held().await, 1);
    let holder: Uuid = sqlx::query_scalar("SELECT device_id FROM writer_leases WHERE books_id = $1")
        .bind(shop)
        .fetch_one(&api.pool)
        .await
        .unwrap();
    assert_eq!(holder, till, "the push renewed the lease for the device that pushed");
}
