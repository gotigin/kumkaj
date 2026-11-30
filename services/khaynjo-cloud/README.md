# Khaynjo Cloud (API + DB)

**Own** AWS API + **own** Postgres. Never shared with other products.

Firebase Auth: `khaynjo-2b2a2`. Paddle: Chrome **MEARAJ (Gotigin)**.  
Billing modes: [`docs/BILLING_SANDBOX.md`](docs/BILLING_SANDBOX.md).

## Develop (this is all you need)

From the Kumkaj workspace root:

```bash
./khaynjo-dev              # local/LAN + auto-idle AWS (no Fargate while you work)
./khaynjo-dev paddle       # + real Paddle sandbox checkout
./khaynjo-dev stop         # stop local
```

Then open **`http://127.0.0.1:8012`** or **`http://<your-LAN-IP>:8012`** on a phone/tablet.

Local automatically uses Auth Emulator, Docker DB, Mailpit, sandbox billing.  
`khaynjo.com` / `api.khaynjo.com` stay the hosted stack — you do not flip modes by hand.

Rare: turn hosted API back on → `./khaynjo-dev aws-up`

First-time only: `cp services/khaynjo-cloud/.env.example services/khaynjo-cloud/.env.development`  
(and sandbox Paddle keys if you use `paddle`). If `sites/khaynjo/public/` is missing once:  
`./sites/khaynjo/scripts/preview-web.sh --no-serve`.

## API surface

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/healthz` | liveness |
| GET | `/v1/me` | ensure account |
| GET | `/v1/plans` | plan catalog |
| GET | `/v1/me/subscription` | current plan |
| GET | `/v1/billing/config` | sandbox/live + providers |
| POST | `/v1/billing/checkout` | start mock / Paddle |
| POST | `/v1/billing/webhooks/paddle` | activate after pay |

## AWS deploy

See [`scripts/deploy-aws.md`](scripts/deploy-aws.md). Ops profile: Gotigin / `ap-south-1`.
