# Cloud next session (owner)

## Done

- HTTPS APIs: `https://api.khaynjo.com` / `api.moklanjo.com` / `api.kirano.shop` / `api.tabiyat.shop`.
- Sites + apps use those HTTPS bases; Firebase Hosting redeployed.
- **Stripe discarded** for Gotigin cloud billing: India is not a supported *business location* for Stripe Tax (`stripe_tax_inactive`). Code/routes/env no longer offer Stripe.
- Billing: **Paddle sandbox** for local/LAN; unpaid **mock** only for API smoke (`./khaynjo-dev mock`).
- **Khaynjo local/LAN first:** `./khaynjo-dev` boots the site + Auth Emulator + local API + your dev database (Docker compose) + Mailpit + **Paddle sandbox checkout** (pay / cancel / decline); Ctrl+C stops it all. Starting dev never touches AWS (since 2026-12-10 it no longer scales the hosted API to 0 — run `./khaynjo-dev aws-idle` yourself when you want that). Moklanjo, Kirano, Tabiyat: `./sites/<product>/scripts/preview-web.sh` (same stack).
- Testing rules: [TESTING.md](TESTING.md). Sandbox guide: [services/khaynjo-cloud/docs/BILLING_SANDBOX.md](../services/khaynjo-cloud/docs/BILLING_SANDBOX.md).

## Prove on local/LAN (default)

```bash
# From kumkaj-workspace root — one command; never touches AWS
./khaynjo-dev              # Paddle sandbox checkout (./khaynjo-dev fast = no wasm build)
# Phone / other till: http://<LAN_IP>:8012
./khaynjo-dev stop
# Rare hosted bring-up: ./khaynjo-dev aws-up
```

## Next — live flip (only after local/LAN green)

1. Owner explicitly approves `BILLING_MODE=live`.
2. Live catalog: floor + quota/speed configure + obligatory support — min ₹9k/yr ex-tax; see [`CLOUD_PLANS.md`](CLOUD_PLANS.md).
3. Live API key + client token + live notification URL → `/v1/billing/webhooks/paddle`.
4. Live `paddle_price_id`s on plans; SSM secrets; keep `BILLING_ALLOW_MOCK=0`.
5. `./scripts/aws-dev-cost-start.sh` then one real card E2E on `khaynjo.com` / `api.khaynjo.com`.
6. SES production sending for `noreply@khaynjo.com` (no `MAIL_SMTP_URL` on AWS).

## Blocked

- `BILLING_MODE=live` until you explicitly approve.
