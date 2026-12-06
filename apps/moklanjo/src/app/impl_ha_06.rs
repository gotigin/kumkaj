impl App {
    fn handle_actions_reports_backup(&mut self, cx: &mut Cx, actions: &Actions) {
        // Spreadsheet (CSV): copy out, or bring parties / items in.
        for (btn, which) in [
            (ids!(csv_copy_day), "day"),
            (ids!(csv_copy_outstanding), "outstanding"),
            (ids!(csv_copy_parties), "parties"),
            (ids!(csv_copy_items), "items"),
            (ids!(csv_copy_ledger), "ledger"),
        ] {
            if self.ui.button(cx, btn).clicked(actions) {
                let text = (|| -> Result<String, String> {
                    let st = app_state().lock().unwrap();
                    let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
                    match which {
                        "day" => store.day_book_csv(),
                        "outstanding" => store.outstanding_csv(),
                        "parties" => store.parties_csv(),
                        "items" => store.items_csv(),
                        _ => {
                            let id = st
                                .selected_customer_id
                                .clone()
                                .ok_or_else(|| "Pick a party first (Parties tab)".to_string())?;
                            store.party_ledger_csv(&id)
                        }
                    }
                })();
                match text {
                    Ok(text) => {
                        self.copy_text_to_clipboard(cx, &text);
                        self.set_status(cx, "CSV copied — paste into your spreadsheet");
                    }
                    Err(e) => self.set_status(cx, e),
                }
            }
        }
        if self
            .ui
            .button(cx, ids!(csv_import_parties))
            .clicked(actions)
        {
            let dialog = FileDialog::new()
                .set_title("Choose parties CSV".into())
                .add_filter("CSV".into(), vec!["csv".into(), "txt".into()])
                .set_id(live_id!(csv_parties_pick));
            cx.open_select_file_dialog(dialog);
            self.set_status(cx, "Opening CSV picker…");
        }
        if self.ui.button(cx, ids!(csv_import_items)).clicked(actions) {
            let dialog = FileDialog::new()
                .set_title("Choose items / rates CSV".into())
                .add_filter("CSV".into(), vec!["csv".into(), "txt".into()])
                .set_id(live_id!(csv_items_pick));
            cx.open_select_file_dialog(dialog);
            self.set_status(cx, "Opening CSV picker…");
        }
        if self
            .ui
            .button(cx, ids!(csv_import_pincodes))
            .clicked(actions)
        {
            let dialog = FileDialog::new()
                .set_title("Choose pincodes CSV".into())
                .add_filter("CSV".into(), vec!["csv".into(), "txt".into()])
                .set_id(live_id!(csv_pincodes_pick));
            cx.open_select_file_dialog(dialog);
            self.set_status(cx, "Opening CSV picker…");
        }
        if self
            .ui
            .button(cx, ids!(csv_import_carrier_bill))
            .clicked(actions)
        {
            let dialog = FileDialog::new()
                .set_title("Choose carrier bill CSV".into())
                .add_filter("CSV".into(), vec!["csv".into(), "txt".into()])
                .set_id(live_id!(csv_carrier_bill_pick));
            cx.open_select_file_dialog(dialog);
            self.set_status(cx, "Opening CSV picker…");
        }
        if self
            .ui
            .button(cx, ids!(csv_copy_carrier_bill))
            .clicked(actions)
        {
            let text = {
                let st = app_state().lock().unwrap();
                st.last_carrier_bill_report.clone()
            };
            if text.trim().is_empty() {
                self.set_status(cx, "Import a carrier bill CSV first");
            } else {
                self.copy_text_to_clipboard(cx, &text);
                self.set_status(cx, "Carrier bill report copied");
            }
        }
        if self
            .ui
            .button(cx, ids!(booking_apply_carrier_cost))
            .clicked(actions)
        {
            let typed = self
                .ui
                .text_input(cx, ids!(booking_carrier_pick_input))
                .text();
            let outcome = {
                let st = app_state().lock().unwrap();
                let currency = st.locale.currency.clone();
                st.last_carrier_compare
                    .iter()
                    .find(|r| {
                        r.carrier_name.eq_ignore_ascii_case(typed.trim())
                            || r.carrier_party_id == typed.trim()
                    })
                    .map(|r| {
                        (
                            r.carrier_name.clone(),
                            locale::format_major_input(r.cost_paise, &currency),
                        )
                    })
            };
            match outcome {
                Some((name, amount)) => {
                    self.ui
                        .text_input(cx, ids!(booking_carrier_cost_input))
                        .set_text(cx, &amount);
                    {
                        let mut st = app_state().lock().unwrap();
                        st.booking_carrier_cost = amount;
                    }
                    self.set_status(cx, format!("Carrier cost set from {name}"));
                }
                None => self.set_status(
                    cx,
                    "Type a carrier name from the compare line (e.g. Delhivery)",
                ),
            }
            self.sync_chrome(cx);
        }

        let inv_minus = self.ui.button(cx, ids!(inv_adjust_minus)).clicked(actions);
        let inv_plus = self.ui.button(cx, ids!(inv_adjust_plus)).clicked(actions);
        if inv_minus || inv_plus {
            let name = self.ui.text_input(cx, ids!(inv_item_input)).text();
            let qty_text = self.ui.text_input(cx, ids!(inv_qty_input)).text();
            let note = self.ui.text_input(cx, ids!(inv_note_input)).text();
            let result = (|| -> Result<String, String> {
                let mut st = app_state().lock().unwrap();
                let actor = st.actor()?;
                if !actor.can_access_inventory() && !actor.is_owner() {
                    return Err("Not allowed to change stock".into());
                }
                let qty: i64 = qty_text
                    .trim()
                    .parse()
                    .map_err(|_| "Quantity must be a whole number".to_string())?;
                if qty <= 0 {
                    return Err("Quantity must be more than zero".into());
                }
                let product = st.find_product_by_name(&name)?;
                if !product.tracks_stock() {
                    return Err(format!(
                        "{} is not stock tracked — tap Start tracking first",
                        product.name
                    ));
                }
                let delta = if inv_plus { qty } else { -qty };
                let msg = st.books_op(BooksOp::AdjustStock {
                    product_id: product.id,
                    delta_qty: delta,
                    note: note.trim().to_string(),
                })?;
                if st.device_role != DeviceRole::Client {
                    st.refresh_inventory_text()?;
                }
                Ok(msg)
            })();
            match result {
                Ok(msg) => {
                    self.ui.text_input(cx, ids!(inv_qty_input)).set_text(cx, "");
                    self.set_status(cx, msg);
                }
                Err(e) => self.set_status(cx, e),
            }
            self.sync_chrome(cx);
        }
        if self.ui.button(cx, ids!(inv_track)).clicked(actions) {
            let name = self.ui.text_input(cx, ids!(inv_item_input)).text();
            let qty_text = self.ui.text_input(cx, ids!(inv_qty_input)).text();
            let result = (|| -> Result<String, String> {
                let mut st = app_state().lock().unwrap();
                let actor = st.actor()?;
                if !actor.can_access_inventory() && !actor.is_owner() {
                    return Err("Not allowed to change stock".into());
                }
                let product = st.find_product_by_name(&name)?;
                // Start at zero, then book the typed count as an opening move so
                // the paper trail shows where the first quantity came from.
                let opening: i64 = match qty_text.trim() {
                    "" => 0,
                    other => other
                        .parse()
                        .map_err(|_| "Quantity must be a whole number".to_string())?,
                };
                if opening < 0 {
                    return Err("Quantity cannot be negative".into());
                }
                let msg = st.books_op(BooksOp::StartStockTracking {
                    product_id: product.id,
                    opening,
                })?;
                if st.device_role != DeviceRole::Client {
                    st.refresh_inventory_text()?;
                }
                Ok(msg)
            })();
            match result {
                Ok(msg) => {
                    self.ui.text_input(cx, ids!(inv_qty_input)).set_text(cx, "");
                    self.set_status(cx, msg);
                }
                Err(e) => self.set_status(cx, e),
            }
            self.sync_chrome(cx);
        }
        if self.ui.button(cx, ids!(inv_purchase)).clicked(actions) {
            let name = self.ui.text_input(cx, ids!(inv_item_input)).text();
            let qty_text = self.ui.text_input(cx, ids!(inv_qty_input)).text();
            let cost_text = self.ui.text_input(cx, ids!(inv_cost_input)).text();
            let supplier = self.ui.text_input(cx, ids!(inv_supplier_input)).text();
            let note = self.ui.text_input(cx, ids!(inv_note_input)).text();
            let result = (|| -> Result<String, String> {
                let mut st = app_state().lock().unwrap();
                let qty_milli = parse_qty_to_milli(&qty_text)?;
                let product = st.find_product_by_name(&name)?;
                let currency = st.locale.currency.clone();
                let unit_cost = match cost_text.trim() {
                    "" => 0,
                    other => locale::parse_major_input(other, &currency)?,
                };
                let msg = st.books_op(BooksOp::RecordPurchase {
                    supplier: supplier.trim().to_string(),
                    party_kind: String::new(),
                    on_account: false,
                    product_id: product.id,
                    qty_milli,
                    unit_cost_paise: unit_cost,
                    note: note.trim().to_string(),
                })?;
                if st.device_role != DeviceRole::Client {
                    st.refresh_inventory_text()?;
                }
                Ok(msg)
            })();
            match result {
                Ok(msg) => {
                    self.ui.text_input(cx, ids!(inv_qty_input)).set_text(cx, "");
                    self.ui
                        .text_input(cx, ids!(inv_cost_input))
                        .set_text(cx, "");
                    self.set_status(cx, msg);
                }
                Err(e) => self.set_status(cx, e),
            }
            self.sync_chrome(cx);
        }
        if self.ui.button(cx, ids!(org_save)).clicked(actions) {
            let name = self.ui.text_input(cx, ids!(org_name_input)).text();
            let result = (|| -> Result<String, String> {
                let mut st = app_state().lock().unwrap();
                let actor = st.actor()?;
                if !actor.can_access_branches() && !actor.is_owner() {
                    return Err("Only Owner can rename the business".into());
                }
                let msg = st.books_op(BooksOp::RenameBusiness { name })?;
                if st.device_role != DeviceRole::Client {
                    st.refresh_branches_text()?;
                }
                Ok(msg)
            })();
            match result {
                Ok(msg) => self.set_status(cx, msg),
                Err(e) => self.set_status(cx, e),
            }
            self.sync_chrome(cx);
        }
        if self.ui.button(cx, ids!(branch_export)).clicked(actions) {
            let job = (|| -> Result<PathBuf, String> {
                let st = app_state().lock().unwrap();
                let actor = st.actor()?;
                if !actor.can_access_branches() && !actor.is_owner() {
                    return Err("Only Owner can export a branch day".into());
                }
                let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
                Ok(store.db_path().to_path_buf())
            })();
            match job {
                Ok(db) => {
                    self.set_status(cx, "Exporting day…");
                    self.paint_submit_busy_chrome(cx);
                    branch_export_job(db);
                }
                Err(e) => self.set_status(cx, e),
            }
        }
        if self.ui.button(cx, ids!(branch_import)).clicked(actions) {
            let result = (|| -> Result<String, String> {
                let mut st = app_state().lock().unwrap();
                let actor = st.actor()?;
                if !actor.can_access_branches() && !actor.is_owner() {
                    return Err("Only Owner can import a branch day".into());
                }
                let path = store::data_dir()?
                    .join("backups")
                    .join("import_branch_snapshot.json");
                if !path.exists() {
                    return Err("Missing backups/import_branch_snapshot.json".into());
                }
                let json = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
                let msg = st.books_op(BooksOp::ImportBranchSnapshot { json })?;
                if st.device_role != DeviceRole::Client {
                    st.refresh_branches_text()?;
                }
                Ok(msg)
            })();
            match result {
                Ok(msg) => self.set_status(cx, msg),
                Err(e) => self.set_status(cx, e),
            }
            self.sync_chrome(cx);
        }
        for cancel_id in [
            ids!(branch_export_cancel),
            ids!(branch_import_cancel),
        ] {
            if self.ui.button(cx, cancel_id).clicked(actions) {
                request_books_job_cancel();
                self.paint_submit_busy_chrome(cx);
            }
        }
        if self
            .ui
            .button(cx, ids!(branch_consolidated))
            .clicked(actions)
        {
            let result = (|| -> Result<(), String> {
                let mut st = app_state().lock().unwrap();
                let actor = st.actor()?;
                if !actor.can_access_branches() && !actor.is_owner() {
                    return Err("Only Owner can see the roll-up".into());
                }
                let report = st
                    .store
                    .as_ref()
                    .ok_or_else(|| "No store".to_string())?
                    .consolidated_report()?;
                let mut lines = vec![
                    format!("{} — all outlets today", report.org_name),
                    format!(
                        "Sales {} · {}",
                        report.totals.sale_count,
                        st.money(report.totals.revenue())
                    ),
                    format!(
                        "Cash {} · UPI {} · Card {}",
                        st.money(report.totals.cash()),
                        st.money(report.totals.upi()),
                        st.money(report.totals.card())
                    ),
                    format!(
                        "Still owed {} · Expenses {}",
                        st.money(Money(report.outstanding_credit_paise)),
                        st.money(Money(report.expenses_paise))
                    ),
                    String::new(),
                    "Per branch:".to_string(),
                ];
                for (branch_name, totals) in &report.branches {
                    lines.push(format!(
                        "  {branch_name} · {} sales · {}",
                        totals.sale_count,
                        st.money(totals.revenue())
                    ));
                }
                if !report.stale_branches.is_empty() {
                    lines.push(format!(
                        "Last known only: {}",
                        report.stale_branches.join(", ")
                    ));
                }
                if !report.missing_branches.is_empty() {
                    lines.push(format!(
                        "No snapshot yet: {}",
                        report.missing_branches.join(", ")
                    ));
                }
                st.branches_text = lines.join("\n");
                st.status = "Roll-up ready".into();
                Ok(())
            })();
            if let Err(e) = result {
                self.set_status(cx, e);
            }
            self.sync_chrome(cx);
        }

        if self.ui.button(cx, ids!(lock_login_ok)).clicked(actions) {
            self.try_unlock_with_login(cx);
        }

        if self.ui.button(cx, ids!(unit_add)).clicked(actions) {
            let code = self.ui.text_input(cx, ids!(unit_code_input)).text();
            let name = self.ui.text_input(cx, ids!(unit_name_input)).text();
            let result = (|| -> Result<(), String> {
                let mut st = app_state().lock().unwrap();
                let msg = st.books_op(BooksOp::AddUnit {
                    code: code.clone(),
                    name,
                })?;
                st.status = msg;
                Ok(())
            })();
            match result {
                Ok(()) => {
                    self.ui
                        .text_input(cx, ids!(unit_code_input))
                        .set_text(cx, "");
                    self.ui
                        .text_input(cx, ids!(unit_name_input))
                        .set_text(cx, "");
                }
                Err(e) => self.set_status(cx, e),
            }
            self.sync_chrome(cx);
        }
        if self.ui.button(cx, ids!(conv_add)).clicked(actions) {
            let from = self.ui.text_input(cx, ids!(conv_from_input)).text();
            let to = self.ui.text_input(cx, ids!(conv_to_input)).text();
            let factor_text = self.ui.text_input(cx, ids!(conv_factor_input)).text();
            let result = (|| -> Result<(), String> {
                let factor_milli = parse_qty_to_milli(&factor_text)
                    .map_err(|_| "Factor must be a number > 0".to_string())?;
                let mut st = app_state().lock().unwrap();
                let msg = st.books_op(BooksOp::AddUnitConversion {
                    from_code: from,
                    to_code: to,
                    factor_milli,
                })?;
                st.status = msg;
                Ok(())
            })();
            match result {
                Ok(()) => {
                    self.ui
                        .text_input(cx, ids!(conv_from_input))
                        .set_text(cx, "");
                    self.ui.text_input(cx, ids!(conv_to_input)).set_text(cx, "");
                    self.ui
                        .text_input(cx, ids!(conv_factor_input))
                        .set_text(cx, "");
                }
                Err(e) => self.set_status(cx, e),
            }
            self.sync_chrome(cx);
        }
        if self.ui.button(cx, ids!(find_printers_btn)).clicked(actions) {
            let is_client = app_state().lock().unwrap().device_role == DeviceRole::Client;
            if is_client {
                self.set_status(cx, app_t("printers_host_only"));
            } else {
                print_share::find_printers_in_background();
                find_printers_armed().store(true, std::sync::atomic::Ordering::SeqCst);
                self.paint_submit_busy_chrome(cx);
                self.show_found_printers(cx);
                self.set_status(cx, app_t("printers_looking"));
            }
        }
        if self.ui.button(cx, ids!(find_printers_cancel)).clicked(actions) {
            print_share::cancel_find_printers();
            self.paint_submit_busy_chrome(cx);
        }
        for (format_id, idle, active) in [
            (
                print_share::FORMAT_KOT,
                ids!(printer_mode_thermal),
                ids!(printer_mode_thermal_on),
            ),
            (
                print_share::FORMAT_STANDARD_PORTRAIT,
                ids!(printer_mode_standard),
                ids!(printer_mode_standard_on),
            ),
            (
                print_share::FORMAT_STANDARD_LANDSCAPE,
                ids!(printer_mode_landscape),
                ids!(printer_mode_landscape_on),
            ),
        ] {
            if self.choice_chip_clicked(cx, actions, idle, active) {
                let is_client = app_state().lock().unwrap().device_role == DeviceRole::Client;
                if is_client {
                    self.set_status(cx, app_t("printers_host_only"));
                } else {
                    let result = (|| -> Result<(), String> {
                        let mut st = app_state().lock().unwrap();
                        let key = parse_courier_route_key(&st.printer_route_key);
                        st.printer_draft.set_route_format(key, format_id);
                        if let Some(base) = st.printers_base() {
                            print_share::save_device_printers(&base, &st.printer_draft)?;
                        }
                        Ok(())
                    })();
                    if let Err(e) = result {
                        self.set_status(cx, e);
                    }
                    self.sync_chrome(cx);
                }
            }
        }
        if self.ui.button(cx, ids!(printer_format_custom)).clicked(actions) {
            let is_client = app_state().lock().unwrap().device_role == DeviceRole::Client;
            if is_client {
                self.set_status(cx, app_t("printers_host_only"));
            } else {
                let result = (|| -> Result<String, String> {
                    let mut st = app_state().lock().unwrap();
                    let key = parse_courier_route_key(&st.printer_route_key);
                    let from = st.printer_draft.format_id_for(key);
                    let label = st.t("printer_format_custom_label");
                    let id = st.printer_draft.add_format_from(&from, &label);
                    st.printer_draft.set_route_format(key, &id);
                    if let Some(base) = st.printers_base() {
                        print_share::save_device_printers(&base, &st.printer_draft)?;
                    }
                    Ok(st.t("printer_format_custom_added"))
                })();
                match result {
                    Ok(msg) => self.set_status(cx, msg),
                    Err(e) => self.set_status(cx, e),
                }
                self.sync_chrome(cx);
            }
        }
        if self.ui.button(cx, ids!(printer_add_cancel)).clicked(actions) {
            // Legacy Cancel (async add removed) — clear any stuck busy flag.
            printer_add_cancel_flag().store(true, std::sync::atomic::Ordering::SeqCst);
            printer_add_busy().store(false, std::sync::atomic::Ordering::SeqCst);
            clear_books_work_status();
            self.paint_submit_busy_chrome(cx);
        }
        // Add/Remove save printers.json on this thread — same as Save printers.
        // Background + busy set_text froze Settings ("Adding printer…" forever).
        // Host-only: a Client must not write shop-wide printers.json.
        if self.ui.button(cx, ids!(printer_add)).clicked(actions) {
            let is_client = app_state().lock().unwrap().device_role == DeviceRole::Client;
            if is_client {
                self.set_status(cx, app_t("printers_host_only"));
            } else {
                let label = self.ui.text_input(cx, ids!(printer_label_input)).text();
                let target = self.ui.text_input(cx, ids!(printer_target_input)).text();
                let result = {
                    let mut st = app_state().lock().unwrap();
                    st.printer_draft.add_printer(&label, &target);
                    match st.printers_base().as_deref() {
                        Some(base) => print_share::save_device_printers(base, &st.printer_draft)
                            .map(|()| st.t("printers_saved")),
                        None => Err("No store path to save printers".into()),
                    }
                };
                self.ui.text_input(cx, ids!(printer_label_input)).set_text(cx, "");
                self.ui.text_input(cx, ids!(printer_target_input)).set_text(cx, "");
                printer_add_busy().store(false, std::sync::atomic::Ordering::SeqCst);
                clear_books_work_status();
                match result {
                    Ok(msg) | Err(msg) => self.set_status(cx, msg),
                }
                self.paint_submit_busy_chrome(cx);
                self.sync_chrome(cx);
            }
        }
        if self.ui.button(cx, ids!(printer_remove)).clicked(actions) {
            let is_client = app_state().lock().unwrap().device_role == DeviceRole::Client;
            if is_client {
                self.set_status(cx, app_t("printers_host_only"));
            } else {
                let result = {
                    let mut st = app_state().lock().unwrap();
                    let id = st.printer_draft.printers.last().map(|p| p.id.clone());
                    if let Some(id) = id {
                        st.printer_draft.remove_printer(&id);
                    }
                    match st.printers_base().as_deref() {
                        Some(base) => print_share::save_device_printers(base, &st.printer_draft)
                            .map(|()| st.t("printers_saved")),
                        None => Err("No store path to save printers".into()),
                    }
                };
                printer_add_busy().store(false, std::sync::atomic::Ordering::SeqCst);
                clear_books_work_status();
                match result {
                    Ok(msg) | Err(msg) => self.set_status(cx, msg),
                }
                self.paint_submit_busy_chrome(cx);
                self.sync_chrome(cx);
            }
        }
        if self.ui.button(cx, ids!(route_add)).clicked(actions)
            || self
                .ui
                .text_input(cx, ids!(route_add_printer_input))
                .returned(actions)
                .is_some()
        {
            let is_client = app_state().lock().unwrap().device_role == DeviceRole::Client;
            if is_client {
                self.set_status(cx, app_t("printers_host_only"));
            } else {
                let pick = self.ui.text_input(cx, ids!(route_add_printer_input)).text();
                match self.assign_printer_to_focused_route(cx, &pick) {
                    Ok(msg) => self.set_status(cx, msg),
                    Err(e) => self.set_status(cx, e),
                }
                self.sync_chrome(cx);
            }
        }
        if self.ui.button(cx, ids!(route_up)).clicked(actions)
            || self.ui.button(cx, ids!(route_down)).clicked(actions)
            || self.ui.button(cx, ids!(route_remove)).clicked(actions)
            || self.ui.button(cx, ids!(route_clear)).clicked(actions)
        {
            let is_client = app_state().lock().unwrap().device_role == DeviceRole::Client;
            if is_client {
                self.set_status(cx, app_t("printers_host_only"));
            } else {
                let up = self.ui.button(cx, ids!(route_up)).clicked(actions);
                let down = self.ui.button(cx, ids!(route_down)).clicked(actions);
                let remove = self.ui.button(cx, ids!(route_remove)).clicked(actions);
                let clear = self.ui.button(cx, ids!(route_clear)).clicked(actions);
                let result = (|| -> Result<(), String> {
                    let mut st = app_state().lock().unwrap();
                    let key_str = st.printer_route_key.clone();
                    let key = parse_courier_route_key(&key_str);
                    let route = st.printer_draft.route_mut(key);
                    if clear {
                        route.clear();
                    } else if remove {
                        route.pop();
                    } else if up && route.len() >= 2 {
                        let i = route.len() - 1;
                        route.swap(i - 1, i);
                    } else if down && route.len() >= 2 {
                        route.swap(0, 1);
                    }
                    if let Some(base) = st.printers_base() {
                        print_share::save_device_printers(&base, &st.printer_draft)?;
                    }
                    Ok(())
                })();
                if let Err(e) = result {
                    self.set_status(cx, e);
                }
                self.sync_chrome(cx);
            }
        }
        for (mm, idle, on) in [
            (58u32, ids!(job_width_58), ids!(job_width_58_on)),
            (80, ids!(job_width_80), ids!(job_width_80_on)),
            (100, ids!(job_width_100), ids!(job_width_100_on)),
            (210, ids!(job_width_210), ids!(job_width_210_on)),
        ] {
            if self.choice_chip_clicked(cx, actions, idle, on) {
                self.ui
                    .text_input(cx, ids!(job_width_input))
                    .set_text(cx, &mm.to_string());
                if let Err(e) = self.apply_focused_job(None, None, Some(mm), None) {
                    self.set_status(cx, e);
                }
                self.sync_chrome(cx);
            }
        }
        if let Some(text) = self
            .ui
            .text_input(cx, ids!(job_width_input))
            .changed(actions)
        {
            if let Ok(mm) = text.trim().parse::<u32>() {
                if (40..=210).contains(&mm) {
                    let current = {
                        let st = app_state().lock().unwrap();
                        let key = parse_courier_route_key(&st.printer_route_key);
                        st.printer_draft.format_for(key).shown_content_width_mm()
                    };
                    if mm != current {
                        if let Err(e) = self.apply_focused_job(None, None, Some(mm), None) {
                            self.set_status(cx, e);
                        }
                        self.sync_chrome(cx);
                    }
                }
            }
        }
        if self
            .choice_chip_clicked(cx, actions, ids!(job_layout_portrait), ids!(job_layout_portrait_on))
        {
            if let Err(e) = self.apply_focused_job(Some(false), None, None, None) {
                self.set_status(cx, e);
            }
            self.sync_chrome(cx);
        }
        if self.choice_chip_clicked(
            cx,
            actions,
            ids!(job_layout_landscape),
            ids!(job_layout_landscape_on),
        ) {
            if let Err(e) = self.apply_focused_job(Some(true), None, None, None) {
                self.set_status(cx, e);
            }
            self.sync_chrome(cx);
        }
        for (delivery, idle, on) in [
            (
                print_share::DELIVERY_SYSTEM_SPOOLER,
                ids!(job_deliv_os),
                ids!(job_deliv_os_on),
            ),
            (
                print_share::DELIVERY_ESCPOS,
                ids!(job_deliv_escpos),
                ids!(job_deliv_escpos_on),
            ),
        ] {
            if self.choice_chip_clicked(cx, actions, idle, on) {
                if let Err(e) = self.apply_focused_job(None, Some(delivery), None, None) {
                    self.set_status(cx, e);
                }
                self.sync_chrome(cx);
            }
        }
        // Width and size save themselves a moment after typing stops.
        if self.ui.text_input(cx, ids!(job_width_input)).changed(actions).is_some()
            || self.ui.text_input(cx, ids!(job_size_input)).changed(actions).is_some()
        {
            self.schedule_format_autosave(cx);
        }
        // Where the job sits on its paper: the 3 × 3 grid under the preview's
        // printer (owner, 2026-11-17) — a picture of the paper, so left is
        // the paper's left in every language.
        {
            let mut picked = None;
            for (down, row) in job_place_cells().into_iter().enumerate() {
                for (across, (idle, on)) in row.into_iter().enumerate() {
                    if self.choice_chip_clicked(cx, actions, idle, on) {
                        picked = Some((down, across));
                    }
                }
            }
            if let Some((down, across)) = picked {
                if let Err(e) = self.apply_focused_job_place(os_paper::Place::new(down as u8, across as u8)) {
                    self.set_status(cx, e);
                }
                self.sync_chrome(cx);
            }
        }
        // The job preview's printer: which saved printer's paper it is drawn on.
        if self.ui.button(cx, ids!(job_preview_paper_dd)).clicked(actions) {
            {
                let mut st = app_state().lock().unwrap();
                if st.suggest_open == Some(SuggestField::JobPreviewPaper) {
                    st.suggest_open = None;
                } else {
                    // A driver that could not be read is asked again.
                    os_paper::forget_failed();
                    st.open_suggest(SuggestField::JobPreviewPaper, "");
                }
            }
            self.sync_job_preview(cx);
            self.ui
                .widget(cx, SuggestField::JobPreviewPaper.list())
                .redraw(cx);
        }
        // Settings → Printers: tap a printer to open its paper where it sits;
        // tap it again to close it (docs/PRINTER.md § Paper and preview).
        let mut tapped: Option<usize> = None;
        for part in [ids!(printers_rows), ids!(printers_after_rows)] {
            let widget = self.ui.widget(cx, part);
            let list = widget.portal_list(cx, ids!(list));
            for (item_id, item) in list.items_with_actions(actions) {
                if item.button(cx, ids!(row)).clicked(actions)
                    || item.button(cx, ids!(row_on)).clicked(actions)
                {
                    tapped = widget
                        .borrow::<PrinterPaperRows>()
                        .map(|rows| rows.printer_index(item_id));
                }
            }
        }
        if let Some(i) = tapped {
            {
                let mut st = app_state().lock().unwrap();
                let id = st.printer_draft.printers.get(i).map(|p| p.id.clone());
                st.printer_paper_open = if st.printer_paper_open == id { None } else { id };
            }
            self.paint_printer_rows(cx);
        }
        // Its Width / Length: saved as soon as both read as a paper (a blank
        // length is a roll); half-typed or out-of-range text is left alone.
        // Saving configures the print queue too.
        let w_typed = self.ui.text_input(cx, ids!(printer_paper_w_input)).changed(actions).is_some();
        let l_typed = self.ui.text_input(cx, ids!(printer_paper_l_input)).changed(actions).is_some();
        if w_typed || l_typed {
            let read = |s: String| -> Option<f64> {
                let t = s.trim().replace(',', ".");
                if t.is_empty() {
                    return Some(0.0);
                }
                t.parse::<f64>().ok().filter(|v| v.is_finite())
            };
            let w = read(self.ui.text_input(cx, ids!(printer_paper_w_input)).text());
            let l = read(self.ui.text_input(cx, ids!(printer_paper_l_input)).text());
            let saved = {
                let mut st = app_state().lock().unwrap();
                let open = st.printer_paper_open.clone();
                match (open, w, l) {
                    (Some(id), Some(w), Some(l))
                        if st.device_role != DeviceRole::Client
                            && st.printer_draft.set_printer_paper_mm(&id, w, l) =>
                    {
                        match st.printers_base() {
                            Some(base) => print_share::save_device_printers(&base, &st.printer_draft)
                                .map(|()| true),
                            None => Err("Storage not ready".to_string()),
                        }
                    }
                    _ => Ok(false),
                }
            };
            match saved {
                Ok(true) => {
                    self.paint_printer_rows(cx);
                    self.sync_job_preview(cx);
                }
                Ok(false) => {}
                Err(e) => self.set_status(cx, e),
            }
        }
        // Its head width in dots (ESC/POS): typed, or tapped as one of the
        // three common heads. Blank clears it; a half-typed or out-of-range
        // number is left alone (as the paper above). docs/PRINTER.md.
        {
            let chip = [(ids!(head_dots_384), 384u32), (ids!(head_dots_576), 576), (ids!(head_dots_832), 832)]
                .into_iter()
                .find(|(id, _)| self.ui.button(cx, *id).clicked(actions))
                .map(|(_, dots)| dots);
            let typed = self.ui.text_input(cx, ids!(printer_head_input)).changed(actions).is_some();
            let dots = match chip {
                Some(d) => Some(d),
                None if typed => {
                    let t = self.ui.text_input(cx, ids!(printer_head_input)).text();
                    let t = t.trim();
                    if t.is_empty() { Some(0) } else { t.parse::<u32>().ok() }
                }
                None => None,
            };
            if let Some(dots) = dots {
                let saved = {
                    let mut st = app_state().lock().unwrap();
                    match st.printer_paper_open.clone() {
                        Some(id)
                            if st.device_role != DeviceRole::Client
                                && st.printer_draft.set_printer_head_dots(&id, dots) =>
                        {
                            match st.printers_base() {
                                Some(base) => print_share::save_device_printers(&base, &st.printer_draft)
                                    .map(|()| true),
                                None => Err("Storage not ready".to_string()),
                            }
                        }
                        _ => Ok(false),
                    }
                };
                match saved {
                    Ok(true) => {
                        if chip.is_some() {
                            // A tap shows its number at once (never under typing).
                            self.ui.text_input(cx, ids!(printer_head_input)).set_text(cx, &dots.to_string());
                        }
                        self.paint_printer_rows(cx);
                    }
                    Ok(false) => {}
                    Err(e) => self.set_status(cx, e),
                }
            }
        }
        if self.ui.button(cx, ids!(job_format_test)).clicked(actions) {
            self.print_focused_job_sample(cx);
        }
        if self.ui.button(cx, ids!(printers_save)).clicked(actions) {
            let is_client = app_state().lock().unwrap().device_role == DeviceRole::Client;
            if is_client {
                self.set_status(cx, app_t("printers_host_only"));
            } else {
                let result = {
                    let st = app_state().lock().unwrap();
                    let printers = st.printer_draft.clone();
                    match st.printers_base().as_deref() {
                        Some(base) => print_share::save_device_printers(base, &printers)
                            .map(|()| st.t("printers_saved")),
                        None => Err("Storage not ready".to_string()),
                    }
                };
                match result {
                    Ok(msg) | Err(msg) => self.set_status(cx, msg),
                }
                self.sync_chrome(cx);
            }
        }
        if self.ui.button(cx, ids!(print_test_btn)).clicked(actions) {
            let is_client = app_state().lock().unwrap().device_role == DeviceRole::Client;
            if is_client {
                let result = (|| -> Result<String, String> {
                    let mut st = app_state().lock().unwrap();
                    let route_key = st.printer_route_key.clone();
                    st.books_op(BooksOp::PrintTestPage { route_key })
                })();
                match result {
                    Ok(msg) => self.set_status(cx, msg),
                    Err(e) => self.set_status(cx, e),
                }
            } else {
                let (dir, msg, own, target_desc) = {
                    let st = app_state().lock().unwrap();
                    let mut own: String = st.venue_title.trim().to_string();
                    let phrase = st.t("print_test_page");
                    if phrase != "Print a test page" {
                        own = format!("{own}\n{phrase}");
                    }
                    let own = own.trim().lines().map(|l| format!("{l}\n")).collect::<String>();
                    let targets = st.printer_draft.targets_for(print_share::RouteKey::Receipt);
                    let desc = targets
                        .first()
                        .map(print_share::describe)
                        .or_else(|| {
                            st.printer_draft
                                .printers
                                .first()
                                .map(|p| print_share::describe(&print_share::parse_target(&p.target)))
                        })
                        .unwrap_or_else(|| "No printer".into());
                    (st.data_base.clone(), st.t("test_page_sent"), own, desc)
                };
                let when = {
                    let st = app_state().lock().unwrap();
                    st.fiscal.format_now()
                };
                let page = format!(
                    "{app} - test page\n{own}{target_desc}\n{when}\n\nIf you can read this, printing works here.\n",
                    app = store::APP_LABEL,
                );
                match print_share::print_text(print_share::PrintKind::Receipt, &page, dir.as_deref()) {
                    Ok(_) => self.set_status(cx, msg),
                    Err(e) => self.set_status(cx, e),
                }
            }
        }
        if self.ui.button(cx, ids!(measure_save)).clicked(actions) {
            let dim = self.ui.text_input(cx, ids!(measure_dim_input)).text();
            let weight = self.ui.text_input(cx, ids!(measure_weight_input)).text();
            let divisor_text = self.ui.text_input(cx, ids!(measure_divisor_input)).text();
            let slab_text = self.ui.text_input(cx, ids!(measure_slab_input)).text();
            let parsed = (|| -> Result<domain::BookingMeasureSettings, String> {
                let st = app_state().lock().unwrap();
                let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
                let mut settings = store.booking_measure_settings();
                if !dim.trim().is_empty() {
                    settings.dim_unit = dim.trim().to_ascii_lowercase();
                }
                if !weight.trim().is_empty() {
                    settings.weight_unit = weight.trim().to_ascii_lowercase();
                }
                if !divisor_text.trim().is_empty() {
                    settings.volumetric_divisor = booking::parse_positive(&divisor_text)
                        .filter(|d| *d > precise::ZERO)
                        .ok_or_else(|| "Volumetric divisor must be a number > 0".to_string())?;
                }
                if !slab_text.trim().is_empty() {
                    settings.slab_kg = booking::parse_positive(&slab_text)
                        .filter(|d| *d > precise::ZERO)
                        .ok_or_else(|| "Slab must be a number > 0 (in kg)".to_string())?;
                }
                Ok(settings)
            })();
            match parsed {
                Ok(settings) => {
                    self.apply_measure_settings(cx, settings);
                    self.ui
                        .text_input(cx, ids!(measure_dim_input))
                        .set_text(cx, "");
                    self.ui
                        .text_input(cx, ids!(measure_weight_input))
                        .set_text(cx, "");
                    self.ui
                        .text_input(cx, ids!(measure_divisor_input))
                        .set_text(cx, "");
                    self.ui
                        .text_input(cx, ids!(measure_slab_input))
                        .set_text(cx, "");
                }
                Err(e) => self.set_status(cx, e),
            }
            self.sync_chrome(cx);
        }
        if self.ui.button(cx, ids!(venue_brand_save)).clicked(actions) {
            self.save_venue_brand(cx);
        }
        if self.ui.button(cx, ids!(print_stamp_pick)).clicked(actions) {
            let dialog = FileDialog::new()
                .set_title("Choose receipt stamp".into())
                .add_filter(
                    "Images".into(),
                    vec![
                        "webp".into(),
                        "png".into(),
                        "jpg".into(),
                        "jpeg".into(),
                    ],
                )
                .set_id(live_id!(print_stamp_pick));
            cx.open_select_file_dialog(dialog);
            self.set_status(cx, "Opening stamp picker…");
        }
        if self.ui.button(cx, ids!(print_stamp_clear)).clicked(actions) {
            let outcome = (|| -> Result<String, String> {
                let mut st = app_state().lock().unwrap();
                st.books_op(BooksOp::ClearReceiptStamp)
            })();
            match outcome {
                Ok(m) => self.set_status(cx, m),
                Err(e) => self.set_status(cx, e),
            }
            self.sync_chrome(cx);
        }
        if self.ui.button(cx, ids!(print_qr_pick)).clicked(actions) {
            let dialog = FileDialog::new()
                .set_title("Choose payment QR".into())
                .add_filter(
                    "Images".into(),
                    vec![
                        "webp".into(),
                        "png".into(),
                        "jpg".into(),
                        "jpeg".into(),
                    ],
                )
                .set_id(live_id!(print_qr_pick));
            cx.open_select_file_dialog(dialog);
            self.set_status(cx, "Opening payment QR picker…");
        }
        if self.ui.button(cx, ids!(print_qr_clear)).clicked(actions) {
            let outcome = (|| -> Result<String, String> {
                let mut st = app_state().lock().unwrap();
                st.books_op(BooksOp::ClearPaymentQr)
            })();
            match outcome {
                Ok(m) => self.set_status(cx, m),
                Err(e) => self.set_status(cx, e),
            }
            self.sync_chrome(cx);
        }
        if self.ui.button(cx, ids!(awb_pool_add)).clicked(actions) {
            let carrier = self.ui.text_input(cx, ids!(awb_pool_carrier_input)).text();
            let start_t = self.ui.text_input(cx, ids!(awb_pool_start_input)).text();
            let end_t = self.ui.text_input(cx, ids!(awb_pool_end_input)).text();
            let prefix = self.ui.text_input(cx, ids!(awb_pool_prefix_input)).text();
            let label = self.ui.text_input(cx, ids!(awb_pool_label_input)).text();
            let outcome = (|| -> Result<String, String> {
                let mut st = app_state().lock().unwrap();
                let start_n: i64 = start_t
                    .trim()
                    .parse()
                    .map_err(|_| "Start no. must be a number".to_string())?;
                let end_n: i64 = end_t
                    .trim()
                    .parse()
                    .map_err(|_| "End no. must be a number".to_string())?;
                st.books_op(BooksOp::AddAwbPool {
                    carrier,
                    prefix,
                    start_n,
                    end_n,
                    label,
                })
            })();
            match outcome {
                Ok(m) => self.set_status(cx, m),
                Err(e) => self.set_status(cx, e),
            }
            self.sync_chrome(cx);
        }
        for btn in [ids!(reports_bill_chase), ids!(credit_bill_chase)] {
            if self.ui.button(cx, btn).clicked(actions) {
                let text = (|| -> Result<String, String> {
                    let st = app_state().lock().unwrap();
                    let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
                    store.pending_bills_chase_text()
                })();
                match text {
                    Ok(t) => {
                        let rows: Vec<ReportRow> = t
                            .lines()
                            .map(|l| ReportRow::Line(l.to_string()))
                            .collect();
                        self.set_report_rows(cx, ids!(reports_label), rows);
                        self.copy_text_to_clipboard(cx, &t);
                        self.set_status(cx, "Chase list shown · also copied");
                        let mut st = app_state().lock().unwrap();
                        st.nav_back.clear();
                        st.nav_forward.clear();
                        st.screen = Screen::Reports;
                        st.reports_nav = ReportsNav::Bank;
                    }
                    Err(e) => self.set_status(cx, e),
                }
                self.sync_chrome(cx);
            }
        }
        if self.ui.button(cx, ids!(reports_month_mix)).clicked(actions) {
            let ym = chrono::Local::now().format("%Y-%m").to_string();
            let text = (|| -> Result<String, String> {
                let st = app_state().lock().unwrap();
                let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
                store.month_mix_report_text(&ym)
            })();
            match text {
                Ok(t) => {
                    let rows: Vec<ReportRow> = t
                        .lines()
                        .map(|l| ReportRow::Line(l.to_string()))
                        .collect();
                    self.set_report_rows(cx, ids!(reports_label), rows);
                    self.copy_text_to_clipboard(cx, &t);
                    self.set_status(cx, format!("Month mix {ym} · copied"));
                }
                Err(e) => self.set_status(cx, e),
            }
            self.sync_chrome(cx);
        }
        if self.ui.button(cx, ids!(csv_copy_gst_month)).clicked(actions) {
            let ym = chrono::Local::now().format("%Y-%m").to_string();
            let text = (|| -> Result<String, String> {
                let st = app_state().lock().unwrap();
                let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
                store.month_gst_summary_csv(&ym)
            })();
            match text {
                Ok(t) => {
                    self.copy_text_to_clipboard(cx, &t);
                    self.set_status(cx, format!("Month GST CSV {ym} copied — for your CA"));
                }
                Err(e) => self.set_status(cx, e),
            }
        }
        if self.ui.button(cx, ids!(venue_icon_pick)).clicked(actions) {
            self.pick_venue_icon(cx);
        }
        if self.ui.button(cx, ids!(venue_icon_clear)).clicked(actions) {
            self.clear_venue_icon(cx);
        }
        if self.ui.button(cx, ids!(onboard_icon_pick)).clicked(actions) {
            self.pick_onboard_icon(cx);
        }

        self.handle_diag_actions(cx, actions);
        if self.ui.button(cx, ids!(backup_btn)).clicked(actions) {
            // VACUUM INTO can take seconds on a busy shop — never block the UI.
            // Owner or Backup screen only (Sales Settings alone is not enough).
            let job = (|| -> Result<(PathBuf, PathBuf), String> {
                let st = app_state().lock().unwrap();
                let actor = st
                    .session
                    .as_ref()
                    .ok_or_else(|| "Sign in required".to_string())?;
                if !actor.is_owner() && !actor.can_access_backup() {
                    return Err("Not allowed to create a backup".into());
                }
                let store = st.store.as_ref().ok_or_else(|| "No store".to_string())?;
                let dest = default_backup_path()?;
                Ok((store.db_path().to_path_buf(), dest))
            })();
            match job {
                Ok((db, dest)) => {
                    self.set_status(cx, "Creating backup…");
                    self.paint_submit_busy_chrome(cx);
                    backup_job(db, dest);
                }
                Err(e) => self.set_status(cx, e),
            }
        }
        for cancel_id in [
            ids!(backup_cancel),
            ids!(restore_cancel),
            ids!(backup_copy_cancel),
            ids!(csv_import_cancel),
        ] {
            if self.ui.button(cx, cancel_id).clicked(actions) {
                request_books_job_cancel();
                self.paint_submit_busy_chrome(cx);
            }
        }

        if self.ui.button(cx, ids!(restore_btn)).clicked(actions) {
            // Owner only (plus server host) — Backup Settings alone is not enough.
            let gate = {
                let st = app_state().lock().unwrap();
                if let Err(e) = st.require_server_host("Restore a backup") {
                    Err(e)
                } else if !st.session.as_ref().is_some_and(|a| a.is_owner()) {
                    Err(st.t("restore_owner_only"))
                } else {
                    Ok((
                        st.store.as_ref().map(|s| s.auto_backup_dir()),
                        st.t("restore_backup"),
                    ))
                }
            };
            match gate {
                Err(e) => self.set_status(cx, e),
                Ok((start, title)) => {
                    let mut dialog = FileDialog::new()
                        .set_title(title)
                        .add_filter("Backups".into(), vec!["sqlite3".into()])
                        .set_id(live_id!(restore_pick));
                    if let Some(dir) = start {
                        dialog = dialog.set_location(dir);
                    }
                    cx.open_select_file_dialog(dialog);
                }
            }
        }

        if self.ui.button(cx, ids!(wipe_trading)).clicked(actions)
            || self.ui.button(cx, ids!(wipe_trading_on)).clicked(actions)
        {
            let mut st = app_state().lock().unwrap();
            st.wipe_sel_trading = !st.wipe_sel_trading;
            drop(st);
            self.paint_wipe_data_chrome(cx);
        }
        if self.ui.button(cx, ids!(wipe_schema)).clicked(actions)
            || self.ui.button(cx, ids!(wipe_schema_on)).clicked(actions)
        {
            let mut st = app_state().lock().unwrap();
            st.wipe_sel_schema = !st.wipe_sel_schema;
            drop(st);
            self.paint_wipe_data_chrome(cx);
        }
        if self.ui.button(cx, ids!(wipe_ui)).clicked(actions)
            || self.ui.button(cx, ids!(wipe_ui_on)).clicked(actions)
        {
            let mut st = app_state().lock().unwrap();
            st.wipe_sel_ui = !st.wipe_sel_ui;
            drop(st);
            self.paint_wipe_data_chrome(cx);
        }
        if self.ui.button(cx, ids!(wipe_data_btn)).clicked(actions) {
            match self.apply_owner_local_wipe(cx) {
                Ok(msg) => {
                    // A refusal shown a moment ago (wrong / missing PIN) is answered.
                    self.clear_snack(cx);
                    self.set_status(cx, msg);
                }
                Err(e) => self.show_refusal(cx, e),
            }
        }
    }

    /// Assign a pool printer to the focused Receipt/Label place (append Output;
    /// one printer once — first that works order).
    fn assign_printer_to_focused_route(
        &mut self,
        cx: &mut Cx,
        label_or_id: &str,
    ) -> Result<String, String> {
        let _ = cx;
        let pick = label_or_id.trim();
        let mut st = app_state().lock().unwrap();
        if pick.is_empty() {
            return Err("Add a printer above, then pick its name here".into());
        }
        let key = parse_courier_route_key(&st.printer_route_key);
        let Some(pid) = st
            .printer_draft
            .printers
            .iter()
            .find(|p| p.label.eq_ignore_ascii_case(pick) || p.id == pick)
            .map(|p| p.id.clone())
        else {
            return Err("No printer with that name — pick one from the list".into());
        };
        let route = st.printer_draft.route_mut(key);
        if !route.iter().any(|id| id == &pid) {
            route.push(pid);
        }
        if let Some(base) = st.printers_base() {
            print_share::save_device_printers(&base, &st.printer_draft)?;
        }
        Ok(st.t("printers_saved"))
    }
}
