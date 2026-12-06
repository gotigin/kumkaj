//! Per-shop cloud entitlement (docs/CLOUD_PLANS.md §1 and §5).
//!
//! Sync follows the shop's subscribed configuration, keyed by `books_id`.
//! Free forever and dedicated support-only do not include live sync. The
//! paid live-cloud floor (any `includes_live_cloud` configuration, minimum
//! 10 GB + 2.5 Mbps) does. There is no unpaid sync allowance.
//!
//! After `ends_at`: one calendar month of grace (still live), then one
//! calendar month retrieve-only (pull; no new uploads or writer lease).
//! Past that, sync is closed. An open-ended live row (`ends_at` null, used
//! for custom) stays live.

use chrono::{DateTime, Duration, Months, Utc};
use uuid::Uuid;

pub const MSG_NO_ENTITLEMENT: &str = "shop has no live cloud entitlement";
pub const MSG_NO_LIVE_SYNC: &str = "shop entitlement does not include live sync";
pub const MSG_ENDED: &str = "shop live cloud entitlement has ended";
pub const MSG_RETRIEVE_ONLY: &str = "shop cloud is in retrieve-only window; new uploads are closed";
pub const MSG_SIBLING_OVERWRITE: &str = "refusing to overwrite a sibling shop entitlement";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncOp {
    Push,
    Pull,
    Lease,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncGate {
    Allow,
    Deny {
        http_status: u16,
        message: &'static str,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntitlementSnap {
    pub includes_live_cloud: bool,
    pub status: String,
    pub ends_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coverage {
    Live,
    RetrieveOnly,
    Ended,
}

fn deny(http_status: u16, message: &'static str) -> SyncGate {
    SyncGate::Deny {
        http_status,
        message,
    }
}

fn add_months(t: DateTime<Utc>, months: u32) -> DateTime<Utc> {
    t.checked_add_months(Months::new(months))
        .unwrap_or_else(|| t + Duration::days(30 * i64::from(months)))
}

/// Where `now` sits relative to subscription end. `None` is an open term.
pub fn coverage(now: DateTime<Utc>, ends_at: Option<DateTime<Utc>>) -> Coverage {
    let Some(ends) = ends_at else {
        return Coverage::Live;
    };
    if now <= ends {
        return Coverage::Live;
    }
    if now <= add_months(ends, 1) {
        return Coverage::Live;
    }
    if now <= add_months(ends, 2) {
        return Coverage::RetrieveOnly;
    }
    Coverage::Ended
}

pub fn gate_sync(now: DateTime<Utc>, snap: Option<&EntitlementSnap>, op: SyncOp) -> SyncGate {
    let Some(snap) = snap else {
        return deny(402, MSG_NO_ENTITLEMENT);
    };
    if snap.status != "active" {
        return deny(
            402,
            if snap.includes_live_cloud {
                MSG_ENDED
            } else {
                MSG_NO_ENTITLEMENT
            },
        );
    }
    if !snap.includes_live_cloud {
        return deny(403, MSG_NO_LIVE_SYNC);
    }
    match coverage(now, snap.ends_at) {
        Coverage::Live => SyncGate::Allow,
        Coverage::RetrieveOnly => match op {
            SyncOp::Pull => SyncGate::Allow,
            SyncOp::Push | SyncOp::Lease => deny(402, MSG_RETRIEVE_ONLY),
        },
        Coverage::Ended => deny(402, MSG_ENDED),
    }
}

/// A shop upsert may refresh `target` only. Any other `books_id` in the
/// write set is a sibling overwrite and must be refused.
pub fn assert_shop_write_isolated(target: Uuid, touched: &[Uuid]) -> Result<(), &'static str> {
    if touched.iter().any(|id| *id != target) {
        Err(MSG_SIBLING_OVERWRITE)
    } else {
        Ok(())
    }
}

/// Support-only credit applies to this shop's own unused support year.
/// An unattached account template credits a live-cloud checkout only when
/// the account has no shop entitlement rows yet (legacy single shop that
/// was not auto-attached). A sibling shop's support is never spent here.
pub fn support_credit_applies(
    this_shop_plan: Option<&str>,
    account_is_support_only: bool,
    shop_entitlement_rows: usize,
) -> bool {
    match this_shop_plan {
        Some("support_only") => true,
        Some(_) => false,
        None => account_is_support_only && shop_entitlement_rows == 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(live: bool, status: &str, ends: Option<DateTime<Utc>>) -> EntitlementSnap {
        EntitlementSnap {
            includes_live_cloud: live,
            status: status.to_string(),
            ends_at: ends,
        }
    }

    fn at(rfc: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(rfc)
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn paid_floor_allows_sync_support_only_does_not() {
        let now = at("2026-06-01T00:00:00Z");
        let ends = at("2027-06-01T00:00:00Z");
        let live = snap(true, "active", Some(ends));
        assert_eq!(gate_sync(now, Some(&live), SyncOp::Push), SyncGate::Allow);
        assert_eq!(gate_sync(now, Some(&live), SyncOp::Pull), SyncGate::Allow);
        assert_eq!(gate_sync(now, Some(&live), SyncOp::Lease), SyncGate::Allow);

        let support = snap(false, "active", Some(ends));
        assert_eq!(
            gate_sync(now, Some(&support), SyncOp::Push),
            deny(403, MSG_NO_LIVE_SYNC)
        );
        assert_eq!(
            gate_sync(now, Some(&support), SyncOp::Pull),
            deny(403, MSG_NO_LIVE_SYNC)
        );
        assert_eq!(
            gate_sync(now, None, SyncOp::Lease),
            deny(402, MSG_NO_ENTITLEMENT)
        );
    }

    #[test]
    fn grace_is_live_then_retrieve_then_closed() {
        let ends = at("2026-01-01T00:00:00Z");
        let live = snap(true, "active", Some(ends));

        assert_eq!(
            gate_sync(ends, Some(&live), SyncOp::Push),
            SyncGate::Allow,
            "last instant of the paid year"
        );
        let grace_end = add_months(ends, 1);
        assert_eq!(
            gate_sync(grace_end, Some(&live), SyncOp::Lease),
            SyncGate::Allow,
            "end of the one-month grace"
        );
        let retrieve = grace_end + Duration::seconds(1);
        assert_eq!(
            gate_sync(retrieve, Some(&live), SyncOp::Pull),
            SyncGate::Allow
        );
        assert_eq!(
            gate_sync(retrieve, Some(&live), SyncOp::Push),
            deny(402, MSG_RETRIEVE_ONLY)
        );
        assert_eq!(
            gate_sync(retrieve, Some(&live), SyncOp::Lease),
            deny(402, MSG_RETRIEVE_ONLY)
        );
        let retrieve_end = add_months(ends, 2);
        assert_eq!(
            gate_sync(retrieve_end, Some(&live), SyncOp::Pull),
            SyncGate::Allow
        );
        let closed = retrieve_end + Duration::seconds(1);
        assert_eq!(
            gate_sync(closed, Some(&live), SyncOp::Pull),
            deny(402, MSG_ENDED)
        );
        assert_eq!(
            gate_sync(closed, Some(&live), SyncOp::Push),
            deny(402, MSG_ENDED)
        );
    }

    #[test]
    fn open_ended_live_custom_stays_live() {
        let row = snap(true, "active", None);
        assert_eq!(
            gate_sync(at("2030-01-01T00:00:00Z"), Some(&row), SyncOp::Push),
            SyncGate::Allow
        );
    }

    #[test]
    fn shop_write_refuses_sibling_books() {
        let shop_a = Uuid::from_u128(1);
        let shop_b = Uuid::from_u128(2);
        assert_eq!(assert_shop_write_isolated(shop_b, &[shop_b]), Ok(()));
        assert_eq!(
            assert_shop_write_isolated(shop_b, &[shop_a]),
            Err(MSG_SIBLING_OVERWRITE)
        );
        assert_eq!(
            assert_shop_write_isolated(shop_b, &[shop_b, shop_a]),
            Err(MSG_SIBLING_OVERWRITE)
        );
    }

    #[test]
    fn support_credit_does_not_cross_shops() {
        assert!(support_credit_applies(Some("support_only"), false, 2));
        assert!(!support_credit_applies(Some("live_cloud"), true, 2));
        assert!(!support_credit_applies(None, true, 2));
        assert!(support_credit_applies(None, true, 0));
        assert!(!support_credit_applies(None, false, 0));
    }
}
