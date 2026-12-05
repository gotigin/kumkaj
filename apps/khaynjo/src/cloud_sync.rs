//! Bilateral cloud sync — catch-up by diary events, never whole-file wipe.
//!
//! Safety first:
//! - Empty local never uploads over non-empty cloud.
//! - Push and pull both run (mutual incompleteness is normal).
//! - Freshness never claims "up to date" while unsent or unapplied &gt; 0.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::cloud_api::{self, CloudFingerprint, PushEventBody, PushResult, PullResponse};
use crate::store::{LocalBooksFingerprint, Store, SyncFreshness};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OrientAction {
    /// Both empty or already aligned enough to catch up.
    BilateralCatchUp,
    /// Local empty, cloud has history — restore only (never push wipe).
    RestoreFromCloud,
    /// Local has data, cloud empty — seed after owner confirm.
    SeedCloudNeedsConfirm,
    /// Both have data — union via bilateral (default).
    BilateralUnion,
}

#[derive(Clone, Debug)]
pub struct OrientDecision {
    pub action: OrientAction,
    pub local: LocalBooksFingerprint,
    pub cloud_has_data: bool,
    pub cloud_event_count: i64,
    pub cloud_head_seq: i64,
}

/// Decide how to connect without destroying either side.
pub fn orient(local: &LocalBooksFingerprint, cloud: &CloudFingerprint) -> OrientDecision {
    let cloud_has = cloud.has_data || cloud.event_count > 0;
    let action = match (local.has_data, cloud_has) {
        (false, true) => OrientAction::RestoreFromCloud,
        (true, false) => OrientAction::SeedCloudNeedsConfirm,
        (true, true) => OrientAction::BilateralUnion,
        (false, false) => OrientAction::BilateralCatchUp,
    };
    OrientDecision {
        action,
        local: local.clone(),
        cloud_has_data: cloud_has,
        cloud_event_count: cloud.event_count,
        cloud_head_seq: cloud.head_seq,
    }
}

#[derive(Clone, Debug, Default)]
pub struct CatchUpReport {
    pub pushed: usize,
    pub push_duplicates: usize,
    pub push_quarantined: usize,
    pub pulled: usize,
    pub applied: usize,
    pub head_seq: i64,
    pub blocked_reason: Option<String>,
    pub freshness: Option<SyncFreshness>,
}

/// Ensure cloud book + device row, then bilateral push/pull per orientation.
///
/// `allow_seed_empty_cloud`: owner confirmed seeding when cloud is empty.
/// `steal_lease`: take writer lease from another device (after UI warn).
pub fn bilateral_catch_up(
    store: &Store,
    id_token: &str,
    allow_seed_empty_cloud: bool,
    steal_lease: bool,
) -> Result<CatchUpReport, String> {
    store.ensure_sync_identity()?;
    let mut report = CatchUpReport::default();

    // Pause blocks pull/apply. Duress pause must not tip off (no special copy).
    if store.cloud_sync_paused()? {
        report.freshness = Some(store.sync_freshness()?);
        if store.cloud_sync_pause_reason()? != "duress" {
            report.blocked_reason = Some(
                "Cloud sync paused after wipe. Use Backup → Restore from cloud or Start fresh."
                    .into(),
            );
        }
        return Ok(report);
    }

    let books_id = store.books_id()?;
    let device_id = store.device_id()?;
    let local = store.local_books_fingerprint()?;

    // Register lineage on the hub.
    let ensured = cloud_api::sync_ensure_book(id_token, &books_id, None)?;
    let books_id = ensured.books_id;
    cloud_api::sync_register_device(id_token, &books_id, &device_id, None)?;

    let fp = cloud_api::sync_fingerprint(id_token, &books_id)?;
    let decision = orient(&local, &fp);

    match decision.action {
        OrientAction::RestoreFromCloud => {
            // Pull only — never push empty over cloud.
            pull_and_apply(store, id_token, &books_id, &mut report)?;
        }
        OrientAction::SeedCloudNeedsConfirm if !allow_seed_empty_cloud => {
            report.blocked_reason = Some(
                "Cloud has no history for this shop yet. Confirm once to start backing up."
                    .into(),
            );
            report.freshness = Some(store.sync_freshness()?);
            return Ok(report);
        }
        OrientAction::SeedCloudNeedsConfirm
        | OrientAction::BilateralCatchUp
        | OrientAction::BilateralUnion => {
            let lease = cloud_api::sync_acquire_lease(id_token, &books_id, &device_id, steal_lease)?;
            if !lease.ok {
                // Fork / dual-writer guard: never auto-steal; never pick live.
                report.blocked_reason = Some(format!(
                    "Another device is writing ({}). This till will only pull — do not steal the lease without checking unsent work on that device.",
                    lease.holder_device_id
                ));
                // Still pull so this device can catch up read-only.
                pull_and_apply(store, id_token, &books_id, &mut report)?;
                report.freshness = Some(store.sync_freshness()?);
                return Ok(report);
            }
            push_outbox(store, id_token, &books_id, &device_id, &mut report)?;
            pull_and_apply(store, id_token, &books_id, &mut report)?;
        }
    }

    report.freshness = Some(store.sync_freshness()?);
    Ok(report)
}

fn push_outbox(
    store: &Store,
    id_token: &str,
    books_id: &str,
    device_id: &str,
    report: &mut CatchUpReport,
) -> Result<(), String> {
    let pending = store.list_pending_outbox(100)?;
    if pending.is_empty() {
        return Ok(());
    }
    let mut events = Vec::with_capacity(pending.len());
    let mut ids = Vec::with_capacity(pending.len());
    for (id, branch_id, event_type, payload_json) in &pending {
        let payload: Value = serde_json::from_str(payload_json).unwrap_or(Value::Null);
        events.push(PushEventBody {
            event_id: id.clone(),
            branch_id: Some(branch_id.clone()),
            event_type: event_type.clone(),
            schema_ver: Some(1),
            hlc: Some(String::new()),
            payload,
        });
        ids.push(id.clone());
    }
    let result: PushResult =
        cloud_api::sync_push_events(id_token, books_id, device_id, &events)?;
    report.pushed = result.accepted;
    report.push_duplicates = result.duplicates;
    report.push_quarantined = result.quarantined;
    report.head_seq = result.head_seq;
    // Only clear outbox when every row landed (accepted or duplicate).
    // Quarantined rows stay pending so we never drop customer money events.
    if result.quarantined == 0 && result.accepted + result.duplicates == events.len() {
        for id in &ids {
            store.mark_outbox_synced(id)?;
        }
    }
    Ok(())
}

fn pull_and_apply(
    store: &Store,
    id_token: &str,
    books_id: &str,
    report: &mut CatchUpReport,
) -> Result<(), String> {
    let mut after = store.cloud_pull_cursor()?;
    loop {
        let page: PullResponse = cloud_api::sync_pull_events(id_token, books_id, after, 100)?;
        if page.events.is_empty() {
            report.head_seq = page.head_seq;
            break;
        }
        for ev in &page.events {
            let payload = serde_json::to_string(&ev.payload).unwrap_or_else(|_| "{}".into());
            store.upsert_sync_inbox(
                &ev.event_id,
                ev.seq,
                books_id,
                &ev.device_id,
                &ev.branch_id,
                &ev.event_type,
                ev.schema_ver,
                &ev.hlc,
                &payload,
                &ev.received_at,
            )?;
            after = after.max(ev.seq);
            report.pulled += 1;
        }
        store.set_cloud_pull_cursor(after)?;
        report.head_seq = page.head_seq;
        if !page.has_more {
            break;
        }
    }
    report.applied = store.apply_pending_sync_inbox(500)?;
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncStatusView {
    pub books_id: String,
    pub unsent: i64,
    pub unapplied: i64,
    pub pull_cursor: i64,
    pub claim_up_to_date: bool,
    pub note: String,
}

impl SyncStatusView {
    pub fn from_store(store: &Store) -> Result<Self, String> {
        let f = store.sync_freshness()?;
        let claim = f.fully_caught_up;
        let note = if f.paused {
            if store.cloud_sync_pause_reason().unwrap_or_default() == "duress" {
                // Tip-off safe: look idle, not "wiped".
                "Ready.".into()
            } else {
                "Sync paused after wipe — Restore or Start fresh in Backup.".into()
            }
        } else if claim {
            "Caught up with cloud.".into()
        } else if f.unsent_outbox > 0 && f.unapplied_inbox > 0 {
            format!(
                "{} unsent locally, {} waiting to apply from cloud.",
                f.unsent_outbox, f.unapplied_inbox
            )
        } else if f.unsent_outbox > 0 {
            format!("{} changes not yet backed up.", f.unsent_outbox)
        } else if f.unapplied_inbox > 0 {
            format!("{} cloud changes waiting to apply.", f.unapplied_inbox)
        } else {
            "Sync in progress…".into()
        };
        Ok(Self {
            books_id: f.books_id,
            unsent: f.unsent_outbox,
            unapplied: f.unapplied_inbox,
            pull_cursor: f.pull_cursor,
            claim_up_to_date: claim,
            note,
        })
    }
}

/// Owner-visible restore after Backup policy-1 pause (never from duress unlock chrome).
pub fn restore_from_cloud_after_pause(
    store: &Store,
    id_token: &str,
) -> Result<CatchUpReport, String> {
    store.clear_cloud_sync_pause_for_restore()?;
    bilateral_catch_up(store, id_token, true, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud_api::CloudFingerprint;

    #[test]
    fn empty_local_never_seeds_over_cloud() {
        let local = LocalBooksFingerprint {
            books_id: "b".into(),
            device_id: "d".into(),
            sale_count: 0,
            product_count: 0,
            unsent_outbox: 0,
            has_data: false,
        };
        let cloud = CloudFingerprint {
            books_id: "b".into(),
            event_count: 12,
            head_seq: 12,
            head_event_id: Some("e".into()),
            has_data: true,
        };
        assert_eq!(orient(&local, &cloud).action, OrientAction::RestoreFromCloud);
    }

    #[test]
    fn both_sides_data_is_bilateral_union() {
        let local = LocalBooksFingerprint {
            books_id: "b".into(),
            device_id: "d".into(),
            sale_count: 3,
            product_count: 1,
            unsent_outbox: 1,
            has_data: true,
        };
        let cloud = CloudFingerprint {
            books_id: "b".into(),
            event_count: 5,
            head_seq: 5,
            head_event_id: None,
            has_data: true,
        };
        assert_eq!(orient(&local, &cloud).action, OrientAction::BilateralUnion);
    }

    #[test]
    fn local_data_empty_cloud_needs_confirm() {
        let local = LocalBooksFingerprint {
            books_id: "b".into(),
            device_id: "d".into(),
            sale_count: 1,
            product_count: 0,
            unsent_outbox: 0,
            has_data: true,
        };
        let cloud = CloudFingerprint {
            books_id: "b".into(),
            event_count: 0,
            head_seq: 0,
            head_event_id: None,
            has_data: false,
        };
        assert_eq!(
            orient(&local, &cloud).action,
            OrientAction::SeedCloudNeedsConfirm
        );
    }
}
