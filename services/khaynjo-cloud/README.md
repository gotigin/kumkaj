# Khaynjo Cloud (API + DB)

**Own** AWS API + **own** Postgres. Never shared with other products.

Firebase Auth: `khaynjo-2b2a2`. Paddle: Chrome **MEARAJ (Gotigin)**.  
Billing modes: [`docs/BILLING_SANDBOX.md`](docs/BILLING_SANDBOX.md).

## Develop (this is all you need)

From the Kumkaj workspace root:

```bash
./khaynjo-dev              # local/LAN + Paddle sandbox checkout (pay / cancel / decline)
./khaynjo-dev mock         # unpaid mock only (no payment overlay)
./khaynjo-dev stop         # stop local
```

Then open **`http://127.0.0.1:8012`** or **`http://<your-LAN-IP>:8012`** on a phone/tablet.

Local automatically uses Auth Emulator, Docker DB, Mailpit, and **Paddle sandbox** checkout
(pay / cancel / decline). No ngrok. After overlay pay, the site confirms via `/v1/billing/confirm`.  
`khaynjo.com` / `api.khaynjo.com` stay the hosted stack — you do not flip modes by hand.

Rare: turn hosted API back on → `./khaynjo-dev aws-up`

First-time only: copy `.env.example` → `.env.development` with sandbox Paddle keys.  
If `sites/khaynjo/public/` is missing once: `./sites/khaynjo/scripts/preview-web.sh --no-serve`.

### Tests

`cargo test` runs the rules that need no database (sync gate, entitlement
state, messaging rule, pricing, the refusal body and its codes). Everything
that needs rows is tested against a real Postgres and is skipped unless asked
for — give it an **empty local** database (never the dev volume, never a
hosted one):

```bash
docker run --rm -d --name khaynjo-cloud-test-pg -e POSTGRES_PASSWORD=t -p 127.0.0.1:5439:5432 postgres:16-alpine
KHAYNJO_TEST_DATABASE_URL=postgres://postgres:t@127.0.0.1:5439/postgres cargo test -- --ignored pg_ --test-threads=1
docker stop khaynjo-cloud-test-pg
```

They apply every migration from scratch. `db.rs` checks the rows: one
account's shops are entitled separately (buying or renewing one never changes
another), another account cannot entitle a shop, the grace → retrieve-only →
closed windows after a term ends, payment activation, the writer lease, and
the shop list with each shop's own entitlement. `http_tests.rs` serves the
whole API on a loopback port (mock billing, dev tokens, no provider, no mail)
and asks it over HTTP: every refusal of every route is the error body below
with its code, a shop's entitlement is readable by its owner only, `ensure`
keeps a changed shop name, and what the entitlement gates.

`scripts/shop-smoke.sh` asks an API that is **already running** the same
per-shop contract with curl: two accounts, three shops, mock checkout, each
shop's own entitlement and what it opens and closes, destroy, and — with
`PSQL` set to a psql command for that API's database — the grace,
retrieve-only and ended windows. It needs a debug build started with
`DEV_AUTH_BYPASS=1` and mock billing, refuses any `BASE` other than
`127.0.0.1` / `localhost`, starts and stops nothing, and keeps every answer
under `target/khaynjo-cloud-smoke/`. A pass proves the harness only (dev
tokens, no payment gateway).

## API surface

Sign-in is `Authorization: Bearer <Firebase ID token>` on every route except
`/healthz` and the Paddle webhook (which is signed by Paddle).

| Method | Path | Shop entitlement | Purpose |
| --- | --- | --- | --- |
| GET | `/healthz` | — | liveness (no sign-in) |
| GET | `/v1/me` | — | ensure account |
| GET | `/v1/plans` | — | offer catalog (free / live_cloud / support_only / custom) |
| GET | `/v1/pricing` | — | configure rates (floor, ₹/GB, ₹/Mbps, support, steps) |
| GET | `/v1/me/subscription` | — | the account's latest checkout (a template — **not** a shop's entitlement; read that from `/v1/sync/books`) |
| GET | `/v1/billing/config` | — | sandbox/live + providers |
| POST | `/v1/billing/checkout` | — | start Paddle (or mock): `plan_id`, and for `live_cloud` the shop's `books_id` (+ `quota_gb`, `speed_mbps`) |
| POST | `/v1/billing/confirm` | — | activate after overlay pay (Paddle API verify): `transaction_id` |
| POST | `/v1/billing/sandbox/complete` | — | complete a mock checkout: `checkout_id` (sandbox + `BILLING_ALLOW_MOCK=1` only) |
| POST | `/v1/billing/webhooks/paddle` | — | hosted/webhook activation (`Paddle-Signature`, no sign-in) |
| GET | `/v1/sync/books` | open | the account's shops, each with its `entitlement` and `messaging_allowed` |
| POST | `/v1/sync/books` | open | register a shop (`books_id`), keep its `display_name` |
| POST | `/v1/sync/books/{books_id}/devices` | open | register a device for the shop |
| GET | `/v1/sync/books/{books_id}/status` | open | diary size, lease, `display_name`, `entitlement`, `messaging_allowed` |
| GET | `/v1/sync/books/{books_id}/fingerprint` | **gated** like pull | orientation: what the cloud holds |
| GET | `/v1/sync/books/{books_id}/pull` | **gated** (pull) | events after `after_seq` |
| POST | `/v1/sync/books/{books_id}/lease` | **gated** (lease) | take / renew the writer lease |
| POST | `/v1/sync/books/{books_id}/push` | **gated** (push) | append events (200 at most) |
| DELETE | `/v1/sync/books/{books_id}` | open | destroy the shop's cloud copy (the shop and its entitlement stay) |

Every `/v1/sync/books/{books_id}/…` route is for the account that owns the
shop. Anyone else — and anyone asking for an id that does not exist — gets
404 `books_not_found`; another account's shop is never in a list.

### What the entitlement gates

A shop syncs by **its own** entitlement row (one per `books_id`; an account
may own many shops). The rule is `entitlement::gate_sync`:

| The shop's row | fingerprint, pull | push, lease |
| --- | --- | --- |
| none, or not active and not live cloud | 402 `no_entitlement` | 402 `no_entitlement` |
| support only (no live cloud) | 403 `no_live_sync` | 403 `no_live_sync` |
| live cloud: paid term, the month of grace after it, or an open-ended term | allowed | allowed |
| live cloud: the second month after the end | allowed | 402 `retrieve_only` |
| live cloud: later, or a row that is not active | 402 `ended` | 402 `ended` |

Left open on purpose, whatever the entitlement: registering (`POST
/v1/sync/books`, `…/devices`) — a shop has to exist here before it can be
bought for — and reading (`GET /v1/sync/books`, `…/status`) — that is how an
unpaid or lapsed shop learns its state. `DELETE` is open to the owner too.
None of this ever reaches the till: local and LAN work the same, paid or not.

### A shop's entitlement

`GET /v1/sync/books` (per book) and `GET /v1/sync/books/{books_id}/status`
carry:

```json
{
  "entitlement": {
    "plan_id": "live_cloud",
    "includes_live_cloud": true,
    "includes_support": true,
    "state": "live",
    "ends_at": "2027-12-06T10:00:00+00:00",
    "quota_gb": 10,
    "speed_mbps": 2.5
  },
  "messaging_allowed": true
}
```

- `entitlement` is `null` when nothing was bought for the shop.
- `state` is `live` (inside the paid term, or an open-ended one), `grace`,
  `retrieve_only` or `ended` — worked out by the same function the gate uses
  (`entitlement::coverage`), so it says what sync will do. A support-only
  year has no grace or retrieve window: it is `live` until its end, then
  `ended` (`includes_live_cloud: false` says there is no sync either way). A
  row that is not active is `ended`.
- `ends_at` is `null` for an open-ended term (custom); `quota_gb` and
  `speed_mbps` are `null` where the plan has none.
- `messaging_allowed`: whether paid messaging (WhatsApp through Wadhu
  Connect, Cloud SMS) may be sent for this shop — live cloud (or Custom) in
  its term or in grace; not in the retrieve window or after, not for
  support-only, not without a row. It is the rule only
  (`entitlement::messaging_allowed`); no route sends anything yet.

### Error body

Every answer that is not 2xx, from every route, is JSON:

```json
{ "error": "shop has no live cloud entitlement", "code": "no_entitlement" }
```

`code` is stable — branch on it (and on the status). `error` is a fixed
English sentence for a person; its wording may change. What the database or
the payment gateway said is never in either: it is logged (error level) and
the client gets `internal` or `gateway`.

### Error codes

| Code | Status | Meaning |
| --- | --- | --- |
| `unauthorized` | 401 | no token, or the token was not accepted |
| `bad_request` | 400 (a body the route cannot read: 400 / 415 / 422) | a body, query, path or id that is not what the route takes; also a webhook whose signature was not accepted |
| `not_found` | 404 | no such route |
| `method_not_allowed` | 405 | the route does not take this method |
| `internal` | 500 | the service failed (the database, mostly); detail is in the log |
| `gateway` | 502 | the payment gateway failed or answered something unusable — and a payment whose entitlement could not be written; detail is in the log |
| `no_entitlement` | 402 | sync gate: nothing was bought for this shop |
| `ended` | 402 | sync gate: live cloud was bought and is over (past the retrieve window, or the row is not active) |
| `no_live_sync` | 403 | sync gate: the shop's plan (support only) has no live sync |
| `retrieve_only` | 402 | sync gate: second month after the end — fingerprint and pull work, push and lease do not |
| `books_not_found` | 404 | no such shop on this account (unknown, or another account's) |
| `books_other_account` | 409 on `POST /v1/sync/books`, 400 in billing | the shop is registered to another account |
| `device_revoked` | 403 | the device was revoked for this shop |
| `device_not_registered` | 400 | lease or push for a device not registered for this shop (`…/devices` comes first) |
| `lease_held` | 409 | push while another device holds the writer lease |
| `batch_too_large` | 400 | more than 200 events in one push |
| `billing_disabled` | 503 | billing is switched off on this API |
| `provider_unavailable` | 503 or 400 | the payment provider (or the sandbox mock) is not set up on this API for what was asked |
| `unknown_offer` | 400 | not an offer sold through checkout (only `live_cloud` and `support_only` are) |
| `books_id_required` | 400 | `live_cloud` is bought for one shop: send its `books_id` |
| `books_not_registered` | 400 | the shop is not registered yet (`POST /v1/sync/books` comes first) |
| `invalid_books_id` | 400 | checkout: `books_id` is not a shop id |
| `price_out_of_range` | 400 | quota or speed below the minimum, off its step, or absurdly large |
| `support_already_active` | 400 | support-only is already active for this shop (or account) |
| `support_included` | 400 | the shop's live cloud already includes support |
| `checkout_not_found` | 400 | sandbox complete: no such checkout |
| `checkout_other_account` | 400 | sandbox complete: the checkout belongs to another account |
| `payment_not_completed` | 400 | confirm: the gateway says the payment is not completed yet |
| `transaction_other_account` | 400 | confirm: the transaction belongs to another account |
| `invalid_transaction_id` | 400 | confirm: not a Paddle transaction id (`txn_…`) |
| `no_subscription` | 404 | `/v1/me/subscription`: the account has no row |

## AWS deploy

See [`scripts/deploy-aws.md`](scripts/deploy-aws.md). Ops profile: Gotigin / `ap-south-1`.
