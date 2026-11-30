# Cloud next session (owner)

## Done

- HTTPS APIs: `https://api.khaynjo.com` / `api.moklanjo.com` / `api.kirano.shop` / `api.tabiyat.shop`.
- Sites + apps use those HTTPS bases; Firebase Hosting redeployed.
- **Stripe discarded** for Gotigin cloud billing: India is not a supported *business location* for Stripe Tax (`stripe_tax_inactive`). Code/routes/env no longer offer Stripe.
- Billing providers: **mock** (local `BILLING_ALLOW_MOCK=1` only) + **Paddle**.
- **Khaynjo local/LAN first (2026-03):** `services/khaynjo-cloud/scripts/dev-up.sh` boots Docker Postgres + Mailpit + Auth Emulator + API/site on `0.0.0.0`. Prove shop → account → (mock or Paddle sandbox) **without AWS**. Scale ECS to 0 with `aws-dev-cost-stop.sh` while iterating.
- Local mock smoke still: `./scripts/smoke-all-clouds.sh` (labeled mock-only).
- Testing rules: [TESTING.md](TESTING.md). Sandbox guide: [services/khaynjo-cloud/docs/BILLING_SANDBOX.md](../services/khaynjo-cloud/docs/BILLING_SANDBOX.md).

## Prove on local/LAN (default)

```bash
# From kumkaj-workspace root — one command; AWS API auto-idles so you are not charged
./khaynjo-dev              # mock
./khaynjo-dev paddle       # Paddle sandbox
# Phone / other till: http://<LAN_IP>:8012
./khaynjo-dev stop
# Rare hosted bring-up: ./khaynjo-dev aws-up
```

## Next — live flip (only after local/LAN green)

1. Owner explicitly approves `BILLING_MODE=live`.
2. Live catalog: Steady / Swift / Priority yearly INR ex-tax ₹6k / ₹14k / ₹28k.
3. Live API key + client token + live notification URL → `/v1/billing/webhooks/paddle`.
4. Live `paddle_price_id`s on plans; SSM secrets; keep `BILLING_ALLOW_MOCK=0`.
5. `./scripts/aws-dev-cost-start.sh` then one real card E2E on `khaynjo.com` / `api.khaynjo.com`.
6. SES production sending for `noreply@khaynjo.com` (no `MAIL_SMTP_URL` on AWS).

## Blocked

- `BILLING_MODE=live` until you explicitly approve.
