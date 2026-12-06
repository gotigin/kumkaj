//! Drain `notify_outbox` SMS rows through a paired local gateway.
//!
//! Each update is its own statement. HTTP happens between statements so a
//! slow phone cannot hold the books lock across the sale.

use super::Store;
use crate::notify::NotifyOutboxRow;
use crate::sms_gateway::{self, DrainSummary, OutboxWrite, Plan, SmsTransport};
use rusqlite::params;

impl Store {
    fn list_sms_pending(&self, limit: i64) -> Result<Vec<NotifyOutboxRow>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, created_at, channel, to_addr, template_key, payload_json, status, last_error
                 FROM notify_outbox
                 WHERE channel IN ('sms', 'whatsapp_or_sms')
                   AND lower(status) IN ('', 'queued', 'submitting', 'submitted', 'indeterminate')
                 ORDER BY created_at ASC
                 LIMIT ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![limit.max(1)], |r| {
                Ok(NotifyOutboxRow {
                    id: r.get(0)?,
                    created_at: r.get(1)?,
                    channel: r.get(2)?,
                    to_addr: r.get(3)?,
                    template_key: r.get(4)?,
                    payload_json: r.get(5)?,
                    status: r.get(6)?,
                    last_error: r.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    fn write_sms_row(&self, id: &str, write: &OutboxWrite) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE notify_outbox SET status = ?1, last_error = ?2, payload_json = ?3 WHERE id = ?4",
                params![write.status, write.last_error, write.payload_json, id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Hand pending SMS to `transport` and poll ones already accepted.
    /// WhatsApp rows are left alone. Call off the UI thread.
    pub fn drain_sms_outbox(&self, transport: &dyn SmsTransport) -> Result<DrainSummary, String> {
        let rows = self.list_sms_pending(20)?;
        let mut summary = DrainSummary::default();
        for row in rows {
            match sms_gateway::plan(&row) {
                Plan::Skip => {}
                Plan::LocalFail(reason) => {
                    self.write_sms_row(
                        &row.id,
                        &OutboxWrite {
                            status: "failed".into(),
                            last_error: reason,
                            payload_json: row.payload_json.clone(),
                        },
                    )?;
                    summary.failed += 1;
                }
                Plan::Accept { to, body, key } => {
                    let write = sms_gateway::after_accept(&row, transport.accept(&to, &body, &key));
                    let status = write.status.clone();
                    self.write_sms_row(&row.id, &write)?;
                    sms_gateway::note_outcome(&mut summary, &status, false);
                }
                Plan::Poll { gateway_id } => {
                    let write = sms_gateway::after_poll(&row, transport.poll(&gateway_id));
                    let status = write.status.clone();
                    self.write_sms_row(&row.id, &write)?;
                    sms_gateway::note_outcome(&mut summary, &status, true);
                }
            }
        }
        Ok(summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notify::draft_booking_alert;
    use crate::sms_gateway::{GatewayMessage, SmsSendError};
    use std::path::PathBuf;
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Script {
        accepts: Mutex<Vec<String>>,
        polls: Mutex<u32>,
        fail_accept: bool,
    }

    impl SmsTransport for Script {
        fn accept(&self, _to: &str, _body: &str, idempotency_key: &str) -> Result<GatewayMessage, SmsSendError> {
            self.accepts.lock().unwrap().push(idempotency_key.to_string());
            if self.fail_accept {
                return Err(SmsSendError::Transient("phone off".into()));
            }
            Ok(GatewayMessage {
                id: format!("gw-{idempotency_key}"),
                status: "submitted".into(),
                error: None,
            })
        }

        fn poll(&self, id: &str) -> Result<GatewayMessage, SmsSendError> {
            *self.polls.lock().unwrap() += 1;
            Ok(GatewayMessage {
                id: id.into(),
                status: "delivered".into(),
                error: None,
            })
        }
    }

    fn temp_db() -> PathBuf {
        let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        crate::test_dirs::run_root().join(format!("moklanjo-sms-{n}.sqlite3"))
    }

    #[test]
    fn drain_uses_row_id_then_polls_and_skips_whatsapp() {
        let store = Store::open_path(&temp_db()).unwrap();
        let sms = draft_booking_alert("919800000000", "MK4", "Pune", "/track/MK4");
        let sms_id = sms.id.clone();
        store.queue_notify(&sms).unwrap();
        let mut wa = draft_booking_alert("919800000000", "MK9", "Pune", "/track/MK9");
        wa.channel = "whatsapp".into();
        store.queue_notify(&wa).unwrap();
        let script = Script {
            accepts: Mutex::new(Vec::new()),
            polls: Mutex::new(0),
            fail_accept: false,
        };
        let first = store.drain_sms_outbox(&script).unwrap();
        assert_eq!(first.accepted, 1);
        assert_eq!(first.polled, 0);
        assert_eq!(script.accepts.lock().unwrap().as_slice(), [sms_id.as_str()]);
        let second = store.drain_sms_outbox(&script).unwrap();
        assert_eq!(second.polled, 1);
        assert_eq!(second.delivered, 1);
        assert_eq!(*script.polls.lock().unwrap(), 1);
        assert!(script.accepts.lock().unwrap().len() == 1, "no second accept");
        let left = store.list_notify_outbox(10).unwrap();
        let sms_row = left.iter().find(|r| r.id == sms_id).unwrap();
        assert_eq!(sms_row.status, "delivered");
        let wa_row = left.iter().find(|r| r.channel == "whatsapp").unwrap();
        assert_eq!(wa_row.status, "queued");
    }

    #[test]
    fn transient_accept_leaves_the_row_queued() {
        let store = Store::open_path(&temp_db()).unwrap();
        let sms = draft_booking_alert("919800000000", "MK5", "Pune", "/track/MK5");
        let sms_id = sms.id.clone();
        store.queue_notify(&sms).unwrap();
        let script = Script {
            accepts: Mutex::new(Vec::new()),
            polls: Mutex::new(0),
            fail_accept: true,
        };
        let summary = store.drain_sms_outbox(&script).unwrap();
        assert_eq!(summary.left_queued, 1);
        assert_eq!(summary.failed, 0);
        let row = store
            .list_notify_outbox(5)
            .unwrap()
            .into_iter()
            .find(|r| r.id == sms_id)
            .unwrap();
        assert_eq!(row.status, "queued");
        assert_eq!(row.last_error, "phone off");
    }
}
