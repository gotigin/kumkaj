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

## API surface

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/healthz` | liveness |
| GET | `/v1/me` | ensure account |
| GET | `/v1/plans` | plan catalog |
| GET | `/v1/me/subscription` | current plan |
| GET | `/v1/billing/config` | sandbox/live + providers |
| POST | `/v1/billing/checkout` | start Paddle (or mock) |
| POST | `/v1/billing/confirm` | activate after overlay pay (Paddle API verify) |
| POST | `/v1/billing/webhooks/paddle` | hosted/webhook activation |

## AWS deploy

See [`scripts/deploy-aws.md`](scripts/deploy-aws.md). Ops profile: Gotigin / `ap-south-1`.
