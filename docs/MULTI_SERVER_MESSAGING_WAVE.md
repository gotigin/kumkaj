# Multi-server + messaging wave — tracker

Owner plan of 2026-12-05 ("1B / 2C"), for all four apps — Khaynjo, Moklanjo,
Kirano, Tabiyat:

1. one install holds **several shops, each with its own books**, one open at a
   time;
2. the cloud **entitles and syncs each shop on its own** — one account may own
   many shops;
3. messages leave three ways: **Local SMS** (the shop's own phone),
   **WhatsApp through Wadhu Connect**, and **Cloud SMS**.

This file is the tracker. Whoever continues — a person or an agent — starts at
the first open row and keeps the rows honest: what was checked, how, and what
was not.

Work so far alternated between a Cursor session and Claude sessions. The branch
is `multi-server-messaging-wave`; nothing of it is deployed anywhere.

## Rules for this work (owner — locked)

- **Local / LAN first.** No AWS bring-up, no Firebase Hosting deploy, no live
  `BILLING_MODE` until the change is tested locally **and** the owner confirms
  *that* deploy. `./khaynjo-dev` itself calls AWS (it scales the hosted API
  down): a test run that must make no AWS call uses the isolated recipe in
  § How to continue.
- **No shared product crate.** Copy, then diverge — per app and per cloud
  service.
- **Docs are the source of truth; do not invent product shape.** Messaging
  contracts are Wadhu's (another workspace, read only):
  `wadhu-workspace/apps/wadhu-connect/docs/{INTEGRATOR,STATUS}.md`,
  `wadhu-workspace/docs/{LOCAL_SMS,TRANSPORTS}.md`,
  `wadhu-workspace/crates/wadhu-sms-client`. Kumkaj's own:
  [`SMS_MESSAGING.md`](SMS_MESSAGING.md), [`CLOUD_PLANS.md`](CLOUD_PLANS.md),
  [`KHAYNJO_SYNC_SPEC.md`](KHAYNJO_SYNC_SPEC.md).
- **Several shops on one install = isolated books files.** Never two outlets
  in one books file; wipe / backup / restore / remove act on the open shop
  only — `.cursor/rules/multi-server-isolated-books.mdc`.
- **WhatsApp:** do not reopen Meta App Review; do not present
  `connect.wadhu.com/onboard` as the finished client path; do not call today's
  open, unauthenticated Connect send as if it were multi-tenant.
- **Tests never touch the owner's display, printers or data** (private
  display, `KUMKAJ_PRINT_SINK=off`, `./scripts/check-tests-never-print.sh`).

## Where it stands (2026-12-06)

| Phase | What | State |
|---|---|---|
| 0 | Docs and rule say "several shops per install" | **Done** |
| 1 | Several shops per install, all four apps; printers per shop | **Done**, seen working on a desktop screen in all four. Not yet on Android or Windows |
| 2 | Cloud per shop (Khaynjo's cloud first) | Server rules written and unit-tested; a first review found defects (list below). **Not yet run end to end**; the app does not yet say which cloud shop a local shop is linked to; the three sibling clouds are untouched |
| 3b | Local SMS, all four apps | **Built**, seen working against the real SMS Gateway service with no SIM. Defects found afterwards (list below). Not yet with a real SIM |
| 3a | WhatsApp through Wadhu Connect | **Not started** on the Kumkaj side. A real send is blocked until Wadhu ships per-client connections |
| 3c | Cloud SMS | **Not started.** Price, provider and the rules are not decided |
| 4 | Live billing, hosted deploys | **Owner only** |

## Done, and how it was checked

### Phase 0 — docs and rule

Vision §5, `DESIGN.md` (DeviceSetup — Server Mode), `DEV.md` (Branches), and the
rule `.cursor/rules/multi-server-isolated-books.mdc`, which replaced the old
"one Server per install" rule.

### Phase 1 — several shops on one install (all four apps)

- `servers.json` (the list) + `servers/{id}/<app>.sqlite3` (one books file per
  shop). Server Mode: no shop → create the first; one → open it; several → a
  list with Open / Remove / Create new server.
- One shop open at a time; opening another closes the previous books and stops
  the LAN first.
- Remove asks for **that** shop's Owner PIN. The Owner wipe (Settings →
  Backup) acts on the open shop only. Backups and Restore are per shop.
- Per shop beside its books: printers (`printers.json`), the SMS phone
  (`sms_gateway.json`), backups. Moklanjo was the last app still sharing one
  printers file for the whole install (moved 2026-12-06).
- Found on screen and fixed (the unit tests had been green): Kirano's server
  list was a blank page; after Remove or wipe of the open shop its name stayed
  in the header; a refused Open / Remove / wipe was not shown as an error.

Checked: every test target of each app (verdicts below); on a private desktop
display in all four — first shop, second shop, restart, list, open, another
shop's PIN refused, Remove with no / wrong / right PIN, shop-setup wipe with
wrong / right PIN (the other shops and the device files stay), the list at
360 px wide.

Not checked: Android, Windows, the packages in `dist/` (not rebuilt).

### Phase 2 — cloud per shop (Khaynjo's cloud, `services/khaynjo-cloud`)

- Migrations `0007` (sync: books, devices, leases, events), `0008` (configure
  pricing: floor + GB + Mbps + support), `0009` (`shop_entitlements`, one row
  per shop).
- `entitlement.rs`: push / pull / lease are allowed for a shop by **that
  shop's** row — paid term, one month of grace, then retrieve-only for one
  more month, then closed.
- Checkout carries the shop (`books_id`); a payment entitles that one shop.
- The Khaynjo site's shop and account pages were changed for several shops per
  account (`sites/khaynjo/client/*`).

Checked: `cargo test` in the service; three Postgres-backed tests on a
throwaway local database (two shops of one account are entitled separately,
another account cannot entitle a shop, the windows after the term ends);
migrations 0001–0009 apply from scratch.

Not checked: any route through a running API; the site in a browser; the app
against it.

### Phase 3b — Local SMS (all four apps)

Settings → Local SMS: the app finds the shop's phone (Wadhu SMS Gateway) on
the Wi-Fi, pairs with the 6-digit Allow code shown on the phone, and a
background worker hands queued SMS to it. Each app has its own copy
(`sms_gateway.rs`, `store_sms.rs`, and the panel). The pairing is kept beside
that shop's books, so each shop pairs its own phone. With no phone paired, or
the phone not answering, messages wait and the counter never waits.

Checked on screen in each app against the real gateway service on a desktop
(no SIM): a short and a wrong code are refused as errors, the right code
pairs, a queued SMS is accepted with its row id as the idempotency key, the
phone's status is written back, a row with no text fails locally, an email row
is left alone, Forget phone leaves new SMS queued.

Not checked: a message leaving a real phone with a SIM; Android builds.

## Found, not yet fixed

Found on 2026-12-06 by reading the code against Wadhu's gateway source and by
a first review of the cloud work. Each is to be checked again, fixed and
tested; the list shrinks as fixes land.

**Apps**

1. **Local SMS stops after 20 sent messages (all four apps).** The gateway
   does not report "delivered" yet (its plan: "Delivery reports … Not yet"),
   so a sent message stays `submitted`. The worker looks at the 20 oldest
   unfinished rows only, and asks the phone about them every 8 seconds for
   ever; once 20 have been sent, a new SMS is never handed over.
2. **The bill SMS carries the printer's marks** (Khaynjo, Kirano, Tabiyat):
   "Share WhatsApp" also queues the bill as an SMS, with the raw print text
   (size / weight / column marks) instead of the plain text; a row is queued
   even when the sale has no customer phone, and once per tap.
3. **A cloud sign-in on the lock screen opens the shop as Owner (all four
   apps; older than this wave).** Any account — even one registered that
   moment — unlocks the till without the Owner PIN, and becomes the shop's
   linked account.
4. Pairing answers that arrive after another shop was opened are shown (and
   were saved) for the shop that asked; a shop removed while a pairing or a
   send is in flight can get its folder back as an empty one.

**Khaynjo cloud service** (first review; severity as reported, not yet
re-checked)

5. The price formula has no upper bound on speed / quota: a crafted checkout
   can come out under the minimum, or at zero.
6. An older, unpaid checkout that completes later overwrites the shop's newer
   entitlement.
7. A failure between "payment event recorded" and "entitlement written" blocks
   that payment for good.
8. Destroying a shop's cloud copy also deletes its paid entitlement.
9. An event id is unique across all shops, so a cloned shop cannot hold an
   event its original already pushed; one device row per device id breaks
   "destroy" when a copied books file shares the device id.
10. A support-only credit can be used by two checkouts made before either is
    paid.
11. Smaller: the Paddle transaction id is put into a URL unescaped; raw
    database errors reach the client; `local-smoke.sh` still buys the removed
    `steady` plan; several "plan is active" mails per purchase.

**Khaynjo site**

12. The built pages (`static/js/shop.js`, `account.js`) are older than their
    sources and do not send the shop id — a live-cloud checkout is refused
    until they are rebuilt.

## Left — an agent can do it

- Fix and re-test the list above.
- Run Phase 2 end to end on an **isolated** local stack (throwaway database,
  mock billing, no AWS call), then the site in a headless browser.
- App: show which cloud shop the open local shop is linked to; send the shop
  id with an in-app checkout.
- Server side of messaging that the docs already decide: a per-shop gate
  ("live cloud or Custom", same windows as sync) for WhatsApp and Cloud SMS.
- Docs that still say "Steady+" for Cloud SMS (the fixed Steady / Swift /
  Priority plans were replaced by configure-your-own live cloud).

## Left — needs the owner

### Decisions

1. **Moklanjo's booking alert** ends with `Track: /track/<awb>` — a path that
   only opens on the desk's own Wi-Fi. With a phone paired it reaches
   customers as it is.
2. **"Share WhatsApp" also sends the bill by SMS** once a phone is paired
   (Khaynjo, Kirano, Tabiyat) — the whole receipt text, several SMS long. Keep
   it, make it a separate button, or shorten the text?
3. **Failed and waiting SMS are not visible** in any app; Moklanjo has no
   outbox screen at all.
4. **Khaynjo's existing Settings → WhatsApp** (the shop types its own Meta
   token; the app calls Meta directly) does not fit the Connect plan (the
   product's server sends; no Meta token on a device). Keep both, replace it,
   or hide it?
5. **WhatsApp through Connect:** one connection per shop or per account;
   included with live cloud or priced separately; where a shop owner completes
   Meta's sign-up from a desktop / Android app (needs Wadhu's answer too).
6. **Cloud SMS:** which provider; per SMS, prepaid credits or a bundle, and the
   prices; who registers sender ids and templates (India: DLT); when a message
   goes by cloud and when by the shop's phone; whether CRM campaigns may go by
   cloud at all.
7. **Buying again before the year ends** (raise quota, renew early): extend
   from the current end, prorate, or restart the year as the code does now.
   Yearly auto-renewal through Paddle, or a one-off prepaid year.
8. **A paid year when the shop's cloud copy is destroyed or the shop starts
   fresh** (new shop id): does the year follow the shop.
9. **The three sibling clouds** (Kirano, Moklanjo, Tabiyat) still sell Steady /
   Swift / Priority per account and their apps have no shop id. The docs say
   they follow "when their cloud ships" — now, or after Khaynjo is proven?
10. **Khaynjo copies the install's old shared printers** into any shop that has
    none (a new shop inherits them; removed printers come back) on installs
    that still have the old file. Moklanjo does not.
11. **The error bar covers the button at the bottom edge** in all four apps
    (worst in Moklanjo after a wrong wipe PIN).
12. **The Local SMS and WhatsApp settings icons** are copies of the Alerts
    bell.

### Actions only the owner can take

- Pair a real phone with a SIM, send one SMS, watch it arrive.
- Try the builds on Android and on Windows; rebuild the `dist/` packages.
- Approve each deploy by name (AWS, Firebase Hosting, live billing) — none is
  made without it.
- Merge this branch into `main`.

## Test verdicts

2026-12-06, before the fixes listed above. Each app through
`./scripts/check-tests-never-print.sh <app> -- --no-fail-fast` (library, shell
tests in the binary, integration), verbatim:

- khaynjo: library "test result: FAILED. 532 passed; 1 failed; 5 ignored; 0
  measured; 0 filtered out; finished in 203.38s" — the one failure is
  `locale::tests::no_text_is_left_in_english_in_most_packs`, naming only the 20
  `duress_cloud_*` / `cloud_wipe_*` / `cloud_restore_btn` / `cloud_fresh_btn`
  keys (English stand-ins from before this wave; none of the SMS texts). Shell:
  "test result: ok. 82 passed; 0 failed; 0 ignored". Integration: "test result:
  ok. 9 passed; 0 failed".
- moklanjo: library "test result: ok. 339 passed; 0 failed; 3 ignored";
  shell "ok. 44 passed; 0 failed"; integration "ok. 9 passed; 0 failed".
- kirano: library "test result: ok. 349 passed; 0 failed; 3 ignored"; shell
  "ok. 59 passed; 0 failed"; integration "ok. 13 passed; 0 failed".
- tabiyat: library "test result: ok. 350 passed; 0 failed; 3 ignored"; shell
  "ok. 59 passed; 0 failed"; integration "ok. 13 passed; 0 failed".
- "no-print check clean: tests never reached lp / lpr / xdg-open" — all four.
- "lock-guard scan clean" — all four. `check-ui-translations.sh --app <app>`
  exit 0 — all four. Binaries build — all four.
- khaynjo-cloud: `cargo test` "test result: ok. 13 passed; 0 failed; 3
  ignored"; with a throwaway Postgres, `-- --ignored pg_`: "test result: ok. 3
  passed; 0 failed".

Not run: journey / visual-baseline / cert tiers, `ui-text-inventory.sh`,
Android, Windows, `dist/` packages (not rebuilt), the sites, anything hosted.

## How to continue

Read, in this order: this file; the rule
`.cursor/rules/multi-server-isolated-books.mdc`; [`SMS_MESSAGING.md`](SMS_MESSAGING.md);
`DEV.md` § "Settings is one list of nav items" (a new settings item needs a
rail slot, a bottom-bar slot and the `NAV_TABS` size); then Wadhu's contract
docs named above.

- **App tests:** `./scripts/check-tests-never-print.sh <app> -- --no-fail-fast`
  (the `--lib` run alone skips the shell tests).
- **Cloud tests:** `services/khaynjo-cloud/README.md` § Tests — an empty local
  Postgres, never the dev volume, never a hosted database.
- **On-screen checks** were made with throwaway helpers under
  `target/ms-wave/` (not in git): a private Xvfb display per app, the apps'
  `--remote` port, and a lab copy of the SMS Gateway service with no SIM.
  `target/ms-wave/HANDOVER.md` holds the detailed running notes.
- **The owner's dev database** (the Docker volume of `./khaynjo-dev`) has not
  been touched by the Claude sessions. The API applies pending migrations at
  every start, so whichever of 0007–0009 that volume has not seen yet runs at
  the next `./khaynjo-dev`. Because a database remembers a checksum of each
  migration it applied, **never edit 0007–0009** — a schema fix is a new
  migration (0010 and up).
- **An isolated stack for tests** (no AWS call, no provider call, nothing of
  the owner's stack touched): a throwaway Postgres container on its own name
  and port with no volume, a copy of the debug API binary under another name
  started with `env -i` (mock billing, mail off, `DEV_AUTH_BYPASS=1` for
  API-level tests), and a copy of `sites/khaynjo/public/` served on a spare
  port with the two `window.__KUMKAJ_*` overrides injected. Do not call
  `./khaynjo-dev`, `dev-up.sh`, `local-smoke.sh` or `preview-web.sh` for this:
  they use the owner's containers, kill processes by name pattern and rewrite
  tracked files.
