impl App {
    /// Dish / product photos decoded on Makepad's image pool (`load_thumb_at`
    /// during draw) land here: commit each to the image cache, then one
    /// redraw so every list row that asked for it — pooled ones included —
    /// paints the photo on the next frame (Khaynjo lesson: sync decodes in
    /// draw froze the first open of a photo list for seconds on dev builds).
    fn handle_thumb_decodes(&mut self, cx: &mut Cx, actions: &Actions) {
        let mut landed = false;
        for action in actions.iter() {
            if let Some(AsyncImageLoad { image_path, result }) = action.downcast_ref() {
                if let Some(result) = result.borrow_mut().take() {
                    process_async_image_load(cx, image_path, result);
                }
                landed = true;
            }
        }
        if landed {
            self.ui.redraw(cx);
        }
    }

    /// Resolve Team type-or-pick text to one active person.
    /// Prefer id → unique username → lock_label → unique display name.
    /// Never guess among duplicate names (that mistargeted rights/PIN).
    fn find_active_staff(st: &AppState, needle: &str) -> Result<StaffMember, String> {
        let raw = needle.trim();
        if raw.is_empty() {
            return Err("Type a staff name or username, or pick from the list".into());
        }
        if let Some(m) = st.staff.iter().find(|s| s.active && s.id == raw) {
            return Ok(m.clone());
        }
        let by_login: Vec<_> = st
            .staff
            .iter()
            .filter(|s| {
                s.active
                    && !s.login_id.is_empty()
                    && s.login_id.eq_ignore_ascii_case(raw)
            })
            .cloned()
            .collect();
        if by_login.len() == 1 {
            return Ok(by_login.into_iter().next().expect("len 1"));
        }
        if by_login.len() > 1 {
            return Err("Several people share that username — fix Team logins".into());
        }
        if let Some(m) = st
            .staff
            .iter()
            .find(|s| s.active && s.lock_label() == raw)
        {
            return Ok(m.clone());
        }
        let by_label: Vec<_> = st
            .staff
            .iter()
            .filter(|s| s.active && s.lock_label().eq_ignore_ascii_case(raw))
            .cloned()
            .collect();
        if by_label.len() == 1 {
            return Ok(by_label.into_iter().next().expect("len 1"));
        }
        let by_name: Vec<_> = st
            .staff
            .iter()
            .filter(|s| s.active && s.name.trim().eq_ignore_ascii_case(raw))
            .cloned()
            .collect();
        if by_name.len() == 1 {
            return Ok(by_name.into_iter().next().expect("len 1"));
        }
        if by_name.len() > 1 {
            return Err(format!(
                "Several people named \"{raw}\" — pick from the list or use their username"
            ));
        }
        let lower = raw.to_lowercase();
        let by_sub: Vec<_> = st
            .staff
            .iter()
            .filter(|s| {
                s.active
                    && (s.lock_label().to_lowercase().contains(&lower)
                        || s.name.to_lowercase().contains(&lower)
                        || (!s.login_id.is_empty()
                            && s.login_id.to_lowercase().contains(&lower)))
            })
            .cloned()
            .collect();
        if by_sub.len() == 1 {
            return Ok(by_sub.into_iter().next().expect("len 1"));
        }
        if by_sub.len() > 1 {
            return Err(format!(
                "Several matches for \"{raw}\" — pick from the list or type their username"
            ));
        }
        Err(format!("No staff matching \"{raw}\""))
    }

    /// Mouse Back/Forward, left-edge swipe → back, right-edge swipe → forward.
    /// TouchUpdate on phones; primary MouseDown/Up edge drag on desktop.
    /// Peer chrome and drill-downs both push visit history, so Back/Forward
    /// move between screens (empty stack is still a no-op, after dismissing
    /// soft keyboard / in-screen layers).
    fn pointer_navigates(&mut self, cx: &mut Cx, event: &Event, sheet_open: bool) -> bool {
        // An open sheet covers the rail divider: dragging dishes across that
        // line must not resize the rail behind them.
        if !sheet_open && self.pointer_rail_resize(cx, event) {
            return true;
        }
        // Side buttons always consume the event (browser-style). Debounce
        // first so Linux XF86Back/Forward twins do not step twice. They stay
        // live over a sheet: `navigate_back` closes the sheet first.
        match event {
            Event::MouseDown(e) if e.button.is_back() => {
                *mouse_swipe_origin().lock().unwrap() = None;
                if nav_gesture_ok() {
                    let _ = self.navigate_back(cx);
                }
                return true;
            }
            Event::MouseDown(e) if e.button.is_forward() => {
                *mouse_swipe_origin().lock().unwrap() = None;
                if nav_gesture_ok() {
                    let _ = self.navigate_forward(cx);
                }
                return true;
            }
            _ => {}
        }
        // Add dishes covers the window and Done sits in the right-edge strip:
        // no edge swipe starts under a sheet.
        if sheet_open {
            *mouse_swipe_origin().lock().unwrap() = None;
            *swipe_origin().lock().unwrap() = None;
            return false;
        }
        let navigated = match event {
            Event::MouseDown(e) if e.button.is_primary() => {
                // While the rail is showing, left edge is the rail — don't
                // arm swipe-back there. Right-edge forward still works.
                let rail_owns_left = {
                    let st = app_state().lock().unwrap();
                    let unlocked = !matches!(
                        st.screen,
                        Screen::Lock | Screen::DeviceSetup | Screen::Onboard | Screen::ClientPair
                    );
                    unlocked && self.window_inner_width(cx) >= store::TABLET_SHELL_BREAKPOINT_CSS
                };
                let width = self.window_inner_width(cx);
                let mut origin = mouse_swipe_origin().lock().unwrap();
                if e.abs.x < 64.0 && !rail_owns_left {
                    *origin = Some((e.abs, SwipeNav::Back));
                } else if e.abs.x > width - 64.0 {
                    *origin = Some((e.abs, SwipeNav::Forward));
                } else {
                    *origin = None;
                }
                false
            }
            Event::MouseUp(e) if e.button.is_primary() => {
                let start_edge = mouse_swipe_origin().lock().unwrap().take();
                match start_edge {
                    Some((start, edge)) => self.edge_swipe_nav(cx, start, e.abs, edge),
                    None => false,
                }
            }
            Event::TouchUpdate(e) => {
                let width = self.window_inner_width(cx);
                let mut origin = swipe_origin().lock().unwrap();
                let mut nav: Option<SwipeNav> = None;
                let mut start_end: Option<(DVec2, DVec2)> = None;
                for touch in &e.touches {
                    match touch.state {
                        TouchState::Start => {
                            if touch.abs.x < 64.0 {
                                *origin = Some((touch.uid, touch.abs, SwipeNav::Back));
                            } else if touch.abs.x > width - 64.0 {
                                *origin = Some((touch.uid, touch.abs, SwipeNav::Forward));
                            }
                        }
                        TouchState::Stop => {
                            if let Some((uid, start, edge)) = *origin
                                && uid == touch.uid
                            {
                                start_end = Some((start, touch.abs));
                                nav = Some(edge);
                                *origin = None;
                            }
                        }
                        _ => {}
                    }
                }
                drop(origin);
                match (nav, start_end) {
                    (Some(edge), Some((start, end))) => {
                        self.edge_swipe_nav(cx, start, end, edge)
                    }
                    _ => false,
                }
            }
            _ => false,
        };
        if navigated {
            // Claim the gesture slot so a paired XF86Back key doesn't step twice.
            let _ = nav_gesture_ok();
            true
        } else {
            false
        }
    }

    /// Runs after the UI handled a press. An edge swipe armed on that press
    /// stays armed only when nothing claimed it or the page's own scroll
    /// view did. A button, field, card, list, or sideways strip in the 48 px
    /// edge strip claimed it: the control wins, so dragging a strip that
    /// reaches the edge scrolls it and never also goes Back / Forward.
    fn disarm_edge_swipe_if_claimed(&mut self, cx: &mut Cx, event: &Event) {
        let is_press = match event {
            Event::MouseDown(e) => e.button.is_primary(),
            Event::TouchUpdate(e) => e.touches.iter().any(|t| t.state == TouchState::Start),
            _ => false,
        };
        if !is_press {
            return;
        }
        let claimed = event.pointer_claimed_area();
        if claimed.is_empty() {
            return;
        }
        let screen = app_state().lock().unwrap().screen;
        if claimed == self.ui.view(cx, Self::screen_scroll_view(screen)).area() {
            return;
        }
        match event {
            Event::MouseDown(_) => *mouse_swipe_origin().lock().unwrap() = None,
            Event::TouchUpdate(e) => {
                let mut origin = swipe_origin().lock().unwrap();
                if let Some((uid, _, _)) = *origin
                    && e.touches.iter().any(|t| t.state == TouchState::Start && t.uid == uid)
                {
                    *origin = None;
                }
            }
            _ => {}
        }
    }

    fn resolve_data_base(&mut self, cx: &mut Cx) {
        let mut st = app_state().lock().unwrap();
        if st.data_base.is_none() {
            if let Some(dir) = cx.get_data_dir() {
                print_share::use_device_dir(std::path::Path::new(&dir));
                st.data_base = Some(PathBuf::from(dir));
            } else if let Ok(dir) = store::data_dir() {
                print_share::use_device_dir(&dir);
                st.data_base = Some(dir);
            }
        }
        drop(st);
    }

    /// Android: unpack the APK item shelf / templates into filesDir ahead of
    /// time — only on a device that is (or becomes) the Server. A Client
    /// never imports them (its items come from the Server); unpacking
    /// thousands of photos on a first Client open starved the books open on
    /// a slow phone and left the setup screen waiting. Server jobs still call
    /// `ensure_android_menu_assets` themselves before they need the files.
    fn prewarm_menu_assets(base: Option<PathBuf>) {
        if let Some(base) = base {
            let _ = std::thread::Builder::new()
                .name("tabiyat-menu-assets".into())
                .spawn(move || menu_images::ensure_android_menu_assets(&base));
        }
    }

    fn persist_setup_language(st: &mut AppState) {
        let follow = st.language_follow_platform;
        let code = st.locale.language.clone();
        if let Some(store) = st.store.as_ref() {
            let persisted = if follow {
                store.set_platform_language()
            } else {
                store.set_user_language(&code)
            };
            if let Ok(loc) = persisted {
                st.locale = loc;
            }
            st.save_remembered_language();
        }
    }

    /// Server Mode. No server yet: create the first. One server: open it (the
    /// everyday path of a single pharmacy stays one tap). Several: list them so
    /// the owner says which pharmacy — each is its own books file, and only the
    /// one that is opened answers on the LAN.
    fn begin_server_mode(&mut self, cx: &mut Cx) {
        if role_open_busy().load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        self.resolve_data_base(cx);
        Self::prewarm_menu_assets(app_state().lock().unwrap().data_base.clone());
        enum Next {
            CreateFirst,
            Open(String),
            Pick,
        }
        let result = (|| -> Result<(), String> {
            let next = {
                let mut st = app_state().lock().unwrap();
                st.refresh_local_servers()?;
                st.picking_server = false;
                match st.local_servers.as_slice() {
                    [] => Next::CreateFirst,
                    [only] => Next::Open(only.id.clone()),
                    _ => Next::Pick,
                }
            };
            match next {
                Next::CreateFirst => self.activate_new_server(cx, "")?,
                Next::Open(id) => self.activate_existing_server(cx, &id)?,
                Next::Pick => self.open_server_list(cx),
            }
            Ok(())
        })();
        if let Err(e) = result {
            self.set_status(cx, e);
        }
        self.sync_chrome(cx);
    }

    /// Show the pharmacies on this install: open one, create another, or remove
    /// one. Reached from Server when several exist, and from Create new server.
    fn open_server_list(&mut self, cx: &mut Cx) {
        if role_open_busy().load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        self.resolve_data_base(cx);
        {
            let mut st = app_state().lock().unwrap();
            let _ = st.refresh_local_servers();
            st.picking_server = true;
            // The list carries its own "Choose a server" title + ℹ; a status
            // line would only repeat it.
            st.status.clear();
        }
        // The list replaces the rest of the page: start at its top.
        self.ui
            .view(cx, ids!(device_setup_screen))
            .set_scroll_pos(cx, dvec2(0.0, 0.0));
        self.sync_chrome(cx);
    }

    /// The server list is a layer of its own on DeviceSetup: while it is open
    /// the banner, the shop card and the language card step aside, so the
    /// list and its buttons are on screen without a scroll on a phone or a
    /// default desktop window.
    fn paint_server_pick_layer(&mut self, cx: &mut Cx, show: bool) {
        self.ui
            .view(cx, ids!(server_pick_section))
            .set_visible(cx, show);
        for path in [
            ids!(setup_banner_card),
            ids!(setup_brand_card),
            ids!(setup_lang_card),
        ] {
            self.ui.view(cx, path).set_visible(cx, !show);
        }
    }

    /// The server list's fields (new name, remove PIN) must not keep key focus
    /// once the list is acted on: a focused field makes `sync_chrome` take its
    /// typing-only path, and the pharmacy that opens next would be painted with
    /// the previous pharmacy's name and id.
    fn blur_server_pick_fields(&mut self, cx: &mut Cx) {
        for id in [ids!(server_name_input), ids!(server_remove_pin)] {
            let field = self.ui.text_input(cx, id);
            let area = field.area();
            if !area.is_empty() && cx.has_key_focus(area) {
                self.dismiss_soft_keyboard(cx);
                return;
            }
        }
    }

    fn activate_new_server(&mut self, cx: &mut Cx, name: &str) -> Result<(), String> {
        if role_open_busy().load(std::sync::atomic::Ordering::SeqCst) {
            return Ok(());
        }
        self.blur_server_pick_fields(cx);
        self.resolve_data_base(cx);
        let base = {
            let st = app_state().lock().unwrap();
            st.data_base
                .clone()
                .ok_or_else(|| "No data directory".to_string())?
        };
        server_new_job(base, name.to_string());
        self.paint_role_open_busy_chrome(cx);
        Ok(())
    }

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

    /// Whether `opened` is a different books file from the one loaded so far
    /// (another pharmacy on this install, or the first books of this run).
    fn is_other_books(loaded: Option<&Store>, opened: &Store) -> bool {
        loaded.map_or(true, |old| old.db_path() != opened.db_path())
    }

    /// The `sync_chrome` inside a finished open still runs with the open
    /// marked busy, so it only switches screens. That is all it takes when the
    /// same books were loaded at start-up. After another pharmacy's books were
    /// opened, the name, id and PIN prompt on screen are still the previous
    /// pharmacy's until everything is painted once more.
    fn repaint_after_books_switch(&mut self, cx: &mut Cx, other_books: bool) {
        if other_books {
            self.sync_chrome(cx);
        }
    }

    fn finish_server_new_opened(&mut self, cx: &mut Cx, store: Store) {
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
            st.session = None;
            st.clear_team_edit_selection();
            st.onboarding_complete = false;
            st.owner_setup_complete = false;
            st.language_follow_platform = chosen.0;
            st.locale.language = chosen.1;
            Self::persist_setup_language(&mut st);
            if Self::should_offer_app_template(&st) {
                self.enter_app_template_offer(&mut st, true);
            } else {
                self.finish_as_server(&mut st, true);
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
            // Stop the backup loop from reopening this path before the files
            // are deleted (Windows cannot unlink an open SQLite file).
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
        // The PIN field was just used: let the list repaint in full.
        self.blur_server_pick_fields(cx);
        // A refusal shown a moment ago (wrong / missing PIN) is answered now.
        self.clear_snack(cx);
        {
            let mut st = app_state().lock().unwrap();
            let _ = st.refresh_local_servers();
            // Other pharmacies stay listed; with none left the Server / Client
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
    ///
    /// Do **not** call full `reload_all` here — on Android that was a second
    /// multi-second UI-thread freeze (Cancel dead) after the worker already
    /// finished. ClientPair only needs locale + paired flag; the Server
    /// snapshot fills the rest after Pair.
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

    /// Isolated UI smoke (`scripts/run-ui-smoke-isolated.sh`): when
    /// `KUMKAJ_SMOKE_AUTO_SERVER=1`, tap Server once on DeviceSetup so the
    /// harness never needs fragile xdotool hits on the role buttons.
    /// Disabled when `KUMKAJ_ENV=production`.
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
            st.screen == Screen::DeviceSetup && st.session.is_none()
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

    /// Isolated UI smoke: `KUMKAJ_SMOKE_AUTO_UNLOCK=<pin>` fills the Owner
    /// PIN once on Lock and calls the same path as OK. Not for production.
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
        // The list of pharmacies on this install (open one / create another).
        let show_pick = !busy && picking && !awaiting_tmpl;
        // Hide Server/Client while creating/opening, while the server list is
        // open, or while a shop template is offered.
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
                Err(e)
            } else if st.store.is_none() {
                Err("Storage not ready".into())
            } else {
                match st.actor() {
                    Err(e) => Err(e),
                    Ok(actor) => {
                        if let Err(e) = st
                            .store
                            .as_ref()
                            .unwrap()
                            .set_extra_tills_allowed(allowed, &actor)
                        {
                            Err(e)
                        } else {
                            st.extra_tills_allowed = allowed;
                            let msg = if allowed {
                                let store = st.store.as_ref().unwrap();
                                let code = store.ensure_server_pairing_code().unwrap_or_default();
                                let path = store.db_path().to_path_buf();
                                if let Err(e) = net::ensure_server(path) {
                                    format!("Extra tills on, LAN listen failed: {e}")
                                } else {
                                    firewall_job(|| Ok(net::firewall_allows_phones()));
                                    format!("Extra tills on · pairing code {code}")
                                }
                            } else {
                                net::stop_server();
                                "Extra tills off — this device still holds the shop books".into()
                            };
                            Ok(msg)
                        }
                    }
                }
            }
        };
        match err {
            Ok(msg) => self.set_status(cx, msg),
            Err(e) => self.set_status(cx, e),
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
            // QuietFitBtn — Fit, no wrap. Skip when the books reload holds the lock.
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
        expect_server_id: Option<String>,
    ) {
        if client_pair_busy().load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        if host.trim().is_empty() || code.trim().is_empty() {
            self.set_status(cx, "Type the shop device's address and its pairing code");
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
            .name("tabiyat-pair".into())
            .spawn(move || {
                let reply = net::client_pair(
                    &host,
                    &code,
                    name.trim(),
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
            Some(LanOnce::SignIn { staff_id, pin, reply }) => self.finish_lan_sign_in(cx, staff_id, pin, reply),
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
                    // apply_snapshot is SQLite on a busy shop — never on the UI
                    // thread (Android freezes for seconds; DEV.md bug 7b).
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
                            .name("tabiyat-pair-apply".into())
                            .spawn(move || {
                                let result = (|| -> Result<String, String> {
                                    if !client_pair_current(attempt) {
                                        return Err("cancelled".into());
                                    }
                                    let store = Store::open_path(&db)?;
                                    store.set_client_device_pairing(&link.base, &link.device)?;
                                    // Kept to find the Server again if its address changes.
                                    // apply_snapshot clears branding when this id differs from
                                    // the previous shop — set after prepare inside apply.
                                    phone::forget_revision();
                                    net::apply_snapshot(&store, &snap)?;
                                    store.set_paired_server_id(&link.server_id)?;
                                    let _ = net::client_pull_venue_icon(
                                        &store,
                                        &link,
                                        &snap.venue_icon_key,
                                    );
                                    crate::lan_images::request_missing_from_store(&store, &link);
                                    let name = [snap.venue_title.trim(), snap.org_name.trim()]
                                        .into_iter()
                                        .find(|n| !n.is_empty())
                                        .unwrap_or("the shop")
                                        .to_string();
                                    Ok(name)
                                })();
                                if !client_pair_current(attempt)
                                    || matches!(&result, Err(e) if e == "cancelled")
                                {
                                    if let Ok(store) = Store::open_path(&db) {
                                        let _ = store.clear_client_pairing();
                                    }
                                    publish_pair(attempt, LanOnce::PairCancelled(attempt));
                                } else {
                                    publish_pair(attempt, LanOnce::PairApplied(attempt, result));
                                }
                            });
                    } else {
                        self.finish_pair_failed(cx, attempt, "No store".into());
                    }
                }
            }
            Some(LanOnce::PairApplied(attempt, result)) => {
                if client_pair_gen().load(std::sync::atomic::Ordering::SeqCst) != attempt {
                    // Stale attempt — a newer Pair now owns the screen.
                } else if !client_pair_current(attempt) {
                    self.finish_pair_cancelled(cx, attempt);
                } else if let Err(e) = result {
                    self.finish_pair_failed(cx, attempt, e);
                } else if let Ok(name) = result {
                    let opening = app_t("pair_opening");
                    client_pair_set_progress(&opening);
                    {
                        let mut st = app_state().lock().unwrap();
                        st.pair_note = opening.clone();
                    }
                    self.ui
                        .widget(cx, ids!(client_pair_status))
                        .set_text(cx, &opening);
                    self.paint_pair_busy_chrome(cx);
                    let _ = std::thread::Builder::new()
                        .name("tabiyat-pair-books".into())
                        .spawn(move || {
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
                                format!("Paired with {name} — sign in with your shop PIN"),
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
        // The shop forgot this device (Forget on the Server): back to pairing,
        // saying why. Waiting orders stay on the device for after.
        let forgotten = {
            let mut st = app_state().lock().unwrap();
            if st.device_role == DeviceRole::Client && st.client_paired && phone::link_state().needs_pairing {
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
        if forgotten {
            self.sync_chrome(cx);
        }
        let answers = phone::take_done();
        let synced = phone::take_synced();
        if answers.is_empty() && !synced {
            if phone::link_state() != app_state().lock().unwrap().lan_shown {
                app_state().lock().unwrap().lan_shown = phone::link_state();
                self.sync_chrome(cx);
            }
            return;
        }
        let mut snack = None;
        let mut said = None;
        let mut receipt = None;
        // What the shop device could not print for these answers (the bill):
        // said with the answer, never "reached" alone.
        let mut paper: Vec<String> = Vec::new();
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
                        let errors = reply["errors"].as_array().cloned().unwrap_or_default();
                        let mine: Vec<String> = errors
                            .iter()
                            .filter_map(|e| e.as_str())
                            .chain(reply["print_problem"].as_str())
                            .map(str::trim)
                            .filter(|p| !p.is_empty())
                            .map(str::to_string)
                            .collect();
                        for problem in mine {
                            if !paper.contains(&problem) {
                                paper.push(problem);
                            }
                        }
                        let raw = reply["message"]
                            .as_str()
                            .filter(|s| !s.is_empty())
                            .map(str::to_string)
                            .unwrap_or_else(|| answer.done.clone());
                        let (status, slip) = books_op::shift_slip_parts(&raw);
                        let mut status = status.to_string();
                        if let Some(slip) = slip {
                            let dir = st
                                .store
                                .as_ref()
                                .and_then(|s| s.db_path().parent().map(|p| p.to_path_buf()));
                            if let Some(note) = shift_slip_paper_note(print_share::print_text(
                                print_share::PrintKind::Bill,
                                slip,
                                dir.as_deref(),
                            )) {
                                status = format!("{status} · {note}");
                            }
                            st.last_receipt = slip.to_string();
                        }
                        said = Some(status);
                        match answer.follow {
                            phone::Follow::Refresh => {}
                            phone::Follow::Quiet => said = None,
                            phone::Follow::Sale => {
                                if let Ok(sale) = serde_json::from_value::<Sale>(reply) {
                                    said = Some(format!("Billed {} · {}", sale.invoice_no, answer.done));
                                    snack = Some((sale.id, answer.done));
                                }
                            }
                        }
                    }
                }
            }
            st.lan_shown = phone::link_state();
        }
        if !paper.is_empty() {
            let base = said.take().unwrap_or_default();
            said = Some(format!("{base} · paper: {}", paper.join("; ")));
        }
        // Reload outside the answer loop so a long SQL pass does not nest
        // under other UI work holding `app_state` (felt like a Client freeze).
        // Do not refill bill format fields while on Settings — same wipe as
        // Server BOOKS_CHANGED. Draft reset is gated in sync_printer_draft_from_books
        // (update_drafts=false on Settings); live config overlay still applies.
        if synced {
            let mut st = app_state().lock().unwrap();
            let _ = st.reload_all();
            FACET_DIRTY.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        if let Some(msg) = said {
            self.set_status(cx, msg);
        }
        {
            // A bill's own text beats the status on the receipt line.
            let mut st = app_state().lock().unwrap();
            if let Some((sale_id, _)) = &snack
                && let Some(text) = st.store.as_ref().and_then(|s| s.format_receipt_text(sale_id).ok())
            {
                receipt = Some(text);
            }
            if let Some(text) = receipt {
                st.last_receipt = text;
            }
        }
        if let Some((sale_id, text)) = snack {
            self.show_undo_snackbar(cx, sale_id, text);
        }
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
        // never on the device), off the UI thread. Sync strips PIN hashes —
        // never fall through to local authenticate_staff_pin on a Client.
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
                    .name("tabiyat-sign-in".into())
                    .spawn(move || {
                        let reply = net::client_login(&link, staff_id.as_deref(), &pin);
                        *lan_once().lock().unwrap() =
                            Some(LanOnce::SignIn { staff_id, pin, reply });
                        makepad_widgets::makepad_platform::thread::SignalToUI::set_ui_signal();
                    });
                self.sync_chrome(cx);
                return;
            }
            // No URL/token but still marked paired: offline unlock only (remembered PIN).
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
                Err(e) if e.is_offline() => match store.offline_lan_sign_in(staff_id.as_deref(), &pin) {
                    Ok(Some((staff, _))) => (
                        Ok(Some(staff)),
                        Some("Offline — orders wait on this device until the Wi‑Fi is back".to_string()),
                    ),
                    Ok(None) => (Err(format!("{e} — and this person has not signed in on this device before")), None),
                    Err(err) => (Err(err), None),
                },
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
                        && let Some(store) = st.store.as_ref() {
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
                        st.unlock_blocked_until =
                            Some(std::time::Instant::now() + UNLOCK_BLOCK);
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
            // Emergency PIN may be typed in the password field (same digits).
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

    /// Fill Lock → Choose staff modal slots from non-owner people (max 12).
    fn paint_lock_staff_sheet(&mut self, cx: &mut Cx) {
        let (staff, selected) = {
            let st = app_state().lock().unwrap();
            let staff: Vec<(String, String)> = st
                .staff
                .iter()
                .filter(|s| !s.is_owner())
                .map(|s| (s.id.clone(), s.lock_label()))
                .collect();
            (staff, st.lock_staff_id.clone())
        };
        for (slot, path) in [
            (0usize, ids!(lock_s0)),
            (1, ids!(lock_s1)),
            (2, ids!(lock_s2)),
            (3, ids!(lock_s3)),
            (4, ids!(lock_s4)),
            (5, ids!(lock_s5)),
            (6, ids!(lock_s6)),
            (7, ids!(lock_s7)),
            (8, ids!(lock_s8)),
            (9, ids!(lock_s9)),
            (10, ids!(lock_s10)),
            (11, ids!(lock_s11)),
        ] {
            match staff.get(slot) {
                Some((id, label)) => {
                    let mark = if selected.as_ref() == Some(id) {
                        format!("› {label}")
                    } else {
                        label.clone()
                    };
                    self.ui.button(cx, path).set_visible(cx, true);
                    self.ui.button(cx, path).set_text(cx, &mark);
                }
                None => {
                    self.ui.button(cx, path).set_visible(cx, false);
                    self.ui.button(cx, path).set_text(cx, "");
                }
            }
        }
    }

    /// Open the menu window over the order desk: every dish, "All items"
    /// picked, nothing typed. On a desktop the search box takes the keys at
    /// once; on a tablet the keyboard waits for a tap on it (it would hide
    /// half the dishes).
    fn open_upi_qr_modal(&mut self, cx: &mut Cx) {
        let result = (|| -> Result<(String, String, Vec<u8>), String> {
            let st = app_state().lock().unwrap();
            let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
            let vpa = store.upi_vpa()?;
            let payee = store.upi_payee()?;
            let amount = {
                let mut cart = st.cart.clone();
                let _ = store.apply_schemes_to_cart(&mut cart);
                let draft = cart.to_sale_draft()?;
                store.preview_sale_total(&draft)?
            };
            let uri = upi_qr::upi_pay_uri(&vpa, &payee, amount)?;
            let png = upi_qr::upi_qr_png(&uri, 8)?;
            let title_amt = st.money(Money(amount));
            Ok((format!("UPI {title_amt}"), title_amt, png))
        })();
        match result {
            Ok((title, amount, png)) => {
                self.ui
                    .label(cx, ids!(upi_qr_title))
                    .set_text(cx, &title);
                self.ui
                    .label(cx, ids!(upi_qr_amount))
                    .set_text(cx, &amount);
                let img = self.ui.image(cx, ids!(upi_qr_image));
                let _ = img.load_image_from_data(cx, &png);
                img.redraw(cx);
                self.ui.modal(cx, ids!(upi_qr_modal)).open(cx);
            }
            Err(e) => self.set_status(cx, e),
        }
    }

    fn align_menu_pick_cart_page(&mut self, cx: &mut Cx, page: usize) {
        let cat = {
            let st = app_state().lock().unwrap();
            menu_pick_tab_keys(&st)
                .get(page)
                .cloned()
                .flatten()
        };
        let mut st = app_state().lock().unwrap();
        let changed = st.menu_category != cat;
        if changed {
            st.menu_category = cat;
            st.menu_pick_rev = st.menu_pick_rev.wrapping_add(1);
        }
        drop(st);
        // The dish tap that follows refreshes the screen itself: a second
        // full refresh here doubled every tap's work.
        if changed {
            self.sync_chrome(cx);
        }
    }

    fn apply_pending_menu_pick_tab(&mut self, cx: &mut Cx) {
        let Some(idx) = pending_menu_pick_tab().lock().unwrap().take() else {
            return;
        };
        let fill_frequent = {
            let mut st = app_state().lock().unwrap();
            let keys = menu_pick_tab_keys(&st);
            if idx >= keys.len() {
                return;
            }
            st.menu_category = keys.get(idx).cloned().flatten();
            let fill = if st.menu_category.as_deref() == Some(MENU_FREQUENT) {
                st.refresh_frequent_cache();
                Some((st.frequent_days, st.frequent_limit))
            } else {
                None
            };
            st.menu_pick_rev = st.menu_pick_rev.wrapping_add(1);
            fill
        };
        if let Some((days, limit)) = fill_frequent {
            self.ui
                .text_input(cx, ids!(frequent_days_input))
                .set_text(cx, &days.to_string());
            self.ui
                .text_input(cx, ids!(frequent_limit_input))
                .set_text(cx, &limit.to_string());
        }
        self.sync_chrome(cx);
        self.ui.widget(cx, ids!(product_list)).redraw(cx);
    }

  fn snap_menu_pick_scroll_to_category(&mut self, cx: &mut Cx) {
        let vp_w = *menu_pick_viewport_w().lock().unwrap();
        if vp_w < 8.0 {
            return;
        }
        let idx = {
            let st = app_state().lock().unwrap();
            let keys = menu_pick_tab_keys(&st);
            menu_pick_tab_index(&keys, &st.menu_category)
        };
        let scroll = self.ui.view(cx, ids!(pick_scroll));
        scroll.set_scroll_pos(cx, dvec2(idx as f64 * vp_w, 0.0));
    }

    /// Step the horizontal pager one page at a time when a distant category chip is tapped.
    fn start_menu_pick_scroll_anim(&mut self, cx: &mut Cx, from_idx: usize, to_idx: usize) {
        if from_idx == to_idx {
            self.snap_menu_pick_scroll_to_category(cx);
            return;
        }
        let vp_w = *menu_pick_viewport_w().lock().unwrap();
        if vp_w < 8.0 {
            self.snap_menu_pick_scroll_to_category(cx);
            return;
        }
        let step = if to_idx > from_idx { 1i32 } else { -1 };
        let mut step_x = Vec::new();
        let mut i = from_idx as i32;
        loop {
            i += step;
            step_x.push(i as f64 * vp_w);
            if i as usize == to_idx {
                break;
            }
        }
        *menu_pick_scroll_anim().lock().unwrap() = Some(MenuPickScrollAnim {
            step_x,
            step_i: 0,
            step_start: std::time::Instant::now(),
            step_duration: 0.11,
        });
        *menu_pick_scroll_anim_frame().lock().unwrap() = Some(cx.new_next_frame());
    }

    fn tick_menu_pick_scroll_anim(&mut self, cx: &mut Cx) {
        let mut guard = menu_pick_scroll_anim().lock().unwrap();
        let Some(anim) = guard.as_mut() else {
            return;
        };
        let scroll = self.ui.view(cx, ids!(pick_scroll));
        let dt = anim.step_start.elapsed().as_secs_f64();
        if dt >= anim.step_duration {
            if let Some(&x) = anim.step_x.get(anim.step_i) {
                scroll.set_scroll_pos(cx, dvec2(x, 0.0));
                let idx = (x / *menu_pick_viewport_w().lock().unwrap()).round() as usize;
                {
                    let mut st = app_state().lock().unwrap();
                    let keys = menu_pick_tab_keys(&st);
                    let cat = keys.get(idx).cloned().flatten();
                    if st.menu_category != cat {
                        st.menu_category = cat;
                        st.menu_pick_rev = st.menu_pick_rev.wrapping_add(1);
                    }
                }
                anim.step_i += 1;
                anim.step_start = std::time::Instant::now();
                if anim.step_i >= anim.step_x.len() {
                    *guard = None;
                    drop(guard);
                    self.sync_chrome(cx);
                    self.ui.widget(cx, ids!(product_list)).redraw(cx);
                    return;
                }
            } else {
                *guard = None;
            }
        }
        *menu_pick_scroll_anim_frame().lock().unwrap() = Some(cx.new_next_frame());
    }

    fn open_menu_window(&mut self, cx: &mut Cx) {
        {
            let mut st = app_state().lock().unwrap();
            st.menu_pick_open = true;
            st.menu_filter.clear();
            st.menu_category = None;
            st.menu_pick_rev = st.menu_pick_rev.wrapping_add(1);
        }
        *menu_pick_scroll_anim().lock().unwrap() = None;
        let search = self.ui.text_input(cx, ids!(menu_search_input));
        search.set_text(cx, "");
        self.ui.modal(cx, ids!(menu_modal)).open(cx);
        // Do not grab the search field. A touch screen on any OS uses the
        // first contact as a tap; focusing here steals it and the Done
        // button misses. Tap the field to type.
        let _ = search;
        self.snap_menu_pick_scroll_to_category(cx);
        self.sync_chrome(cx);
    }

    /// A sheet covers the window (Add dishes or the UPI QR). While one is
    /// open, nothing behind it may start a gesture: nav tabs, the rail
    /// divider, Floor area tabs, the sidebar list, printer rows, edge swipes.
    fn window_sheet_open(&self, cx: &Cx) -> bool {
        app_state().lock().unwrap().menu_pick_open
            || self.ui.modal(cx, ids!(upi_qr_modal)).is_open()
            || self.ui.modal(cx, ids!(printers_modal)).is_open()
    }

    /// The open sheet's visible rect and its close targets. The overlay's
    /// own area can be empty before it draws; Add dishes then falls back to
    /// its padding against the window.
    fn open_sheet_geometry(&self, cx: &Cx) -> Option<(Rect, Vec<Rect>)> {
        if app_state().lock().unwrap().menu_pick_open {
            let panel = self.ui.view(cx, ids!(menu_panel)).area().rect(cx);
            let sheet = if panel.size.x > 80.0 && panel.size.y > 80.0 {
                panel
            } else {
                menu_sheet_fallback(self.window_inner_size(cx))
            };
            let btn = self.ui.button(cx, ids!(menu_pick_done)).area().rect(cx);
            let padded = Rect {
                pos: dvec2(btn.pos.x - 16.0, btn.pos.y - 16.0),
                size: dvec2(btn.size.x + 32.0, btn.size.y + 32.0),
            };
            let done = if btn.size.x > 8.0 && btn.size.y > 8.0 {
                vec![padded, menu_done_corner(sheet)]
            } else {
                vec![menu_done_corner(sheet)]
            };
            return Some((sheet, done));
        }
        for (modal, sheet) in [
            (ids!(upi_qr_modal), ids!(upi_qr_sheet)),
            (ids!(printers_modal), ids!(printers_sheet)),
        ] {
            if self.ui.modal(cx, modal).is_open() {
                let sheet = self.ui.view(cx, sheet).area().rect(cx);
                // Not drawn yet: treat every press as inside rather than guess.
                if sheet.size.x < 1.0 || sheet.size.y < 1.0 {
                    return None;
                }
                return Some((sheet, Vec::new()));
            }
        }
        None
    }

    fn close_open_sheet(&mut self, cx: &mut Cx) {
        if app_state().lock().unwrap().menu_pick_open {
            self.close_menu_window(cx);
        }
        self.ui.modal(cx, ids!(upi_qr_modal)).close(cx);
        if self.ui.modal(cx, ids!(printers_modal)).is_open() {
            self.close_printers_modal(cx);
        }
    }

    /// Done and the dimmed area around a window-covering sheet, for a mouse
    /// (MouseDown / MouseUp) and a finger (TouchState::Start / Stop).
    /// Button actions do not arrive while Add dishes' search holds focus,
    /// and Makepad's own outside test sees the whole window as inside.
    fn sheet_press(&mut self, cx: &mut Cx, event: &Event) -> bool {
        let (abs, is_release) = match event {
            Event::MouseDown(e) if e.button.is_primary() => (e.abs, false),
            Event::MouseUp(e) if e.button.is_primary() => (e.abs, true),
            Event::TouchUpdate(e) => {
                let mut found = None;
                for t in &e.touches {
                    match t.state {
                        TouchState::Start => found = Some((t.abs, false)),
                        TouchState::Stop => found = Some((t.abs, true)),
                        _ => {}
                    }
                }
                match found {
                    Some(hit) => hit,
                    None => return false,
                }
            }
            _ => return false,
        };
        let Some((sheet, done)) = self.open_sheet_geometry(cx) else {
            *sheet_pressed_at().lock().unwrap() = None;
            return false;
        };
        let target = sheet_press_target(sheet, &done, abs);
        let pressed = if is_release {
            sheet_pressed_at().lock().unwrap().take()
        } else {
            *sheet_pressed_at().lock().unwrap() = Some(target);
            None
        };
        if sheet_press_closes(pressed, is_release, target) {
            *sheet_pressed_at().lock().unwrap() = None;
            self.close_open_sheet(cx);
            return true;
        }
        false
    }

    /// Close the menu window; the next opening starts from the whole menu.
    fn close_menu_window(&mut self, cx: &mut Cx) {
        {
            let mut st = app_state().lock().unwrap();
            st.menu_pick_open = false;
            st.menu_filter.clear();
            st.menu_category = None;
            st.menu_pick_rev = st.menu_pick_rev.wrapping_add(1);
        }
        self.ui.text_input(cx, ids!(menu_search_input)).set_text(cx, "");
        self.ui.modal(cx, ids!(menu_modal)).close(cx);
        self.dismiss_soft_keyboard(cx);
        self.sync_chrome(cx);
    }

    /// After typing in Add dishes search: refresh the grid + empty-state label
    /// only — never full `sync_chrome` (that redraws the whole app every key
    /// and makes Android IME / scroll feel broken).
    fn refresh_menu_pick_search(&mut self, cx: &mut Cx) {
        let (show_empty, empty_msg) = {
            let st = app_state().lock().unwrap();
            let searching = !st.menu_filter.trim().is_empty();
            let products_empty = st.visible_products().is_empty();
            let frequent_empty = !searching
                && st.menu_category.as_deref() == Some(MENU_FREQUENT)
                && products_empty;
            let added_empty = !searching
                && st.menu_category.as_deref() == Some(MENU_ADDED)
                && products_empty;
            let no_match = searching && products_empty;
            let empty_msg = if no_match {
                st.t("no_dish_match")
                    .replace("{q}", st.menu_filter.trim())
            } else if frequent_empty {
                st.t("frequent_empty")
            } else if added_empty {
                st.t("added_items_empty")
            } else {
                String::new()
            };
            (no_match || frequent_empty || added_empty, empty_msg)
        };
        self.ui
            .label(cx, ids!(menu_no_match))
            .set_visible(cx, show_empty);
        if show_empty {
            self.ui.label(cx, ids!(menu_no_match)).set_text(cx, &empty_msg);
        }
        self.ui.widget(cx, ids!(product_list)).redraw(cx);
        self.snap_menu_pick_scroll_to_category(cx);
        self.repair_focused_carets(cx);
    }

    /// Menu window grid (the window stays open for the next dish): a tap
    /// anywhere on a card adds one, the same as its +; â takes one back. A
    /// tap on â or + is that button's alone, never also the card's, and the
    /// release of a page swipe is no tap. True when a card took the batch.
    fn menu_pick_card_tap(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        if menu_pick_swipe_took_press() {
            return false;
        }
        let searching = !app_state().lock().unwrap().menu_filter.trim().is_empty();
        let page_count = if searching {
            1
        } else {
            let st = app_state().lock().unwrap();
            menu_pick_tab_keys(&st).len().min(MENU_PICK_PAGE_MAX)
        };
        let cols = *product_grid_cols().lock().unwrap();
        let slots: [&[LiveId]; 6] = [ids!(c0), ids!(c1), ids!(c2), ids!(c3), ids!(c4), ids!(c5)];
        enum CardTap {
            Add(usize),
            Minus(usize),
        }
        let mut tapped: Option<(usize, CardTap)> = None;
        'pages: for pi in 0..page_count {
            let widget = self.ui.widget(cx, MENU_PICK_GRIDS[pi]);
            let list = widget.portal_list(cx, ids!(list));
            for (row_id, item) in list.items_with_actions(actions) {
                for (col, path) in slots.iter().enumerate().take(cols) {
                    let index = row_id * cols + col;
                    let tile = item.widget(cx, *path).view(cx, ids!(tile));
                    if tile.button(cx, ids!(minus)).clicked(actions) {
                        tapped = Some((pi, CardTap::Minus(index)));
                        break 'pages;
                    } else if tile.button(cx, ids!(plus)).clicked(actions)
                        || tile.finger_up(actions).is_some_and(finger_up_is_tap)
                    {
                        tapped = Some((pi, CardTap::Add(index)));
                        break 'pages;
                    }
                }
            }
        }
        match tapped {
            Some((pi, CardTap::Add(index))) => {
                self.align_menu_pick_cart_page(cx, pi);
                self.add_product_to_cart(cx, index);
                true
            }
            Some((pi, CardTap::Minus(index))) => {
                self.align_menu_pick_cart_page(cx, pi);
                self.remove_product_from_cart(cx, index);
                true
            }
            None => false,
        }
    }

    /// A tile in the menu window: one more of that dish on the order.
    fn add_product_to_cart(&mut self, cx: &mut Cx, index: usize) {
        self.dismiss_soft_keyboard(cx);
        let id = app_state().lock().unwrap().visible_products().get(index).map(|p| p.id.clone());
        if let Some(id) = id {
            self.add_product_by_id(cx, &id);
        }
    }

    /// A card's −: one fewer of that item.
    fn remove_product_from_cart(&mut self, cx: &mut Cx, index: usize) {
        self.dismiss_soft_keyboard(cx);
        let err: Option<String> = {
            let mut st = app_state().lock().unwrap();
            let product = st.visible_products().get(index).cloned();
            match product {
                None => None,
                Some(_) if st.session.as_ref().map(|s| s.can_access_sell()) != Some(true) => {
                    Some("Not allowed to sell".into())
                }
                Some(product) => {
                    match st.cart.remove_one_of(&product.id) {
                        Err(e) => Some(e),
                        Ok(()) => {
                            let left = st.cart.lines.iter().any(|l| l.product_id == product.id);
                            st.status = if left {
                                format!("One {} taken off", product.name)
                            } else {
                                format!("{} taken off the order", product.name)
                            };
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

    fn add_product_by_id(&mut self, cx: &mut Cx, product_id: &str) {
        let err: Option<String> = {
            let mut st = app_state().lock().unwrap();
            if st.session.as_ref().map(|s| s.can_access_sell()) != Some(true) {
                Some("Not allowed to sell".into())
            } else if let Some(product) = st.products.iter().find(|p| p.id == product_id).cloned() {
                match st.cart.add_or_bump_in_stock(&product) {
                    Err(e) => Some(e),
                    Ok(()) => {
                        st.status = Self::sell_add_status(&st, &product);
                        None
                    }
                }
            } else {
                Some("Missing item".into())
            }
        };
        if let Some(e) = err {
            self.set_status(cx, e);
        }
        self.sync_chrome(cx);
    }

    /// Status after a Sell add: Rx owner flag + optional near-expiry buy hint.
    fn sell_add_status(st: &AppState, product: &Product) -> String {
        let price = product.price_now(chrono::Local::now());
        if price.0 == 0 {
            return format!(
                "{} added · it has no price yet — set it on Medicines",
                product.name
            );
        }
        let mut msg = format!("{} added", product.name);
        if product.rx_required {
            msg.push_str(" · Rx expected (owner flag)");
        } else if product.schedule_h {
            msg.push_str(" · Schedule H (owner flag)");
        }
        if let Some(hint) = st
            .store
            .as_ref()
            .and_then(|s| s.product_near_expiry_hint(&product.id).ok())
            .flatten()
        {
            msg = format!("{msg} · {hint}");
        }
        msg
    }

    /// "Find the shop's server" answered: every reply is a tappable row.
    /// Several shops → clear the host so the person must tap the one they want.
    /// One shop → fill that host (they can still retap the row).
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
        let typing = self.text_field_has_focus(cx);
        if !typing {
            if clear_host {
                field.set_text(cx, "");
            } else if let Some(host) = fill_host {
                if field.text().trim().is_empty() || !cx.has_key_focus(field.area()) {
                    field.set_text(cx, &host);
                }
            }
        }
        self.ui
            .widget(cx, ids!(client_found_label))
            .set_text(cx, &plain_display_text(&text));
        self.ui
            .widget(cx, ids!(client_found_label))
            .set_visible(cx, show_label);
        self.ui.widget(cx, ids!(client_found_list)).redraw(cx);
        if self.text_field_has_focus(cx) {
            self.paint_submit_busy_chrome(cx);
            self.ui.redraw(cx);
        } else {
            self.sync_chrome(cx);
        }
    }

    fn paint_business_day_chrome(&mut self, cx: &mut Cx) {
        let biz_day = {
            let st = app_state().lock().unwrap();
            st.store
                .as_ref()
                .and_then(|s| s.business_day_mode().ok())
                .unwrap_or(business_day::BusinessDayMode::UntilDayClose)
        };
        self.paint_choice_pair(
            cx,
            ids!(biz_day_until_close),
            ids!(biz_day_until_close_on),
            matches!(biz_day, business_day::BusinessDayMode::UntilDayClose),
        );
        self.paint_choice_pair(
            cx,
            ids!(biz_day_midnight),
            ids!(biz_day_midnight_on),
            matches!(biz_day, business_day::BusinessDayMode::CalendarMidnight),
        );
    }

    fn paint_history_retention_chrome(&mut self, cx: &mut Cx) {
        let (mode, hours) = {
            let st = app_state().lock().unwrap();
            let retention = st
                .store
                .as_ref()
                .and_then(|s| s.history_retention().ok())
                .unwrap_or(business_day::HistoryRetention::Off);
            (retention, retention.hours())
        };
        use business_day::HistoryRetention;
        self.paint_choice_pair(
            cx,
            ids!(history_off),
            ids!(history_off_on),
            matches!(mode, HistoryRetention::Off),
        );
        self.paint_choice_pair(
            cx,
            ids!(history_day_close),
            ids!(history_day_close_on),
            matches!(mode, HistoryRetention::OnDayClose),
        );
        self.paint_choice_pair(
            cx,
            ids!(history_after_hours),
            ids!(history_after_hours_on),
            matches!(mode, HistoryRetention::AfterHours(_)),
        );
        let hours_visible = matches!(mode, HistoryRetention::AfterHours(_));
        self.ui
            .widget(cx, ids!(history_hours_input))
            .set_visible(cx, hours_visible);
        self.ui
            .button(cx, ids!(history_hours_save))
            .set_visible(cx, hours_visible);
        if hours_visible {
            let cur = self.ui.text_input(cx, ids!(history_hours_input)).text();
            if cur.trim().is_empty() {
                self.ui
                    .text_input(cx, ids!(history_hours_input))
                    .set_text(cx, &hours.to_string());
            }
        }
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

    /// Owner-only local wipe — same categories as Windows uninstall / Delete
    /// books data, but only for the pharmacy that is open: its Owner PIN is
    /// asked, so other pharmacies on this install keep their books and backups.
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
            // Close the books before their files are deleted.
            retarget_auto_backups(None);
            let mut st = app_state().lock().unwrap();
            st.store = None;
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
        }
        let wiped = crate::uninstall_wipe::run_for_books(&base, &books, trading, schema, ui_prefs);
        if schema {
            // The pharmacy is closed either way: back to Server / Client, where
            // any other pharmacies on this install are still listed.
            self.ui.text_input(cx, ids!(wipe_owner_pin)).set_text(cx, "");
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
        self.ui.text_input(cx, ids!(wipe_owner_pin)).set_text(cx, "");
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

/// Where the current press on an open sheet began, cleared on release.
fn sheet_pressed_at() -> &'static Mutex<Option<SheetPress>> {
    static CELL: Mutex<Option<SheetPress>> = Mutex::new(None);
    &CELL
}
