impl App {
fn print_or_share_receipt(&mut self, cx: &mut Cx, text: &str) {
        // The printer gets each line's size, weight, and alignment marks.
        // A person (clipboard, share sheet, screen) gets the words only.
        let plain = print_share::strip_kot_style_marks(text);
        cx.copy_to_clipboard(&plain);
        let _ = print_share::copy_text(&plain);
        // Android: ACTION_SEND chooser, unless a network printer takes the
        // bill. Other platforms ignore this and open the file below.
        if !print_share::prints_here(print_share::PrintKind::Bill) {
            cx.share_text(&plain);
        }
        let app_files = cx.get_data_dir().map(PathBuf::from);
        let copies = app_state()
            .lock()
            .unwrap()
            .store
            .as_ref()
            .and_then(|s| s.bill_slip_format().ok())
            .map(|f| f.copies.clamp(1, 3))
            .unwrap_or(1);
        match print_share::print_route_copies(
            print_share::PrintKind::Bill,
            print_share::RouteKey::Bill,
            text,
            app_files.as_deref(),
            copies,
        ) {
            Ok(share) => {
                let mut st = app_state().lock().unwrap();
                st.last_receipt = plain;
                st.status = if share.opened {
                    format!("Receipt ready · {}", share.path.display())
                } else if cfg!(target_os = "android") {
                    format!("Share sheet opened · saved to {}", share.path.display())
                } else {
                    format!("Receipt copied · saved to {}", share.path.display())
                };
            }
            Err(e) => {
                let mut st = app_state().lock().unwrap();
                st.last_receipt = plain;
                st.status = format!("Receipt copied · file not saved ({e})");
            }
        }
        self.sync_chrome(cx);
    }

    /// Drop soft-keyboard + key focus (Android: tap dish/chip/outside, Back).
    fn dismiss_soft_keyboard(&mut self, cx: &mut Cx) {
        cx.set_key_focus(Area::Empty);
        // Latch dismissed — `hide_text_ime` clears that latch and let the next
        // focused draw re-open the IME without a tap (felt stuck / random).
        cx.text_ime_was_dismissed();
        if let Ok(mut flag) = ime_suppress_refocus().lock() {
            *flag = true;
        }
    }

    /// True when a seller text field (not a button) holds key focus / soft keyboard.
    fn text_field_has_focus(&mut self, cx: &mut Cx) -> bool {
        // Makepad never clears its IME area: after a field loses focus (or its
        // screen is gone) `get_ime_area_rect` still returns that field's last
        // rect. Count the IME only while the focused area is the field that
        // owns it (TextInput focuses and shows the IME with the same draw_bg
        // area) — Khaynjo's header kept "Locked" after a PIN unlock otherwise.
        let ime = cx.get_ime_area_rect();
        let focus = cx.key_focus();
        if ime.size.y > 0.0 && !focus.is_empty() && focus.rect(cx) == ime {
            return true;
        }
        let top_level = [
            ids!(printer_paper_l_input),
            ids!(printer_head_input),
            ids!(printer_paper_w_input),
            ids!(cart_total_input),
            ids!(customer_name_input),
            ids!(menu_name_input),
            ids!(menu_aliases_input),
            ids!(menu_price_input),
            ids!(menu_unit_input),
            ids!(menu_search_input),
            ids!(menu_list_search),
            ids!(tendered_input),
            ids!(tip_input),
            ids!(frequent_days_input),
            ids!(frequent_limit_input),
            ids!(amend_total_input),
            ids!(reason_input),
            ids!(approval_pin_input),
            ids!(credit_add_name),
            ids!(settle_amount_input),
            ids!(staff_name_input),
            ids!(staff_title_input),
            ids!(staff_pin_input),
            ids!(my_pin_input),
            ids!(lock_pin_input),
            ids!(lock_login_id),
            ids!(lock_login_password),
            // ClientPair — must count so Android Back dismisses IME first.
            ids!(client_host_input),
            ids!(client_code_input),
            ids!(client_name_input),
            ids!(server_name_input),
            ids!(server_remove_pin),
            ids!(venue_title_input),
            ids!(menu_tax_input),
            ids!(menu_category_input),
            ids!(menu_modifiers_input),
            ids!(inv_item_input),
            ids!(inv_qty_input),
            ids!(inv_note_input),
            ids!(org_name_input),
            ids!(branch_name_input),
            ids!(branch_code_input),
            ids!(branch_switch_input),

            ids!(country_code_input),

            ids!(business_tax_id_input),
            ids!(service_bps_input),
            ids!(onboard_venue_input),
            ids!(onboard_org_input),
            ids!(mix_cash_input),
            ids!(mix_upi_input),
            ids!(mix_card_input),
            ids!(mix_credit_input),
        ];
        for path in top_level {
            let field = self.ui.text_input(cx, path);
            let area = field.area();
            if !area.is_empty() && cx.has_key_focus(area) {
                return true;
            }
        }
        // Bill format item columns: four boxes per column row.
        for row in BILL_COL_ROWS {
            for input in [id!(col_header), id!(col_width), id!(col_start), id!(col_end)] {
                let area = self.ui.text_input(cx, &[row, input]).area();
                if !area.is_empty() && cx.has_key_focus(area) {
                    return true;
                }
            }
        }
        let (cart_n, amend_n) = {
            let st = app_state().lock().unwrap();
            (st.cart.lines.len(), st.amend_cart.lines.len())
        };
        for (list_path, n) in [
            (ids!(cart_list), cart_n),
            (ids!(amend_cart_list), amend_n),
        ] {
            let host = self.ui.widget(cx, list_path);
            let list = host.portal_list(cx, ids!(list));
            for i in 0..n {
                // Only rows that exist can hold focus: `item` built every
                // cart line on each call (sync_chrome runs this often).
                let Some((_, item)) = list.get_item(i) else {
                    continue;
                };
                for field_id in [ids!(unit_price), ids!(line_total), ids!(note)] {
                    let field = item.text_input(cx, field_id);
                    let area = field.area();
                    if !area.is_empty() && cx.has_key_focus(area) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Natural back: dismiss soft-keyboard when a text field is focused,
    /// else nested in-screen layers (Settings panel → hub), else pop screen
    /// history (mouse Back / left-edge swipe / Android back).
    fn navigate_back(&mut self, cx: &mut Cx) -> bool {
        if role_open_busy().load(std::sync::atomic::Ordering::SeqCst) {
            request_role_open_cancel();
            self.set_status(cx, app_t("cancelled"));
            self.paint_role_open_busy_chrome(cx);
            return true;
        }
        if client_pair_busy().load(std::sync::atomic::Ordering::SeqCst) {
            self.abandon_client_pair(cx);
            return true;
        }
        // Add dishes: Back first hides the keyboard (if search focused), then
        // closes the window — never both in one press.
        if app_state().lock().unwrap().menu_pick_open {
            if self.text_field_has_focus(cx) {
                self.dismiss_soft_keyboard(cx);
                return true;
            }
            self.close_menu_window(cx);
            return true;
        }
        // The UPI QR sheet covers the order: Back closes it, and only it.
        // Android Back also reaches the modal itself, which closes on the
        // same event; leaving the screen under an open sheet stranded it.
        if self.ui.modal(cx, ids!(upi_qr_modal)).is_open() {
            self.ui.modal(cx, ids!(upi_qr_modal)).close(cx);
            return true;
        }
        if self.ui.modal(cx, ids!(printers_modal)).is_open() {
            self.close_printers_modal(cx);
            return true;
        }
        if self.ui.modal(cx, ids!(lock_staff_modal)).is_open() {
            self.ui.modal(cx, ids!(lock_staff_modal)).close(cx);
            return true;
        }
        // Soft keyboard: on Android outside auth/setup, one Back dismisses
        // IME first and stops. On desktop (every screen), blur then continue
        // — a focused search/PIN/rate field must not swallow mouse Back,
        // Alt+←, or header ‹ (looked broken on Lock and everywhere else).
        // Auth/setup on Android also blur then continue so Back still leaves
        // Lock / ClientPair / DeviceSetup.
        if self.text_field_has_focus(cx) {
            self.dismiss_soft_keyboard(cx);
            let auth = matches!(
                app_state().lock().unwrap().screen,
                Screen::Lock
                    | Screen::Onboard
                    | Screen::ClientPair
                    | Screen::DeviceSetup
            );
            #[cfg(target_os = "android")]
            if !auth {
                return true;
            }
            let _ = auth;
        }
        // In-screen layers before screen history (native / mouse / Android back).
        // Suggest lists, Floor Columns floater, Menu dish/category pickers —
        // dismiss first (including Team station checklists that stay open on
        // an outside press).
        if self.dismiss_open_list_for_nav(cx) {
            self.sync_chrome(cx);
            return true;
        }
        {
            let mut st = app_state().lock().unwrap();
            if st.picking_server {
                st.picking_server = false;
                drop(st);
                self.sync_chrome(cx);
                return true;
            }
            // DeviceSetup nested accordion (Language open) closes before leaving.
            if st.screen == Screen::DeviceSetup
                && st
                    .device_setup_sections_open
                    .iter()
                    .any(|k| k == "language")
            {
                st.device_setup_sections_open.retain(|k| k != "language");
                drop(st);
                self.sync_chrome(cx);
                return true;
            }
            // Onboard nested: Bring my book → back to Start fresh choice.
            if st.screen == Screen::Onboard && st.onboard_step == 2 {
                st.onboard_step = 1;
                drop(st);
                self.sync_chrome(cx);
                return true;
            }
            // Settings nested section → hub (never jump straight to Day book).
            if st.screen == Screen::Settings && st.settings_panel.is_some() {
                drop(st);
                self.open_settings_panel(cx, None);
                return true;
            }
        }
        let dest = {
            let mut st = app_state().lock().unwrap();
            if let Some(prev) = st.nav_back.pop() {
                let current = st.screen;
                // Never put Onboard on Forward — once Server/Client
                // (DeviceSetup) is open, shop setup must not return via Forward.
                if current != Screen::Onboard {
                    st.nav_forward.push(current);
                    if st.nav_forward.len() > 32 {
                        st.nav_forward.remove(0);
                    }
                }
                Some(prev)
            } else {
                // Empty stack: setup screens have a fixed parent.
                // Peers with no history stay put (platform Back is a no-op).
                match st.screen {
                    Screen::Lock | Screen::ClientPair | Screen::Onboard => {
                        st.nav_forward.clear();
                        st.must_confirm_device_role = true;
                        st.pin_buffer.clear();
                        st.status = match st.screen {
                            Screen::Onboard => {
                                "Pick Server Mode or Client Mode — Back left shop setup".into()
                            }
                            Screen::ClientPair => {
                                "Pick Server Mode or Client Mode — Back left Client pairing".into()
                            }
                            _ => "Pick Server Mode or Client Mode — Back left unlock".into(),
                        };
                        Some(Screen::DeviceSetup)
                    }
                    _ => None,
                }
            }
        };
        if let Some(prev) = dest {
            clear_exit_back_arm();
            {
                let mut st = app_state().lock().unwrap();
                if prev == Screen::DeviceSetup {
                    st.must_confirm_device_role = true;
                    // Role picker is a fence: drop Forward (esp. Onboard) and
                    // any Onboard still under Back.
                    st.nav_forward.clear();
                    st.nav_back.retain(|s| *s != Screen::Onboard);
                }
                if st.screen == Screen::Team && prev != Screen::Team {
                    st.team_staff_id = None;
                }
                self.set_screen(&mut st, prev, false);
            }
            self.sync_chrome(cx);
            true
        } else {
            // Visit root (DeviceSetup / main peer with empty stack): Android-style
            // "Press back again to exit" on every native OS.
            match note_exit_back_press(cx) {
                Ok(true) => {
                    self.show_snack(cx, SnackKind::Info, app_t("press_back_again_exit"));
                    true
                }
                Ok(false) => false, // Android: unhandled → moveTaskToBack
                Err(()) => true,    // desktop: quit requested
            }
        }
    }

    /// Mouse Forward / right-edge swipe / Alt+Right — redo a screen we backed out of.
    fn navigate_forward(&mut self, cx: &mut Cx) -> bool {
        let dest = {
            let mut st = app_state().lock().unwrap();
            // Skip Onboard — shop setup is never restored by Forward after
            // Server/Client mode.
            loop {
                let Some(next) = st.nav_forward.pop() else {
                    break None;
                };
                if next == Screen::Onboard {
                    continue;
                }
                let current = st.screen;
                st.nav_back.push(current);
                if st.nav_back.len() > 32 {
                    st.nav_back.remove(0);
                }
                break Some(next);
            }
        };
        if let Some(next) = dest {
            {
                let mut st = app_state().lock().unwrap();
                self.set_screen(&mut st, next, false);
            }
            self.sync_chrome(cx);
            true
        } else {
            false
        }
    }

    fn window_inner_size(&self, cx: &Cx) -> DVec2 {
        let size = self.ui.window(cx, ids!(main_window)).get_inner_size(cx);
        dvec2(
            if size.x > 1.0 { size.x } else { 1024.0 },
            if size.y > 1.0 { size.y } else { 768.0 },
        )
    }

    /// Desktop only: stash last size/position and apply it before CreateWindow.
    fn restore_window_geom(&self, cx: &mut Cx) {
        if cfg!(target_os = "android") {
            return;
        }
        if let Some(size) = smoke_window_override() {
            let prefs = store::WindowGeomPrefs {
                width: size.x,
                height: size.y,
                x: 0.0,
                y: 0.0,
            };
            *pending_window_geom().lock().unwrap() = Some(prefs);
            self.ui.window(cx, ids!(main_window)).configure_window(
                cx,
                size,
                dvec2(0.0, 0.0),
                false,
                store::APP_LABEL.to_string(),
            );
            return;
        }
        let Some(prefs) = store::load_window_geom() else {
            *pending_window_geom().lock().unwrap() = None;
            return;
        };
        let min = store::MIN_DESKTOP_WINDOW_CSS;
        let prefs = store::WindowGeomPrefs {
            width: prefs.width.max(min),
            height: prefs.height.max(min),
            x: prefs.x,
            y: prefs.y,
        };
        *pending_window_geom().lock().unwrap() = Some(prefs);
        self.ui.window(cx, ids!(main_window)).configure_window(
            cx,
            dvec2(prefs.width, prefs.height),
            dvec2(prefs.x, prefs.y),
            false,
            store::APP_LABEL.to_string(),
        );
    }

    /// After the OS window exists, force the saved size if create used the DSL default.
    /// Returns true when a restore resize was requested (skip persisting that frame).
    fn apply_pending_window_geom_after_create(&self, cx: &mut Cx) -> bool {
        if cfg!(target_os = "android") {
            return false;
        }
        let Some(prefs) = pending_window_geom().lock().unwrap().take() else {
            return false;
        };
        let win = self.ui.window(cx, ids!(main_window));
        let size = win.get_inner_size(cx);
        let pos = win.get_position(cx);
        let size_mismatch =
            (size.x - prefs.width).abs() > 1.0 || (size.y - prefs.height).abs() > 1.0;
        let pos_mismatch = (pos.x - prefs.x).abs() > 1.0 || (pos.y - prefs.y).abs() > 1.0;
        if size_mismatch {
            win.resize(cx, dvec2(prefs.width, prefs.height));
        }
        if pos_mismatch {
            win.reposition(cx, dvec2(prefs.x, prefs.y));
        }
        size_mismatch || pos_mismatch
    }

    /// Desktop (Windows / Linux / macOS): never allow inner size below the layout floor.
    fn enforce_min_desktop_window_size(&self, cx: &mut Cx) {
        if cfg!(target_os = "android") || smoke_window_override().is_some() {
            return;
        }
        let win = self.ui.window(cx, ids!(main_window));
        let size = win.get_inner_size(cx);
        let min = store::MIN_DESKTOP_WINDOW_CSS;
        let w = size.x.max(min);
        let h = size.y.max(min);
        if (w - size.x).abs() > 0.5 || (h - size.y).abs() > 0.5 {
            win.resize(cx, dvec2(w, h));
        }
    }

    fn persist_window_geom(&self, cx: &Cx) {
        if cfg!(target_os = "android") {
            return;
        }
        // Don't clobber a good saved size with the pre-restore create size.
        if pending_window_geom().lock().unwrap().is_some() {
            return;
        }
        let win = self.ui.window(cx, ids!(main_window));
        // Never persist maximized/fullscreen geometry. A large floating
        // window is a real size and must be kept.
        if win.is_fullscreen(cx) {
            return;
        }
        let size = win.get_inner_size(cx);
        let pos = win.get_position(cx);
        let min = store::MIN_DESKTOP_WINDOW_CSS;
        store::save_window_geom(store::WindowGeomPrefs {
            width: size.x.max(min),
            height: size.y.max(min),
            x: pos.x,
            y: pos.y,
        });
    }

    fn window_inner_width(&self, cx: &Cx) -> f64 {
        self.window_inner_size(cx).x
    }

    /// Caption-bar WxH (left of the Kumkaj title). Controlled by
    /// `KUMKAJ_SHOW_SIZE_BADGE` in this crate's `env/development.env` (not Cargo profile —
    /// Android dev builds use `--release` but still load development.env).
    fn sync_dev_size(&mut self, cx: &mut Cx) {
        let show = store::SHOW_SIZE_BADGE;
        self.ui.view(cx, ids!(dev_size_badge)).set_visible(cx, show);
        if !show {
            return;
        }
        let size = self.window_inner_size(cx);
        // Compact: fits the caption row next to the title without clipping.
        let text = format!("{:.0}×{:.0}", size.x, size.y);
        self.ui.label(cx, ids!(dev_size_label)).set_text(cx, &text);
    }

    fn edge_swipe_nav(
        &mut self,
        cx: &mut Cx,
        start: DVec2,
        end: DVec2,
        edge: SwipeNav,
    ) -> bool {
        let dx = end.x - start.x;
        let dy = (end.y - start.y).abs();
        match edge {
            SwipeNav::Back if dx > 56.0 && dx > dy * 1.25 => self.navigate_back(cx),
            SwipeNav::Forward if dx < -56.0 && (-dx) > dy * 1.25 => self.navigate_forward(cx),
            _ => false,
        }
    }

    /// Drag the rail divider; clamp so rail ≥ [`RAIL_WIDTH_MIN`] and main ≥ [`MAIN_CONTENT_MIN`].
    fn pointer_rail_resize(&mut self, cx: &mut Cx, event: &Event) -> bool {
        const DIVIDER_W: f64 = 6.0;
        let unlocked_rail = {
            let st = app_state().lock().unwrap();
            let unlocked = !matches!(
                st.screen,
                Screen::Lock | Screen::DeviceSetup | Screen::Onboard | Screen::ClientPair
            );
            let wide = self.window_inner_width(cx) >= store::TABLET_SHELL_BREAKPOINT_CSS;
            unlocked && wide && !st.rail_collapsed && rail_width_anim().lock().unwrap().is_none()
        };
        match event {
            Event::MouseDown(e) if e.button.is_primary() && unlocked_rail => {
                // Cancel any leftover tween so drag owns the width.
                *rail_width_anim().lock().unwrap() = None;
                let rail_w = app_state().lock().unwrap().rail_width;
                let x = e.abs.x;
                if x >= rail_w - 2.0 && x <= rail_w + DIVIDER_W + 8.0 {
                    *rail_resize_drag().lock().unwrap() = Some(x - rail_w);
                    *mouse_swipe_origin().lock().unwrap() = None;
                    cx.set_cursor(MouseCursor::ColResize);
                    true
                } else {
                    false
                }
            }
            Event::MouseMove(e) if rail_resize_drag().lock().unwrap().is_some() => {
                let grab = rail_resize_drag().lock().unwrap().unwrap_or(0.0);
                let window_w = self.window_inner_width(cx);
                let max_rail = (window_w - MAIN_CONTENT_MIN - DIVIDER_W).max(RAIL_WIDTH_MIN);
                let new_w = (e.abs.x - grab).clamp(RAIL_WIDTH_MIN, max_rail);
                {
                    app_state().lock().unwrap().rail_width = new_w;
                }
                cx.set_cursor(MouseCursor::ColResize);
                self.apply_shell_layout(cx, true);
                true
            }
            Event::MouseMove(e) if unlocked_rail => {
                // Hover affordance even when SolidView HoverIn was wiped by
                // window-edge leave or a peer SetCursor.
                let rail_w = app_state().lock().unwrap().rail_width;
                let x = e.abs.x;
                if x >= rail_w - 2.0 && x <= rail_w + DIVIDER_W + 8.0 {
                    cx.set_cursor(MouseCursor::ColResize);
                }
                false
            }
            Event::MouseUp(e) if e.button.is_primary() => {
                if rail_resize_drag().lock().unwrap().take().is_some() {
                    self.apply_shell_layout(cx, true);
                    true
                } else {
                    false
                }
            }
            // A finger is wider than the 6px divider, and a touch screen
            // never sends MouseDown for it.
            Event::TouchUpdate(e) => {
                let mut handled = false;
                for t in &e.touches {
                    match t.state {
                        TouchState::Start if unlocked_rail => {
                            *rail_width_anim().lock().unwrap() = None;
                            let rail_w = app_state().lock().unwrap().rail_width;
                            let x = t.abs.x;
                            if x >= rail_w - 12.0 && x <= rail_w + DIVIDER_W + 22.0 {
                                *rail_resize_drag().lock().unwrap() = Some(x - rail_w);
                                *mouse_swipe_origin().lock().unwrap() = None;
                                handled = true;
                            }
                        }
                        TouchState::Move if rail_resize_drag().lock().unwrap().is_some() => {
                            let grab = rail_resize_drag().lock().unwrap().unwrap_or(0.0);
                            let window_w = self.window_inner_width(cx);
                            let max_rail =
                                (window_w - MAIN_CONTENT_MIN - DIVIDER_W).max(RAIL_WIDTH_MIN);
                            let new_w = (t.abs.x - grab).clamp(RAIL_WIDTH_MIN, max_rail);
                            app_state().lock().unwrap().rail_width = new_w;
                            self.apply_shell_layout(cx, true);
                            handled = true;
                        }
                        TouchState::Stop => {
                            if rail_resize_drag().lock().unwrap().take().is_some() {
                                self.apply_shell_layout(cx, true);
                                handled = true;
                            }
                        }
                        _ => {}
                    }
                }
                handled
            }
            _ => false,
        }
    }

    /// Books home accordion bodies + header chevrons from `books_sections_open`.
    /// Skips visibility/height while a section is mid-animation.
    /// No-Sales sessions never see money sections (same as today bar).
    fn sync_books_sections(&mut self, cx: &mut Cx) {
        let (open, lang, may_see) = {
            let st = app_state().lock().unwrap();
            (
                st.books_sections_open.clone(),
                st.locale.language.clone(),
                session_may_see_today(st.session.as_ref()),
            )
        };
        let is_open = |key: &str| open.iter().any(|k| k == key);
        let s = |k: &str| locale::t(&lang, k);
        let animating = accordion_anims().lock().unwrap();
        let sections: &[(&str, &[LiveId], &[LiveId], &str)] = &[
            (
                "today",
                ids!(books_sec_today_hdr),
                ids!(books_sec_today_body),
                "caption_today",
            ),
            (
                "bills",
                ids!(books_sec_bills_hdr),
                ids!(books_sec_bills_body),
                "caption_bills",
            ),
            (
                "payments",
                ids!(books_sec_payments_hdr),
                ids!(books_sec_payments_body),
                "caption_payments_today",
            ),
            (
                "outstanding",
                ids!(books_sec_outstanding_hdr),
                ids!(books_sec_outstanding_body),
                "caption_outstanding",
            ),
            (
                "bank",
                ids!(books_sec_bank_hdr),
                ids!(books_sec_bank_body),
                "caption_bank",
            ),
        ];
        for (key, hdr, body, caption_key) in sections {
            self.ui.button(cx, hdr).set_visible(cx, may_see);
            if !may_see {
                self.ui.view(cx, body).set_visible(cx, false);
                continue;
            }
            let open = is_open(key);
            let mark = if open {
                ACCORDION_MARK_OPEN
            } else {
                ACCORDION_MARK_CLOSED
            };
            self.ui
                .button(cx, hdr)
                .set_text(cx, &format!("{mark}  {}", s(caption_key)));
            if animating.contains_key(*key) {
                continue;
            }
            self.ui.view(cx, body).set_visible(cx, open);
            if let Some(mut v) = self.ui.view(cx, body).borrow_mut() {
                v.walk.height = Size::fit();
            }
        }
    }

    /// LiveId path for any animated accordion body (books / floor / order / setup).
    fn section_body_id(key: &str) -> Option<&'static [LiveId]> {
        match key {
            "today" => Some(ids!(books_sec_today_body)),
            "bills" => Some(ids!(books_sec_bills_body)),
            "payments" => Some(ids!(books_sec_payments_body)),
            "outstanding" => Some(ids!(books_sec_outstanding_body)),
            "bank" => Some(ids!(books_sec_bank_body)),
            "language" => Some(ids!(setup_lang_body)),
            "role" => Some(ids!(setup_role_body)),
            _ => None,
        }
    }

    fn set_section_body_height(&mut self, cx: &mut Cx, body: &[LiveId], height: Option<f64>) {
        if let Some(mut v) = self.ui.view(cx, body).borrow_mut() {
            v.walk.height = match height {
                Some(h) => Size::Fixed(h.max(0.0)),
                None => Size::fit(),
            };
        }
        self.ui.view(cx, body).redraw(cx);
    }

    /// Start a height tween for one accordion body (`will_open` after state flip).
    fn start_section_height_anim(&mut self, cx: &mut Cx, key: &str, will_open: bool) {
        let Some(body) = Self::section_body_id(key) else {
            return;
        };
        let measured = self.ui.view(cx, body).area().rect(cx).size.y;
        let content_h = if measured > 1.0 {
            measured
        } else {
            accordion_estimate_h(key)
        };
        let (from, to) = if will_open { (0.0, 1.0) } else { (1.0, 0.0) };
        if will_open {
            self.ui.view(cx, body).set_visible(cx, true);
            self.set_section_body_height(cx, body, Some(0.0));
        } else {
            self.set_section_body_height(cx, body, Some(content_h));
        }
        accordion_anims().lock().unwrap().insert(
            key.to_string(),
            AccordionAnim {
                from,
                to,
                content_h,
                started: std::time::Instant::now(),
            },
        );
        schedule_ui_tween_frame(cx);
        self.tick_ui_state_anims(cx);
    }

    /// Drive accordion height + rail width tweens; call from `Event::NextFrame`.
    fn tick_ui_state_anims(&mut self, cx: &mut Cx) {
        let now = std::time::Instant::now();
        let mut done_keys = Vec::new();
        let mut any_live = false;
        {
            let mut anims = accordion_anims().lock().unwrap();
            for (key, anim) in anims.iter_mut() {
                let Some(body) = Self::section_body_id(key) else {
                    done_keys.push(key.clone());
                    continue;
                };
                let (progress, done) = accordion_anim_progress(anim, now);
                let h = anim.content_h * progress;
                self.ui.view(cx, body).set_visible(cx, true);
                self.set_section_body_height(cx, body, Some(h));
                if done {
                    done_keys.push(key.clone());
                } else {
                    any_live = true;
                }
            }
            for key in &done_keys {
                let Some(anim) = anims.remove(key) else {
                    continue;
                };
                let Some(body) = Self::section_body_id(key) else {
                    continue;
                };
                if anim.to <= 0.0 {
                    self.ui.view(cx, body).set_visible(cx, false);
                    self.set_section_body_height(cx, body, None);
                } else {
                    self.ui.view(cx, body).set_visible(cx, true);
                    self.set_section_body_height(cx, body, None);
                }
            }
            any_live = any_live || !anims.is_empty();
        }
        if self.tick_rail_width_anim(cx, now) {
            any_live = true;
        }
        if list_height_anims_live() {
            any_live = true;
        }
        if any_live {
            schedule_ui_tween_frame(cx);
        } else {
            *accordion_frame().lock().unwrap() = None;
        }
        self.ui.redraw(cx);
    }

    /// Returns true while a rail width tween is still running.
    fn tick_rail_width_anim(&mut self, cx: &mut Cx, now: std::time::Instant) -> bool {
        let (done, to) = {
            let slot = rail_width_anim().lock().unwrap();
            let Some(anim) = slot.as_ref() else {
                return false;
            };
            let t = now.duration_since(anim.started).as_secs_f64() * 1000.0 / ACCORDION_ANIM_MS;
            (t >= 1.0, anim.to)
        };
        if done {
            *rail_width_anim().lock().unwrap() = None;
            if to > 0.0 {
                app_state().lock().unwrap().rail_width = to;
            }
        }
        let unlocked = {
            let st = app_state().lock().unwrap();
            !matches!(
                st.screen,
                Screen::Lock | Screen::DeviceSetup | Screen::Onboard | Screen::ClientPair
            )
        };
        self.apply_shell_layout(cx, unlocked);
        !done
    }

    fn start_rail_width_anim(&mut self, cx: &mut Cx, from: f64, to: f64) {
        *rail_width_anim().lock().unwrap() = Some(RailWidthAnim {
            from,
            to,
            started: std::time::Instant::now(),
        });
        schedule_ui_tween_frame(cx);
        self.tick_ui_state_anims(cx);
    }

    /// Top (screen) eye — persisted per signed-in user; applies on every screen.
    fn toggle_amounts_screen(&mut self, cx: &mut Cx) {
        {
            let mut st = app_state().lock().unwrap();
            st.amounts_screen_hidden = !st.amounts_screen_hidden;
            if let (Some(store), Some(user)) =
                (st.store.as_ref(), st.session.as_ref().map(lan_key))
            {
                let _ = store.set_amounts_screen_hidden(&user, st.amounts_screen_hidden);
            }
        }
        self.sync_chrome(cx);
    }

    /// Per-figure eye for one amount key (persisted per user):
    /// - Screen **hidden** → add / remove the key in `amount_keys_peek` (still visible).
    /// - Screen **visible** → add / remove the key in `amount_keys_hidden`.
    fn toggle_amount_key(&mut self, cx: &mut Cx, key: &str) {
        toggle_amount_key_prefs(key);
        self.sync_chrome(cx);
    }

    /// Canonical paint path for a discrete money figure + its eye control.
    /// Uses [`amount_key_visible`] + [`display_money`] — pass **only** the money
    /// string; keep the label widget separate and always visible.
    fn paint_amount_value(
        &mut self,
        cx: &mut Cx,
        value_id: &[LiveId],
        eye_id: &[LiveId],
        key: &str,
        text: &str,
    ) {
        let (screen_hidden, keys_hidden, keys_peek) = {
            let st = app_state().lock().unwrap();
            (
                st.amounts_screen_hidden,
                st.amount_keys_hidden.clone(),
                st.amount_keys_peek.clone(),
            )
        };
        let visible = amount_key_visible(screen_hidden, &keys_hidden, &keys_peek, key);
        self.ui
            .widget(cx, value_id)
            .set_text(cx, &plain_display_text(&display_money(text, visible)));
        self.ui.button(cx, eye_id).set_text(cx, eye_glyph(visible));
    }

    fn toggle_books_section(&mut self, cx: &mut Cx, key: &str) {
        if Self::section_body_id(key).is_none() {
            return;
        }
        let will_open = {
            let mut st = app_state().lock().unwrap();
            let open = if let Some(i) = st.books_sections_open.iter().position(|k| k == key) {
                st.books_sections_open.remove(i);
                false
            } else {
                st.books_sections_open.push(key.to_string());
                true
            };
            if let Some(store) = st.store.as_ref() {
                let _ = store.set_books_sections_csv(&books_sections_csv(&st.books_sections_open));
            }
            open
        };
        self.start_section_height_anim(cx, key, will_open);
        self.sync_books_sections(cx);
    }

    fn sync_device_setup_sections(&mut self, cx: &mut Cx) {
        let open = app_state()
            .lock()
            .unwrap()
            .device_setup_sections_open
            .clone();
        let is_open = |key: &str| open.iter().any(|k| k == key);
        let lang = app_state().lock().unwrap().locale.language.clone();
        let s = |k: &str| locale::t(&lang, k);
        let animating = accordion_anims().lock().unwrap();
        let sections: &[(&str, &[LiveId], &[LiveId], &str)] = &[
            (
                "language",
                ids!(setup_lang_hdr),
                ids!(setup_lang_body),
                "language",
            ),
            (
                "role",
                ids!(setup_role_hdr),
                ids!(setup_role_body),
                "this_device",
            ),
        ];
        for (key, hdr, body, caption_key) in sections {
            let open = is_open(key);
            let mark = if open {
                ACCORDION_MARK_OPEN
            } else {
                ACCORDION_MARK_CLOSED
            };
            let caption = s(caption_key).to_uppercase();
            self.ui
                .button(cx, hdr)
                .set_text(cx, &format!("{mark}  {caption}"));
            if animating.contains_key(*key) {
                continue;
            }
            self.ui.view(cx, body).set_visible(cx, open);
            if let Some(mut v) = self.ui.view(cx, body).borrow_mut() {
                v.walk.height = Size::fit();
            }
        }
    }

    fn toggle_device_setup_section(&mut self, cx: &mut Cx, key: &str) {
        let will_open = {
            let mut st = app_state().lock().unwrap();
            if let Some(i) = st.device_setup_sections_open.iter().position(|k| k == key) {
                st.device_setup_sections_open.remove(i);
                false
            } else {
                st.device_setup_sections_open.push(key.to_string());
                true
            }
        };
        self.start_section_height_anim(cx, key, will_open);
        self.sync_device_setup_sections(cx);
        // Language accordion is a nested setup layer — show/hide header ‹.
        self.paint_header_back_chrome(cx);
    }

    /// Docs / debug / LOCAL badges stay out of the day-to-day work surface.
    /// Useful tips use InfoHelp ℹ (books_help, settings_lan_help, …).
    fn hide_docs_and_debug_chrome(&mut self, cx: &mut Cx) {
        let help_ids: &[&[LiveId]] = &[
            ids!(h_other_devices_help),
            ids!(h_other_devices_help_heading),
            // h_duress_help is InfoHelp ℹ — Owner must see it on Team (vision §17).
            ids!(h_optional_login_help),
            ids!(h_feature_access_help),
            ids!(h_rights_help),
            ids!(crm_help),
            ids!(removed_help),
            ids!(h_units_help),
            ids!(h_units_picker_help),
            ids!(h_language_setup_hint),
            ids!(h_currency_use_help),
            ids!(h_country_pack_help),
            ids!(h_brand_shown_help),
            ids!(h_printers_help),
            ids!(h_printers_routes_help),
            ids!(h_restore_help),
            ids!(categories_help),
            ids!(order_help),
            ids!(upi_qr_help),
            ids!(h_mix_type_hint_tabiyat),
            ids!(cart_round_hint),
            ids!(amend_round_hint),
            ids!(approval_hint),
            ids!(frequent_config_help),
            ids!(db_path_label),
            ids!(h_product_only_tabiyat),
            ids!(device_use_question),
            ids!(h_fresh_book_tabiyat),
            ids!(h_later_country_pack),
        ];
        for id in help_ids {
            self.ui.widget(cx, id).set_visible(cx, false);
        }
        for id in [
            ids!(h_local_badge),
            ids!(h_local_badge_2),
            ids!(h_local_badge_3),
        ] {
            self.ui.label(cx, id).set_visible(cx, false);
        }
    }

    /// Settings → Sidebar: pill toggles + Enable/Disable All.
    fn handle_sidebar_nav_list_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        // The list lives on the Settings hub (was its own Sidebar screen).
        {
            let st = app_state().lock().unwrap();
            if st.screen != Screen::Settings || st.settings_panel.is_some() {
                return;
            }
        }
        if self.ui.button(cx, ids!(sidebar_enable_all)).clicked(actions) {
            self.set_all_sidebar_visibility(cx, true);
            return;
        }
        if self.ui.button(cx, ids!(sidebar_disable_all)).clicked(actions) {
            self.set_all_sidebar_visibility(cx, false);
            return;
        }
        let widget = self.ui.widget(cx, ids!(sidebar_nav_list));
        // A drag-reorder release over a toggle must not also flip visibility.
        let suppress = widget
            .as_sidebar_nav_list()
            .borrow()
            .map(|w| w.suppress_face_click)
            .unwrap_or(false);
        if suppress {
            if let Some(mut w) = widget.as_sidebar_nav_list().borrow_mut() {
                w.suppress_face_click = false;
            }
            return;
        }
        let list = widget.portal_list(cx, ids!(list));
        let order_len = app_state().lock().unwrap().nav_order.len();
        let mut changed_vis = false;
        let mut changed_order = false;
        for (item_id, item) in list.items_with_actions(actions) {
            if item_id >= order_len {
                continue;
            }
            let up = item.button(cx, ids!(move_up)).clicked(actions);
            let down = item.button(cx, ids!(move_down)).clicked(actions);
            if up || down {
                let mut st = app_state().lock().unwrap();
                let target = if up {
                    item_id.checked_sub(1)
                } else if item_id + 1 < st.nav_order.len() {
                    Some(item_id + 1)
                } else {
                    None
                };
                if let Some(target) = target {
                    st.nav_order.swap(item_id, target);
                    let done = st.t("sidebar_order_saved");
                    let _ = st.save_nav_layout(done);
                    changed_order = true;
                }
                break;
            }
            if item.button(cx, ids!(face)).clicked(actions) {
                // A row opens its screen, rights checked like the rail (owner,
                // 2026-11-14); the switch and ↑↓ keep their own hits on top.
                let tab = app_state().lock().unwrap().nav_order[item_id];
                self.open_nav_tab(cx, tab);
                return;
            }
            if !item.button(cx, ids!(toggle_hit)).clicked(actions) {
                continue;
            }
            let mut st = app_state().lock().unwrap();
            let tab = st.nav_order[item_id];
            if nav_tab_always_visible(tab) {
                continue;
            }
            if let Some(i) = st.nav_hidden.iter().position(|t| *t == tab) {
                st.nav_hidden.remove(i);
            } else {
                st.nav_hidden.push(tab);
            }
            let done = st.t("sidebar_visibility_saved");
            let _ = st.save_nav_layout(done);
            changed_vis = true;
            break;
        }
        if changed_order {
            let msg = app_state().lock().unwrap().t("sidebar_order_saved");
            self.set_status(cx, msg);
            self.sync_chrome(cx);
        } else if changed_vis {
            let msg = app_state().lock().unwrap().t("sidebar_visibility_saved");
            self.set_status(cx, msg);
            self.sync_chrome(cx);
        }
    }

    /// Show or hide every chrome peer that is allowed to toggle
    /// (Settings and Lock stay on the bar).
    fn set_all_sidebar_visibility(&mut self, cx: &mut Cx, enable: bool) {
        {
            let mut st = app_state().lock().unwrap();
            st.nav_hidden = if enable {
                Vec::new()
            } else {
                NAV_TABS
                    .iter()
                    .copied()
                    .filter(|t| !nav_tab_always_visible(*t))
                    .collect()
            };
            let done = st.t("sidebar_visibility_saved");
            let _ = st.save_nav_layout(done);
        }
        let msg = app_state().lock().unwrap().t("sidebar_visibility_saved");
        self.set_status(cx, msg);
        self.sync_chrome(cx);
    }

    fn virtual_printer_slot_at(&mut self, cx: &mut Cx, abs: DVec2) -> Option<usize> {
        let n = {
            let st = app_state().lock().unwrap();
            st.printer_draft.virtual_printers.len()
        };
        if n == 0 {
            return None;
        }
        let list = self
            .ui
            .widget(cx, ids!(route_assigned_list))
            .portal_list(cx, ids!(list));
        for i in 0..n {
            let item = list.item(cx, i, id!(Line));
            let rect = item.view(cx, ids!(row)).area().rect(cx);
            if rect.size.x > 0.0 && rect.size.y > 0.0 && rect.contains(abs) {
                return Some(i);
            }
        }
        None
    }

    /// Settings → Printers: tap a virtual-printer row to edit it. The rows
    /// are display text, so the tap is read from the pointer: a press and a
    /// release on the same row, less than a tap's travel apart (mouse or
    /// finger). A scroll that ends over a row is not a tap.
    fn pointer_route_printer_drag(&mut self, cx: &mut Cx, event: &Event) -> bool {
        let (abs, is_release) = match event {
            Event::MouseDown(e) if e.button.is_primary() => (e.abs, false),
            Event::MouseUp(e) if e.button.is_primary() => (e.abs, true),
            Event::TouchUpdate(e) => {
                let mut hit = None;
                for t in &e.touches {
                    match t.state {
                        TouchState::Start => hit = Some((t.abs, false)),
                        TouchState::Stop => hit = Some((t.abs, true)),
                        _ => {}
                    }
                }
                match hit {
                    Some(h) => h,
                    None => return false,
                }
            }
            _ => return false,
        };
        let on_panel = app_state().lock().unwrap().screen == Screen::Settings
            && self.ui.view(cx, ids!(settings_panel_printers)).visible();
        if !on_panel {
            *vp_row_press().lock().unwrap() = None;
            return false;
        }
        let at = self.virtual_printer_slot_at(cx, abs);
        if !is_release {
            *vp_row_press().lock().unwrap() = at.map(|slot| (abs, slot));
            return false;
        }
        let pressed = vp_row_press().lock().unwrap().take();
        let slot = match (pressed, at) {
            (Some((from, s0)), Some(s1)) if s0 == s1 && (abs - from).length() < 24.0 => s1,
            _ => return false,
        };
        let msg = {
            let mut st = app_state().lock().unwrap();
            let loaded = st.printer_draft.virtual_printers.get(slot).map(|v| {
                (v.id.clone(), v.name.clone(), v.printer_id.clone(), v.values())
            });
            let Some((id, name, pid, vals)) = loaded else {
                return false;
            };
            st.virtual_printer_sel = Some(id);
            st.printer_selected_id = Some(pid);
            st.printer_vp_landscape = vals.landscape;
            st.printer_vp_em = vals.em;
            st.printer_vp_line = vals.line;
            st.printer_vp_side = vals.side;
            st.printer_vp_delivery = vals.delivery;
            st.printer_vp_paper_width_mm = vals.paper_width_mm;
            st.t("virtual_printer_selected").replace("{name}", &name)
        };
        self.set_status(cx, msg);
        self.paint_printers_panel(cx);
        true
    }

}

/// Where a press on a virtual-printer row began (position, row), cleared on
/// release.
fn vp_row_press() -> &'static Mutex<Option<(DVec2, usize)>> {
    static CELL: Mutex<Option<(DVec2, usize)>> = Mutex::new(None);
    &CELL
}
