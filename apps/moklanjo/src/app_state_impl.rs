impl AppState {
    /// The printer a job's preview is drawn on (`label`: the AWB label, else
    /// the receipt): the one picked in its dropdown while it is still saved,
    /// else that job's first printer, else the first saved printer
    /// (docs/PRINTER.md § Paper and preview). Picking it changes the
    /// preview only.
    fn preview_printer(&self, label: bool) -> Option<&print_share::NamedPrinter> {
        let draft = &self.printer_draft;
        let picked = if label {
            &self.label_preview_printer
        } else {
            &self.receipt_preview_printer
        };
        if let Some(p) = picked.as_deref().and_then(|id| draft.printer_by_id(id)) {
            return Some(p);
        }
        let key = if label {
            print_share::RouteKey::Label
        } else {
            print_share::RouteKey::Receipt
        };
        draft
            .route_for(key)
            .iter()
            .find_map(|id| draft.printer_by_id(id))
            .or_else(|| draft.printers.first())
    }

    /// What a job's preview draws on: the active printer's paper and how the
    /// job is sent (its format: OS document or ESC/POS). With no printer
    /// saved: an 80 mm roll. A printer whose paper is not known yet is asked
    /// (its driver answers on its own thread; the answer fills it and
    /// redraws).
    fn preview_paper(&self, label: bool) -> PreviewPaper {
        let key = if label {
            print_share::RouteKey::Label
        } else {
            print_share::RouteKey::Receipt
        };
        let os_document = self.printer_draft.format_for(key).document;
        let roll = os_paper::PaperMm {
            width_mm: print_share::DEFAULT_PAPER_WIDTH_MM,
            length_mm: 0.0,
        };
        let Some(p) = self.preview_printer(label) else {
            return PreviewPaper { virtual_paper: roll, os_document, own: None };
        };
        // The printer's own page (an OS document prints on it): what its
        // driver last reported. It is asked again here, off the screen; a
        // new answer replaces the reported paper and redraws (`main_impl`).
        if p.has_driver() {
            let _ = os_paper::papers_for(&p.target);
        }
        let own = if os_document { p.reported_paper() } else { None };
        // No virtual paper set yet: the printer's own page is all paper.
        let virtual_paper = p
            .virtual_paper()
            .or_else(|| own.as_ref().map(os_paper::Paper::as_virtual))
            .unwrap_or(roll);
        PreviewPaper { virtual_paper, os_document, own }
    }

    fn boot() -> Self {
        let mut state = Self {
            store: None,
            products: Vec::new(),
            cart: Cart::default(),
            amend_cart: Cart::default(),
            amend_pay: PayMethod::Cash,
            bill_later_extra_kind: "oda".into(),
            sale_revisions: Vec::new(),
            selected_customer_id: None,
            customers: Vec::new(),
            recent_sales: Vec::new(),
            staff: Vec::new(),
            session: None,
            lock_as_owner: true,
            lock_staff_id: None,
            hire_staff_role: StaffRole::Cashier,
            hire_features: StaffFeatures::for_role(StaffRole::Cashier),
            draft_staff_role: StaffRole::Cashier,
            draft_features: StaffFeatures::for_role(StaffRole::Cashier),
            team_staff_id: None,
            team_select_pending: false,
            device_role: DeviceRole::Unset,
            must_confirm_device_role: true,
            language_follow_platform: true,
            picking_server: false,
            local_servers: Vec::new(),
            wipe_sel_trading: false,
            wipe_sel_schema: false,
            wipe_sel_ui: false,
            found_servers: Vec::new(),
            lan_devices: Vec::new(),
            data_base: None,
            printer_draft: print_share::DevicePrinters::default(),
            printer_route_key: "receipt".into(),
            receipt_preview_printer: None,
            label_preview_printer: None,
            printer_paper_open: None,
            owner_setup_complete: false,
            awaiting_app_template: false,
            app_template_selected_id: None,
            onboarding_complete: false,
            client_paired: false,
            extra_tills_allowed: false,
            onboard_step: 1,
            entity_template_id: "moklanjo_agency".into(),
            pending_entity_template_apply: None,
            money_lane: MoneyLane::Declared,
            buy_on_account: false,
            buy_party_kind: "Supplier".into(),
            day_close_text: String::new(),
            ops_panel_text: String::new(),
            branches_text: String::new(),
            screen: Screen::DeviceSetup,
            status: String::new(),
            last_receipt: "No sale yet".into(),
            undo_sale_id: None,
            undo_snack_text: String::new(),
            undo_timer: Timer::empty(),
            format_save_timer: Timer::empty(),
            format_save_job: false,
            snack_text: String::new(),
            snack_kind: SnackKind::Info,
            snack_timer: Timer::empty(),
            live_timer: Timer::empty(),
            pin_buffer: String::new(),
            pin_visible: false,
            selected_sale_id: None,
            selected_expense_id: None,
            attach_pick: None,
            pending_ops_pod: None,
            locale: LocaleSettings::default(),
            fiscal: FiscalSettings::default(),
            country_browse: String::new(),
            venue_title: String::new(),
            venue_icon_key: None,
            nav_order: default_nav_order("en"),
            nav_hidden: parse_nav_layout(None, None, "en").1,
            amounts_screen_hidden: false,
            snack_secs: SnackKind::DEFAULT_SECS,
            pending_cloud_link: None,
            cloud_sign_in: None,
            lock_epoch: 0,
            lock_cloud_password_stale: false,
            lock_cloud_fields_stale: false,
            settings_panel: None,
            settings_panel_after_go: None,
            nav_tab_after_unlock: None,
            last_nav_saved: None,
            form_tab_anchor: None,
            form_tab_skip_submit: false,
            amount_keys_hidden: Vec::new(),
            amount_keys_peek: Vec::new(),
            books_sections_open: Vec::new(),
            device_setup_sections_open: vec!["role".into()],
            draft_venue_icon_path: None,
            pending_backup_copy: None,
            pending_diag_export: None,
            draft_image_key: None,
            draft_party_image_key: None,
            party_form_country: String::new(),
            booking_scope_international: false,
            booking_origin_name: String::new(),
            booking_origin_phone: String::new(),
            booking_origin_address: String::new(),
            booking_destination: String::new(),
            booking_consignee: String::new(),
            booking_consignee_phone: String::new(),
            booking_consignee_address: String::new(),
            booking_actual_kg: String::new(),
            booking_length_cm: String::new(),
            booking_breadth_cm: String::new(),
            booking_height_cm: String::new(),
            booking_cod: String::new(),
            booking_carrier_cost: String::new(),
            booking_declared: String::new(),
            booking_contents: String::new(),
            booking_eway: String::new(),
            booking_insurance: false,
            booking_notify_phone: String::new(),
            booking_fuel: String::new(),
            booking_docket: String::new(),
            booking_zone: String::new(),
            booking_pieces: String::new(),
            booking_carrier_pick: String::new(),
            active_draft_id: None,
            today_board_rows: Vec::new(),
            today_board_filter: TodayBoardFilter::default(),
            today_board_columns: 0,
            booking_bulk_preview_line: String::new(),
            last_carrier_bill_report: String::new(),
            last_carrier_compare: Vec::new(),
            measure_dim_unit: "cm".into(),
            measure_weight_unit: "kg".into(),
            measure_divisor: rust_decimal::Decimal::from(5000),
            measure_slab_kg: rust_decimal::Decimal::new(5, 1),
            measure_dim_factor: rust_decimal::Decimal::ONE,
            measure_weight_factor: rust_decimal::Decimal::ONE,
            expense_tender: PayMethod::Cash,
            expense_tender2: PayMethod::Bank,
            last_awb: String::new(),
            editing_product_id: None,
            pay_in_flight: false,
            lan_sign_in_busy: false,
            pair_note: String::new(),
            failed_unlocks: 0,
            unlock_blocked_until: None,
            pin_reset_required: false,
            nav_back: Vec::new(),
            nav_forward: Vec::new(),
            rail_width: RAIL_WIDTH_DEFAULT,
            rail_collapsed: false,
            reports_nav: ReportsNav::Bank,
            ops_lane: manifest::OpsLane::ToDispatch,
            ops_rows: Vec::new(),
            ops_counts: [0; 5],
            ops_picked: Vec::new(),
            ops_runs: Vec::new(),
            ops_history: Vec::new(),
            ops_reason: None,
            books_report_kind: BooksReportKind::Today,
            report_day_lens: ReportDayLens::ByDayClose,
            suggest_open: None,
            sel_menu: None,
            suggest_rows: Vec::new(),
            suggest_rev: 0,
        };
        // Tests never open this machine's books or printers, and never
        // print. The library's own "capture under cargo test" does not
        // reach the app's tests (they link the library built normally), so
        // they loaded the shop's printers.json and sent real jobs to its
        // printer (2026-11-15).
        let this_machine = !cfg!(test);
        if cfg!(test) {
            print_share::set_sink(print_share::PrintSink::Capture);
        }
        if let Some(dir) = store::data_dir().ok().filter(|_| this_machine) {
            state.data_base = Some(dir.clone());
            print_share::use_device_dir(&dir);
            diag::ensure_ready(&dir, store::APP_ID, env!("CARGO_PKG_VERSION"));
            state.printer_draft = print_share::printers();
            let _ = state.refresh_local_servers();
        }
        let opened = if this_machine {
            Store::open_default()
        } else {
            Err("No local server (tests use their own books)".to_string())
        };
        match opened {
            Ok(store) => {
                state.status = String::new();
                state.store = Some(store);
                let _ = state.reload_all();
                // Always require PIN after a process start. Session restore was
                // skipping the lock screen and jumping straight into Sell.
                if let Some(store) = state.store.as_mut() {
                    let _ = store.set_active_session_staff_id(None);
                }
                state.set_session(None);
                state.pin_buffer.clear();
                state.route_after_stored_role();
            }
            Err(e) => {
                // No local server yet is normal — DeviceSetup will create/pick.
                state.status = if e.contains("No local server") {
                    String::new()
                } else {
                    format!("Storage: {e}")
                };
                state.set_session(None);
                state.must_confirm_device_role = true;
                state.apply_platform_language_preview();
                state.screen = Screen::DeviceSetup;
                state.pin_buffer.clear();
            }
        }
        state
    }

    fn refresh_local_servers(&mut self) -> Result<(), String> {
        let base = self
            .data_base
            .clone()
            .or_else(|| store::data_dir().ok())
            .ok_or_else(|| "No data directory".to_string())?;
        self.data_base = Some(base.clone());
        self.use_open_desk_printers();
        self.local_servers = local_servers::list_local_servers(&base)?;
        Ok(())
    }

    /// Folder that owns the open desk's `printers.json` (beside its books);
    /// the install folder only while no books are open.
    fn printers_base(&self) -> Option<PathBuf> {
        match self.store.as_ref() {
            Some(store) => Some(print_share::printers_dir_for_books(store.db_path())),
            None => self.data_base.clone(),
        }
    }

    /// Put the open desk's own printers in force and in the Settings draft.
    /// Call whenever other books are opened or closed: a desk must never
    /// print on, or save into, another desk's printers.
    fn use_open_desk_printers(&mut self) {
        match (self.store.as_ref(), self.data_base.as_deref()) {
            (Some(store), base) => print_share::use_books_printers(store.db_path(), base),
            (None, Some(base)) => print_share::use_device_dir(base),
            (None, None) => return,
        }
        self.printer_draft = print_share::printers();
    }

    fn reload_all(&mut self) -> Result<(), String> {
        let _span = stall_span("reload_all");
        let store = self.store.as_ref().ok_or("No store")?;
        if self.device_role.is_host() {
            self.lan_devices = store.list_lan_devices().unwrap_or_default();
        }
        self.products = store.list_products(false)?;
        self.recent_sales = store.recent_sales(30)?;
        self.staff = store.list_staff()?;
        // Surface list failures — silent empty was "I added 12 parties and see none".
        self.customers = store.list_customers()?;
        self.locale = store.locale_settings()?;
        self.fiscal = store.fiscal_settings()?;
        self.device_role = DeviceRole::from_meta(store.device_role()?.as_deref());
        self.language_follow_platform =
            store.language_source().unwrap_or(LanguageSource::User) == LanguageSource::Platform;
        self.extra_tills_allowed = store.extra_tills_allowed().unwrap_or(false);
        self.venue_title = store.venue_title()?;
        self.venue_icon_key = store.venue_icon_key()?;
        let (order, hidden) = parse_nav_layout(
            store.nav_order_csv()?.as_deref(),
            store.nav_hidden_csv()?.as_deref(),
            &self.locale.language,
        );
        self.nav_order = order;
        self.nav_hidden = hidden;
        if let Some(user) = self.session.as_ref().map(lan_key) {
            self.amounts_screen_hidden = store.amounts_screen_hidden(&user).unwrap_or(false);
            self.amount_keys_hidden = parse_amount_keys_hidden(
                store.amount_keys_hidden_csv(&user).ok().flatten().as_deref(),
            );
            self.amount_keys_peek = parse_amount_keys_hidden(
                store.amount_keys_peek_csv(&user).ok().flatten().as_deref(),
            );
            self.snack_secs = store
                .snack_secs(&user)
                .unwrap_or(SnackKind::DEFAULT_SECS);
        } else {
            self.snack_secs = SnackKind::DEFAULT_SECS;
        }
        self.books_sections_open = parse_books_sections(store.books_sections_csv()?.as_deref());
        let measure = store.booking_measure_settings();
        self.measure_dim_factor = store
            .factor_to_cm(&measure.dim_unit)
            .unwrap_or(rust_decimal::Decimal::ONE);
        self.measure_weight_factor = store
            .factor_to_kg(&measure.weight_unit)
            .unwrap_or(rust_decimal::Decimal::ONE);
        self.measure_dim_unit = measure.dim_unit;
        self.measure_weight_unit = measure.weight_unit;
        self.measure_divisor = measure.volumetric_divisor;
        self.measure_slab_kg = measure.slab_kg;
        self.owner_setup_complete = store.owner_setup_complete().unwrap_or(true);
        self.onboarding_complete = store.onboarding_complete().unwrap_or(true);
        self.client_paired = store.client_paired().unwrap_or(false);
        self.pin_reset_required = store.pin_reset_required().unwrap_or(false);
        self.entity_template_id = store
            .entity_template_id()
            .unwrap_or_else(|_| "custom".into());
        // Person rights live in the staff roster (synced over LAN). Refresh the
        // signed-in session copy so Team changes on the Server show on chrome
        // without forcing unlock again.
        self.refresh_session_from_staff_roster();
        Ok(())
    }

    /// Drop Team edit target + hire/edit drafts so the next sign-in does not
    /// inherit another person's selection or unsaved Save payload.
    fn clear_team_edit_selection(&mut self) {
        self.team_staff_id = None;
        self.team_select_pending = false;
        self.hire_staff_role = StaffRole::Cashier;
        // X12: hire defaults at actor ceiling when signed in.
        self.hire_features = self
            .session
            .as_ref()
            .map(|a| Store::features_for_hire(StaffRole::Cashier, a))
            .unwrap_or_else(|| StaffFeatures::for_role(StaffRole::Cashier));
        self.draft_staff_role = StaffRole::Cashier;
        self.draft_features = StaffFeatures::for_role(StaffRole::Cashier);
    }

    /// Let `who` in, or lock the till (`None`) — the one place `session`
    /// changes, so every unlock, lock and shop switch ends what was waiting
    /// on the lock screen: a cloud sign-in still on its way is dropped when
    /// it answers (`lock_epoch`), the typed cloud password is emptied, and a
    /// lock drops a sign-in held for the Owner's PIN. Unlocks go through
    /// [`Self::unlock`], which links or drops that held sign-in.
    fn set_session(&mut self, who: Option<StaffMember>) {
        if who.is_none() {
            self.pending_cloud_link = None;
        }
        self.session = who;
        self.lock_epoch = self.lock_epoch.wrapping_add(1);
        self.lock_cloud_password_stale = true;
    }

    /// `who` was let in. `by_own_pin`: they typed their own PIN here
    /// (first-run Owner setup and the new Owner PIN after a reset count) —
    /// not a login, an emergency PIN or login, or the cloud's own account.
    /// A cloud sign-in held for the Owner's PIN leaves memory either way; it
    /// is handed back to be linked only for the Owner's own PIN, on the shop
    /// device, for the shop it was made for, within ten minutes.
    fn unlock(&mut self, who: StaffMember, by_own_pin: bool) -> Option<PendingCloudLink> {
        let held = self.pending_cloud_link.take();
        let owner_pin = by_own_pin && who.is_owner();
        self.set_session(Some(who));
        let open = self.store.as_ref().map(|s| s.db_path().to_path_buf());
        held.filter(|link| {
            owner_pin
                && self.device_role != DeviceRole::Client
                && open.as_deref() == Some(link.books.as_path())
                && link.at.elapsed() < std::time::Duration::from_secs(600)
        })
    }

    /// Continue was tapped on the lock screen (request `seq`): the ticket its
    /// answer must still match. `None` with no books open.
    fn start_cloud_sign_in(&mut self, seq: u64) -> Option<CloudSignInTicket> {
        let books = self.store.as_ref()?.db_path().to_path_buf();
        let ticket = CloudSignInTicket { books, seq, lock_epoch: self.lock_epoch };
        self.cloud_sign_in = Some(ticket.clone());
        Some(ticket)
    }

    /// Cancel: the sign-in on its way counts for nothing, and its password
    /// goes.
    fn cancel_cloud_sign_in(&mut self) {
        self.cloud_sign_in = None;
        self.lock_cloud_password_stale = true;
    }

    /// Cancel has something to drop: a request is still waited for
    /// (`waiting`), or a sign-in's ticket is outstanding — its answer may
    /// already be here (the wait is 0) while the screen still shows Cancel.
    fn cloud_cancel_has_work(&self, waiting: bool) -> bool {
        waiting || self.cloud_sign_in.is_some()
    }

    /// Sign-in `ticket` was answered. Whatever the answer, the typed password
    /// goes. True only when the answer may still be decided: it is the
    /// sign-in the screen waits for (the latest, not cancelled, not decided
    /// yet), its books are the open books, and nobody was let in and the
    /// till did not lock since it started.
    fn take_cloud_sign_in(&mut self, ticket: &CloudSignInTicket) -> bool {
        self.lock_cloud_password_stale = true;
        if self.cloud_sign_in.as_ref() != Some(ticket) {
            return false;
        }
        self.cloud_sign_in = None;
        ticket.lock_epoch == self.lock_epoch
            && self
                .store
                .as_ref()
                .is_some_and(|s| s.db_path() == ticket.books.as_path())
    }

    /// Another shop's books were just opened on this install. Drop everything
    /// that belonged to the previous shop and lived only in memory: who was
    /// signed in, the booking being punched, the party / bill / parcel that
    /// was picked, the open Settings section, texts worked out from its
    /// figures. The lists themselves come from the new books (`reload_all`).
    ///
    /// Ids are per books file, so a cart line or a picked sale carried over
    /// would point at nothing — or at another rate — in the shop now open.
    /// The wrong-PIN wait is kept: switching shops is not a way around it.
    fn reset_for_other_books(&mut self) {
        self.cloud_sign_in = None;
        self.lock_cloud_fields_stale = true;
        // Also drops a sign-in held for the Owner's PIN and ends one on its
        // way (`set_session`).
        self.set_session(None);
        self.lock_staff_id = None;
        self.lock_as_owner = true;
        self.pin_buffer.clear();
        self.pin_visible = false;
        self.clear_team_edit_selection();
        self.cart = Cart::default();
        self.amend_cart = Cart::default();
        self.amend_pay = PayMethod::Cash;
        self.sale_revisions.clear();
        self.selected_customer_id = None;
        self.money_lane = MoneyLane::Declared;
        self.buy_on_account = false;
        self.day_close_text.clear();
        self.ops_panel_text.clear();
        self.branches_text.clear();
        self.last_receipt = "No sale yet".into();
        self.undo_sale_id = None;
        self.undo_snack_text.clear();
        self.snack_text.clear();
        self.selected_sale_id = None;
        self.selected_expense_id = None;
        self.attach_pick = None;
        self.pending_ops_pod = None;
        self.settings_panel = None;
        self.settings_panel_after_go = None;
        self.nav_tab_after_unlock = None;
        self.last_nav_saved = None;
        self.suggest_open = None;
        self.suggest_rows.clear();
        self.found_servers.clear();
        self.booking_origin_name.clear();
        self.booking_origin_phone.clear();
        self.booking_origin_address.clear();
        self.booking_destination.clear();
        self.booking_consignee.clear();
        self.booking_consignee_phone.clear();
        self.booking_consignee_address.clear();
        self.booking_actual_kg.clear();
        self.booking_length_cm.clear();
        self.booking_breadth_cm.clear();
        self.booking_height_cm.clear();
        self.booking_cod.clear();
        self.booking_carrier_cost.clear();
        self.booking_declared.clear();
        self.booking_contents.clear();
        self.booking_eway.clear();
        self.booking_insurance = false;
        self.booking_notify_phone.clear();
        self.booking_fuel.clear();
        self.booking_docket.clear();
        self.booking_zone.clear();
        self.booking_pieces.clear();
        self.booking_carrier_pick.clear();
        self.active_draft_id = None;
        self.today_board_rows.clear();
        self.today_board_filter = TodayBoardFilter::All;
        self.booking_bulk_preview_line.clear();
        self.last_carrier_bill_report.clear();
        self.last_carrier_compare.clear();
        self.last_awb.clear();
        self.editing_product_id = None;
        self.pay_in_flight = false;
        self.ops_rows.clear();
        self.ops_picked.clear();
        self.ops_history.clear();
        self.ops_reason = None;
        self.ops_counts = [0; 5];
        self.receipt_preview_printer = None;
        self.label_preview_printer = None;
        self.printer_paper_open = None;
        self.draft_image_key = None;
        self.draft_party_image_key = None;
        self.party_form_country.clear();
        self.pending_entity_template_apply = None;
    }

    /// Overlay live `staff` features/rights onto `session` (same person id).
    /// Missing or inactive → clear session and lock (do not keep stale rights).
    fn refresh_session_from_staff_roster(&mut self) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let id = session.id.clone();
        let fresh = self
            .staff
            .iter()
            .find(|s| s.id == id && s.active)
            .cloned();
        let Some(fresh) = fresh else {
            self.set_session(None);
            self.clear_team_edit_selection();
            self.pin_buffer.clear();
            self.screen = Screen::Lock;
            return;
        };
        if let Some(session) = self.session.as_mut() {
            session.name = fresh.name;
            session.role = fresh.role;
            session.role_title = fresh.role_title;
            session.features = fresh.features;
            session.active = fresh.active;
            session.login_id = fresh.login_id;
        }
        // If Team stripped Credit/Items/… while they were on that screen,
        // leave it for the first peer they may still open (or Lock).
        if !session_may_stay_on(self.screen, self) {
            self.screen = first_allowed_work_screen(self);
        }
    }

    /// Booking desk catalogue: sell cards only; party overrides for the
    /// selected consignor (or defaults when no party).
    fn booking_catalog_products(&self) -> Vec<Product> {
        let selected = self.selected_customer_id.as_deref().unwrap_or("");
        self.products
            .iter()
            .filter(|p| {
                if !p.is_sell_card() {
                    return false;
                }
                let pid = p.party_id.trim();
                pid.is_empty() || (!selected.is_empty() && pid == selected)
            })
            .cloned()
            .collect()
    }

    /// Prefer a party-specific sell card for the same zone when consignor is set.
    fn resolve_booking_product(&self, product: &Product) -> Product {
        if !product.is_sell_card() {
            return product.clone();
        }
        let Some(cid) = self.selected_customer_id.as_deref() else {
            return product.clone();
        };
        if !product.party_id.trim().is_empty() || product.zone_id.trim().is_empty() {
            return product.clone();
        }
        self.products
            .iter()
            .find(|p| {
                p.is_sell_card()
                    && p.zone_id == product.zone_id
                    && p.party_id == cid
                    && p.available
                    && !p.archived
            })
            .cloned()
            .unwrap_or_else(|| product.clone())
    }

    fn uses_lan(&self) -> bool {
        self.device_role == DeviceRole::Server && self.extra_tills_allowed
    }

    /// Every process start: language + Server/Client on one screen.
    /// UI opens in the platform language so non-English users can read it;
    /// changing language updates this screen immediately.
    fn route_after_stored_role(&mut self) {
        self.must_confirm_device_role = true;
        self.picking_server = false;
        let _ = self.refresh_local_servers();
        self.apply_platform_language_preview();
        self.screen = Screen::DeviceSetup;
        // A known role shows as the selected Server / Client button — no
        // status line restating it (cluster text, owner 2026-11-14).
        self.status = match self.device_role {
            DeviceRole::Unset => self.t("device_use_q"),
            _ => String::new(),
        };
        // Warm LAN only after they confirm Server + extra tills on Lock path.
        // Do not start the server while the chooser is open.
    }

    /// Lock Owner/Staff chip: remembered preference, else first-time default
    /// (Client → Staff, Server → Owner). Forces Owner when setup/staff/PIN
    /// reset require it.
    fn apply_lock_role_selection(&mut self) {
        let has_staff = self.staff.iter().any(|s| !s.is_owner());
        if !self.owner_setup_complete || !has_staff || self.pin_reset_required {
            self.lock_as_owner = true;
            return;
        }
        let prefer = self
            .store
            .as_ref()
            .and_then(|s| s.lock_role_prefer_owner().ok())
            .flatten();
        self.lock_as_owner = match prefer {
            Some(as_owner) => as_owner,
            // First time on this books file: Client → Staff, Server → Owner.
            None => !matches!(self.device_role, DeviceRole::Client),
        };
        if !self.lock_as_owner && self.lock_staff_id.is_none() {
            self.lock_staff_id = self
                .staff
                .iter()
                .find(|s| !s.is_owner())
                .map(|s| s.id.clone());
        }
    }

    /// The app-global remembered language choice for this install, if any.
    /// One choice for the whole device — not per shop, not per staff role.
    fn remembered_language(&self) -> Option<(bool, String)> {
        let base = self.data_base.as_ref()?;
        local_servers::load_app_language(base)
    }

    /// Apply the remembered app-global language (and sync the opened shop's
    /// books file so store-side formatting matches). Returns false when the
    /// user has never picked a language on this install.
    fn apply_remembered_language(&mut self) -> bool {
        let Some((follow, code)) = self.remembered_language() else {
            return false;
        };
        self.language_follow_platform = follow;
        if follow {
            self.locale.language = locale::detect_platform_language();
            if let Some(store) = self.store.as_ref() {
                let _ = store.set_platform_language();
            }
        } else if locale::language_by_code(&code).is_some() {
            self.locale.language = code.clone();
            if let Some(store) = self.store.as_ref()
                && let Ok(loc) = store.set_user_language(&code)
            {
                self.locale = loc;
            }
        }
        true
    }

    /// Remember the current language choice app-globally (this device).
    fn save_remembered_language(&self) {
        if let Some(base) = self.data_base.as_ref() {
            let _ = local_servers::save_app_language(
                base,
                self.language_follow_platform,
                &self.locale.language,
            );
        }
    }

    /// DeviceSetup previews in the remembered language when the user has
    /// picked one on this install; only a first-ever run previews in the
    /// OS language. Never overwrite a remembered choice with the OS default.
    fn apply_platform_language_preview(&mut self) {
        if self.apply_remembered_language() {
            return;
        }
        self.language_follow_platform = true;
        let platform = locale::detect_platform_language();
        self.locale.language = platform;
    }

    /// Device exception: only the shop host may do this (backup folder, extra
    /// tills, pairing code, forget a device, restore). A Client's copy is not
    /// the shop.
    fn require_server_host(&self, what: &str) -> Result<(), String> {
        if self.device_role == DeviceRole::Client {
            return Err(format!("{what} on the shop device — this is an extra till"));
        }
        Ok(())
    }

    /// Person-level book write. A Client asks the shop over `POST /books`;
    /// the shop applies it and this device reloads after a local apply.
    fn books_op(&mut self, op: BooksOp) -> Result<String, String> {
        if self.device_role == DeviceRole::Client {
            let label = op.label();
            let done = op.done_message();
            self.lan_job("/books", &op, label, done.clone(), phone::Follow::Refresh, false)?;
            return Ok(done);
        }
        let actor = self.actor()?;
        let store = self.store.as_ref().ok_or_else(|| "No store".to_string())?;
        let msg = store.apply_books_op(op, &actor)?;
        let _ = self.reload_all();
        Ok(msg)
    }

    /// Sidebar show/hide and order are the shop's: every device shows the
    /// same rail (role rights still hide what a person may not open). The
    /// shop device writes its books; an extra till asks the shop and gets the
    /// shop's layout back with the next sync — it used to write only its own
    /// copy (2026-11-14). `done` is the line the person reads once saved.
    fn save_nav_layout(&mut self, done: String) -> Result<(), String> {
        let hidden = nav_hidden_csv(&self.nav_hidden);
        let order = nav_order_csv(&self.nav_order);
        if self.device_role == DeviceRole::Client {
            let op = BooksOp::SetNavLayout { hidden, order };
            let label = op.label();
            self.lan_job("/books", &op, label, done, phone::Follow::Refresh, false)?;
            return Ok(());
        }
        let store = self.store.as_ref().ok_or("No store")?;
        store.set_nav_hidden_csv(&hidden)?;
        store.set_nav_order_csv(&order)
    }

    /// Hand a write to the device's LAN worker (Client only). `queued`
    /// writes (a booking's payment, a settlement) wait through a Wi‑Fi
    /// drop; the rest need the Server now. `done` is the status line once
    /// the Server agreed; its refusal shows in its own words instead.
    fn lan_job(
        &self,
        path: &str,
        body: &impl serde::Serialize,
        label: String,
        done: String,
        follow: phone::Follow,
        queued: bool,
    ) -> Result<String, String> {
        let actor = self.actor()?;
        let store = self.store.as_ref().ok_or("No store")?;
        if !store.client_paired()? {
            return Err("Pair this device with the office first".into());
        }
        let id = new_id();
        let job = phone::Job {
            id: id.clone(),
            path: path.into(),
            body: serde_json::to_string(body).map_err(|e| e.to_string())?,
            label,
            done,
            follow,
            table_id: String::new(),
            staff_key: lan_key(&actor),
            queued,
        };
        phone::send(store, job)?;
        Ok(id)
    }

    /// A paired device asks for the Server's books; the device worker
    /// fetches them and the screen reloads when they land. Never waits.
    fn pull_from_server(&mut self) {
        if self.device_role == DeviceRole::Client {
            phone::want_sync();
        }
    }

    /// Item lookup for the ops screens: exact name first, then unique-ish
    /// "contains" so sellers can type "chai" for "Masala Chai".
    fn find_product_by_name(&self, name: &str) -> Result<Product, String> {
        let needle = name.trim();
        if needle.is_empty() {
            return Err("Type an item name first".into());
        }
        let lower = needle.to_lowercase();
        let exact: Vec<&Product> = self
            .products
            .iter()
            .filter(|p| p.matches_label(needle))
            .collect();
        if exact.len() > 1 {
            return Err(format!(
                "More than one item is called \"{needle}\". Names are labels; pick the item on the list."
            ));
        }
        if let Some(product) = exact.first() {
            return Ok((*product).clone());
        }
        let partial: Vec<&Product> = self
            .products
            .iter()
            .filter(|p| {
                p.name.to_lowercase().contains(&lower)
                    || p.aliases()
                        .iter()
                        .any(|alias| alias.to_lowercase().contains(&lower))
            })
            .collect();
        if partial.len() > 1 {
            return Err(format!(
                "\"{needle}\" matches more than one item. Type more of the name."
            ));
        }
        partial
            .first()
            .cloned()
            .cloned()
            .ok_or_else(|| format!("No item matches \"{needle}\""))
    }

    fn refresh_inventory_text(&mut self) -> Result<(), String> {
        let store = self.store.as_ref().ok_or("No store")?;
        let low = store.list_low_stock(5)?;
        let movements = store.list_stock_movements(12)?;
        let tracked: Vec<&Product> = self.products.iter().filter(|p| p.tracks_stock()).collect();
        let mut lines = Vec::new();
        if tracked.is_empty() {
            lines.push("No item is stock tracked yet — type a name and tap Start tracking.".into());
        } else {
            lines.push("On hand:".to_string());
            for p in tracked.iter().take(20) {
                lines.push(format!("  {} · {}", p.name, p.stock_qty));
            }
        }
        lines.push(String::new());
        if low.is_empty() {
            lines.push("Low stock: nothing at or below 5.".to_string());
        } else {
            lines.push("Low stock (5 or less):".to_string());
            for p in &low {
                lines.push(format!("  {} · {} left", p.name, p.stock_qty));
            }
        }
        lines.push(String::new());
        if movements.is_empty() {
            lines.push("No stock movements yet.".to_string());
        } else {
            lines.push("Recent movements:".to_string());
            for m in &movements {
                let when = &m.created_at[..m.created_at.len().min(16)];
                let sign = if m.delta_qty >= 0 { "+" } else { "" };
                let note = if m.note.trim().is_empty() {
                    String::new()
                } else {
                    format!(" ({})", m.note.trim())
                };
                lines.push(format!(
                    "  {when} {} {sign}{} {}{note}",
                    m.product_name, m.delta_qty, m.reason
                ));
            }
        }
        let purchases = store.list_purchases(5)?;
        lines.push(String::new());
        if purchases.is_empty() {
            lines.push("No purchases yet.".to_string());
        } else {
            lines.push("Recent purchases:".to_string());
            for purchase in &purchases {
                let line_count = store.purchase_lines(&purchase.id)?.len();
                let supplier = if purchase.supplier.trim().is_empty() {
                    "Supplier"
                } else {
                    purchase.supplier.trim()
                };
                lines.push(format!(
                    "  {supplier} · {} · {line_count} lines",
                    self.money(purchase.total())
                ));
            }
        }
        self.ops_panel_text = lines.join("\n");
        Ok(())
    }

    /// Today's cash-up, with the last recorded close underneath it so the owner
    /// can tell a fresh day from one already signed off.
    fn refresh_day_close_text(&mut self) -> Result<(), String> {
        let store = self.store.as_ref().ok_or("No store")?;
        let mut text = store.day_close_summary()?;
        match store.last_day_close_at()? {
            Some(at) => {
                let shown = at[..at.len().min(19)].replace('T', " ");
                text.push_str(&format!("\nLast recorded close: {shown}\n"));
            }
            None => text.push_str("\nNo day close recorded yet.\n"),
        }
        self.day_close_text = text;
        Ok(())
    }

    /// Books home: money in/out, AR/AP, cash vs bank (not sales-only day close).
    /// On the Server: what other devices just changed — today's bookings,
    /// party balances, which devices are on — read again from the books.
    /// Today's figures follow in `sync_chrome`, which reads them itself.
    fn refresh_live_lists(&mut self) {
        let Some(store) = self.store.as_ref() else {
            return;
        };
        // Prefer keep-last on failure — never wipe a full party book to empty.
        if let Ok(recent) = store.recent_sales(30) {
            self.recent_sales = recent;
        }
        if let Ok(customers) = store.list_customers() {
            self.customers = customers;
        }
        if let Ok(devices) = store.list_lan_devices() {
            self.lan_devices = devices;
        }
    }

    fn refresh_books_overview(&mut self) -> Result<(), String> {
        let store = self.store.as_ref().ok_or("No store")?;
        self.day_close_text = store.books_overview_text()?;
        Ok(())
    }

    /// Align Reports day lens with shop business-day default (view can still override).
    fn sync_report_day_lens_from_shop(&mut self) {
        let mode = self
            .store
            .as_ref()
            .and_then(|s| s.business_day_mode().ok())
            .unwrap_or(business_day::BusinessDayMode::UntilDayClose);
        self.report_day_lens = ReportDayLens::from_shop_mode(mode);
    }

    /// Load the bank-books body for [`Self::books_report_kind`] into `day_close_text`.
    fn load_books_report(&mut self) -> Result<(), String> {
        let store = self.store.as_ref().ok_or_else(|| "No store".to_string())?;
        let lens = self.report_day_lens;
        self.day_close_text = match self.books_report_kind {
            BooksReportKind::Today => store.books_report_today_for_mode(lens.as_mode())?,
            BooksReportKind::Month => store.books_report_text("month")?,
            BooksReportKind::Aging => store.outstanding_pack_text()?,
            BooksReportKind::BalanceSheet => store.balance_sheet_text()?,
        };
        Ok(())
    }

    /// Reports screen body for the active facet (bank books / ops / COD / riders).
    fn refresh_reports_facet(&mut self) -> Result<(), String> {
        match self.reports_nav {
            ReportsNav::Bank => self.load_books_report(),
            ReportsNav::Ops => self.refresh_ops_board(),
            other => {
                let store = self.store.as_ref().ok_or("No store")?;
                let facet = match other {
                    ReportsNav::Bank => unreachable!(),
                    ReportsNav::Ops => courier_ops_view::OpsFacet::Ops,
                    ReportsNav::Cod => courier_ops_view::OpsFacet::Cod,
                    ReportsNav::Riders => courier_ops_view::OpsFacet::Riders,
                };
                self.day_close_text = courier_ops_view::facet_text(store, facet)?;
                Ok(())
            }
        }
    }

    /// Re-read the Ops board from the books: lane counts, the lane's
    /// parcels, recent runs, and the picked parcel's history. Picks that
    /// left the lane (moved on another till, or by this action) drop off.
    fn refresh_ops_board(&mut self) -> Result<(), String> {
        let store = self.store.as_ref().ok_or("No store")?;
        self.ops_counts = store.ops_lane_counts()?;
        self.ops_rows = store.ops_board_rows(self.ops_lane, OPS_BOARD_LIMIT)?;
        let in_lane: std::collections::HashSet<&str> =
            self.ops_rows.iter().map(|r| r.sale_id.as_str()).collect();
        self.ops_picked.retain(|id| in_lane.contains(id.as_str()));
        self.ops_runs = store.list_manifests(8)?;
        self.ops_history = match self.ops_picked.as_slice() {
            [one] => {
                let events = store.list_tracking_events(one)?;
                let awb = self
                    .ops_rows
                    .iter()
                    .find(|r| r.sale_id == *one)
                    .map(|r| r.awb_no.clone())
                    .unwrap_or_default();
                let mut rows = vec![ReportRow::Head(format!("{} · {awb}", self.t("parcel_history")))];
                for e in events.iter().rev() {
                    let label = self.t(manifest::TrackingStatus::parse(&e.status).label_key());
                    let when = self.fiscal.format_datetime(&e.created_at);
                    rows.push(ReportRow::Kv(format!("{when} · {label}"), e.actor_name.clone()));
                    if !e.note.trim().is_empty() {
                        rows.push(ReportRow::Sub(e.note.trim().to_string()));
                    }
                }
                rows
            }
            _ => Vec::new(),
        };
        // Plain text of the lane for Copy report (and a non-empty marker so
        // the screen does not re-read the books on every repaint).
        let lane = self.t(self.ops_lane.label_key());
        let mut text = format!("{lane} · {}\n", self.ops_rows.len());
        for r in &self.ops_rows {
            text.push_str(&format!("{} · {} · {}\n", r.awb_no, r.destination, r.consignee_name));
        }
        self.day_close_text = text;
        Ok(())
    }

    fn refresh_branches_text(&mut self) -> Result<(), String> {
        let store = self.store.as_ref().ok_or("No store")?;
        let org = store.org_name()?;
        let branches = store.list_branches()?;
        let active_id = store.active_branch_id()?;
        // Each branch is its own business (vision §5): the rows are these books
        // and other branches' imported day snapshots. Data only — what the
        // list is belongs in the heading's ℹ (docs/DESIGN.md), not in a line here.
        let mut lines = vec![format!("Business: {org}"), String::new()];
        for b in &branches {
            let marker = if b.id == active_id { "●" } else { "○" };
            let state = if b.is_this_device || b.id == active_id {
                "selling from this device".to_string()
            } else if b.last_sync_at.trim().is_empty() {
                "no snapshot imported yet".to_string()
            } else {
                format!(
                    "snapshot {}",
                    &b.last_sync_at[..b.last_sync_at.len().min(16)]
                )
            };
            lines.push(format!("  {marker} {} · {state}", b.label()));
        }
        self.branches_text = lines.join("\n");
        Ok(())
    }

    /// The open shop was removed, or its setup wiped: nothing of it stays in
    /// memory — not its cart or sign-in (`reset_for_other_books`), and not
    /// its name or logo, which the header went on showing over the list of
    /// the shops that are left.
    fn forget_open_shop(&mut self) {
        self.reset_for_other_books();
        self.venue_title.clear();
        self.venue_icon_key = None;
        self.draft_venue_icon_path = None;
    }

    fn display_venue_title(&self) -> String {
        let t = self.venue_title.trim();
        if t.is_empty() {
            "Your shop".into()
        } else {
            t.to_string()
        }
    }

    /// Owner-chosen in-app mark only. Never falls back to the Kumkaj package icon.
    fn venue_icon_path(&self) -> Option<PathBuf> {
        match self.venue_icon_key.as_deref() {
            Some(key) if key.starts_with("custom:") => {
                let file = &key["custom:".len()..];
                self.store
                    .as_ref()
                    .and_then(|s| s.brand_images_dir().ok())
                    .map(|d| d.join(file))
                    .filter(|p| p.is_file())
            }
            _ => None,
        }
    }

    fn actor(&self) -> Result<StaffMember, String> {
        self.session
            .clone()
            .ok_or_else(|| "Unlock with PIN first".to_string())
    }

    /// Load this signed-in user's amount-visibility prefs (global across screens).
    fn reload_amount_visibility(&mut self) {
        let Some(store) = self.store.as_ref() else {
            return;
        };
        let Some(user) = self.session.as_ref().map(lan_key) else {
            self.snack_secs = SnackKind::DEFAULT_SECS;
            return;
        };
        self.amounts_screen_hidden = store.amounts_screen_hidden(&user).unwrap_or(false);
        self.amount_keys_hidden =
            parse_amount_keys_hidden(store.amount_keys_hidden_csv(&user).ok().flatten().as_deref());
        self.amount_keys_peek =
            parse_amount_keys_hidden(store.amount_keys_peek_csv(&user).ok().flatten().as_deref());
        self.snack_secs = store
            .snack_secs(&user)
            .unwrap_or(SnackKind::DEFAULT_SECS);
    }

    /// Unlock brings each person back to the nav item they last had
    /// selected on this device (owner, 2026-11-15). Written only when it
    /// changes, and never while a worker holds the books (the write would
    /// wait on it — a freeze); the next paint writes it then.
    fn remember_nav_tab(&mut self, tab: Option<NavTab>) {
        let Some(tab) = tab.filter(|t| *t != NavTab::Lock) else {
            return;
        };
        let Some(user) = self.session.as_ref().map(lan_key) else {
            return;
        };
        if self
            .last_nav_saved
            .as_ref()
            .is_some_and(|(u, t)| *u == user && *t == tab)
        {
            return;
        }
        if heavy_books_job() || client_pair_busy().load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let Some(store) = self.store.as_ref() else {
            return;
        };
        if store.set_last_nav_key(&user, nav_tab_key(tab)).is_ok() {
            self.last_nav_saved = Some((user, tab));
        }
    }

    fn money(&self, m: Money) -> String {
        m.format_localized(&self.locale.currency, &self.fiscal)
    }

    /// Decimal mark the seller's country writes money with. Edit fields are
    /// filled with it; parsing accepts either mark regardless.
    fn decimal_sep(&self) -> &str {
        self.fiscal.decimal_sep()
    }

    /// Tax the open cart will have added at the till. Always 0 for a shop that
    /// prices with Tax inside price, where the strip above already shows the real bill.
    fn cart_tax_estimate_paise(&self) -> i64 {
        if self.fiscal.tax_pricing.is_inclusive() {
            return 0;
        }
        self.cart
            .lines
            .iter()
            .map(|line| {
                let bps = self
                    .products
                    .iter()
                    .find(|p| p.id == line.product_id)
                    .map(|p| p.tax_bps)
                    .unwrap_or(0);
                fiscal::tax_on_amount(line.applied_total().paise(), bps, TaxPricing::AddedAtTill)
            })
            .sum()
    }

    /// One line under the totals strip: silent unless exclusive tax is about
    /// to change what the customer actually pays.
    fn cart_tax_estimate_line(&self) -> String {
        let tax = self.cart_tax_estimate_paise();
        let service = self.fiscal.service_on(self.cart.line_sum().paise());
        if tax <= 0 && service <= 0 {
            return " ".to_string();
        }
        let mut parts = Vec::new();
        if tax > 0 {
            parts.push(format!(
                "+ {} {}",
                self.fiscal.tax_label(),
                self.money(Money(tax))
            ));
        }
        if service > 0 {
            parts.push(format!("+ Service {}", self.money(Money(service))));
        }
        format!(
            "{} · pay {}",
            parts.join(" "),
            self.money(Money(self.cart.rounded_total().paise() + tax + service))
        )
    }

    /// Rights shown on the Team screen for the selected staff: the draft if
    /// the owner touched it, else that person's role preset.
    fn team_draft_rights(&self) -> domain::Rights {
        if let Some(r) = &self.draft_features.rights {
            return r.clone();
        }
        let role = self
            .team_staff_id
            .as_ref()
            .and_then(|id| self.staff.iter().find(|s| &s.id == id))
            .map(|s| s.role)
            .unwrap_or(StaffRole::Cashier);
        domain::Rights::for_role(role)
    }

    fn t(&self, key: &str) -> String {
        let tmpl = entity_template::resolve(&self.entity_template_id);
        locale::t_overlay(&self.locale.language, key, tmpl.label_overrides)
    }

    /// Actual / volumetric / chargeable kg from the booking desk fields.
    /// The user types in their chosen units; everything returned here is
    /// canonical kg (dims converted to cm first) — what the books record.
    fn booking_weights(
        &self,
    ) -> (
        rust_decimal::Decimal,
        rust_decimal::Decimal,
        rust_decimal::Decimal,
    ) {
        let zero = precise::ZERO;
        let typed = |raw: &str| booking::parse_positive(raw).unwrap_or(zero);
        let actual = booking::to_base(typed(&self.booking_actual_kg), self.measure_weight_factor);
        let l = booking::to_base(typed(&self.booking_length_cm), self.measure_dim_factor);
        let b = booking::to_base(typed(&self.booking_breadth_cm), self.measure_dim_factor);
        let h = booking::to_base(typed(&self.booking_height_cm), self.measure_dim_factor);
        let divisor = if self.booking_scope_international {
            booking::volumetric_divisor_international()
        } else {
            self.measure_divisor
        };
        let vol = booking::volumetric_kg(l, b, h, divisor);
        let chargeable = booking::chargeable_kg(actual, l, b, h, divisor, self.measure_slab_kg);
        (actual, vol, chargeable)
    }

    fn apply_booking_fields(&self, draft: &mut domain::SaleDraft) {
        let dial = &self.fiscal.country_code;
        draft.origin_name = self.booking_origin_name.trim().to_string();
        draft.origin_phone = with_calling_code(&self.booking_origin_phone, dial);
        draft.origin_address = self.booking_origin_address.trim().to_string();
        draft.destination = self.booking_destination.trim().to_string();
        draft.consignee_name = self.booking_consignee.trim().to_string();
        draft.consignee_phone = with_calling_code(&self.booking_consignee_phone, dial);
        draft.consignee_address = self.booking_consignee_address.trim().to_string();
        let (actual, vol, chargeable) = self.booking_weights();
        draft.actual_weight_kg = actual;
        draft.volumetric_weight_kg = vol;
        draft.chargeable_weight_kg = chargeable;
        // Resolve typed zone name (or id) to the zone master id — never store a free-text name.
        let zone_typed = self.booking_zone.trim();
        draft.zone_id = if zone_typed.is_empty() {
            String::new()
        } else {
            self.store
                .as_ref()
                .and_then(|s| s.list_zones().ok())
                .and_then(|zones| {
                    zones
                        .into_iter()
                        .find(|z| z.id == zone_typed || z.name.eq_ignore_ascii_case(zone_typed))
                })
                .map(|z| z.id)
                .unwrap_or_default()
        };
        let currency = self.locale.currency.clone();
        draft.cod_paise = booking::parse_extra_amount(&self.booking_cod, &currency).unwrap_or(0);
        draft.carrier_cost_paise =
            booking::parse_extra_amount(&self.booking_carrier_cost, &currency).unwrap_or(0);
        draft.declared_value_paise =
            booking::parse_extra_amount(&self.booking_declared, &currency).unwrap_or(0);
        draft.contents = self.booking_contents.trim().to_string();
        draft.eway_bill_no = self.booking_eway.trim().to_string();
        draft.insurance = self.booking_insurance;
        draft.notify_phone = with_calling_code(&self.booking_notify_phone, dial);
        let mut extras = Vec::new();
        if let Some(p) =
            booking::parse_extra_amount(&self.booking_fuel, &currency).filter(|p| *p > 0)
        {
            extras.push(booking::booking_extra(rates::ExtraChargeKind::Fuel, p));
        }
        if let Some(p) =
            booking::parse_extra_amount(&self.booking_docket, &currency).filter(|p| *p > 0)
        {
            extras.push(booking::booking_extra(rates::ExtraChargeKind::Docket, p));
        }
        draft.extras_json = serde_json::to_string(&extras).unwrap_or_else(|_| "[]".into());
        let pieces = self.booking_pieces.trim();
        draft.piece_count = if pieces.is_empty() {
            1
        } else {
            pieces.parse::<i64>().unwrap_or(1).max(1)
        };
        let carrier_typed = self.booking_carrier_pick.trim();
        draft.carrier_party_id = if carrier_typed.is_empty() {
            String::new()
        } else {
            self.store
                .as_ref()
                .and_then(|s| s.list_customers().ok())
                .and_then(|parties| {
                    parties.into_iter().find(|p| {
                        p.id == carrier_typed || p.name.eq_ignore_ascii_case(carrier_typed)
                    })
                })
                .map(|p| p.id)
                .unwrap_or_default()
        };
    }

    fn capture_booking_desk_snapshot(&self) -> BookingDeskSnapshot {
        BookingDeskSnapshot {
            cart: self.cart.clone(),
            selected_customer_id: self.selected_customer_id.clone(),
            booking_scope_international: self.booking_scope_international,
            origin_name: self.booking_origin_name.clone(),
            origin_phone: self.booking_origin_phone.clone(),
            origin_address: self.booking_origin_address.clone(),
            destination: self.booking_destination.clone(),
            consignee: self.booking_consignee.clone(),
            consignee_phone: self.booking_consignee_phone.clone(),
            consignee_address: self.booking_consignee_address.clone(),
            actual_kg: self.booking_actual_kg.clone(),
            length_cm: self.booking_length_cm.clone(),
            breadth_cm: self.booking_breadth_cm.clone(),
            height_cm: self.booking_height_cm.clone(),
            cod: self.booking_cod.clone(),
            carrier_cost: self.booking_carrier_cost.clone(),
            declared: self.booking_declared.clone(),
            contents: self.booking_contents.clone(),
            eway: self.booking_eway.clone(),
            insurance: self.booking_insurance,
            notify_phone: self.booking_notify_phone.clone(),
            fuel: self.booking_fuel.clone(),
            docket: self.booking_docket.clone(),
            zone: self.booking_zone.clone(),
            pieces: self.booking_pieces.clone(),
            carrier_pick: self.booking_carrier_pick.clone(),
        }
    }

    fn apply_booking_desk_snapshot(&mut self, snap: &BookingDeskSnapshot) {
        self.cart = snap.cart.clone();
        self.money_lane = snap.cart.money_lane;
        self.selected_customer_id = snap.selected_customer_id.clone();
        self.booking_scope_international = snap.booking_scope_international;
        self.booking_origin_name = snap.origin_name.clone();
        self.booking_origin_phone = snap.origin_phone.clone();
        self.booking_origin_address = snap.origin_address.clone();
        self.booking_destination = snap.destination.clone();
        self.booking_consignee = snap.consignee.clone();
        self.booking_consignee_phone = snap.consignee_phone.clone();
        self.booking_consignee_address = snap.consignee_address.clone();
        self.booking_actual_kg = snap.actual_kg.clone();
        self.booking_length_cm = snap.length_cm.clone();
        self.booking_breadth_cm = snap.breadth_cm.clone();
        self.booking_height_cm = snap.height_cm.clone();
        self.booking_cod = snap.cod.clone();
        self.booking_carrier_cost = snap.carrier_cost.clone();
        self.booking_declared = snap.declared.clone();
        self.booking_contents = snap.contents.clone();
        self.booking_eway = snap.eway.clone();
        self.booking_insurance = snap.insurance;
        self.booking_notify_phone = snap.notify_phone.clone();
        self.booking_fuel = snap.fuel.clone();
        self.booking_docket = snap.docket.clone();
        self.booking_zone = snap.zone.clone();
        self.booking_pieces = snap.pieces.clone();
        self.booking_carrier_pick = snap.carrier_pick.clone();
    }

    fn booking_desk_is_dirty(&self) -> bool {
        !self.capture_booking_desk_snapshot().is_empty()
    }

    fn refresh_today_board(&mut self) -> Result<(), String> {
        let store = self.store.as_ref().ok_or_else(|| "No store".to_string())?;
        let limit = 200i64;
        let mut cards = Vec::new();
        for d in store.list_open_booking_drafts()? {
            let snap = &d.snapshot;
            let line2 = if snap.destination.trim().is_empty() {
                snap.consignee.trim().to_string()
            } else {
                snap.destination.trim().to_string()
            };
            let line3 = if snap.cart.lines.is_empty() {
                self.t("board_card_no_charges")
            } else {
                format!(
                    "{} {}",
                    snap.cart.lines.len(),
                    self.t("board_card_charges")
                )
            };
            cards.push(TodayBoardCard {
                id: d.id.clone(),
                is_draft: true,
                title: d.title.clone(),
                line2,
                line3,
                amount_paise: snap.cart.rounded_total().paise(),
                at: d.updated_at.clone(),
            });
        }
        for sale in store.list_sales_in_business_day(limit)? {
            if sale.status != "completed" {
                continue;
            }
            let mut title = sale.origin_name.trim().to_string();
            if title.is_empty() {
                title = sale.consignee_name.trim().to_string();
            }
            if title.is_empty() && !sale.awb_no.is_empty() {
                title = sale.awb_no.clone();
            }
            if title.is_empty() {
                title = self.t("board_card_booked");
            }
            let line2 = sale.destination.trim().to_string();
            let mut line3 = Vec::new();
            if !sale.awb_no.is_empty() {
                line3.push(sale.awb_no.clone());
            }
            if !sale.pay_method.is_empty() {
                line3.push(sale.pay_method.clone());
            }
            let at = if sale.user_at.trim().is_empty() {
                sale.created_at.clone()
            } else {
                sale.user_at.clone()
            };
            cards.push(TodayBoardCard {
                id: sale.id.clone(),
                is_draft: false,
                title,
                line2,
                line3: line3.join(" · "),
                amount_paise: sale.total_paise,
                at,
            });
        }
        cards.sort_by(|a, b| b.at.cmp(&a.at));
        self.today_board_rows = cards;
        Ok(())
    }

    fn park_booking_desk(&mut self) -> Result<(), String> {
        if !self.booking_desk_is_dirty() {
            return Err(self.t("board_park_nothing"));
        }
        let snap = self.capture_booking_desk_snapshot();
        let actor = self.actor()?;
        let existing = self.active_draft_id.clone();
        if self.device_role == DeviceRole::Client {
            let req = net::RemoteParkDraftRequest {
                id: existing,
                snapshot: snap,
            };
            let done = self.t("board_parked");
            self.lan_job(
                "/booking_draft",
                &req,
                self.t("park_draft"),
                done,
                phone::Follow::Refresh,
                false,
            )?;
            self.active_draft_id = None;
            self.pull_from_server();
            return Ok(());
        }
        let store = self.store.as_mut().ok_or_else(|| "No store".to_string())?;
        let draft = store.park_booking_draft_from_snapshot(existing.as_deref(), snap, &actor)?;
        self.active_draft_id = None;
        let _ = draft;
        Ok(())
    }

    fn resume_booking_draft(&mut self, id: &str) -> Result<(), String> {
        let store = self.store.as_ref().ok_or_else(|| "No store".to_string())?;
        let draft = store
            .get_booking_draft(id)?
            .ok_or_else(|| self.t("board_draft_gone"))?;
        if draft.status != "draft" {
            return Err(self.t("board_draft_closed"));
        }
        self.apply_booking_desk_snapshot(&draft.snapshot);
        self.active_draft_id = Some(draft.id);
        Ok(())
    }

    /// Drop a parked draft from Board (not books — never posted).
    fn discard_today_board_draft(&mut self, id: &str) -> Result<String, String> {
        let actor = self.actor()?;
        if self.device_role == DeviceRole::Client {
            let req = net::RemoteBookingDraftDiscardRequest {
                id: id.to_string(),
            };
            let done = self.t("board_discarded");
            self.lan_job(
                "/booking_draft_discard",
                &req,
                self.t("board_discard"),
                done.clone(),
                phone::Follow::Refresh,
                false,
            )?;
            if self.active_draft_id.as_deref() == Some(id) {
                self.clear_booking_desk();
            }
            self.pull_from_server();
            let _ = self.refresh_today_board();
            return Ok(done);
        }
        let store = self.store.as_ref().ok_or_else(|| "No store".to_string())?;
        store.discard_booking_draft(id, &actor)?;
        if self.active_draft_id.as_deref() == Some(id) {
            self.clear_booking_desk();
        }
        self.refresh_today_board()?;
        Ok(self.t("board_discarded"))
    }

    fn clear_booking_desk(&mut self) {
        self.active_draft_id = None;
        self.cart.clear();
        self.booking_origin_name.clear();
        self.booking_origin_phone.clear();
        self.booking_origin_address.clear();
        self.booking_destination.clear();
        self.booking_consignee.clear();
        self.booking_consignee_phone.clear();
        self.booking_consignee_address.clear();
        self.booking_actual_kg.clear();
        self.booking_length_cm.clear();
        self.booking_breadth_cm.clear();
        self.booking_height_cm.clear();
        self.booking_cod.clear();
        self.booking_carrier_cost.clear();
        self.booking_declared.clear();
        self.booking_contents.clear();
        self.booking_eway.clear();
        self.booking_insurance = false;
        self.booking_notify_phone.clear();
        self.booking_fuel.clear();
        self.booking_docket.clear();
        self.booking_zone.clear();
        self.booking_pieces.clear();
        self.booking_carrier_pick.clear();
        self.booking_bulk_preview_line.clear();
        self.last_awb.clear();
        self.selected_customer_id = None;
    }

    /// What a "type or pick" field can offer, before narrowing.
    fn suggest_candidates(&self, field: SuggestField) -> Vec<suggest::SuggestRow> {
        if field.is_printer_pick() && self.printer_draft.printers.is_empty() {
            return vec![suggest::SuggestRow::new(
                self.t("find_printers"),
                FIND_PRINTERS_ROW.to_string(),
            )];
        }
        use suggest::SuggestRow;
        let parties = |filter: fn(&Customer) -> bool| {
            self.customers
                .iter()
                .filter(|c| c.active && filter(c))
                .map(|c| {
                    let sub = [c.kind_label.trim(), c.phone.trim()]
                        .into_iter()
                        .filter(|x| !x.is_empty())
                        .collect::<Vec<_>>()
                        .join(" · ");
                    SuggestRow::new(c.name.clone(), sub)
                })
                .collect::<Vec<_>>()
        };
        let all_parties = || parties(|_| true);
        let carriers = || parties(|c| c.is_carrier());
        let consignors = || parties(|c| c.is_consignor());
        let suppliers = || {
            parties(|c| domain::party_has_role(&c.kind_label, domain::PARTY_ROLE_SUPPLIER))
        };
        let units = || {
            let all = self
                .store
                .as_ref()
                .and_then(|s| s.list_units().ok())
                .unwrap_or_default();
            let mut v: Vec<SuggestRow> = all
                .iter()
                .map(|u| SuggestRow::new(u.code.clone(), u.name.clone()))
                .collect();
            let mut used: Vec<SuggestRow> = self
                .products
                .iter()
                .map(|p| p.unit_label.trim().to_string())
                .filter(|u| !u.is_empty())
                .map(|u| SuggestRow::new(u, ""))
                .collect();
            used.append(&mut v);
            used
        };
        let zones = || {
            self.store
                .as_ref()
                .and_then(|s| s.list_zones().ok())
                .unwrap_or_default()
                .into_iter()
                .map(|z| SuggestRow::new(z.name, ""))
                .collect::<Vec<_>>()
        };
        match field {
            SuggestField::BookingDestination => self
                .store
                .as_ref()
                .and_then(|s| s.suggest_destinations("", 60).ok())
                .unwrap_or_default()
                .into_iter()
                .map(|d| SuggestRow::new(d, ""))
                .collect(),
            SuggestField::BookingZone | SuggestField::MenuZone => zones(),
            SuggestField::BookingCarrier
            | SuggestField::MenuCarrier
            | SuggestField::AwbPoolCarrier
            | SuggestField::OpsCarrier => {
                let mut rows = carriers();
                for r in &self.last_carrier_compare {
                    let sub = locale::format_major_input(r.cost_paise, &self.locale.currency);
                    rows.insert(0, SuggestRow::new(r.carrier_name.clone(), sub));
                }
                rows
            }
            SuggestField::BookingOrigin
            | SuggestField::CustomerName
            | SuggestField::CreditParty
            | SuggestField::MenuParty
            | SuggestField::OpsParty => {
                let mut rows = consignors();
                rows.extend(all_parties());
                rows
            }
            SuggestField::MenuUnit
            | SuggestField::ConvFrom
            | SuggestField::ConvTo
            | SuggestField::MeasureDim
            | SuggestField::MeasureWeight => units(),
            SuggestField::MenuTax => self
                .store
                .as_ref()
                .and_then(|s| s.list_tax_rates().ok())
                .unwrap_or_default()
                .into_iter()
                .filter(|r| r.active)
                .map(|r| {
                    let pct = format!("{:.2}", r.bps as f64 / 100.0);
                    let pct = format!("{}%", pct.trim_end_matches('0').trim_end_matches('.'));
                    SuggestRow::new(r.name, pct)
                })
                .collect(),
            SuggestField::MenuCategory => self
                .store
                .as_ref()
                .and_then(|s| s.list_categories().ok())
                .unwrap_or_default()
                .into_iter()
                .map(|c| SuggestRow::new(c.name, ""))
                .collect(),
            SuggestField::BuyItem | SuggestField::InvItem => self
                .products
                .iter()
                .map(|p| {
                    let unit = p.unit_label.trim();
                    SuggestRow::new(p.name.clone(), unit.to_string())
                })
                .collect(),
            SuggestField::BuySupplier | SuggestField::InvSupplier => {
                let mut rows = suppliers();
                rows.extend(carriers());
                rows.extend(all_parties());
                rows
            }
            SuggestField::TeamPick => self
                .staff
                .iter()
                .filter(|m| m.active)
                .map(|m| {
                    // Value must be unique — bare display names can collide and
                    // rank() would drop duplicates, then pick the wrong person.
                    let login = m.login_id.trim();
                    let sub = if login.is_empty() {
                        m.name.clone()
                    } else {
                        format!("{} · {login}", m.name)
                    };
                    SuggestRow::new(m.lock_label(), sub)
                })
                .collect(),
            SuggestField::Country => fiscal::COUNTRY_PROFILES
                .iter()
                .map(|c| SuggestRow::new(c.code, c.name_en))
                .collect(),
            SuggestField::PrinterTarget => {
                let here = self.t("printers_heading");
                print_share::found_printers()
                    .into_iter()
                    .map(|name| SuggestRow::new(name, here.clone()))
                    .collect()
            }
            // Every saved printer as `name · paper`; ✓ = the preview's.
            SuggestField::JobPreviewPaper => {
                let label = self.printer_route_key == "label";
                ask_drivers(&self.printer_draft.printers);
                let active = self.preview_printer(label).map(|p| p.id.clone());
                preview_paper_rows(&self.printer_draft.printers, active.as_deref(), |k| self.t(k))
                    .into_iter()
                    .map(|r| {
                        let row = SuggestRow::new(r.title, String::new());
                        if r.selected {
                            row.with_action("\u{2713}")
                        } else {
                            row
                        }
                    })
                    .collect()
            }
            SuggestField::RouteAddPrinter => self
                .printer_draft
                .printers
                .iter()
                .map(|p| SuggestRow::new(p.label.clone(), p.target.clone()))
                .collect(),
            SuggestField::ReceiptPrinters => courier_route_printer_suggest_rows(
                &self.printer_draft,
                print_share::RouteKey::Receipt,
                |k| self.t(k),
            ),
            SuggestField::LabelPrinters => courier_route_printer_suggest_rows(
                &self.printer_draft,
                print_share::RouteKey::Label,
                |k| self.t(k),
            ),
            SuggestField::OpsRider | SuggestField::SettleRider => self
                .store
                .as_ref()
                .and_then(|s| s.list_riders().ok())
                .unwrap_or_default()
                .into_iter()
                .map(|r| SuggestRow::new(r.name, r.phone))
                .collect(),
            SuggestField::PartyCountry => fiscal::COUNTRY_PROFILES
                .iter()
                .filter(|c| c.code != fiscal::GENERIC_CODE)
                .map(|c| {
                    let dial = fiscal::calling_code(c.code);
                    let sub = if dial.is_empty() {
                        c.code.to_string()
                    } else {
                        format!("{} · {dial}", c.code)
                    };
                    SuggestRow::new(c.name_en, sub)
                })
                .collect(),
            SuggestField::PartyState => {
                let typed = self.party_form_country.trim();
                let code = if typed.is_empty() {
                    self.fiscal.country_code.clone()
                } else {
                    country_code_from_label(typed)
                };
                let mut rows: Vec<SuggestRow> = fiscal::admin_areas(&code)
                    .iter()
                    .map(|s| SuggestRow::new(*s, ""))
                    .collect();
                // Also offer areas already typed on parties.
                for c in &self.customers {
                    for part in c.address.split(|ch| ch == ',' || ch == '\n') {
                        let p = part.trim();
                        if p.len() >= 3 && p.len() <= 48 {
                            rows.push(SuggestRow::new(p, ""));
                        }
                    }
                }
                rows
            }
            SuggestField::PartyPincode => {
                let mut rows: Vec<SuggestRow> = Vec::new();
                let mut seen = std::collections::HashSet::new();
                for c in &self.customers {
                    for token in c.address.split(|ch: char| !(ch.is_ascii_alphanumeric())) {
                        let digits: String =
                            token.chars().filter(|ch| ch.is_ascii_digit()).collect();
                        if digits.len() >= 4
                            && digits.len() <= 10
                            && digits.len() >= token.len().saturating_sub(1)
                            && seen.insert(digits.clone())
                        {
                            rows.push(SuggestRow::new(digits, ""));
                        }
                    }
                }
                rows
            }
        }
    }

    /// Open (or re-narrow) a field's list.
    fn open_suggest(&mut self, field: SuggestField, query: &str) {
        let q = if matches!(field, SuggestField::BookingDestination) && !query.trim().is_empty() {
            // Destination uses store-side ranking (pins + past sales).
            let ranked = self
                .store
                .as_ref()
                .and_then(|s| s.suggest_destinations(query, 60).ok())
                .unwrap_or_default()
                .into_iter()
                .map(|d| suggest::SuggestRow::new(d, ""))
                .collect::<Vec<_>>();
            self.suggest_rows = suggest::rank(ranked, "");
            self.suggest_open = Some(field);
            self.suggest_rev = self.suggest_rev.wrapping_add(1);
            return;
        } else {
            query
        };
        self.suggest_rows = suggest::rank(self.suggest_candidates(field), q);
        self.suggest_open = Some(field);
        self.suggest_rev = self.suggest_rev.wrapping_add(1);
    }

    /// Money-lane chip words in the UI language (`lane_*_label` keys). The
    /// template's English copy stays for books / report text only.
    fn lane_declared_label(&self) -> String {
        self.t("lane_declared_label")
    }

    fn lane_owner_label(&self) -> String {
        self.t("lane_owner_label")
    }

    /// One-line/multi-line “today” strip. Word prefixes and counts stay
    /// readable; only money slots go through [`display_money`].
    fn today_label(&self, amounts_visible: bool) -> String {
        match self.store.as_ref().and_then(|s| s.today_totals().ok()) {
            Some(t) => {
                let outstanding = self
                    .store
                    .as_ref()
                    .and_then(|s| s.outstanding_credit_total().ok())
                    .unwrap_or(0);
                let money = |m: Money| display_money(&self.money(m), amounts_visible);
                let mut lines = vec![format!(
                    "{}: {} · {}",
                    self.t("today_prefix"),
                    t.sale_count,
                    money(t.revenue())
                )];
                if t.declared_paise != 0 || t.owner_lane_paise != 0 {
                    lines.push(format!(
                        "{} {} · {} {}",
                        self.lane_declared_label(),
                        money(Money(t.declared_paise)),
                        self.lane_owner_label(),
                        money(Money(t.owner_lane_paise))
                    ));
                }
                lines.push(format!(
                    "{} {} · {} {} · {} {}",
                    self.t("cash"),
                    money(t.cash()),
                    self.t("upi"),
                    money(t.upi()),
                    self.t("card"),
                    money(t.card())
                ));
                if t.credit_paise != 0 || outstanding != 0 {
                    lines.push(format!(
                        "{} {} {} · {} {}",
                        self.t("credit"),
                        self.t("today_mid"),
                        money(t.credit()),
                        self.t("owed"),
                        money(Money(outstanding))
                    ));
                }
                if t.rounding_paise != 0 {
                    lines.push(format!(
                        "{} {}",
                        self.t("round_word"),
                        money(t.rounding())
                    ));
                }
                // Markdown treats a single \\n as a soft break (often one
                // clipped line). Paragraph breaks so WrapLabel wraps each row
                // inside the bar instead of truncating at the right edge.
                lines.join("\n\n")
            }
            None => format!("{}: —", self.t("today_prefix")),
        }
    }
}
