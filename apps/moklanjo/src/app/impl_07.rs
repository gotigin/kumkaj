impl App {
    fn activate_existing_server(&mut self, cx: &mut Cx, server_id: &str) -> Result<(), String> {
        if role_open_busy().load(std::sync::atomic::Ordering::SeqCst) {
            return Ok(());
        }
        self.blur_server_pick_fields(cx);
        self.resolve_data_base(cx);
        let (base, switching_in) = {
            let st = app_state().lock().unwrap();
            (
                st.data_base
                    .clone()
                    .ok_or_else(|| "No data directory".to_string())?,
                st.device_role != DeviceRole::Server,
            )
        };
        server_existing_job(base, server_id.to_string(), switching_in);
        self.paint_role_open_busy_chrome(cx);
        Ok(())
    }

    fn finish_server_existing_opened(&mut self, cx: &mut Cx, store: Store, switching_in: bool) {
        self.paint_role_open_busy_chrome(cx);
        let (old, other_books, open_path) = {
            let mut st = app_state().lock().unwrap();
            let old = st.store.take();
            let other_books = Self::is_other_books(old.as_ref(), &store);
            let open_path = store.db_path().to_path_buf();
            st.store = Some(store);
            st.picking_server = false;
            let _ = st.refresh_local_servers();
            if other_books {
                st.reset_for_other_books();
            }
            let chosen = (st.language_follow_platform, st.locale.language.clone());
            let _ = st.reload_all();
            st.language_follow_platform = chosen.0;
            st.locale.language = chosen.1;
            Self::persist_setup_language(&mut st);
            // Unfinished new shop (killed before PIN) re-offers until applied/skipped.
            if Self::should_offer_app_template(&st) {
                self.enter_app_template_offer(&mut st, switching_in);
            } else {
                self.finish_as_server(&mut st, switching_in);
            }
            (old, other_books, open_path)
        };
        retarget_auto_backups(Some(open_path));
        drop_store_off_ui(old);
        self.sync_chrome(cx);
        end_role_open_busy();
        self.paint_role_open_busy_chrome(cx);
        self.repaint_after_books_switch(cx, other_books);
        self.maybe_smoke_auto_unlock(cx);
    }

    /// First-run restore finished: books are the backup; skip templates → Lock.
    fn finish_server_restored_opened(&mut self, cx: &mut Cx, store: Store) {
        self.paint_role_open_busy_chrome(cx);
        let (old, other_books, open_path) = {
            let mut st = app_state().lock().unwrap();
            let old = st.store.take();
            let other_books = Self::is_other_books(old.as_ref(), &store);
            let open_path = store.db_path().to_path_buf();
            st.store = Some(store);
            st.picking_server = false;
            st.awaiting_app_template = false;
            let _ = st.refresh_local_servers();
            if other_books {
                st.reset_for_other_books();
            }
            let chosen = (st.language_follow_platform, st.locale.language.clone());
            let _ = st.reload_all();
            st.language_follow_platform = chosen.0;
            st.locale.language = chosen.1;
            Self::persist_setup_language(&mut st);
            st.session = None;
            st.clear_team_edit_selection();
            // Owner PIN / staff come from the backup (reload_all set owner_setup_complete).
            self.finish_as_server(&mut st, true);
            st.status = st.t("setup_restored");
            (old, other_books, open_path)
        };
        retarget_auto_backups(Some(open_path));
        drop_store_off_ui(old);
        self.sync_chrome(cx);
        end_role_open_busy();
        self.paint_role_open_busy_chrome(cx);
        self.repaint_after_books_switch(cx, other_books);
        self.maybe_smoke_auto_unlock(cx);
    }

    /// DeviceSetup: pick a backup when no Server exists yet.
    fn begin_setup_restore(&mut self, cx: &mut Cx) {
        if role_open_busy().load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        self.resolve_data_base(cx);
        let (ok, title) = {
            let mut st = app_state().lock().unwrap();
            let _ = st.refresh_local_servers();
            if !st.local_servers.is_empty() {
                (false, st.t("choose_device_use"))
            } else {
                (true, st.t("restore_backup"))
            }
        };
        if !ok {
            self.set_status(
                cx,
                "This install already has a shop server — use Settings → Backup → Restore backup.",
            );
            return;
        }
        cx.open_select_file_dialog(
            FileDialog::new()
                .set_title(title)
                .add_filter("Backups".into(), vec!["sqlite3".into()])
                .set_id(live_id!(setup_restore_pick)),
        );
    }

    fn restore_backup_on_setup(&mut self, cx: &mut Cx, backup: PathBuf) {
        if role_open_busy().load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        self.resolve_data_base(cx);
        let job = (|| -> Result<PathBuf, String> {
            store::check_backup_file(&backup)?;
            let mut st = app_state().lock().unwrap();
            let _ = st.refresh_local_servers();
            if !st.local_servers.is_empty() {
                return Err(
                    "This install already has a shop server — use Settings → Backup → Restore backup."
                        .into(),
                );
            }
            st.data_base
                .clone()
                .ok_or_else(|| "No data directory".to_string())
        })();
        match job {
            Ok(base) => {
                server_restore_job(base, backup);
                self.paint_role_open_busy_chrome(cx);
            }
            Err(e) => self.set_status(cx, e),
        }
    }

    /// Isolated UI smoke (`scripts/run-ui-smoke-isolated.sh`): auto Server once.
    fn maybe_smoke_auto_server(&mut self, cx: &mut Cx) {
        use std::sync::atomic::{AtomicBool, Ordering};
        static DONE: AtomicBool = AtomicBool::new(false);
        if DONE.load(Ordering::SeqCst) {
            return;
        }
        if std::env::var("KUMKAJ_ENV").ok().as_deref() == Some("production") {
            return;
        }
        let on = matches!(
            std::env::var("KUMKAJ_SMOKE_AUTO_SERVER").ok().as_deref(),
            Some("1" | "true" | "yes" | "on")
        );
        if !on {
            return;
        }
        if role_open_busy().load(Ordering::SeqCst) {
            return;
        }
        let on_setup = {
            let st = app_state().lock().unwrap();
            st.screen == Screen::DeviceSetup && st.session.is_none() && !st.awaiting_app_template
        };
        if !on_setup {
            return;
        }
        DONE.store(true, Ordering::SeqCst);
        log!("Kumkaj smoke: auto Server");
        self.begin_server_mode(cx);
        // A data dir that already holds servers lands on the list: the harness
        // opens the one used last, as a person would tap Open.
        let pick_from = {
            let st = app_state().lock().unwrap();
            if st.picking_server {
                st.data_base.clone()
            } else {
                None
            }
        };
        if let Some(base) = pick_from {
            if let Ok(Some(id)) = local_servers::active_or_first_server_id(&base) {
                if let Err(e) = self.activate_existing_server(cx, &id) {
                    self.set_status(cx, e);
                }
            }
        }
    }

    /// Isolated UI smoke: `KUMKAJ_SMOKE_AUTO_UNLOCK=<pin>` once on Lock.
    fn maybe_smoke_auto_unlock(&mut self, cx: &mut Cx) {
        use std::sync::atomic::{AtomicBool, Ordering};
        static DONE: AtomicBool = AtomicBool::new(false);
        if DONE.load(Ordering::SeqCst) {
            return;
        }
        if std::env::var("KUMKAJ_ENV").ok().as_deref() == Some("production") {
            return;
        }
        let Ok(pin) = std::env::var("KUMKAJ_SMOKE_AUTO_UNLOCK") else {
            return;
        };
        let pin = pin.trim().to_string();
        if pin.len() < 4 {
            return;
        }
        let ready = {
            let st = app_state().lock().unwrap();
            st.screen == Screen::Lock
                && st.session.is_none()
                && st.owner_setup_complete
                && st.store.is_some()
                && !st.pin_reset_required
        };
        if !ready {
            return;
        }
        DONE.store(true, Ordering::SeqCst);
        {
            let mut st = app_state().lock().unwrap();
            st.lock_as_owner = true;
            st.pin_buffer = pin;
        }
        log!("Kumkaj smoke: auto unlock");
        self.try_unlock(cx);
    }

    /// A refusal (wrong or missing PIN, not the Owner) is an error whatever
    /// its wording. The snack kind is otherwise guessed from English words,
    /// and a line read as plain Info is not shown as a snack while locked —
    /// so "Only the Owner can remove a server" appeared on the status line
    /// under an older snack that still said the PIN was missing.
    fn show_refusal(&mut self, cx: &mut Cx, msg: String) {
        self.set_status_line_only(cx, &msg);
        self.show_snack(cx, SnackKind::Error, msg);
    }

    /// Wipe a local server from this device. Owner PIN of **that** shop
    /// required (vision §17) — not staff, not an unlocked non-owner session.
    fn delete_existing_server(&mut self, cx: &mut Cx, server_id: &str) -> Result<(), String> {
        self.resolve_data_base(cx);
        let pin = self.ui.text_input(cx, ids!(server_remove_pin)).text();
        let base = {
            let st = app_state().lock().unwrap();
            st.data_base
                .clone()
                .ok_or_else(|| "No data directory".to_string())?
        };
        let target = local_servers::server_db_path(&base, server_id);
        // Prove Owner while the books file is still open / unlockable.
        {
            let st = app_state().lock().unwrap();
            if let Some(actor) = st.session.as_ref() {
                if !actor.is_owner() {
                    return Err(st.t("only_owner_remove_server"));
                }
            }
            let open_is_target = st
                .store
                .as_ref()
                .is_some_and(|s| s.db_path() == target.as_path());
            if open_is_target {
                let store = st
                    .store
                    .as_ref()
                    .ok_or_else(|| "Storage not ready".to_string())?;
                if store.owner_setup_complete().unwrap_or(false) {
                    let pin = pin.trim();
                    if pin.is_empty() {
                        return Err(st.t("owner_pin_remove_server"));
                    }
                    if store.authenticate_owner_pin(pin)?.is_none() {
                        return Err(st.t("only_owner_remove_server"));
                    }
                }
            } else {
                drop(st);
                if let Err(e) = local_servers::assert_owner_may_delete(&base, server_id, &pin) {
                    let st = app_state().lock().unwrap();
                    return Err(match e.as_str() {
                        "owner_pin_remove_server" => st.t("owner_pin_remove_server"),
                        "only_owner_remove_server" => st.t("only_owner_remove_server"),
                        _ => e,
                    });
                }
            }
        }
        let clearing = {
            let st = app_state().lock().unwrap();
            st.store
                .as_ref()
                .is_some_and(|s| s.db_path() == target.as_path())
        };
        if clearing {
            net::stop_server();
            // The backup loop must not reopen this path before the files go.
            retarget_auto_backups(None);
            let old = {
                let mut st = app_state().lock().unwrap();
                let old = st.store.take();
                // Its name, logo, cart and sign-in go with it.
                st.forget_open_shop();
                st.session = None;
                st.clear_team_edit_selection();
                st.onboarding_complete = false;
                st.owner_setup_complete = false;
                old
            };
            drop_store_before_delete(old);
        }
        local_servers::delete_local_server(&base, server_id)?;
        self.ui
            .text_input(cx, ids!(server_remove_pin))
            .set_text(cx, "");
        self.blur_server_pick_fields(cx);
        self.clear_snack(cx);
        {
            let mut st = app_state().lock().unwrap();
            let _ = st.refresh_local_servers();
            // Other shops stay listed; with none left the Server / Client
            // choice (and first-run Restore backup) comes back.
            if st.local_servers.is_empty() {
                st.picking_server = false;
                st.status = st.t("choose_device_use");
            } else {
                st.picking_server = true;
                st.status.clear();
            }
        }
        self.sync_chrome(cx);
        Ok(())
    }

    fn finish_as_server(&mut self, st: &mut AppState, switching_in: bool) {
        st.device_role = DeviceRole::Server;
        st.must_confirm_device_role = false;
        st.picking_server = false;
        st.pin_buffer.clear();
        st.nav_back.clear();
        st.nav_forward.clear();
        // Parent of Lock so mouse/Android Back returns to Server/Client pick.
        st.nav_back.push(Screen::DeviceSetup);
        if let Some(store) = st.store.as_ref() {
            let _ = store.set_device_role(DeviceRole::Server.as_str());
            if switching_in {
                if let Ok(Some(owner)) = store
                    .list_staff()
                    .map(|s| s.into_iter().find(|m| m.is_owner()))
                {
                    let _ = store.set_extra_tills_allowed(false, &owner);
                }
                st.extra_tills_allowed = false;
                net::stop_server();
            } else if st.extra_tills_allowed {
                let path = store.db_path().to_path_buf();
                if net::ensure_server(path).is_ok() {
                    firewall_job(|| Ok(net::firewall_allows_phones()));
                }
            }
        }
        // First Server lock → Owner; else remembered chip.
        st.apply_lock_role_selection();
        st.screen = Screen::Lock;
        // No "Server Mode — set Owner PIN / unlock as Owner" line: the PIN
        // prompt and its ℹ say it (cluster text, owner 2026-11-14).
        st.status.clear();
    }

    /// Start Client Mode without blocking the UI (first open migrates the
    /// client cache — can take a long time on Android). Busy chrome + Cancel
    /// replace Server/Client until the worker finishes.
    fn begin_client_mode(&mut self, cx: &mut Cx) {
        if role_open_busy().load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        self.resolve_data_base(cx);
        let base = {
            let st = app_state().lock().unwrap();
            st.data_base.clone()
        };
        let Some(base) = base else {
            // Never call set_status while holding app_state (deadlock).
            self.set_status(cx, "No data directory");
            return;
        };
        client_mode_job(base);
        self.paint_role_open_busy_chrome(cx);
    }

    /// Apply a Store opened on the client-mode worker (Signal handler).
    /// Skip full `reload_all` — on Android that froze the UI (Cancel dead)
    /// after the worker finished; ClientPair only needs paired + language.
    fn finish_client_mode_opened(&mut self, cx: &mut Cx, store: Store) {
        if role_cancelled() {
            drop_store_off_ui(Some(store));
            end_role_open_busy();
            self.paint_role_open_busy_chrome(cx);
            self.set_status(cx, app_t("cancelled"));
            return;
        }
        // Busy chrome still on ("Preparing desk…") from role_open_finish.
        self.paint_role_open_busy_chrome(cx);
        // The device is an extra till from here on: the workers that follow a
        // shop's own books (backups, the SMS phone, cloud sync) are pointed
        // away from the shop that was open. They kept running on it, and a
        // later Remove of that shop did not stop them first.
        retarget_auto_backups(None);
        let client_paired = store_client_paired(Some(&store));
        let status_msg = {
            let mut st = app_state().lock().unwrap();
            let old = st.store.take();
            // From a shop's own books to the extra-till cache: nothing punched
            // or picked in that shop may ride along.
            if Self::is_other_books(old.as_ref(), &store) {
                st.reset_for_other_books();
            }
            st.store = Some(store);
            // The Client cache has printers of its own, never a desk's.
            st.use_open_desk_printers();
            st.picking_server = false;
            let chosen = (st.language_follow_platform, st.locale.language.clone());
            st.client_paired = client_paired;
            st.language_follow_platform = chosen.0;
            st.locale.language = chosen.1;
            Self::persist_setup_language(&mut st);
            st.device_role = DeviceRole::Client;
            st.must_confirm_device_role = false;
            st.owner_setup_complete = true;
            st.onboarding_complete = true;
            st.extra_tills_allowed = false;
            st.pin_buffer.clear();
            st.nav_back.clear();
            st.nav_forward.clear();
            st.products.clear();
            st.staff.clear();
            st.recent_sales.clear();
            st.found_servers.clear();
            st.apply_lock_role_selection();
            // Always ClientPair — Find / tap a shop / Pair. Never skip to Lock
            // and trap the till on a previous pairing (multi-server Wi‑Fi).
            st.nav_back.push(Screen::DeviceSetup);
            st.screen = Screen::ClientPair;
            // No instruction bar (the English-only "Client Mode — find the
            // Server…" / "unlock to sell" outlived their screens): the
            // pairing screen's ℹ says how (2026-11-14).
            let _ = client_paired;
            let msg = String::new();
            st.status.clear();
            (old, msg)
        };
        drop_store_off_ui(status_msg.0);
        end_role_open_busy();
        self.paint_role_open_busy_chrome(cx);
        self.show_screen(cx, Screen::ClientPair);
        self.paint_header_back_chrome(cx);
        self.set_status(cx, status_msg.1);
        *deferred_role_open_sync_frame().lock().unwrap() = Some(cx.new_next_frame());
    }

    fn paint_role_open_busy_chrome(&mut self, cx: &mut Cx) {
        let busy = role_open_busy().load(std::sync::atomic::Ordering::SeqCst);
        let cancel = app_t("cancel");
        let status = books_work_status()
            .lock()
            .unwrap()
            .clone()
            .unwrap_or_else(|| app_t("opening_client"));
        // Unknown (state busy elsewhere) shows neither extra button.
        let (awaiting_tmpl, no_servers, has_servers, picking) = app_state()
            .try_lock()
            .map(|st| {
                (
                    st.awaiting_app_template,
                    st.local_servers.is_empty(),
                    !st.local_servers.is_empty(),
                    st.picking_server,
                )
            })
            .unwrap_or((false, false, false, false));
        // The list of servers on this install (open one / create another).
        let show_pick = !busy && picking && !awaiting_tmpl;
        // Hide Server/Client while creating/opening, while the server list is
        // open, or while Shop templates is offered.
        let idle = !busy && !show_pick && !awaiting_tmpl;
        self.ui
            .view(cx, ids!(device_role_actions))
            .set_visible(cx, idle);
        // No Server yet: Restore backup. A Server exists: Create new server.
        self.ui
            .button(cx, ids!(device_role_restore))
            .set_visible(cx, idle && no_servers);
        self.ui
            .button(cx, ids!(device_role_new_server))
            .set_visible(cx, idle && has_servers);
        self.paint_server_pick_layer(cx, show_pick);
        self.ui
            .view(cx, ids!(app_template_section))
            .set_visible(cx, awaiting_tmpl && !busy);
        self.ui
            .widget(cx, ids!(device_role_busy_label))
            .set_text(cx, &plain_display_text(&status));
        self.ui
            .widget(cx, ids!(device_role_busy_label))
            .set_visible(cx, busy);
        self.ui
            .button(cx, ids!(device_role_cancel))
            .set_text(cx, &cancel);
        self.ui
            .button(cx, ids!(device_role_cancel))
            .set_visible(cx, busy);
    }

    fn set_extra_tills(&mut self, cx: &mut Cx, allowed: bool) {
        self.ensure_store(cx);
        let err = {
            let mut st = app_state().lock().unwrap();
            if let Err(e) = st.require_server_host("Change extra tills") {
                Some(e)
            } else if st.store.is_none() {
                Some("Storage not ready".into())
            } else {
                match st.actor() {
                    Err(e) => Some(e),
                    Ok(actor) => {
                        if let Err(e) = st
                            .store
                            .as_ref()
                            .unwrap()
                            .set_extra_tills_allowed(allowed, &actor)
                        {
                            Some(e)
                        } else {
                            st.extra_tills_allowed = allowed;
                            if allowed {
                                let store = st.store.as_ref().unwrap();
                                let code = store.ensure_server_pairing_code().unwrap_or_default();
                                let path = store.db_path().to_path_buf();
                                if let Err(e) = net::ensure_server(path) {
                                    st.status = format!("Extra tills on, LAN listen failed: {e}");
                                } else {
                                    st.status = format!("Extra tills on · pairing code {code}");
                                    firewall_job(|| Ok(net::firewall_allows_phones()));
                                }
                            } else {
                                net::stop_server();
                                st.status =
                                    "Extra tills off — this device still holds the shop books"
                                        .into();
                            }
                            None
                        }
                    }
                }
            }
        };
        if let Some(e) = err {
            self.set_status(cx, e);
        }
        self.sync_chrome(cx);
    }

    /// Copy digits from the lock PIN field into `pin_buffer` (max 12).
    fn sync_pin_buffer_from_field(&mut self, cx: &mut Cx) {
        let text = self.ui.text_input(cx, ids!(lock_pin_input)).text();
        let digits: String = text.chars().filter(|c| c.is_ascii_digit()).take(12).collect();
        let mut st = app_state().lock().unwrap();
        st.pin_buffer = digits;
    }

    /// Seconds left on the wrong-PIN block, or None when unlock may proceed.
    fn unlock_block_remaining(&self) -> Option<u64> {
        let mut st = app_state().lock().unwrap();
        let until = st.unlock_blocked_until?;
        match until.checked_duration_since(std::time::Instant::now()) {
            Some(left) => Some(left.as_secs() + 1),
            None => {
                st.unlock_blocked_until = None;
                None
            }
        }
    }

    /// Replace Pair now with the progress line and Cancel for this attempt.
    fn paint_pair_busy_chrome(&mut self, cx: &mut Cx) {
        let busy = client_pair_busy().load(std::sync::atomic::Ordering::SeqCst);
        let status = client_pair_progress().lock().unwrap().clone();
        self.ui.button(cx, ids!(client_pair_btn)).set_visible(cx, !busy);
        self.ui
            .widget(cx, ids!(client_pair_progress))
            .set_visible(cx, busy);
        if busy && !status.is_empty() {
            self.ui
                .widget(cx, ids!(client_pair_progress))
                .set_text(cx, &plain_display_text(&status));
        }
        self.ui
            .button(cx, ids!(client_pair_cancel))
            .set_visible(cx, busy);
        if busy {
            let cancel = app_state().try_lock().ok().map(|st| st.t("cancel"));
            if let Some(cancel) = cancel {
                self.ui
                    .button(cx, ids!(client_pair_cancel))
                    .set_text(cx, &cancel);
            }
        }
    }

    /// Hide Pair now immediately. The worker drops its result when it next looks.
    fn abandon_client_pair(&mut self, cx: &mut Cx) {
        if !client_pair_busy().load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        net::set_pair_abandoned(true);
        client_pair_cancel().store(true, std::sync::atomic::Ordering::SeqCst);
        client_pair_busy().store(false, std::sync::atomic::Ordering::SeqCst);
        client_pair_progress().lock().unwrap().clear();
        self.paint_pair_busy_chrome(cx);
        if let Ok(mut st) = app_state().try_lock() {
            let msg = st.t("cancelled");
            st.pair_note = msg.clone();
            drop(st);
            self.set_status(cx, msg);
        }
    }

    fn finish_pair_cancelled(&mut self, cx: &mut Cx, attempt: u64) {
        if client_pair_gen().load(std::sync::atomic::Ordering::SeqCst) != attempt {
            return;
        }
        client_pair_clear();
        self.paint_pair_busy_chrome(cx);
        if let Ok(mut st) = app_state().try_lock() {
            let msg = st.t("cancelled");
            st.pair_note = msg.clone();
            drop(st);
            self.set_status(cx, msg);
        }
    }

    fn finish_pair_failed(&mut self, cx: &mut Cx, attempt: u64, msg: String) {
        if client_pair_gen().load(std::sync::atomic::Ordering::SeqCst) != attempt {
            return;
        }
        client_pair_clear();
        self.paint_pair_busy_chrome(cx);
        app_state().lock().unwrap().pair_note = msg.clone();
        self.ui
            .widget(cx, ids!(client_pair_status))
            .set_text(cx, &msg);
        self.set_status(cx, msg);
    }

    /// Pair now: hide the button, show Connecting… and Cancel, talk off the UI thread.
    fn start_client_pair(
        &mut self,
        cx: &mut Cx,
        host: String,
        code: String,
        name: String,
        device_id: String,
        expect_server_id: Option<String>,
    ) {
        if client_pair_busy().load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        if host.trim().is_empty() || code.trim().is_empty() {
            self.set_status(
                cx,
                "Type the office device's address and its pairing code",
            );
            return;
        }
        self.dismiss_soft_keyboard(cx);
        let connecting = app_t("lan_connecting");
        let attempt = client_pair_begin(&connecting);
        {
            let mut st = app_state().lock().unwrap();
            st.pair_note = connecting.clone();
        }
        self.ui
            .widget(cx, ids!(client_pair_status))
            .set_text(cx, &connecting);
        self.paint_pair_busy_chrome(cx);
        let _ = std::thread::Builder::new()
            .name("courier-pair".into())
            .spawn(move || {
                let reply = net::client_pair(
                    &host,
                    &code,
                    name.trim(),
                    &device_id,
                    expect_server_id.as_deref(),
                );
                let abandon = !client_pair_current(attempt)
                    || matches!(&reply, Err(e) if e.code() == "cancelled");
                if abandon {
                    publish_pair(attempt, LanOnce::PairCancelled(attempt));
                } else {
                    publish_pair(attempt, LanOnce::Paired(attempt, reply));
                }
            });
    }

    /// What the device's LAN threads brought back: pairing, sign-in, the
    /// Server's answers to writes, fresh books.
    fn take_lan_answers(&mut self, cx: &mut Cx) {
        let once = lan_once().lock().unwrap().take();
        match once {
            Some(LanOnce::SignIn {
                staff_id,
                pin,
                reply,
            }) => self.finish_lan_sign_in(cx, staff_id, pin, reply),
            Some(LanOnce::Paired(attempt, reply)) => {
                let cancelled = !client_pair_current(attempt)
                    || matches!(&reply, Err(e) if e.code() == "cancelled");
                if client_pair_gen().load(std::sync::atomic::Ordering::SeqCst) != attempt {
                    // Stale attempt — a newer Pair now owns the screen.
                } else if cancelled {
                    self.finish_pair_cancelled(cx, attempt);
                } else if let Err(e) = reply.as_ref() {
                    self.finish_pair_failed(cx, attempt, e.to_string());
                } else if let Ok((link, snap)) = reply {
                    let db = {
                        let st = app_state().lock().unwrap();
                        st.store.as_ref().map(|s| s.db_path().to_path_buf())
                    };
                    if let Some(db) = db {
                        let finishing = app_t("pair_finishing");
                        client_pair_set_progress(&finishing);
                        {
                            let mut st = app_state().lock().unwrap();
                            st.pair_note = finishing.clone();
                        }
                        self.ui
                            .widget(cx, ids!(client_pair_status))
                            .set_text(cx, &finishing);
                        self.paint_pair_busy_chrome(cx);
                        let _ = std::thread::Builder::new()
                            .name("courier-pair-apply".into())
                            .spawn(move || {
                                let applied = (|| -> Result<String, String> {
                                    if !client_pair_current(attempt) {
                                        return Err("cancelled".into());
                                    }
                                    let store = Store::open_path(&db)?;
                                    store.set_client_device_pairing(&link.base, &link.device)?;
                                    store.set_paired_server_id(&link.server_id)?;
                                    phone::forget_revision();
                                    net::apply_snapshot(&store, &snap)?;
                                    let name = [snap.venue_title.trim(), snap.org_name.trim()]
                                        .into_iter()
                                        .find(|n| !n.is_empty())
                                        .unwrap_or("the office")
                                        .to_string();
                                    Ok(name)
                                })();
                                if !client_pair_current(attempt)
                                    || matches!(&applied, Err(e) if e == "cancelled")
                                {
                                    if let Ok(store) = Store::open_path(&db) {
                                        let _ = store.clear_client_pairing();
                                    }
                                    publish_pair(attempt, LanOnce::PairCancelled(attempt));
                                    return;
                                }
                                let name = match applied {
                                    Ok(name) => name,
                                    Err(e) => {
                                        publish_pair(attempt, LanOnce::PairBooksReady(attempt, Err(e)));
                                        return;
                                    }
                                };
                                let opening = app_t("pair_opening");
                                client_pair_set_progress(&opening);
                                makepad_widgets::makepad_platform::thread::SignalToUI::set_ui_signal();
                                enum BooksOut {
                                    Ready(Option<std::path::PathBuf>),
                                    Cancelled,
                                    Failed(String),
                                }
                                let outcome = {
                                    let mut st = app_state().lock().unwrap();
                                    if !client_pair_current(attempt) {
                                        if let Some(store) = st.store.as_ref() {
                                            let _ = store.clear_client_pairing();
                                        }
                                        st.client_paired = false;
                                        st.screen = Screen::ClientPair;
                                        BooksOut::Cancelled
                                    } else {
                                        match st.reload_all() {
                                            Ok(()) if !client_pair_current(attempt) => {
                                                if let Some(store) = st.store.as_ref() {
                                                    let _ = store.clear_client_pairing();
                                                }
                                                st.client_paired = false;
                                                st.screen = Screen::ClientPair;
                                                BooksOut::Cancelled
                                            }
                                            Ok(()) => {
                                                let path = st
                                                    .store
                                                    .as_ref()
                                                    .map(|s| s.db_path().to_path_buf());
                                                st.client_paired = true;
                                                st.session = None;
                                                st.clear_team_edit_selection();
                                                st.lock_staff_id = None;
                                                st.lock_as_owner = false;
                                                st.screen = Screen::Lock;
                                                st.pair_note.clear();
                                                BooksOut::Ready(path)
                                            }
                                            Err(e) => BooksOut::Failed(e),
                                        }
                                    }
                                };
                                match outcome {
                                    BooksOut::Ready(path) => {
                                        if let Some(path) = path {
                                            phone::start(path);
                                        }
                                        publish_pair(
                                            attempt,
                                            LanOnce::PairBooksReady(attempt, Ok(name)),
                                        );
                                    }
                                    BooksOut::Cancelled => {
                                        publish_pair(attempt, LanOnce::PairCancelled(attempt));
                                    }
                                    BooksOut::Failed(e) => {
                                        publish_pair(attempt, LanOnce::PairBooksReady(attempt, Err(e)));
                                    }
                                }
                            });
                    } else {
                        self.finish_pair_failed(cx, attempt, "No store".into());
                    }
                }
            }
            Some(LanOnce::PairBooksReady(attempt, result)) => {
                if client_pair_gen().load(std::sync::atomic::Ordering::SeqCst) != attempt {
                    // Stale attempt — a newer Pair now owns the screen.
                } else {
                    match result {
                        Ok(name) => {
                            client_pair_clear();
                            self.paint_pair_busy_chrome(cx);
                            self.dismiss_soft_keyboard(cx);
                            self.show_screen(cx, Screen::Lock);
                            self.set_status(
                                cx,
                                format!("Paired with {name} — sign in with your office PIN"),
                            );
                            self.sync_chrome(cx);
                        }
                        Err(e) => self.finish_pair_failed(cx, attempt, e),
                    }
                }
            }
            Some(LanOnce::PairCancelled(attempt)) => self.finish_pair_cancelled(cx, attempt),
            None => {}
        }
        // The office forgot this device (Forget on the Server): back to
        // pairing, saying why. Waiting bookings stay on the device for after.
        let forgotten = {
            let mut st = app_state().lock().unwrap();
            if st.device_role == DeviceRole::Client
                && st.client_paired
                && phone::link_state().needs_pairing
            {
                st.client_paired = false;
                if let Some(store) = st.store.as_ref() {
                    let _ = store.clear_client_pairing();
                }
                st.session = None;
                st.clear_team_edit_selection();
                st.pair_note = st.t("device_forgotten");
                st.screen = Screen::ClientPair;
                true
            } else {
                false
            }
        };
        let answers = phone::take_done();
        let synced = phone::take_synced();
        if answers.is_empty() && !synced {
            // The header's link line may have changed (offline, waiting).
            self.sync_chrome(cx);
            return;
        }
        let _ = forgotten;
        let mut snack = None;
        let mut said = None;
        {
            let mut st = app_state().lock().unwrap();
            for answer in answers {
                match answer.reply {
                    Err(e) => {
                        // The Server's own words, said about what it was.
                        said = Some(if e.is_offline() {
                            format!("{} — {e}", answer.label)
                        } else {
                            format!("{}: {e}", answer.label)
                        });
                        if e.code() == "pair_again" {
                            st.client_paired = false;
                        }
                    }
                    Ok(reply) => {
                        said = Some(answer.done.clone());
                        if answer.follow == phone::Follow::Sale
                            && let Ok(sale) = serde_json::from_value::<Sale>(reply)
                        {
                            st.last_awb = sale.awb_no.clone();
                            said = Some(if sale.awb_no.is_empty() {
                                format!("Booked · {}", answer.done)
                            } else {
                                format!("Booked · AWB {} · {}", sale.awb_no, answer.done)
                            });
                            snack = Some((sale.id, answer.done));
                        }
                    }
                }
            }
            if synced {
                let _ = st.reload_all();
            }
        }
        if let Some(msg) = said {
            self.set_status(cx, msg);
        }
        if let Some((sale_id, _)) = &snack {
            // A booking's own receipt beats the status on the receipt line.
            let mut st = app_state().lock().unwrap();
            if let Some(text) = st
                .store
                .as_ref()
                .and_then(|s| s.format_receipt_text(sale_id).ok())
            {
                st.last_receipt = text;
            }
        }
        if let Some((sale_id, text)) = snack {
            self.show_undo_snackbar(cx, sale_id, text);
        }
        self.sync_chrome(cx);
    }

    fn show_found_servers(&mut self, cx: &mut Cx, found: Vec<net::FoundServer>) {
        let (text, show_label, fill_host, clear_host) = {
            let mut st = app_state().lock().unwrap();
            let (text, show_label, fill_host, clear_host) = if found.is_empty() {
                (st.t("no_server_found"), true, None, false)
            } else if found.len() == 1 {
                (st.t("servers_found_pick"), true, Some(found[0].host.clone()), false)
            } else {
                (st.t("servers_found_pick"), true, None, true)
            };
            st.found_servers = found;
            (text, show_label, fill_host, clear_host)
        };
        let field = self.ui.text_input(cx, ids!(client_host_input));
        if clear_host {
            field.set_text(cx, "");
        } else if let Some(host) = fill_host {
            field.set_text(cx, &host);
        }
        self.ui
            .widget(cx, ids!(client_found_label))
            .set_text(cx, &plain_display_text(&text));
        self.ui
            .widget(cx, ids!(client_found_label))
            .set_visible(cx, show_label);
        self.ui.widget(cx, ids!(client_found_list)).redraw(cx);
        self.sync_chrome(cx);
    }

    fn try_unlock(&mut self, cx: &mut Cx) {
        self.ensure_store(cx);
        {
            let st = app_state().lock().unwrap();
            if st.must_confirm_device_role || st.device_role == DeviceRole::Unset {
                drop(st);
                self.go(cx, Screen::DeviceSetup);
                return;
            }
        }
        let (pin, lock_as_owner, lock_staff_id, has_store, owner_setup_complete, pin_reset) = {
            let st = app_state().lock().unwrap();
            (
                st.pin_buffer.clone(),
                st.lock_as_owner,
                st.lock_staff_id.clone(),
                st.store.is_some(),
                st.owner_setup_complete,
                st.pin_reset_required,
            )
        };
        if !has_store {
            self.set_status(cx, "Storage not ready — restart the app");
            return;
        }
        // Too many wrong PINs: sit out the block before trying again.
        if let Some(left) = self.unlock_block_remaining() {
            self.set_status(
                cx,
                format!("Too many wrong PINs — wait {left}s, then try again"),
            );
            return;
        }
        if pin.len() < 4 {
            self.set_status(cx, "Enter at least 4 digits, then OK");
            return;
        }

        // First-run Owner PIN setup (Server shop UX).
        if !owner_setup_complete {
            let result = (|| -> Result<(), String> {
                let mut st = app_state().lock().unwrap();
                let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
                let member = store.complete_owner_setup(&pin)?;
                let _ = store.set_active_session_staff_id(Some(&member.id));
                st.owner_setup_complete = true;
                st.onboarding_complete = false;
                st.onboard_step = 1;
                st.session = Some(member);
                st.reload_amount_visibility();
                st.pin_buffer.clear();
                st.pin_visible = false;
                st.lock_as_owner = true;
                // Nested under DeviceSetup so Back returns to Server/Client.
                st.nav_back.clear();
                st.nav_forward.clear();
                st.nav_back.push(Screen::DeviceSetup);
                st.screen = Screen::Onboard;
                st.status = "Owner ready — set up your shop".into();
                let _ = st.reload_all();
                Ok(())
            })();
            match result {
                Ok(()) => {
                    log!("Kumkaj owner setup ok");
                    self.settle_pending_cloud_link(cx);
                }
                Err(ref e) => {
                    log!("Kumkaj owner setup failed: {e}");
                    let mut st = app_state().lock().unwrap();
                    st.pin_buffer.clear();
                    st.pin_visible = false;
                    drop(st);
                    self.set_status(cx, e.clone());
                }
            }
            self.sync_chrome(cx);
            return;
        }

        // The upgrade that replaced the PIN hasher handed every account back as
        // 0000. Reuse the first-run setup flow to get a real Owner PIN before
        // the till opens.
        if pin_reset {
            let result = (|| -> Result<(), String> {
                let mut st = app_state().lock().unwrap();
                let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
                let member = store.complete_pin_reset(&pin)?;
                let _ = store.set_active_session_staff_id(Some(&member.id));
                st.session = Some(member.clone());
                st.reload_amount_visibility();
                st.pin_buffer.clear();
                st.pin_visible = false;
                st.lock_as_owner = true;
                st.failed_unlocks = 0;
                st.screen = unlocked_home_from(&mut st);
                st.status = format!("New Owner PIN set — welcome back, {}", member.lock_label());
                let _ = st.refresh_books_overview();
                let _ = st.reload_all();
                Ok(())
            })();
            match result {
                Ok(()) => {
                    log!("Kumkaj owner PIN reset ok");
                    self.settle_pending_cloud_link(cx);
                }
                Err(ref e) => {
                    log!("Kumkaj owner PIN reset failed: {e}");
                    let mut st = app_state().lock().unwrap();
                    st.pin_buffer.clear();
                    st.pin_visible = false;
                    drop(st);
                    self.set_status(cx, e.clone());
                }
            }
            self.sync_chrome(cx);
            return;
        }

        // A paired device signs in on the Server (PINs are checked there,
        // never on the device). Sync strips PIN hashes — never fall through
        // to local authenticate_staff_pin on a Client.
        let (is_client_paired, lan_link, staff_id_for_lan) = {
            let st = app_state().lock().unwrap();
            let is_client_paired = st.device_role == DeviceRole::Client && st.client_paired;
            let staff_id = if lock_as_owner {
                None
            } else {
                lock_staff_id.clone().or_else(|| {
                    st.staff
                        .iter()
                        .find(|s| !s.is_owner())
                        .map(|s| s.id.clone())
                })
            };
            let link = is_client_paired
                .then(|| {
                    st.store.as_ref().and_then(|s| {
                        Some(net::Link {
                            base: s.server_url().ok()??,
                            device: s.client_device_token().ok()??,
                            ..net::Link::default()
                        })
                    })
                })
                .flatten();
            (is_client_paired, link, staff_id)
        };
        if is_client_paired {
            if let Some(link) = lan_link {
                {
                    let mut st = app_state().lock().unwrap();
                    if st.lan_sign_in_busy {
                        return;
                    }
                    st.lan_sign_in_busy = true;
                    st.status = "Checking your PIN with the shop…".into();
                }
                let pin = pin.clone();
                let staff_id = staff_id_for_lan.clone();
                let _ = std::thread::Builder::new()
                    .name("moklanjo-sign-in".into())
                    .spawn(move || {
                        let reply = net::client_login(&link, staff_id.as_deref(), &pin);
                        *lan_once().lock().unwrap() = Some(LanOnce::SignIn {
                            staff_id,
                            pin,
                            reply,
                        });
                        makepad_widgets::makepad_platform::thread::SignalToUI::set_ui_signal();
                    });
                self.sync_chrome(cx);
                return;
            }
            let (auth, note) = {
                let st = app_state().lock().unwrap();
                match st.store.as_ref() {
                    Some(store) => match store.offline_lan_sign_in(staff_id_for_lan.as_deref(), &pin)
                    {
                        Ok(Some((staff, _))) => (
                            Ok(Some(staff)),
                            Some(
                                "Offline — orders wait on this device until the Wi‑Fi is back"
                                    .to_string(),
                            ),
                        ),
                        Ok(None) => (
                            Err(
                                "Can't reach the shop's server — check the Wi‑Fi (or unlock once while online so this device remembers your PIN)"
                                    .into(),
                            ),
                            None,
                        ),
                        Err(e) => (Err(e), None),
                    },
                    None => (Err("No store".into()), None),
                }
            };
            self.finish_unlock(cx, auth, lock_as_owner, note);
            return;
        }

        // Auth runs without holding the app mutex (PIN verify must not freeze the UI).
        // Emergency unlock PIN is checked first (wipe + open as Owner, looks normal).
        let mut emergency = false;
        let auth = {
            let st = app_state().lock().unwrap();
            match st.store.as_ref() {
                Some(store) => {
                    if let Ok(Some(owner)) = store.try_duress_unlock(&pin) {
                        emergency = true;
                        Ok(Some(owner))
                    } else if lock_as_owner {
                        store.authenticate_owner_pin(&pin)
                    } else {
                        match &lock_staff_id {
                            Some(id) => store.authenticate_staff_pin(id, &pin),
                            None => Ok(None),
                        }
                    }
                }
                None => Err("No store".into()),
            }
        };
        // An emergency unlock links nothing: a cloud sign-in that was waiting
        // for the Owner's PIN is dropped, unseen.
        if emergency {
            app_state().lock().unwrap().pending_cloud_link = None;
        }
        self.finish_unlock(cx, auth, lock_as_owner, None);
    }

    /// The Server's answer to a device's sign-in. Out of reach: whoever last
    /// signed in on this device may unlock with the session saved then.
    fn finish_lan_sign_in(
        &mut self,
        cx: &mut Cx,
        staff_id: Option<String>,
        pin: String,
        reply: Result<net::LoginOk, net::LanError>,
    ) {
        let lock_as_owner = staff_id.is_none();
        let (auth, note) = {
            let mut st = app_state().lock().unwrap();
            st.lan_sign_in_busy = false;
            let Some(store) = st.store.as_ref() else {
                return;
            };
            match reply {
                Ok(ok) => {
                    let saved = store.remember_lan_sign_in(&ok.staff, &pin, &ok.session);
                    phone::signed_in();
                    (saved.map(|()| Some(ok.staff)), None)
                }
                Err(e) if e.is_offline() => {
                    match store.offline_lan_sign_in(staff_id.as_deref(), &pin) {
                        Ok(Some((staff, _))) => (
                            Ok(Some(staff)),
                            Some(
                                "Offline — orders wait on this device until the Wi‑Fi is back"
                                    .to_string(),
                            ),
                        ),
                        Ok(None) => (
                            Err(format!(
                                "{e} — and this person has not signed in on this device before"
                            )),
                            None,
                        ),
                        Err(err) => (Err(err), None),
                    }
                }
                Err(e) if e.code() == "wrong_pin" => (Ok(None), None),
                Err(e) if e.code() == "pair_again" => {
                    // Forgotten by the shop: pair again, and say why.
                    let _ = store.clear_client_pairing();
                    st.client_paired = false;
                    st.pair_note = st.t("device_forgotten");
                    st.screen = Screen::ClientPair;
                    (Err(st.pair_note.clone()), None)
                }
                Err(e) => (Err(e.to_string()), None),
            }
        };
        self.finish_unlock(cx, auth, lock_as_owner, note);
    }

    fn finish_unlock(
        &mut self,
        cx: &mut Cx,
        auth: Result<Option<StaffMember>, String>,
        lock_as_owner: bool,
        note: Option<String>,
    ) {
        let result = {
            let mut st = app_state().lock().unwrap();
            if !st.lock_as_owner && st.lock_staff_id.is_none() {
                st.lock_staff_id = st
                    .staff
                    .iter()
                    .find(|s| !s.is_owner())
                    .map(|s| s.id.clone());
            }
            match auth {
                Ok(Some(member)) => {
                    if let Some(store) = st.store.as_ref() {
                        let _ = store.set_active_session_staff_id(Some(&member.id));
                    }
                    st.session = Some(member.clone());
                    st.reload_amount_visibility();
                    st.sync_report_day_lens_from_shop();
                    st.pin_buffer.clear();
                    st.pin_visible = false;
                    st.failed_unlocks = 0;
                    st.unlock_blocked_until = None;
                    if st.device_role == DeviceRole::Client && !st.client_paired {
                        st.nav_back.clear();
                        st.nav_forward.clear();
                        st.nav_back.push(Screen::DeviceSetup);
                        st.screen = Screen::ClientPair;
                        st.status = "Pair to the shop device before selling".into();
                    } else if st.device_role.is_host() && !st.onboarding_complete {
                        st.nav_back.clear();
                        st.nav_forward.clear();
                        st.nav_back.push(Screen::DeviceSetup);
                        st.screen = Screen::Onboard;
                        st.status = format!("Welcome, {} — finish shop setup", member.lock_label());
                    } else {
                        // Main till is a visit root — no Back into setup.
                        st.nav_back.clear();
                        st.nav_forward.clear();
                        st.screen = unlocked_home_from(&mut st);
                        st.status = match &note {
                            Some(note) => format!("Welcome, {} · {note}", member.lock_label()),
                            None => format!("Welcome, {}", member.lock_label()),
                        };
                        let _ = st.refresh_books_overview();
                    }
                    if st.device_role == DeviceRole::Client
                        && st.client_paired
                        && let Some(store) = st.store.as_ref()
                    {
                        phone::start(store.db_path().to_path_buf());
                    }
                    // The books live here: back them up every day.
                    if st.device_role.is_host()
                        && let Some(store) = st.store.as_ref()
                    {
                        start_auto_backups(store.db_path().to_path_buf());
                    }
                    if st.uses_lan()
                        && let Some(store) = st.store.as_ref()
                    {
                        let path = store.db_path().to_path_buf();
                        if net::ensure_server(path).is_ok() {
                            firewall_job(|| Ok(net::firewall_allows_phones()));
                        }
                    }
                    Ok(())
                }
                Ok(None) => {
                    st.pin_buffer.clear();
                    st.pin_visible = false;
                    st.failed_unlocks = st.failed_unlocks.saturating_add(1);
                    if st.failed_unlocks >= UNLOCK_ATTEMPT_LIMIT {
                        st.failed_unlocks = 0;
                        st.unlock_blocked_until = Some(std::time::Instant::now() + UNLOCK_BLOCK);
                        Err(format!(
                            "Too many wrong PINs — locked for {}s",
                            UNLOCK_BLOCK.as_secs()
                        ))
                    } else {
                        let left = UNLOCK_ATTEMPT_LIMIT - st.failed_unlocks;
                        Err(if lock_as_owner {
                            format!("Wrong Owner PIN — {left} tries left")
                        } else if st.lock_staff_id.is_none() {
                            "Add staff in Team first, or unlock as Owner".into()
                        } else {
                            let who = st
                                .lock_staff_id
                                .as_ref()
                                .and_then(|id| st.staff.iter().find(|s| &s.id == id))
                                .map(|s| s.lock_label())
                                .unwrap_or_else(|| "selected staff".into());
                            format!("Wrong PIN for {who} — {left} tries left")
                        })
                    }
                }
                Err(e) => Err(e),
            }
        };
        match result {
            Ok(()) => log!("Kumkaj unlock ok"),
            Err(ref e) => log!("Kumkaj unlock failed: {e}"),
        }
        match result {
            Ok(()) => self.settle_pending_cloud_link(cx),
            Err(e) => self.set_status(cx, e),
        }
        self.sync_chrome(cx);
    }

    /// Soft-keyboard Done / Unlock-with-login: same path as the login button.
    fn try_unlock_with_login(&mut self, cx: &mut Cx) {
        let login = self.ui.text_input(cx, ids!(lock_login_id)).text();
        let password = self.ui.text_input(cx, ids!(lock_login_password)).text();
        let result = (|| -> Result<(), String> {
            let mut st = app_state().lock().unwrap();
            if st.pin_reset_required {
                return Err("Owner must set a new PIN first".into());
            }
            let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
            let mut emergency = false;
            let member = if let Some(owner) = store.try_duress_unlock(&password)? {
                emergency = true;
                owner
            } else {
                store
                    .authenticate_login(&login, &password)?
                    .ok_or_else(|| "Wrong login or password".to_string())?
            };
            let _ = store.set_active_session_staff_id(Some(&member.id));
            st.session = Some(member.clone());
            if emergency {
                st.pending_cloud_link = None;
            }
            st.reload_amount_visibility();
            st.screen = if st.device_role.is_host() && !st.onboarding_complete {
                Screen::Onboard
            } else {
                unlocked_home_from(&mut st)
            };
            st.status = format!("Welcome, {}", member.lock_label());
            let _ = st.reload_all();
            if st.screen == Screen::Books {
                let _ = st.refresh_books_overview();
            }
            Ok(())
        })();
        match result {
            Ok(()) => self.settle_pending_cloud_link(cx),
            Err(e) => self.set_status(cx, e),
        }
        self.sync_chrome(cx);
    }

    fn paint_cloud_auth_busy_chrome(&mut self, cx: &mut Cx) {
        let busy = cloud_auth_busy().load(std::sync::atomic::Ordering::SeqCst);
        let status = cloud_auth_progress().lock().unwrap().clone();
        self.ui.button(cx, ids!(lock_cloud_ok)).set_visible(cx, !busy);
        self.ui
            .widget(cx, ids!(lock_cloud_progress))
            .set_visible(cx, busy);
        if busy && !status.is_empty() {
            self.ui
                .widget(cx, ids!(lock_cloud_progress))
                .set_text(cx, &plain_display_text(&status));
        }
        self.ui
            .button(cx, ids!(lock_cloud_cancel))
            .set_visible(cx, busy);
        self.ui
            .button(cx, ids!(lock_cloud_forgot))
            .set_visible(cx, !busy);
        self.ui
            .button(cx, ids!(lock_cloud_web))
            .set_visible(cx, !busy);
        self.ui
            .button(cx, ids!(lock_cloud_shop))
            .set_visible(cx, !busy);
        if busy {
            if let Ok(st) = app_state().try_lock() {
                let cancel = st.t("cloud_cancel");
                drop(st);
                self.ui
                    .button(cx, ids!(lock_cloud_cancel))
                    .set_text(cx, &cancel);
            }
        }
    }

    fn abandon_cloud_auth(&mut self, cx: &mut Cx) {
        if !cloud_auth_busy().load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        cloud_auth_cancel().store(true, std::sync::atomic::Ordering::SeqCst);
        cloud_auth_busy().store(false, std::sync::atomic::Ordering::SeqCst);
        cloud_auth_progress().lock().unwrap().clear();
        self.paint_cloud_auth_busy_chrome(cx);
        self.clear_stale_work_status(cx);
        self.set_status(cx, app_t("cancelled"));
    }

    /// Register-or-sign-in with Firebase, then ensure cloud account via `/v1/me`.
    fn start_cloud_continue(&mut self, cx: &mut Cx) {
        if cloud_auth_busy().swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        cloud_auth_cancel().store(false, std::sync::atomic::Ordering::SeqCst);
        let email = self.ui.text_input(cx, ids!(lock_cloud_email)).text();
        let password = self.ui.text_input(cx, ids!(lock_cloud_password)).text();
        {
            let mut st = app_state().lock().unwrap();
            st.cloud_sign_in_books = st.store.as_ref().map(|s| s.db_path().to_path_buf());
        }
        let name = self.ui.text_input(cx, ids!(lock_cloud_name)).text();
        let progress = app_t("cloud_signing_in");
        *cloud_auth_progress().lock().unwrap() = progress.clone();
        self.show_work_status(cx, progress);
        self.paint_cloud_auth_busy_chrome(cx);
        std::thread::spawn(move || {
            let result = cloud_api::continue_and_ensure(
                &email,
                &password,
                Some(name.as_str()).filter(|s| !s.trim().is_empty()),
            );
            if cloud_auth_cancel().load(std::sync::atomic::Ordering::SeqCst) {
                cloud_auth_busy().store(false, std::sync::atomic::Ordering::SeqCst);
                return;
            }
            *cloud_once().lock().unwrap() = Some(CloudOnce::Continue(result));
            cloud_auth_busy().store(false, std::sync::atomic::Ordering::SeqCst);
            cloud_auth_progress().lock().unwrap().clear();
            makepad_widgets::makepad_platform::thread::SignalToUI::set_ui_signal();
        });
    }

    fn start_cloud_forgot(&mut self, cx: &mut Cx) {
        if cloud_auth_busy().swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        cloud_auth_cancel().store(false, std::sync::atomic::Ordering::SeqCst);
        let email = self.ui.text_input(cx, ids!(lock_cloud_email)).text();
        let progress = app_t("cloud_sending_reset");
        *cloud_auth_progress().lock().unwrap() = progress.clone();
        self.show_work_status(cx, progress);
        self.paint_cloud_auth_busy_chrome(cx);
        std::thread::spawn(move || {
            let result = cloud_auth::send_password_reset(&email);
            if cloud_auth_cancel().load(std::sync::atomic::Ordering::SeqCst) {
                cloud_auth_busy().store(false, std::sync::atomic::Ordering::SeqCst);
                return;
            }
            *cloud_once().lock().unwrap() = Some(CloudOnce::Forgot(result));
            cloud_auth_busy().store(false, std::sync::atomic::Ordering::SeqCst);
            cloud_auth_progress().lock().unwrap().clear();
            makepad_widgets::makepad_platform::thread::SignalToUI::set_ui_signal();
        });
    }

    fn take_cloud_answers(&mut self, cx: &mut Cx) {
        let once = cloud_once().lock().unwrap().take();
        match once {
            Some(CloudOnce::Continue(reply)) => self.finish_cloud_continue(cx, reply),
            Some(CloudOnce::Forgot(reply)) => {
                self.paint_cloud_auth_busy_chrome(cx);
                self.clear_stale_work_status(cx);
                match reply {
                    Ok(()) => self.set_status(cx, app_t("cloud_forgot_sent")),
                    Err(e) => self.set_status(cx, e),
                }
            }
            None => {}
        }
    }

    fn finish_cloud_continue(
        &mut self,
        cx: &mut Cx,
        reply: Result<cloud_api::CloudBootstrap, String>,
    ) {
        self.paint_cloud_auth_busy_chrome(cx);
        self.clear_stale_work_status(cx);
        let bootstrap = match reply {
            Ok(b) => b,
            Err(e) => {
                self.set_status(cx, e);
                return;
            }
        };
        let created = bootstrap.created_auth;
        let plan_title = bootstrap
            .subscription
            .as_ref()
            .map(|s| s.title.clone())
            .unwrap_or_else(|| "Free forever".into());
        let catalog = bootstrap
            .plans
            .iter()
            .filter(|p| p.includes_live_cloud && p.plan_id != "custom")
            .map(|p| {
                format!(
                    "{} {}",
                    p.title,
                    cloud_api::format_plan_price_inr(p.price_inr_paise)
                )
            })
            .collect::<Vec<_>>()
            .join(" · ");
        let billing_note = match bootstrap.billing.as_ref() {
            Some(b) if b.enabled => format!(
                " Cloud billing: {} ({})",
                b.default_provider.as_deref().unwrap_or("—"),
                b.providers.join(",")
            ),
            _ => String::new(),
        };
        let (welcome_line, status_msg) = {
            let st = app_state().lock().unwrap();
            let base = st
                .t("cloud_welcome")
                .replace("{user}", &bootstrap.me.username)
                .replace("{plan}", &plan_title);
            let mut msg = if created {
                format!("{} — {}", st.t("cloud_created"), base)
            } else {
                base
            };
            // The line for the lock screen, without the plan list.
            let welcome = msg.clone();
            if !catalog.is_empty() {
                msg.push_str(&format!(" | Plans: {catalog}"));
            }
            if !billing_note.is_empty() {
                msg.push_str(&billing_note);
            }
            (welcome, msg)
        };
        // The fields are shared by every shop on this install: the typed
        // password does not stay for the next shop's lock screen.
        self.ui.text_input(cx, ids!(lock_cloud_password)).set_text(cx, "");
        // What this sign-in may do here (`cloud_auth::LockSignIn`): signing in
        // proves who the person is, not that this shop is theirs.
        let decided = (|| -> Result<Option<(cloud_auth::LockSignIn, PathBuf)>, String> {
            let mut st = app_state().lock().unwrap();
            if st.pin_reset_required {
                return Err("Owner must set a new PIN first".into());
            }
            let started_for = st.cloud_sign_in_books.take();
            let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
            let books = store.db_path().to_path_buf();
            // Another shop was opened while the cloud was answering: this
            // answer is not for it.
            if started_for.as_deref() != Some(books.as_path()) {
                return Ok(None);
            }
            let linked = store.cloud_firebase_uid().ok().flatten().unwrap_or_default();
            let owner_unlocked = st.session.as_ref().is_some_and(|m| m.is_owner());
            Ok(Some((
                cloud_auth::lock_sign_in(
                    st.device_role == DeviceRole::Client,
                    &linked,
                    &bootstrap.session.local_id,
                    owner_unlocked,
                ),
                books,
            )))
        })();
        match decided {
            Err(e) => self.set_status(cx, e),
            Ok(None) => {}
            // A Client till: the account is checked; a shop is linked on the
            // shop device.
            Ok(Some((cloud_auth::LockSignIn::AccountOnly, _))) => self.set_status(cx, status_msg),
            Ok(Some((cloud_auth::LockSignIn::WaitForOwnerPin, books))) => {
                // Signed in — and that alone opens nothing. The Owner's PIN
                // links this shop to the account (`settle_pending_cloud_link`).
                let line = {
                    let mut st = app_state().lock().unwrap();
                    let line = format!("{welcome_line} — {}", st.t("enter_owner_passcode"));
                    st.pending_cloud_link = Some(PendingCloudLink {
                        books,
                        bootstrap,
                        status_msg,
                        at: std::time::Instant::now(),
                    });
                    st.lock_as_owner = true;
                    st.pin_buffer.clear();
                    st.pin_visible = false;
                    line
                };
                self.set_status(cx, line);
            }
            Ok(Some((cloud_auth::LockSignIn::OpenAsOwner, _))) => {
                self.apply_cloud_link(cx, bootstrap, status_msg, true)
            }
            Ok(Some((cloud_auth::LockSignIn::LinkNow, _))) => {
                self.apply_cloud_link(cx, bootstrap, status_msg, false)
            }
        }
        self.sync_chrome(cx);
    }

    /// Someone just unlocked. A cloud sign-in that was waiting for the Owner's
    /// PIN (`LockSignIn::WaitForOwnerPin`) now links the shop to that account —
    /// only for the Owner, on the shop device, for the shop it was made for,
    /// within ten minutes. Anyone else unlocking drops it; an emergency unlock
    /// drops it where it is detected (the till must look normal, and nothing
    /// may be linked from it).
    fn settle_pending_cloud_link(&mut self, cx: &mut Cx) {
        let link = {
            let mut st = app_state().lock().unwrap();
            let Some(pending) = st.pending_cloud_link.take() else {
                return;
            };
            let owner = st.session.as_ref().is_some_and(|m| m.is_owner());
            let same_shop = st
                .store
                .as_ref()
                .is_some_and(|s| s.db_path() == pending.books.as_path());
            let fresh = pending.at.elapsed() < std::time::Duration::from_secs(600);
            (owner && same_shop && fresh && st.device_role != DeviceRole::Client)
                .then_some(pending)
        };
        if let Some(pending) = link {
            self.apply_cloud_link(cx, pending.bootstrap, pending.status_msg, false);
        }
    }

    /// Link the open shop to the signed-in account: keep the session beside
    /// its books and note the account in the books. `open_as_owner`: also
    /// unlock as Owner — only for the account the shop was already linked to
    /// (`LockSignIn::OpenAsOwner`).
    fn apply_cloud_link(
        &mut self,
        cx: &mut Cx,
        bootstrap: cloud_api::CloudBootstrap,
        status_msg: String,
        open_as_owner: bool,
    ) {
        let apply = (|| -> Result<(), String> {
            let mut st = app_state().lock().unwrap();
            if st.pin_reset_required {
                return Err("Owner must set a new PIN first".into());
            }
            let db_path = st
                .store
                .as_ref()
                .map(|s| s.db_path().to_path_buf())
                .ok_or_else(|| "No store".to_string())?;
            cloud_auth::save_session(&db_path, &bootstrap.session)?;
            if let Some(store) = st.store.as_ref() {
                store.save_cloud_account_meta(
                    &bootstrap.me.account_id,
                    &bootstrap.me.username,
                    &bootstrap.session.local_id,
                    bootstrap
                        .me
                        .email
                        .as_deref()
                        .or(bootstrap.session.email.as_deref()),
                )?;
            }
            let owner = if open_as_owner {
                st.store
                    .as_ref()
                    .and_then(|s| s.list_staff().ok())
                    .and_then(|staff| staff.into_iter().find(|m| m.is_owner()))
            } else {
                None
            };
            if let Some(member) = owner {
                if let Some(store) = st.store.as_ref() {
                    let _ = store.set_active_session_staff_id(Some(&member.id));
                }
                st.session = Some(member);
                st.reload_amount_visibility();
                st.screen = if st.device_role.is_host() && !st.onboarding_complete {
                    Screen::Onboard
                } else {
                    unlocked_home_from(&mut st)
                };
                let _ = st.reload_all();
                if st.screen == Screen::Books {
                    let _ = st.refresh_books_overview();
                }
            }
            st.status = status_msg.clone();
            Ok(())
        })();
        match apply {
            Ok(()) => self.set_status(cx, status_msg),
            Err(e) => self.set_status(cx, e),
        }
    }

    fn sync_booking_desk_from_ui(&mut self, cx: &mut Cx) {
        let mut st = app_state().lock().unwrap();
        st.booking_origin_name = self
            .ui
            .text_input(cx, ids!(booking_origin_name_input))
            .text();
        st.booking_origin_phone = self
            .ui
            .text_input(cx, ids!(booking_origin_phone_input))
            .text();
        st.booking_origin_address = self
            .ui
            .text_input(cx, ids!(booking_origin_address_input))
            .text();
        st.booking_destination = self
            .ui
            .text_input(cx, ids!(booking_destination_input))
            .text();
        st.booking_zone = self.ui.text_input(cx, ids!(booking_zone_input)).text();
        st.booking_consignee = self.ui.text_input(cx, ids!(booking_consignee_input)).text();
        st.booking_consignee_phone = self
            .ui
            .text_input(cx, ids!(booking_consignee_phone_input))
            .text();
        st.booking_consignee_address = self
            .ui
            .text_input(cx, ids!(booking_consignee_address_input))
            .text();
        st.booking_actual_kg = self.ui.text_input(cx, ids!(booking_actual_kg_input)).text();
        st.booking_length_cm = self.ui.text_input(cx, ids!(booking_length_cm_input)).text();
        st.booking_breadth_cm = self
            .ui
            .text_input(cx, ids!(booking_breadth_cm_input))
            .text();
        st.booking_height_cm = self.ui.text_input(cx, ids!(booking_height_cm_input)).text();
        st.booking_cod = self.ui.text_input(cx, ids!(booking_cod_input)).text();
        st.booking_carrier_cost = self
            .ui
            .text_input(cx, ids!(booking_carrier_cost_input))
            .text();
        st.booking_pieces = self.ui.text_input(cx, ids!(booking_pieces_input)).text();
        st.booking_carrier_pick = self
            .ui
            .text_input(cx, ids!(booking_carrier_pick_input))
            .text();
        st.booking_declared = self
            .ui
            .text_input(cx, ids!(booking_declared_input))
            .text();
        st.booking_contents = self
            .ui
            .text_input(cx, ids!(booking_contents_input))
            .text();
        st.booking_eway = self.ui.text_input(cx, ids!(booking_eway_input)).text();
        st.booking_fuel = self.ui.text_input(cx, ids!(booking_fuel_input)).text();
        st.booking_docket = self.ui.text_input(cx, ids!(booking_docket_input)).text();
        st.booking_notify_phone = self.ui.text_input(cx, ids!(booking_notify_input)).text();
    }

    /// Draft item thumb + image hint while typing a name (no full chrome).
    fn paint_menu_draft_thumb(&mut self, cx: &mut Cx) {
        let image_hint = {
            let st = app_state().lock().unwrap();
            let name = self.ui.text_input(cx, ids!(menu_name_input)).text();
            menu_images::describe_image(st.draft_image_key.as_deref(), &name)
        };
        self.ui
            .widget(cx, ids!(image_status))
            .set_text(cx, &plain_display_text(&image_hint));
        let (draft_key, name) = {
            let st = app_state().lock().unwrap();
            (
                st.draft_image_key.clone(),
                self.ui.text_input(cx, ids!(menu_name_input)).text(),
            )
        };
        let dir = item_images_dir();
        let path = image_key_path(draft_key.as_deref(), &dir, lan_images::PhotoKind::Item);
        let preview = self.ui.widget(cx, ids!(draft_preview));
        apply_thumb_avatar(cx, &preview, &name, &path);
    }

    /// Chargeable kg + carrier compare labels only — weight/dim typing must not
    /// rebuild the whole shell (IME freeze on phones).
    fn paint_booking_weight_preview(&mut self, cx: &mut Cx) {
        let mut st = app_state().lock().unwrap();
        let (actual, vol, chargeable) = st.booking_weights();
        let weight_unit = st.measure_weight_unit.clone();
        let weight_factor = st.measure_weight_factor;
        let charge_line = if chargeable > precise::ZERO {
            if weight_factor == rust_decimal::Decimal::ONE {
                format!(
                    "Chargeable {} kg (actual {} · vol {})",
                    precise::format_kg(chargeable),
                    precise::format_kg(actual),
                    precise::format_kg(vol)
                )
            } else {
                format!(
                    "Chargeable {} {} ({} kg) · actual {} · vol {}",
                    precise::format_kg(booking::from_base(chargeable, weight_factor)),
                    weight_unit,
                    precise::format_kg(chargeable),
                    precise::format_kg(booking::from_base(actual, weight_factor)),
                    precise::format_kg(booking::from_base(vol, weight_factor))
                )
            }
        } else {
            "Chargeable: set weight or L×B×H".into()
        };
        let dest = st.booking_destination.trim().to_string();
        let mut zone_for_compare = st.booking_zone.trim().to_string();
        let mut pin_line = String::new();
        if let Some(store) = st.store.as_ref()
            && rates::is_india_pincode(&dest)
        {
            match store.lookup_pincode(&dest) {
                Ok(hits) if !hits.is_empty() => {
                    let first = &hits[0];
                    pin_line = first.serves_label();
                    if zone_for_compare.is_empty() && !first.zone_name.is_empty() {
                        zone_for_compare = first.zone_name.clone();
                    }
                }
                Ok(_) => pin_line = "Pincode not in service table".into(),
                Err(_) => {}
            }
        }
        let currency = st.locale.currency.clone();
        let consignor = st.selected_customer_id.clone().unwrap_or_default();
        let mut compare_line = String::new();
        let mut compare_rows = Vec::new();
        if chargeable > precise::ZERO
            && !zone_for_compare.is_empty()
            && let Some(store) = st.store.as_ref()
        {
            let zone_id = store.list_zones().ok().and_then(|zones| {
                zones.into_iter().find(|z| {
                    z.id == zone_for_compare || z.name.eq_ignore_ascii_case(&zone_for_compare)
                })
            });
            if let Some(z) = zone_id
                && let Ok((sell, rows)) =
                    store.compare_carriers_for_zone(&z.id, chargeable, &consignor)
            {
                compare_line = rates::format_carrier_compare(sell, &rows, &currency);
                compare_rows = rows;
            }
        }
        st.last_carrier_compare = compare_rows;
        drop(st);
        self.ui
            .widget(cx, ids!(chargeable_kg_label))
            .set_text(cx, &plain_display_text(&charge_line));
        self.ui
            .widget(cx, ids!(booking_pincode_label))
            .set_text(cx, &plain_display_text(&pin_line));
        self.ui
            .widget(cx, ids!(booking_compare_label))
            .set_text(cx, &plain_display_text(&compare_line));
    }

    /// Persist + live-apply booking measure settings. The desk unit chips
    /// and the Settings → Booking measures form both land here, so the
    /// desk reflects a change immediately.
    fn apply_measure_settings(&mut self, cx: &mut Cx, settings: domain::BookingMeasureSettings) {
        let result = (|| -> Result<(), String> {
            let mut st = app_state().lock().unwrap();
            let msg = st.books_op(BooksOp::SetBookingMeasures {
                settings: settings.clone(),
            })?;
            // Server reload_all already refreshed these; a Client needs the
            // optimistic local copy until the next snapshot lands.
            if st.device_role == DeviceRole::Client {
                let (dim_factor, weight_factor) = {
                    let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
                    (
                        store.factor_to_cm(&settings.dim_unit),
                        store.factor_to_kg(&settings.weight_unit),
                    )
                };
                st.measure_dim_factor = dim_factor.unwrap_or(rust_decimal::Decimal::ONE);
                st.measure_weight_factor = weight_factor.unwrap_or(rust_decimal::Decimal::ONE);
                st.measure_dim_unit = settings.dim_unit;
                st.measure_weight_unit = settings.weight_unit;
                st.measure_divisor = settings.volumetric_divisor;
                st.measure_slab_kg = settings.slab_kg;
            }
            st.status = msg;
            Ok(())
        })();
        if let Err(e) = result {
            self.set_status(cx, e);
        }
        self.sync_chrome(cx);
    }

    /// Desk chip shortcut: change only the dimension and/or weight unit.
    fn apply_measure_units(&mut self, cx: &mut Cx, dim: Option<String>, weight: Option<String>) {
        let current = {
            let st = app_state().lock().unwrap();
            st.store.as_ref().map(|s| s.booking_measure_settings())
        };
        let Some(mut settings) = current else {
            self.set_status(cx, "Storage not ready");
            return;
        };
        if let Some(dim) = dim {
            settings.dim_unit = dim;
        }
        if let Some(weight) = weight {
            settings.weight_unit = weight;
        }
        self.apply_measure_settings(cx, settings);
    }

    fn clear_booking_desk_ui(&mut self, cx: &mut Cx) {
        for id in [
            ids!(booking_origin_name_input),
            ids!(booking_origin_phone_input),
            ids!(booking_origin_address_input),
            ids!(booking_destination_input),
            ids!(booking_zone_input),
            ids!(booking_consignee_input),
            ids!(booking_consignee_phone_input),
            ids!(booking_consignee_address_input),
            ids!(booking_actual_kg_input),
            ids!(booking_length_cm_input),
            ids!(booking_breadth_cm_input),
            ids!(booking_height_cm_input),
            ids!(booking_cod_input),
            ids!(booking_carrier_cost_input),
            ids!(booking_pieces_input),
            ids!(booking_carrier_pick_input),
            ids!(booking_declared_input),
            ids!(booking_contents_input),
            ids!(booking_eway_input),
            ids!(booking_fuel_input),
            ids!(booking_docket_input),
            ids!(booking_notify_input),
        ] {
            self.ui.text_input(cx, id).set_text(cx, "");
        }
    }

    /// After resuming a parked draft — push every booking field to the widgets.
    fn fill_booking_desk_ui(&mut self, cx: &mut Cx) {
        let pairs: [(&[LiveId], String); 22] = {
            let st = app_state().lock().unwrap();
            [
                (ids!(booking_origin_name_input), st.booking_origin_name.clone()),
                (ids!(booking_origin_phone_input), st.booking_origin_phone.clone()),
                (ids!(booking_origin_address_input), st.booking_origin_address.clone()),
                (ids!(booking_destination_input), st.booking_destination.clone()),
                (ids!(booking_zone_input), st.booking_zone.clone()),
                (ids!(booking_consignee_input), st.booking_consignee.clone()),
                (ids!(booking_consignee_phone_input), st.booking_consignee_phone.clone()),
                (ids!(booking_consignee_address_input), st.booking_consignee_address.clone()),
                (ids!(booking_actual_kg_input), st.booking_actual_kg.clone()),
                (ids!(booking_length_cm_input), st.booking_length_cm.clone()),
                (ids!(booking_breadth_cm_input), st.booking_breadth_cm.clone()),
                (ids!(booking_height_cm_input), st.booking_height_cm.clone()),
                (ids!(booking_cod_input), st.booking_cod.clone()),
                (ids!(booking_carrier_cost_input), st.booking_carrier_cost.clone()),
                (ids!(booking_pieces_input), st.booking_pieces.clone()),
                (ids!(booking_carrier_pick_input), st.booking_carrier_pick.clone()),
                (ids!(booking_declared_input), st.booking_declared.clone()),
                (ids!(booking_contents_input), st.booking_contents.clone()),
                (ids!(booking_eway_input), st.booking_eway.clone()),
                (ids!(booking_fuel_input), st.booking_fuel.clone()),
                (ids!(booking_docket_input), st.booking_docket.clone()),
                (ids!(booking_notify_input), st.booking_notify_phone.clone()),
            ]
        };
        for (id, text) in pairs {
            self.ui.text_input(cx, id).set_text(cx, &text);
        }
    }

    /// Party = consignor / customer / sender. Fill desk FROM fields; leave
    /// blank cells alone when the party record has no phone/address yet.
    fn fill_booking_consignor_from_party(&mut self, cx: &mut Cx, party: &domain::Customer) {
        {
            let mut st = app_state().lock().unwrap();
            st.booking_origin_name = party.name.clone();
            if !party.phone.trim().is_empty() {
                st.booking_origin_phone = party.phone.clone();
            }
            if !party.address.trim().is_empty() {
                st.booking_origin_address = party.address.clone();
            }
        }
        self.ui
            .text_input(cx, ids!(booking_origin_name_input))
            .set_text(cx, &party.name);
        if !party.phone.trim().is_empty() {
            self.ui
                .text_input(cx, ids!(booking_origin_phone_input))
                .set_text(cx, &party.phone);
        }
        if !party.address.trim().is_empty() {
            self.ui
                .text_input(cx, ids!(booking_origin_address_input))
                .set_text(cx, &party.address);
        }
    }

    fn add_product_to_cart(&mut self, cx: &mut Cx, index: usize) {
        self.sync_booking_desk_from_ui(cx);
        let err: Option<String> = {
            let mut st = app_state().lock().unwrap();
            if st.session.as_ref().map(|s| s.can_access_sell()) != Some(true) {
                Some("Not allowed to book".into())
            } else if let Some(raw) = st.booking_catalog_products().get(index).cloned() {
                let product = st.resolve_booking_product(&raw);
                match st.cart.add_or_bump_in_stock(&product) {
                    Err(e) => Some(e),
                    Ok(()) => {
                        let (_, _, chargeable) = st.booking_weights();
                        if let Some(line) = st.cart.lines.last_mut() {
                            if let Err(e) =
                                booking::apply_weight_and_slab(line, &product, chargeable)
                            {
                                Some(e)
                            } else {
                                st.status = format!("{} on booking", product.name);
                                None
                            }
                        } else {
                            st.status = format!("{} on booking", product.name);
                            None
                        }
                    }
                }
            } else {
                Some("Missing rate".into())
            }
        };
        if let Some(e) = err {
            self.set_status(cx, e);
        }
        self.sync_chrome(cx);
    }

    fn handle_modifier_chips(
        &mut self,
        cx: &mut Cx,
        actions: &Actions,
        item: &WidgetRef,
        index: usize,
        amend: bool,
    ) {
        let slot = if item.button(cx, ids!(mod_0)).clicked(actions) {
            Some(0)
        } else if item.button(cx, ids!(mod_1)).clicked(actions) {
            Some(1)
        } else if item.button(cx, ids!(mod_2)).clicked(actions) {
            Some(2)
        } else {
            None
        };
        let page_delta = if item.button(cx, ids!(mod_next)).clicked(actions) {
            Some(1)
        } else if item.button(cx, ids!(mod_prev)).clicked(actions) {
            Some(-1)
        } else {
            None
        };
        if slot.is_none() && page_delta.is_none() {
            return;
        }
        if amend {
            self.commit_amend_row_fields(cx, index, item);
        } else {
            self.commit_cart_row_fields(cx, index, item);
        }
        let result = (|| -> Result<String, String> {
            let mut st = app_state().lock().unwrap();
            let product_id = {
                let cart = if amend { &st.amend_cart } else { &st.cart };
                cart.lines
                    .get(index)
                    .map(|l| l.product_id.clone())
                    .ok_or_else(|| "Missing cart line".to_string())?
            };
            let mods = st
                .products
                .iter()
                .find(|p| p.id == product_id)
                .map(|p| p.modifiers())
                .unwrap_or_default();
            let cart = if amend {
                &mut st.amend_cart
            } else {
                &mut st.cart
            };
            if let Some(delta) = page_delta {
                cart.shift_modifier_page(index, delta, mods.len());
                return Ok(String::new());
            }
            let page = cart.lines.get(index).map(|l| l.modifier_page).unwrap_or(0);
            let pages = mods.len().div_ceil(domain::MODIFIER_PAGE).max(1);
            let start = (page % pages) * domain::MODIFIER_PAGE;
            let modifier = mods
                .get(start + slot.unwrap_or(0))
                .cloned()
                .ok_or_else(|| "No modifier there".to_string())?;
            let on = cart.toggle_modifier(index, &modifier)?;
            let price = st.money(modifier.price());
            Ok(if on {
                format!("{} added · {price}", modifier.name)
            } else {
                format!("{} removed", modifier.name)
            })
        })();
        match result {
            Ok(status) if !status.is_empty() => self.set_status(cx, status),
            Ok(_) => {}
            Err(e) => self.set_status(cx, e),
        }
        self.sync_chrome(cx);
    }

    /// Cart `−`/`+`. Raising a tracked line stops at the on-hand count so the
    /// refusal lands on the button, not on the customer at the till.
    fn bump_cart_line(&mut self, cx: &mut Cx, index: usize, delta: i64) {
        let err: Option<String> = {
            let mut st = app_state().lock().unwrap();
            let blocked = if delta > 0 {
                match st.cart.lines.get(index).map(|l| l.product_id.clone()) {
                    Some(product_id) => st
                        .products
                        .iter()
                        .find(|p| p.id == product_id)
                        .filter(|p| p.tracks_stock())
                        .filter(|p| st.cart.qty_of(&product_id) + delta > p.stock_qty)
                        .map(|p| format!("Only {} of {} in stock", p.stock_qty, p.name)),
                    None => None,
                }
            } else {
                None
            };
            if blocked.is_none() {
                st.cart.bump_qty(index, delta);
            }
            blocked
        };
        if let Some(e) = err {
            self.set_status(cx, e);
        }
        self.sync_chrome(cx);
    }

    /// Claim the charge slot. False means a charge is already running, and the
    /// caller must return without touching the cart.
    fn begin_pay(&mut self, cx: &mut Cx) -> bool {
        {
            let mut st = app_state().lock().unwrap();
            if st.pay_in_flight {
                st.status = "Charging — one moment".into();
            } else {
                st.pay_in_flight = true;
                return true;
            }
        }
        self.sync_chrome(cx);
        false
    }

    fn end_pay(&mut self) {
        app_state().lock().unwrap().pay_in_flight = false;
    }

    fn show_undo_snackbar(&mut self, cx: &mut Cx, sale_id: String, text: String) {
        let mut st = app_state().lock().unwrap();
        if !st.undo_timer.is_empty() {
            cx.stop_timer(st.undo_timer);
        }
        let secs = SnackKind::clamp_secs(st.snack_secs);
        st.undo_sale_id = Some(sale_id);
        st.undo_snack_text = text;
        st.undo_timer = cx.start_timeout(secs);
    }

    fn clear_undo_snackbar(&mut self, cx: &mut Cx) {
        let mut st = app_state().lock().unwrap();
        if !st.undo_timer.is_empty() {
            cx.stop_timer(st.undo_timer);
            st.undo_timer = Timer::empty();
        }
        st.undo_sale_id = None;
        st.undo_snack_text.clear();
    }

    fn undo_last_sale(&mut self, cx: &mut Cx) {
        let result = (|| -> Result<(), String> {
            let (is_client, sale_id, actor) = {
                let st = app_state().lock().unwrap();
                let actor = st.actor()?;
                let sale_id = st
                    .undo_sale_id
                    .clone()
                    .ok_or_else(|| "Nothing to undo".to_string())?;
                (st.device_role == DeviceRole::Client, sale_id, actor)
            };
            if is_client {
                let mut st = app_state().lock().unwrap();
                st.lan_job(
                    "/undo",
                    &net::RemoteUndoRequest {
                        sale_id: sale_id.clone(),
                    },
                    "Undo".into(),
                    "Booking undone on the office's books".into(),
                    phone::Follow::Refresh,
                    false,
                )?;
                st.status = "Undoing…".into();
                st.undo_sale_id = None;
                st.undo_snack_text.clear();
                return Ok(());
            }
            let mut st = app_state().lock().unwrap();
            let store = st.store.as_mut().ok_or_else(|| "No store".to_string())?;
            let sale = store.quick_undo_sale(&sale_id, &actor)?;
            st.cart = Cart::from_sale(&sale);
            st.selected_customer_id = sale.customer_id.clone();
            st.last_receipt = format!("Undone {}", &sale.id[..8.min(sale.id.len())]);
            st.status = "Sale undone — cart restored".into();
            st.undo_sale_id = None;
            st.undo_snack_text.clear();
            st.reload_all()?;
            Ok(())
        })();
        {
            let mut st = app_state().lock().unwrap();
            if !st.undo_timer.is_empty() {
                cx.stop_timer(st.undo_timer);
                st.undo_timer = Timer::empty();
            }
        }
        if let Err(e) = result {
            self.set_status(cx, e);
            self.clear_undo_snackbar(cx);
        } else {
            self.go_peer(cx, Screen::Pos);
        }
        self.sync_chrome(cx);
    }

    fn apply_cart_total_from_input(&mut self, cx: &mut Cx) {
        self.apply_cart_total_from_input_inner(cx, true);
    }

    /// Live Rounded edits must move totals immediately — waiting for blur
    /// leaves the field on the previous total and confuses the cashier.
    fn apply_cart_total_from_input_live(&mut self, cx: &mut Cx) {
        self.apply_cart_total_from_input_inner(cx, false);
    }

    fn apply_cart_total_from_input_inner(&mut self, cx: &mut Cx, report_errors: bool) {
        let total_field = self.ui.text_input(cx, ids!(cart_total_input));
        let text = total_field.text();
        let field_focused = cx.has_key_focus(total_field.area());
        let result = (|| -> Result<(), String> {
            let mut st = app_state().lock().unwrap();
            if st.cart.is_empty() {
                return Err("Cart is empty".into());
            }
            let currency = st.locale.currency.clone();
            let minor = locale::parse_major_input(&text, &currency)?;
            if minor <= 0 {
                return Err("Rounded Total must be > 0".into());
            }
            let applied = st.cart.applied_total().paise();
            // Live `changed` can fire with a stale field after ADD. Ignore
            // mismatches when there is no explicit bill round and the seller
            // is not actively editing this field.
            if !report_errors
                && st.cart.charge_total.is_none()
                && minor != applied
                && !field_focused
            {
                return Ok(());
            }
            st.cart.set_charge_total(Money(minor))?;
            st.status = if st.cart.rounding().paise() == 0
                && st.cart.applied_total().paise() == st.cart.actual_total().paise()
            {
                "Rounded Total equals Applied Total".into()
            } else {
                format!(
                    "Actual {} · Applied {} · Rounded {} · round {}",
                    st.money(st.cart.actual_total()),
                    st.money(st.cart.applied_total()),
                    st.money(st.cart.rounded_total()),
                    st.money(st.cart.rounding())
                )
            };
            Ok(())
        })();
        if let Err(e) = result
            && report_errors
        {
            self.set_status(cx, e);
        }
        self.sync_chrome(cx);
    }

    fn apply_cart_unit_price(&mut self, cx: &mut Cx, index: usize, text: &str) {
        let result = (|| -> Result<(), String> {
            let mut st = app_state().lock().unwrap();
            let currency = st.locale.currency.clone();
            let minor = locale::parse_major_input(text, &currency)?;
            st.cart.set_unit_price(index, Money(minor))?;
            st.status = format!(
                "Unit price set · line {}",
                st.money(
                    st.cart
                        .lines
                        .get(index)
                        .map(|l| l.line_total())
                        .unwrap_or_default()
                )
            );
            Ok(())
        })();
        if let Err(e) = result {
            self.set_status(cx, e);
        }
        self.sync_chrome(cx);
    }

    fn apply_cart_line_total(&mut self, cx: &mut Cx, index: usize, text: &str) {
        let result = (|| -> Result<(), String> {
            let mut st = app_state().lock().unwrap();
            let currency = st.locale.currency.clone();
            let minor = locale::parse_major_input(text, &currency)?;
            st.cart.set_line_total(index, Money(minor))?;
            st.status = format!(
                "Line Applied {} · Actual {} · @ unchanged {}",
                st.money(Money(minor)),
                st.money(
                    st.cart
                        .lines
                        .get(index)
                        .map(|l| l.actual_total())
                        .unwrap_or(Money(0))
                ),
                st.money(
                    st.cart
                        .lines
                        .get(index)
                        .map(|l| l.unit_price)
                        .unwrap_or(Money(0))
                )
            );
            Ok(())
        })();
        if let Err(e) = result {
            self.set_status(cx, e);
        }
        self.sync_chrome(cx);
    }

    fn paint_wipe_data_chrome(&mut self, cx: &mut Cx) {
        let (trading, schema, ui_prefs) = {
            let st = app_state().lock().unwrap();
            (st.wipe_sel_trading, st.wipe_sel_schema, st.wipe_sel_ui)
        };
        self.paint_choice_pair(cx, ids!(wipe_trading), ids!(wipe_trading_on), trading);
        self.paint_choice_pair(cx, ids!(wipe_schema), ids!(wipe_schema_on), schema);
        self.paint_choice_pair(cx, ids!(wipe_ui), ids!(wipe_ui_on), ui_prefs);
    }

    /// The server list is a layer of its own on DeviceSetup: while it is open
    /// the banner, the shop card and the language card step aside, so the
    /// list and its buttons are on screen without a scroll on a phone.
    fn paint_server_pick_layer(&mut self, cx: &mut Cx, show: bool) {
        self.ui
            .view(cx, ids!(server_pick_section))
            .set_visible(cx, show);
        for path in [
            ids!(setup_band),
            ids!(setup_brand_card),
            ids!(setup_lang_card),
        ] {
            self.ui.view(cx, path).set_visible(cx, !show);
        }
    }

    /// Owner-only local wipe — the open shop only. Same three categories as
    /// Windows uninstall; that install-wide wipe stays [`uninstall_wipe::run`].
    fn apply_owner_local_wipe(&mut self, cx: &mut Cx) -> Result<String, String> {
        let pin = self.ui.text_input(cx, ids!(wipe_owner_pin)).text();
        let (trading, schema, ui_prefs, msg_none, msg_owner, msg_pin) = {
            let st = app_state().lock().unwrap();
            if !st.session.as_ref().is_some_and(|a| a.is_owner()) {
                return Err(st.t("wipe_owner_only"));
            }
            (
                st.wipe_sel_trading,
                st.wipe_sel_schema,
                st.wipe_sel_ui,
                st.t("wipe_nothing_selected"),
                st.t("wipe_owner_only"),
                st.t("wipe_owner_pin_needed"),
            )
        };
        if !trading && !schema && !ui_prefs {
            return Err(msg_none);
        }
        let (base, books) = {
            let st = app_state().lock().unwrap();
            let store = st
                .store
                .as_ref()
                .ok_or_else(|| "Storage not ready".to_string())?;
            let pin = pin.trim();
            if pin.is_empty() {
                return Err(msg_pin);
            }
            if store.authenticate_owner_pin(pin)?.is_none() {
                return Err(msg_owner);
            }
            let base = st
                .data_base
                .clone()
                .or_else(|| store::data_dir().ok())
                .ok_or_else(|| "No data directory".to_string())?;
            (base, store.db_path().to_path_buf())
        };
        net::stop_server();
        if schema {
            // Close the books before their files are deleted. Other shops stay
            // in the registry.
            retarget_auto_backups(None);
            let old = {
                let mut st = app_state().lock().unwrap();
                let old = st.store.take();
                // Its name, logo, cart and sign-in go with it.
                st.forget_open_shop();
                st.session = None;
                st.clear_team_edit_selection();
                st.onboarding_complete = false;
                st.owner_setup_complete = false;
                st.extra_tills_allowed = false;
                st.wipe_sel_trading = false;
                st.wipe_sel_schema = false;
                st.wipe_sel_ui = false;
                old
            };
            drop_store_before_delete(old);
        }
        let wiped = crate::uninstall_wipe::run_for_books(&base, &books, trading, schema, ui_prefs);
        self.ui.text_input(cx, ids!(wipe_owner_pin)).set_text(cx, "");
        if schema {
            let done = {
                let mut st = app_state().lock().unwrap();
                let _ = st.refresh_local_servers();
                st.picking_server = false;
                st.device_role = DeviceRole::Server;
                st.must_confirm_device_role = true;
                st.nav_back.clear();
                st.nav_forward.clear();
                st.screen = Screen::DeviceSetup;
                let done = st.t("wipe_schema_done");
                st.status = match &wiped {
                    Ok(()) => done.clone(),
                    Err(e) => e.clone(),
                };
                done
            };
            self.paint_wipe_data_chrome(cx);
            self.sync_chrome(cx);
            return wiped.map(|()| done);
        }
        if let Err(e) = wiped {
            self.sync_chrome(cx);
            return Err(e);
        }
        {
            let mut st = app_state().lock().unwrap();
            let _ = st.reload_all();
            st.wipe_sel_trading = false;
            st.wipe_sel_schema = false;
            st.wipe_sel_ui = false;
        }
        self.paint_wipe_data_chrome(cx);
        self.sync_chrome(cx);
        Ok(app_t("wipe_done"))
    }
}
