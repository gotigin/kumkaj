# Khaynjo Sync Spec

**Promise:** Customers must feel their books are safe even when they mess up.
Recovery, corruption resistance, and honest sync status are product
responsibilities — not optional polish.

Canonical architecture discussion: [`CLOUD_AND_SYNC_DISCUSSION.md`](CLOUD_AND_SYNC_DISCUSSION.md),
plans/commercial: [`CLOUD_PLANS.md`](CLOUD_PLANS.md).
Offline vs cloud wipe / duress: [`KHAYNJO_CLOUD_VS_OFFLINE.md`](KHAYNJO_CLOUD_VS_OFFLINE.md).

## Non‑negotiables

1. Offline till + LAN always work; cloud never hostages the till.
2. Sync is a **diary of events**, not whole-file replace.
3. **Mutual incompleteness is normal** — device and cloud can each miss
   pages. Default fix is **bilateral catch-up** (push *and* pull) until
   both share the same append-only facts.
4. Empty local **never** uploads over non-empty cloud.
5. Unsent local work is never discarded without an explicit typed confirm.
6. True forks (two live histories) require a human pick-live; archive
   imports stay **labeled** so day/Z reports stay honest.
7. UI never claims “fully up to date” while unsent or unpulled &gt; 0.
8. Freshness always shows: last upload device/time + unsent + unpulled.

## Incomplete vs conflict

| Situation | Meaning | Action |
| --- | --- | --- |
| Missing pages | Each side has unique `event_id`s | Bilateral union |
| Disagreeing page | Same `event_id`, different payload | Quarantine |
| Parallel live tills | Same `books_id`, divergent heads after dual write | Fork → pick live |

## Identity

| Id | Meaning |
| --- | --- |
| `account_id` | Cloud person (Firebase) |
| `books_id` | Permanent shop-file lineage |
| `branch_id` | Outlet inside one books file |
| `device_id` | This install (revocable) |
| `event_id` | Idempotent diary line |

**Clone as new shop** assigns a new `books_id`. USB copy keeps the old one
(fork risk on connect).

## Event envelope

```json
{
  "event_id": "uuid",
  "books_id": "uuid",
  "device_id": "uuid",
  "branch_id": "",
  "event_type": "sale.finalize",
  "schema_ver": 1,
  "hlc": "…",
  "payload": { }
}
```

Unknown `schema_ver` → quarantine; do not skip the cursor past it.

## Money

- Finalize is immutable.
- Void / refund / adjust = **new** compensating events.
- Stock on hand = sum of movements (never sync absolute qty as truth).

## Orientation matrix

| Local | Cloud | Default |
| --- | --- | --- |
| Empty | Has data | Restore (never upload empty) |
| Has data | Empty | Seed after confirm |
| Both have unique events | — | Bilateral catch-up |
| Destructive replace requested | — | Confirm + discard rules |

## Writer lease

One device uploads at a time. Steal requires warn: previous writer may
still have unsent work. Pull-only devices may restore/report without the lease.

## Invariants (must stay green)

See plan `khaynjo_cloud_sync` invariants 1–17 (empty-wipe, idempotency,
compensating money, stock ledger, quarantine, revoke, lease, labeled
archive, clone, offline sell, freshness honesty, mutual-incompleteness
union, no auto-P5-on-both-data).

## Implementation map (this tree)

| Layer | Location |
| --- | --- |
| Spec (this doc) | `docs/KHAYNJO_SYNC_SPEC.md` |
| Cloud schema | `services/khaynjo-cloud/migrations/0007_sync_books.sql` |
| Cloud HTTP | `services/khaynjo-cloud/src/sync.rs` — `/v1/sync/books…` |
| Local identity + inbox | `apps/khaynjo/src/store.rs` — `books_id`, `device_id`, `sync_inbox` (schema 2) |
| Client API | `apps/khaynjo/src/cloud_api.rs` — `sync_*` |
| Bilateral catch-up | `apps/khaynjo/src/cloud_sync.rs` — `orient` + `bilateral_catch_up` |
| Continuous sync | `ensure_cloud_sync_loop` — ~20s push/pull + lease heartbeat while session exists |
| After sign-in | Lock cloud continue → start loop + immediate catch-up + honest status |

Money events (`sale.finalize`) already enqueue on finalize. Catalog / stock /
blob event types apply next; unknown types stay in the inbox until a build
understands them (cursor does not skip unknown `schema_ver`).
