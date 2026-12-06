impl App {
fn paint_chrome(&mut self, cx: &mut Cx) {
        let lang = app_state().lock().unwrap().locale.language.clone();
        let s = |key: &str| locale::t(&lang, key);
        // Short chrome labels for bottom chips + rail (wrap, no ellipsis).
        // Page titles stay long (`items` = "Rates & services"); chrome uses `nav_items`.
        let books = s("books");
        let sell = s("sell");
        let buy = s("buy");
        let rates = s("nav_items");
        let board = s("nav_board");
        let sales = s("sales");
        let day_close = s("day_close");
        let reports = s("nav_reports");
        let inventory = s("inventory");
        let branches = s("branches");
        let credit = s("credit");
        let team = s("team");
        let settings = s("nav_settings");
        let lock = s("nav_lock");
        let riders = s("riders");
        // Slots pack preference + rights (must match paint_nav_tabs).
        let order = current_nav_chrome_order();
        let label_for = |tab: NavTab| -> &str {
            match tab {
                NavTab::Books => &books,
                NavTab::Sell => &sell,
                NavTab::Board => &board,
                NavTab::Buy => &buy,
                NavTab::Rates => &rates,
                NavTab::Ops => "Ops",
                NavTab::Cod => "COD",
                NavTab::Riders => &riders,
                NavTab::Sales => &sales,
                NavTab::DayClose => &day_close,
                NavTab::Reports => &reports,
                NavTab::Inventory => &inventory,
                NavTab::Branches => &branches,
                NavTab::Credit => &credit,
                NavTab::Team => &team,
                NavTab::Settings => &settings,
                NavTab::Lock => &lock,
                _ => "",
            }
        };
        for pairs in [self.bottom_nav_pairs(), self.rail_nav_pairs()] {
            for (slot, (idle, on)) in pairs.iter().enumerate() {
                if let Some(tab) = order.get(slot).copied() {
                    // A Settings section reads its Settings-list name.
                    let name = match label_for(tab) {
                        "" => nav_tab_label(tab, &lang),
                        l => l.to_string(),
                    };
                    let caption = nav_tab_caption(tab, &name);
                    self.ui.button(cx, idle).set_text(cx, &caption);
                    self.ui.button(cx, on).set_text(cx, &caption);
                }
            }
        }
        self.paint_nav_icons(cx, &order);
        self.paint_sidebar_settings_icons(cx);
        self.ui
            .button(cx, ids!(more_items))
            .set_text(cx, &s("items"));
        self.ui
            .button(cx, ids!(more_sales))
            .set_text(cx, &s("sales_refunds"));
        self.ui
            .button(cx, ids!(more_day_close))
            .set_text(cx, &s("day_close"));
        self.ui
            .button(cx, ids!(more_reports))
            .set_text(cx, &s("reports_expenses"));
        self.ui
            .button(cx, ids!(more_inventory))
            .set_text(cx, &s("inventory_stock"));
        self.ui
            .button(cx, ids!(more_branches))
            .set_text(cx, &s("branches_org"));
        self.ui
            .button(cx, ids!(more_credit))
            .set_text(cx, &s("credit_customers"));
        self.ui
            .button(cx, ids!(more_team))
            .set_text(cx, &s("team_pins"));
        self.ui
            .button(cx, ids!(more_settings))
            .set_text(cx, &s("backup_settings"));
        self.ui
            .button(cx, ids!(more_lock))
            .set_text(cx, &s("lock_app"));
        self.ui
            .button(cx, ids!(books_to_sell))
            .set_text(cx, &s("sell_money_in"));
        self.ui
            .button(cx, ids!(books_to_buy))
            .set_text(cx, &s("buy_money_out"));
        self.ui
            .button(cx, ids!(books_day_close))
            .set_text(cx, &s("day_close"));
        self.ui
            .button(cx, ids!(books_reports))
            .set_text(cx, &s("reports_expenses"));
        self.ui
            .button(cx, ids!(books_credit))
            .set_text(cx, &s("credit_customers"));
        // Same rights as chrome peers — hide hub jumps the person cannot open.
        {
            let caps = nav_caps_from(&app_state().lock().unwrap());
            let sales_ops = caps.sales || caps.is_owner;
            self.ui
                .view(cx, ids!(books_to_sell_slot))
                .set_visible(cx, caps.sell);
            self.ui
                .view(cx, ids!(books_to_buy_slot))
                .set_visible(cx, caps.buy_ok());
            self.ui
                .view(cx, ids!(books_day_close_slot))
                .set_visible(cx, sales_ops);
            self.ui
                .view(cx, ids!(books_reports_slot))
                .set_visible(cx, sales_ops);
            self.ui
                .view(cx, ids!(books_credit_slot))
                .set_visible(cx, caps.credit);
        }
        self.ui
            .button(cx, ids!(buy_purchase))
            .set_text(cx, &s("record_purchase"));
        self.ui
            .button(cx, ids!(buy_expense_add))
            .set_text(cx, &s("add_expense"));
        self.ui
            .button(cx, ids!(buy_to_inventory))
            .set_text(cx, &s("inventory_stock"));
        {
            let help = self.ui.widget(cx, ids!(buy_help)).as_info_help();
            help.set_title(cx, &s("buy"));
            help.set_nav_icon(cx, NavTab::Buy);
            help.set_tip(&plain_display_text(&s("buy_help")));
        }
        self.ui
            .button(cx, ids!(client_pair_back))
            .set_text(cx, &s("back"));
        self.ui
            .button(cx, ids!(clear_cart))
            .set_text(cx, &s("clear"));
        self.ui
            .button(cx, ids!(pay_mix))
            .set_text(cx, &s("take_payment"));
        {
            let st = app_state().lock().unwrap();
            let declared = st.lane_declared_label();
            let owner = st.lane_owner_label();
            let lane = match st.money_lane {
                MoneyLane::Declared => &declared,
                MoneyLane::Owner => &owner,
            };
            let lane_body = st.t("money_lane_bill").replace("{lane}", lane);
            self.ui
                .widget(cx, ids!(money_lane_label))
                .set_text(cx, &plain_display_text(&lane_body));
            for path in [ids!(lane_declared), ids!(lane_declared_on)] {
                self.ui.button(cx, path).set_text(cx, &declared);
            }
            for path in [ids!(lane_owner), ids!(lane_owner_on)] {
                self.ui.button(cx, path).set_text(cx, &owner);
            }
        }
        let (editing, editing_name) = {
            let st = app_state().lock().unwrap();
            let editing = st.editing_product_id.is_some();
            let name = st.editing_product_id.as_ref().and_then(|id| {
                st.products
                    .iter()
                    .find(|product| product.id == *id)
                    .map(|product| product.name.clone())
            });
            (editing, name)
        };
        self.ui.button(cx, ids!(menu_new)).set_visible(cx, editing);
        self.ui
            .button(cx, ids!(menu_new))
            .set_text(cx, &s("new_item"));
        self.ui
            .button(cx, ids!(menu_add))
            .set_text(cx, &s(if editing { "save" } else { "add_item" }));
        self.ui.widget(cx, ids!(menu_mode_label)).set_text(
            cx,
            &plain_display_text(&match editing_name {
                Some(name) => format!("{}: {name}", s("editing_item")),
                None => s("adding_item"),
            }),
        );
        self.ui
            .button(cx, ids!(image_clear))
            .set_text(cx, &s("clear_photo"));
        self.ui
            .button(cx, ids!(image_pick))
            .set_text(cx, &s("photo"));
        self.ui
            .button(cx, ids!(party_image_clear))
            .set_text(cx, &s("clear_logo"));
        self.ui
            .button(cx, ids!(party_image_pick))
            .set_text(cx, &s("pick_logo"));
        for path in [ids!(booking_scope_domestic), ids!(booking_scope_domestic_on)] {
            self.ui.button(cx, path).set_text(cx, &s("domestic"));
        }
        for path in [ids!(booking_scope_intl), ids!(booking_scope_intl_on)] {
            self.ui.button(cx, path).set_text(cx, &s("international"));
        }
        self.ui
            .label(cx, ids!(h_booking_insurance))
            .set_text(cx, &s("insurance_label"));
        for path in [ids!(booking_insurance_no), ids!(booking_insurance_no_on)] {
            self.ui.button(cx, path).set_text(cx, &s("no_label"));
        }
        for path in [ids!(booking_insurance_yes), ids!(booking_insurance_yes_on)] {
            self.ui.button(cx, path).set_text(cx, &s("yes_label"));
        }
        self.ui
            .label(cx, ids!(h_buy_party_kind))
            .set_text(cx, &s("new_party_kind_label"));
        for path in [ids!(buy_kind_supplier), ids!(buy_kind_supplier_on)] {
            self.ui.button(cx, path).set_text(cx, &s("role_supplier"));
        }
        for path in [ids!(buy_kind_carrier), ids!(buy_kind_carrier_on)] {
            self.ui.button(cx, path).set_text(cx, &s("role_carrier"));
        }
        self.ui
            .label(cx, ids!(h_route_pick))
            .set_text(cx, &s("print_route_label"));
        for path in [ids!(route_pick_receipt), ids!(route_pick_receipt_on)] {
            self.ui.button(cx, path).set_text(cx, &s("route_receipt"));
        }
        for path in [ids!(route_pick_label), ids!(route_pick_label_on)] {
            self.ui.button(cx, path).set_text(cx, &s("route_label"));
        }
        for path in [ids!(role_owner), ids!(role_owner_on)] {
            self.ui.button(cx, path).set_text(cx, &s("owner"));
        }
        for path in [ids!(role_staff), ids!(role_staff_on)] {
            self.ui.button(cx, path).set_text(cx, &s("staff"));
        }
        self.ui
            .button(cx, ids!(lock_staff_prev))
            .set_text(cx, &s("prev"));
        self.ui
            .button(cx, ids!(lock_staff_next))
            .set_text(cx, &s("next"));
        self.ui.button(cx, ids!(pin_ok)).set_text(cx, &s("ok"));
        for path in [ids!(device_role_server), ids!(device_role_server_on)] {
            self.ui.button(cx, path).set_text(cx, &s("this_shop"));
        }
        self.ui
            .button(cx, ids!(device_role_restore))
            .set_text(cx, &s("restore_backup"));
        for path in [ids!(device_role_client), ids!(device_role_client_on)] {
            self.ui.button(cx, path).set_text(cx, &s("extra_till"));
        }
        self.ui
            .button(cx, ids!(customer_clear))
            .set_text(cx, &s("clear"));
        self.ui
            .button(cx, ids!(undo_snack_btn))
            .set_text(cx, &s("undo"));
        self.ui
            .button(cx, ids!(inv_adjust_minus))
            .set_text(cx, &s("stock_minus"));
        self.ui
            .button(cx, ids!(inv_adjust_plus))
            .set_text(cx, &s("stock_plus"));
        self.ui
            .button(cx, ids!(inv_track))
            .set_text(cx, &s("start_tracking"));
        self.ui
            .button(cx, ids!(inv_purchase))
            .set_text(cx, &s("record_purchase"));
        self.ui
            .button(cx, ids!(settle_cash))
            .set_text(cx, &s("settle_cash"));
        self.ui
            .button(cx, ids!(settle_card))
            .set_text(cx, &s("settle_card"));
        self.ui
            .button(cx, ids!(amend_pay_cash))
            .set_text(cx, &s("cash"));
        self.ui
            .button(cx, ids!(amend_pay_card))
            .set_text(cx, &s("card"));
        {
            let help = self.ui.widget(cx, ids!(items_help_label)).as_info_help();
            help.set_title(cx, &s("items"));
            help.set_nav_icon(cx, NavTab::Rates);
            help.set_tip(&plain_display_text(&s("items_help")));
        }
        {
            let help = self.ui.widget(cx, ids!(more_help)).as_info_help();
            help.set_title(cx, &s("more"));
            help.set_nav_icon(cx, NavTab::Rates);
            help.set_tip(&plain_display_text(&s("more_help_moklanjo")));
        }
        {
            let help = self.ui.widget(cx, ids!(books_help)).as_info_help();
            help.set_title(cx, &s("books"));
            help.set_nav_icon(cx, NavTab::Books);
            help.set_tip(&plain_display_text(&s("books_help")));
        }
        {
            let help = self.ui.widget(cx, ids!(sales_help)).as_info_help();
            help.set_title(cx, &s("sales"));
            help.set_nav_icon(cx, NavTab::Sales);
            help.set_tip(&plain_display_text(&s("amend_help")));
        }
        {
            let help = self.ui.widget(cx, ids!(credit_help)).as_info_help();
            help.set_title(cx, &s("credit"));
            help.set_nav_icon(cx, NavTab::Credit);
            help.set_tip(&plain_display_text(&s("credit_help")));
        }
        self.ui
            .text_input(cx, ids!(credit_add_kind))
            .set_empty_text(cx, s("party_kind_ph"));
        {
            let help = self.ui.widget(cx, ids!(team_help)).as_info_help();
            help.set_title(cx, &s("team"));
            help.set_nav_icon(cx, NavTab::Team);
            help.set_tip(&plain_display_text(&s("team_owner_help")));
        }
        {
            let help = self.ui.widget(cx, ids!(settings_help)).as_info_help();
            help.set_title(cx, &s("nav_settings"));
            help.set_nav_icon(cx, NavTab::Settings);
            // One list of nav items now: how to open, order and show them.
            help.set_tip(&plain_display_text(&format!(
                "{}\n\n{}",
                s("settings_hub_help"),
                s("sidebar_settings_help")
            )));
        }
        self.ui
            .button(cx, ids!(sidebar_enable_all))
            .set_text(cx, &s("sidebar_enable_all"));
        self.ui
            .button(cx, ids!(sidebar_disable_all))
            .set_text(cx, &s("sidebar_disable_all"));
        {
            let help = self.ui.widget(cx, ids!(day_close_help)).as_info_help();
            help.set_title(cx, &s("day_close"));
            help.set_nav_icon(cx, NavTab::DayClose);
            help.set_tip(&plain_display_text(&s("day_close_help")));
        }
        {
            let help = self.ui.widget(cx, ids!(business_day_help)).as_info_help();
            help.set_title(cx, &s("business_day"));
            help.set_tip(&plain_display_text(&s("business_day_help")));
        }
        for path in [ids!(biz_day_until_close), ids!(biz_day_until_close_on)] {
            self.ui
                .button(cx, path)
                .set_text(cx, &s("biz_day_until_close"));
        }
        for path in [ids!(biz_day_midnight), ids!(biz_day_midnight_on)] {
            self.ui.button(cx, path).set_text(cx, &s("biz_day_midnight"));
        }
        {
            let help = self.ui.widget(cx, ids!(reports_help)).as_info_help();
            help.set_title(cx, &s("nav_reports"));
            help.set_nav_icon(cx, NavTab::Reports);
            help.set_tip(&plain_display_text(&s("reports_help")));
        }
        {
            let help = self.ui.widget(cx, ids!(report_day_lens_help)).as_info_help();
            help.set_title(cx, &s("report_day_lens"));
            help.set_tip(&plain_display_text(&s("report_day_lens_help")));
        }
        for path in [ids!(report_lens_day_close), ids!(report_lens_day_close_on)] {
            self.ui
                .button(cx, path)
                .set_text(cx, &s("report_lens_day_close"));
        }
        for path in [ids!(report_lens_midnight), ids!(report_lens_midnight_on)] {
            self.ui
                .button(cx, path)
                .set_text(cx, &s("report_lens_midnight"));
        }
        for path in [ids!(reports_today), ids!(reports_today_on)] {
            self.ui.button(cx, path).set_text(cx, &s("reports_today"));
        }
        for path in [ids!(reports_month), ids!(reports_month_on)] {
            self.ui.button(cx, path).set_text(cx, &s("reports_month"));
        }
        for path in [ids!(reports_aging), ids!(reports_aging_on)] {
            self.ui.button(cx, path).set_text(cx, &s("reports_aging"));
        }
        for path in [ids!(reports_balance_sheet), ids!(reports_balance_sheet_on)] {
            self.ui
                .button(cx, path)
                .set_text(cx, &s("reports_balance_sheet"));
        }
        self.ui
            .button(cx, ids!(expense_add))
            .set_text(cx, &s("add_expense"));
        self.ui
            .widget(cx, ids!(reports_expense_heading))
            .set_text(cx, &plain_display_text(&s("add_expense")));
        self.ui
            .widget(cx, ids!(reports_bank_heading))
            .set_text(cx, &plain_display_text(&s("bank_book")));
        {
            let help = self.ui.widget(cx, ids!(board_help)).as_info_help();
            help.set_title(cx, &s("nav_board"));
            help.set_nav_icon(cx, NavTab::Board);
            help.set_tip(&plain_display_text(&s("board_help")));
        }
        {
            let help = self.ui.widget(cx, ids!(inventory_help)).as_info_help();
            help.set_title(cx, &s("inventory"));
            help.set_nav_icon(cx, NavTab::Inventory);
            help.set_tip(&plain_display_text(&s("stock_type_help")));
        }
        {
            let help = self.ui.widget(cx, ids!(branches_help)).as_info_help();
            help.set_title(cx, &s("branches"));
            help.set_nav_icon(cx, NavTab::Branches);
            help.set_tip(&plain_display_text(&s("branch_export_help")));
        }
        {
            let help = self.ui.widget(cx, ids!(setup_lang_help)).as_info_help();
            help.set_title(cx, "");
            help.set_tip(&plain_display_text(&s("language_setup_hint")));
        }
        self.ui
            .widget(cx, ids!(device_setup_banner))
            .set_text(cx, &plain_display_text(&s("this_device")));
        self.ui
            .widget(cx, ids!(device_use_question))
            .set_visible(cx, false);
        {
            let help = self.ui.widget(cx, ids!(setup_device_help)).as_info_help();
            help.set_title(cx, "");
            help.set_tip(&plain_display_text(&s("device_setup_help")));
        }
        {
            let help = self.ui.widget(cx, ids!(server_pair_help)).as_info_help();
            help.set_title(cx, "");
            help.set_tip(&plain_display_text(&s("lan_join_help")));
        }
        {
            let help = self.ui.widget(cx, ids!(client_pair_help)).as_info_help();
            help.set_title(cx, "");
            help.set_tip(&plain_display_text(&s("pair_intro")));
        }
        self.ui
            .widget(cx, ids!(server_pick_title))
            .set_text(cx, &plain_display_text(&s("choose_server")));
        {
            let help = self.ui.widget(cx, ids!(server_pick_help)).as_info_help();
            // Tip-only — title is the sibling WrapLabel (ℹ hugs the label).
            help.set_title(cx, "");
            help.set_tip(&plain_display_text(&s("choose_server_hint")));
        }
        self.ui
            .widget(cx, ids!(lock_cloud_title))
            .set_text(cx, &plain_display_text(&s("cloud_account_title")));
        {
            let help = self.ui.widget(cx, ids!(lock_cloud_help)).as_info_help();
            help.set_title(cx, "");
            help.set_tip(&plain_display_text(&s("cloud_account_help")));
        }
        self.ui
            .text_input(cx, ids!(lock_cloud_name))
            .set_empty_text(cx, s("cloud_name_ph"));
        self.ui
            .text_input(cx, ids!(lock_cloud_email))
            .set_empty_text(cx, s("cloud_email_ph"));
        self.ui
            .text_input(cx, ids!(lock_cloud_password))
            .set_empty_text(cx, s("cloud_password_ph"));
        self.ui
            .button(cx, ids!(lock_cloud_ok))
            .set_text(cx, &s("cloud_continue"));
        self.ui
            .button(cx, ids!(lock_cloud_forgot))
            .set_text(cx, &s("cloud_forgot"));
        self.ui
            .button(cx, ids!(lock_cloud_web))
            .set_text(cx, &s("cloud_web_methods"));
        self.ui
            .button(cx, ids!(lock_cloud_shop))
            .set_text(cx, "Cloud plans / shop");
        self.ui
            .button(cx, ids!(lock_cloud_cancel))
            .set_text(cx, &s("cloud_cancel"));
        self.ui
            .widget(cx, ids!(lock_cloud_progress))
            .set_text(cx, &plain_display_text(&s("cloud_signing_in")));
        self.ui
            .widget(cx, ids!(lock_login_title))
            .set_text(cx, &plain_display_text(&s("or_unlock_shop_login")));
        {
            let help = self.ui.widget(cx, ids!(lock_login_help)).as_info_help();
            help.set_title(cx, "");
            help.set_tip(&plain_display_text(&s("shop_login_help")));
        }
        self.paint_cloud_auth_busy_chrome(cx);
        for path in [ids!(server_create_new), ids!(device_role_new_server)] {
            self.ui.button(cx, path).set_text(cx, &s("create_new_server"));
        }
        self.ui
            .button(cx, ids!(server_pick_cancel))
            .set_text(cx, &s("back"));
        self.ui
            .text_input(cx, ids!(server_name_input))
            .set_empty_text(cx, s("new_server_name_ph"));
        self.ui
            .text_input(cx, ids!(server_remove_pin))
            .set_empty_text(cx, s("server_remove_pin_ph"));
        let awaiting_app_template = {
            let st = app_state().lock().unwrap();
            st.awaiting_app_template
                && !role_open_busy().load(std::sync::atomic::Ordering::SeqCst)
        };
        self.paint_app_template_chrome(cx, awaiting_app_template);
        // Device-role chip visibility (idle/active pair) is owned by paint_choice_state.
        self.ui
            .button(cx, ids!(lang_setup_platform))
            .set_text(cx, &s("lang_follow_platform"));
        self.ui
            .button(cx, ids!(lang_setup_platform_on))
            .set_text(cx, &s("lang_follow_platform"));
        self.ui
            .button(cx, ids!(lang_setup_user))
            .set_text(cx, &s("lang_pick_user"));
        self.ui
            .button(cx, ids!(lang_setup_user_on))
            .set_text(cx, &s("lang_pick_user"));
        self.ui
            .button(cx, ids!(settings_lang_platform))
            .set_text(cx, &s("lang_follow_platform"));
        self.ui
            .button(cx, ids!(settings_lang_platform_on))
            .set_text(cx, &s("lang_follow_platform"));
        self.ui
            .button(cx, ids!(settings_lang_user))
            .set_text(cx, &s("lang_pick_user"));
        self.ui
            .button(cx, ids!(settings_lang_user_on))
            .set_text(cx, &s("lang_pick_user"));
        let selected_lang_line = {
            let st = app_state().lock().unwrap();
            let code = if st.language_follow_platform {
                locale::detect_platform_language()
            } else {
                st.locale.language.clone()
            };
            let name = locale::language_by_code(&code)
                .map(|l| format!("{} · {}", l.native_name, l.name_en))
                .unwrap_or_else(|| code.clone());
            if st.language_follow_platform {
                format!("{}: {name}", st.t("lang_platform_now"))
            } else {
                format!("{}: {name}", st.t("selected_language"))
            }
        };
        self.ui
            .widget(cx, ids!(setup_lang_selected))
            .set_text(cx, &plain_display_text(&selected_lang_line));
        self.ui
            .widget(cx, ids!(settings_lang_selected))
            .set_text(cx, &plain_display_text(&selected_lang_line));
    }

    /// LiveId path of the page `ScrollYView` for `screen`.
    fn screen_scroll_view(screen: Screen) -> &'static [LiveId] {
        match screen {
            Screen::DeviceSetup => ids!(device_setup_screen),
            Screen::Lock => ids!(lock_screen),
            Screen::Onboard => ids!(onboard_screen),
            Screen::ClientPair => ids!(client_pair_screen),
            Screen::Books => ids!(books_screen),
            Screen::Pos => ids!(pos_catalog_scroll),
            Screen::Board => ids!(board_screen),
            Screen::Buy => ids!(buy_screen),
            Screen::Rates => ids!(menu_screen),
            Screen::More => ids!(more_screen),
            Screen::Sales => ids!(sales_screen),
            Screen::Credit => ids!(credit_screen),
            Screen::Team => ids!(team_screen),
            Screen::Settings => ids!(settings_screen),
            Screen::DayClose => ids!(day_close_screen),
            Screen::Reports => ids!(reports_screen),
            Screen::Inventory => ids!(inventory_screen),
            Screen::Branches => ids!(branches_screen),
        }
    }

    /// Keyboard scroll for the active page ScrollYView.
    /// ↑/↓ move by a line step; PgUp jumps to top; PgDn jumps to bottom.
    /// Returns true when the key was consumed (including no-op at limits).
    fn handle_scroll_key(&mut self, cx: &mut Cx, e: &KeyEvent) -> bool {
        if !matches!(
            e.key_code,
            KeyCode::ArrowUp
                | KeyCode::ArrowDown
                | KeyCode::PageUp
                | KeyCode::PageDown
                | KeyCode::Home
                | KeyCode::End
        ) {
            return false;
        }
        if e.modifiers.control || e.modifiers.alt || e.modifiers.logo {
            return false;
        }
        // Only a text field owns these keys (caret movement). A button that
        // kept focus after a click must not — that silently disabled
        // Page Up / Page Down after any tap.
        if self.text_field_has_focus(cx) {
            return false;
        }
        let screen = app_state().lock().unwrap().screen;
        let view = self.ui.view(cx, Self::screen_scroll_view(screen));
        let pos = view.get_scroll_pos();
        let total = view.get_scroll_view_total();
        let visible = view.get_scroll_view_visible();
        let max_y = (total.y - visible.y).max(0.0);
        // One comfortable line; hold-to-repeat uses is_repeat from the OS.
        const ARROW_STEP: f64 = 48.0;
        let new_y = match e.key_code {
            KeyCode::ArrowUp => (pos.y - ARROW_STEP).max(0.0),
            KeyCode::ArrowDown => (pos.y + ARROW_STEP).min(max_y),
            // A screenful, keeping a line of the old view for context — as
            // browsers and native apps do. Home / End go to the ends.
            KeyCode::PageUp => (pos.y - (visible.y - ARROW_STEP).max(ARROW_STEP)).max(0.0),
            KeyCode::PageDown => (pos.y + (visible.y - ARROW_STEP).max(ARROW_STEP)).min(max_y),
            KeyCode::Home => 0.0,
            KeyCode::End => max_y,
            _ => return false,
        };
        if (new_y - pos.y).abs() < 0.5 {
            return true;
        }
        view.set_scroll_pos(cx, dvec2(pos.x, new_y));
        view.redraw(cx);
        true
    }

    fn show_screen(&mut self, cx: &mut Cx, screen: Screen) {
        let _span = stall_span("show_screen");
        // Leaving mid-edit: a typed width / size is applied now.
        self.flush_format_autosave(cx);
        if sel_screen_changed(screen) {
            self.clear_page_selection(cx);
            // A field on the screen we left keeps key focus while hidden:
            // `text_field_has_focus` then holds sync_chrome in its typing
            // early-return (Khaynjo's header kept "Locked" after a PIN unlock).
            cx.set_key_focus(Area::Empty);
        }
        let pairs = [
            (ids!(device_setup_screen), screen == Screen::DeviceSetup),
            (ids!(lock_screen), screen == Screen::Lock),
            (ids!(onboard_screen), screen == Screen::Onboard),
            (ids!(client_pair_screen), screen == Screen::ClientPair),
            (ids!(books_screen), screen == Screen::Books),
            (ids!(pos_screen), screen == Screen::Pos),
            (ids!(board_screen), screen == Screen::Board),
            (ids!(buy_screen), screen == Screen::Buy),
            (ids!(menu_screen), screen == Screen::Rates),
            (ids!(more_screen), screen == Screen::More),
            (ids!(sales_screen), screen == Screen::Sales),
            (ids!(credit_screen), screen == Screen::Credit),
            (ids!(team_screen), screen == Screen::Team),
            (ids!(settings_screen), screen == Screen::Settings),
            (ids!(day_close_screen), screen == Screen::DayClose),
            (ids!(reports_screen), screen == Screen::Reports),
            (ids!(inventory_screen), screen == Screen::Inventory),
            (ids!(branches_screen), screen == Screen::Branches),
        ];
        for (path, visible) in pairs {
            self.ui.view(cx, path).set_visible(cx, visible);
        }
        let unlocked = !matches!(
            screen,
            Screen::Lock | Screen::DeviceSetup | Screen::Onboard | Screen::ClientPair
        );
        // Nested setup (Onboard, Client pair, open Language / server pick)
        // uses the same header ‹ as every other nested screen. Lock stays bare.
        let setup_back = setup_shows_header_back(&app_state().lock().unwrap());
        self.ui.view(cx, ids!(header)).set_visible(cx, unlocked || setup_back);
        self.ui
            .button(cx, ids!(amounts_eye))
            .set_visible(cx, unlocked);
        let show_today = unlocked
            && session_may_see_today(app_state().lock().unwrap().session.as_ref());
        self.ui.view(cx, ids!(today_bar)).set_visible(cx, show_today);
        self.apply_shell_layout(cx, unlocked);
        self.paint_nav_tabs(cx, screen);
        if screen == Screen::Settings {
            self.sync_settings_panels(cx);
            self.sync_diag_panel(cx);
        }
    }

    /// Phone (<720): bottom tabs; Booking panes side by side, one screen each.
    /// Tablet/desktop (≥720): side rail; Parcel | Counter side by side under
    /// sticky `booking_desk_top` (Fixed panes in ScrollX).
    fn apply_shell_layout(&mut self, cx: &mut Cx, unlocked: bool) {
        const DESIGN_DESKTOP_W: f64 = store::DEFAULT_DESKTOP_WINDOW_W;
        const DIVIDER_W: f64 = 6.0;
        const DESK_LEFT_MIN: f64 = 600.0;
        const DESK_RIGHT_MIN: f64 = 520.0;
        const DESK_GAP: f64 = 16.0;
        // Phone: how much of the next pane shows at the screen's edge, so a
        // sideways swipe to Counter (or back to Parcel) is plain to see.
        const DESK_PEEK: f64 = 28.0;
        let window_w = {
            let w = self.window_inner_width(cx);
            if w >= 1.0 { w } else { DESIGN_DESKTOP_W }
        };
        let shell_wide = window_w >= store::TABLET_SHELL_BREAKPOINT_CSS;
        let rail_collapsed = app_state().lock().unwrap().rail_collapsed;
        let max_rail = (window_w - MAIN_CONTENT_MIN - DIVIDER_W).max(RAIL_WIDTH_MIN);
        let preferred = {
            let mut st = app_state().lock().unwrap();
            let clamped = st.rail_width.clamp(RAIL_WIDTH_MIN, max_rail);
            st.rail_width = clamped;
            clamped
        };
        let (anim_w, expanding) = {
            let slot = rail_width_anim().lock().unwrap();
            match slot.as_ref() {
                Some(anim) => {
                    let t = std::time::Instant::now()
                        .duration_since(anim.started)
                        .as_secs_f64()
                        * 1000.0
                        / ACCORDION_ANIM_MS;
                    let p = accordion_ease(t);
                    let w = (anim.from + (anim.to - anim.from) * p).max(0.0);
                    (Some(w), anim.to > 0.0)
                }
                None => (None, false),
            }
        };
        let rail_animating = anim_w.is_some();
        // Sidebar mode only: user can hide the whole rail (zero width).
        // Phone bottom tabs are never affected. During expand keep the rail
        // visible from the first frame; during collapse until width ≈ 0.
        let show_rail = unlocked
            && shell_wide
            && match anim_w {
                Some(w) => expanding || w > 0.5,
                None => !rail_collapsed,
            };
        let show_bottom = unlocked && !shell_wide;
        self.ui.view(cx, ids!(nav_rail)).set_visible(cx, show_rail);
        self.ui
            .view(cx, ids!(rail_divider))
            .set_visible(cx, show_rail);
        self.ui
            .view(cx, ids!(bottom_nav))
            .set_visible(cx, show_bottom);
        // Tabs vs rail decides who carries the gesture-bar pad.
        self.fit_inside_system_bars(cx);
        self.ui.button(cx, ids!(rail_expand_btn)).set_visible(
            cx,
            unlocked && shell_wide && rail_collapsed && !rail_animating,
        );
        self.ui
            .button(cx, ids!(rail_collapse_btn))
            .set_visible(cx, show_rail && !rail_collapsed && !rail_animating);

        let rail_w = if let Some(w) = anim_w {
            set_view_walk(
                cx,
                &self.ui.view(cx, ids!(nav_rail)),
                Walk {
                    width: Size::Fixed(w),
                    height: Size::fill(),
                    ..Default::default()
                },
            );
            w
        } else if show_rail {
            set_view_walk(
                cx,
                &self.ui.view(cx, ids!(nav_rail)),
                Walk {
                    width: Size::Fixed(preferred),
                    height: Size::fill(),
                    ..Default::default()
                },
            );
            preferred
        } else {
            0.0
        };

        let content_w = (window_w
            - if show_rail { rail_w + DIVIDER_W } else { 0.0 }
            - 32.0)
            .max(280.0);
        *content_width().lock().unwrap() = content_w;
        // Parcel | Counter always side by side, phones included — never one
        // above the other (owner, 2026-11-02). Both fit: they share the
        // width. Else each keeps its min and the desk pans sideways, but a
        // pane is never wider than the screen: on a phone each fills it
        // (less a peek of the other) instead of a 600 px form to pan inside.
        let desk_row = self.ui.view(cx, ids!(booking_desk_row));
        set_view_flow(cx, &desk_row, Flow::right());
        set_view_walk(
            cx,
            &desk_row,
            Walk {
                width: Size::fit(),
                height: Size::fill(),
                ..Default::default()
            },
        );
        let (left_w, right_w) =
            booking_desk_pane_widths(content_w, DESK_LEFT_MIN, DESK_RIGHT_MIN, DESK_GAP, DESK_PEEK);
        let (left_w, right_w) = (Size::Fixed(left_w), Size::Fixed(right_w));
        set_view_walk(
            cx,
            &self.ui.view(cx, ids!(pos_catalog_scroll)),
            Walk {
                width: left_w,
                height: Size::fill(),
                ..Default::default()
            },
        );
        set_view_walk(
            cx,
            &self.ui.view(cx, ids!(pos_cart_scroll)),
            Walk {
                width: right_w,
                height: Size::fill(),
                ..Default::default()
            },
        );
        self.ui.view(cx, ids!(pos_catalog_scroll)).set_visible(cx, true);
        self.ui.view(cx, ids!(pos_cart_scroll)).set_visible(cx, true);
    }

    /// Nav slot hardware in DSL order. Slots are positions; which tab a
    /// slot shows comes from `AppState.nav_order` (drag to swap).
    fn bottom_nav_pairs(&self) -> [(&[LiveId], &[LiveId]); NAV_TABS.len()] {
        [
            (ids!(nav_books), ids!(nav_books_on)),
            (ids!(nav_sell), ids!(nav_sell_on)),
            (ids!(nav_board), ids!(nav_board_on)),
            (ids!(nav_buy), ids!(nav_buy_on)),
            (ids!(nav_rates), ids!(nav_rates_on)),
            (ids!(nav_ops), ids!(nav_ops_on)),
            (ids!(nav_cod), ids!(nav_cod_on)),
            (ids!(nav_riders), ids!(nav_riders_on)),
            (ids!(nav_sales), ids!(nav_sales_on)),
            (ids!(nav_day_close), ids!(nav_day_close_on)),
            (ids!(nav_reports), ids!(nav_reports_on)),
            (ids!(nav_inventory), ids!(nav_inventory_on)),
            (ids!(nav_branches), ids!(nav_branches_on)),
            (ids!(nav_credit), ids!(nav_credit_on)),
            (ids!(nav_team), ids!(nav_team_on)),
            (ids!(nav_settings), ids!(nav_settings_on)),
            (ids!(nav_lock), ids!(nav_lock_on)),
            (ids!(nav_x16), ids!(nav_x16_on)),
            (ids!(nav_x17), ids!(nav_x17_on)),
            (ids!(nav_x18), ids!(nav_x18_on)),
            (ids!(nav_x19), ids!(nav_x19_on)),
            (ids!(nav_x20), ids!(nav_x20_on)),
            (ids!(nav_x21), ids!(nav_x21_on)),
            (ids!(nav_x22), ids!(nav_x22_on)),
            (ids!(nav_x23), ids!(nav_x23_on)),
            (ids!(nav_x24), ids!(nav_x24_on)),
            (ids!(nav_x25), ids!(nav_x25_on)),
            (ids!(nav_x26), ids!(nav_x26_on)),
            (ids!(nav_x27), ids!(nav_x27_on)),
            (ids!(nav_x28), ids!(nav_x28_on)),
        ]
    }

    fn rail_nav_pairs(&self) -> [(&[LiveId], &[LiveId]); NAV_TABS.len()] {
        [
            (ids!(rail_books), ids!(rail_books_on)),
            (ids!(rail_sell), ids!(rail_sell_on)),
            (ids!(rail_board), ids!(rail_board_on)),
            (ids!(rail_buy), ids!(rail_buy_on)),
            (ids!(rail_rates), ids!(rail_rates_on)),
            (ids!(rail_ops), ids!(rail_ops_on)),
            (ids!(rail_cod), ids!(rail_cod_on)),
            (ids!(rail_riders), ids!(rail_riders_on)),
            (ids!(rail_sales), ids!(rail_sales_on)),
            (ids!(rail_day_close), ids!(rail_day_close_on)),
            (ids!(rail_reports), ids!(rail_reports_on)),
            (ids!(rail_inventory), ids!(rail_inventory_on)),
            (ids!(rail_branches), ids!(rail_branches_on)),
            (ids!(rail_credit), ids!(rail_credit_on)),
            (ids!(rail_team), ids!(rail_team_on)),
            (ids!(rail_settings), ids!(rail_settings_on)),
            (ids!(rail_lock), ids!(rail_lock_on)),
            (ids!(rail_x16), ids!(rail_x16_on)),
            (ids!(rail_x17), ids!(rail_x17_on)),
            (ids!(rail_x18), ids!(rail_x18_on)),
            (ids!(rail_x19), ids!(rail_x19_on)),
            (ids!(rail_x20), ids!(rail_x20_on)),
            (ids!(rail_x21), ids!(rail_x21_on)),
            (ids!(rail_x22), ids!(rail_x22_on)),
            (ids!(rail_x23), ids!(rail_x23_on)),
            (ids!(rail_x24), ids!(rail_x24_on)),
            (ids!(rail_x25), ids!(rail_x25_on)),
            (ids!(rail_x26), ids!(rail_x26_on)),
            (ids!(rail_x27), ids!(rail_x27_on)),
            (ids!(rail_x28), ids!(rail_x28_on)),
        ]
    }

    fn bottom_nav_icon_ids(&self) -> [&[LiveId]; NAV_TABS.len()] {
        [
            ids!(nav_books_icon),
            ids!(nav_sell_icon),
            ids!(nav_board_icon),
            ids!(nav_buy_icon),
            ids!(nav_rates_icon),
            ids!(nav_ops_icon),
            ids!(nav_cod_icon),
            ids!(nav_riders_icon),
            ids!(nav_sales_icon),
            ids!(nav_day_close_icon),
            ids!(nav_reports_icon),
            ids!(nav_inventory_icon),
            ids!(nav_branches_icon),
            ids!(nav_credit_icon),
            ids!(nav_team_icon),
            ids!(nav_settings_icon),
            ids!(nav_lock_icon),
            ids!(nav_x16_icon),
            ids!(nav_x17_icon),
            ids!(nav_x18_icon),
            ids!(nav_x19_icon),
            ids!(nav_x20_icon),
            ids!(nav_x21_icon),
            ids!(nav_x22_icon),
            ids!(nav_x23_icon),
            ids!(nav_x24_icon),
            ids!(nav_x25_icon),
            ids!(nav_x26_icon),
            ids!(nav_x27_icon),
            ids!(nav_x28_icon),
        ]
    }

    fn rail_nav_icon_ids(&self) -> [&[LiveId]; NAV_TABS.len()] {
        [
            ids!(rail_books_icon),
            ids!(rail_sell_icon),
            ids!(rail_board_icon),
            ids!(rail_buy_icon),
            ids!(rail_rates_icon),
            ids!(rail_ops_icon),
            ids!(rail_cod_icon),
            ids!(rail_riders_icon),
            ids!(rail_sales_icon),
            ids!(rail_day_close_icon),
            ids!(rail_reports_icon),
            ids!(rail_inventory_icon),
            ids!(rail_branches_icon),
            ids!(rail_credit_icon),
            ids!(rail_team_icon),
            ids!(rail_settings_icon),
            ids!(rail_lock_icon),
            ids!(rail_x16_icon),
            ids!(rail_x17_icon),
            ids!(rail_x18_icon),
            ids!(rail_x19_icon),
            ids!(rail_x20_icon),
            ids!(rail_x21_icon),
            ids!(rail_x22_icon),
            ids!(rail_x23_icon),
            ids!(rail_x24_icon),
            ids!(rail_x25_icon),
            ids!(rail_x26_icon),
            ids!(rail_x27_icon),
            ids!(rail_x28_icon),
        ]
    }

    /// Slot icons follow the visible chrome order (same tab the caption wears).
    fn paint_nav_icons(&mut self, cx: &mut Cx, order: &[NavTab]) {
        for icons in [self.bottom_nav_icon_ids(), self.rail_nav_icon_ids()] {
            for (slot, icon_id) in icons.iter().enumerate() {
                if let Some(tab) = order.get(slot).copied() {
                    load_nav_icon_once(cx, &self.ui.image(cx, icon_id), tab);
                }
            }
        }
    }

    /// Settings → Sidebar list icons: same load path as the rail, run
    /// from chrome sync (outside PortalList draw) so WebP textures are
    /// ready before the next paint.
    fn paint_sidebar_settings_icons(&mut self, cx: &mut Cx) {
        // The list lives on the Settings hub (was its own Sidebar screen).
        {
            let st = app_state().lock().unwrap();
            if st.screen != Screen::Settings || st.settings_panel.is_some() {
                return;
            }
        }
        let order = app_state().lock().unwrap().nav_order.clone();
        let list = self
            .ui
            .widget(cx, ids!(sidebar_nav_list))
            .portal_list(cx, ids!(list));
        for (i, tab) in order.iter().enumerate() {
            let item = list.item(cx, i, id!(Item));
            load_nav_icon_once(cx, &item.image(cx, ids!(icon)), *tab);
        }
    }

    fn nav_slot_wrappers(&self, rail: bool) -> [&[LiveId]; NAV_TABS.len()] {
        if rail {
            [
                ids!(rail_books_slot),
                ids!(rail_sell_slot),
                ids!(rail_board_slot),
                ids!(rail_buy_slot),
                ids!(rail_rates_slot),
                ids!(rail_ops_slot),
                ids!(rail_cod_slot),
                ids!(rail_riders_slot),
                ids!(rail_sales_slot),
                ids!(rail_day_close_slot),
                ids!(rail_reports_slot),
                ids!(rail_inventory_slot),
                ids!(rail_branches_slot),
                ids!(rail_credit_slot),
                ids!(rail_team_slot),
                ids!(rail_settings_slot),
                ids!(rail_lock_slot),
                ids!(rail_x16_slot),
                ids!(rail_x17_slot),
                ids!(rail_x18_slot),
                ids!(rail_x19_slot),
                ids!(rail_x20_slot),
                ids!(rail_x21_slot),
                ids!(rail_x22_slot),
                ids!(rail_x23_slot),
                ids!(rail_x24_slot),
                ids!(rail_x25_slot),
                ids!(rail_x26_slot),
                ids!(rail_x27_slot),
                ids!(rail_x28_slot),
            ]
        } else {
            [
                ids!(nav_books_slot),
                ids!(nav_sell_slot),
                ids!(nav_board_slot),
                ids!(nav_buy_slot),
                ids!(nav_rates_slot),
                ids!(nav_ops_slot),
                ids!(nav_cod_slot),
                ids!(nav_riders_slot),
                ids!(nav_sales_slot),
                ids!(nav_day_close_slot),
                ids!(nav_reports_slot),
                ids!(nav_inventory_slot),
                ids!(nav_branches_slot),
                ids!(nav_credit_slot),
                ids!(nav_team_slot),
                ids!(nav_settings_slot),
                ids!(nav_lock_slot),
                ids!(nav_x16_slot),
                ids!(nav_x17_slot),
                ids!(nav_x18_slot),
                ids!(nav_x19_slot),
                ids!(nav_x20_slot),
                ids!(nav_x21_slot),
                ids!(nav_x22_slot),
                ids!(nav_x23_slot),
                ids!(nav_x24_slot),
                ids!(nav_x25_slot),
                ids!(nav_x26_slot),
                ids!(nav_x27_slot),
                ids!(nav_x28_slot),
            ]
        }
    }

    /// Exactly one nav peer highlighted for `screen` (bottom and/or rail).
    /// Slot order packs preference + rights: peers the signed-in person cannot
    /// open never take a slot (draw used to re-show them after sync_chrome hid
    /// them — that left forbidden tabs visible on Client / staff unlocks).
    fn paint_nav_tabs(&mut self, cx: &mut Cx, screen: Screen) {
        let (reports_nav, order) = {
            let reports_nav = app_state().lock().unwrap().reports_nav;
            (reports_nav, current_nav_chrome_order())
        };
        // A Settings section on the bar lights up itself; otherwise Settings.
        let own = {
            let mut st = app_state().lock().unwrap();
            let own = (screen == Screen::Settings)
                .then(|| st.settings_panel.and_then(nav_tab_for_settings_panel))
                .flatten();
            // Unlock brings this person back to the item now selected — a
            // Settings section too, whether or not it is on the bar.
            if st.screen == screen {
                st.remember_nav_tab(own.or_else(|| nav_tab_for(screen, reports_nav)));
            }
            own
        };
        let active = own
            .filter(|t| order.contains(t))
            .or_else(|| nav_tab_for(screen, reports_nav));
        for (rail, pairs) in [
            (false, self.bottom_nav_pairs()),
            (true, self.rail_nav_pairs()),
        ] {
            let wraps = self.nav_slot_wrappers(rail);
            for (slot, (idle, on)) in pairs.iter().enumerate() {
                self.clear_button_animators(cx, idle);
                self.clear_button_animators(cx, on);
                let show = slot < order.len();
                self.ui.view(cx, wraps[slot]).set_visible(cx, show);
                if !show {
                    self.ui.button(cx, idle).set_visible(cx, false);
                    self.ui.button(cx, on).set_visible(cx, false);
                    continue;
                }
                let selected = active == Some(order[slot]);
                self.ui.button(cx, idle).set_visible(cx, !selected);
                self.ui.button(cx, on).set_visible(cx, selected);
            }
        }
    }

    fn sync_awb_pools_label(&mut self, cx: &mut Cx) {
        let text = app_state()
            .lock()
            .unwrap()
            .store
            .as_ref()
            .and_then(|s| s.awb_pools_status_text().ok())
            .unwrap_or_else(|| "No carrier AWB pools set.\n".into());
        let rows: Vec<ReportRow> = text
            .lines()
            .map(|l| ReportRow::Line(l.to_string()))
            .collect();
        self.set_report_rows(cx, ids!(awb_pools_label), rows);
    }

    fn sync_venue_brand(&mut self, cx: &mut Cx) {
        let (title, header_title, server_id_short, icon_path, icon_hint, onboard_icon_hint, saved_title) = {
            let st = app_state().lock().unwrap();
            // listing_name: shop, else business/org, else product name.
            let title = st
                .store
                .as_ref()
                .and_then(|s| s.listing_name().ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| {
                    if st.venue_title.trim().is_empty() {
                        "Moklanjo".to_string()
                    } else {
                        st.display_venue_title()
                    }
                });
            // Short server id beside the shop name (smaller sibling label).
            // No books open (the open shop was just removed or wiped): no id —
            // the registry's next shop is not the one on screen.
            let server_id_short = st
                .store
                .as_ref()
                .and(st.data_base.as_ref())
                .and_then(|base| local_servers::active_server_id(base).ok().flatten())
                .map(|id| id.chars().take(8).collect::<String>())
                .filter(|id| !id.is_empty());
            // Multi-outlet owners need to see which shop this device is selling
            // for; a single Main-only setup keeps the plain venue name.
            let header_title = {
                let branch_count = st
                    .store
                    .as_ref()
                    .and_then(|s| s.list_branches().ok())
                    .map(|b| b.len())
                    .unwrap_or(0);
                match st.store.as_ref().and_then(|s| s.active_branch().ok()) {
                    Some(branch) if branch_count > 1 => {
                        let tag = if branch.code.trim().is_empty() {
                            branch.name.clone()
                        } else {
                            branch.code.clone()
                        };
                        format!("{title} · {tag}")
                    }
                    _ => title.clone(),
                }
            };
            // Draft pick shows immediately; saved key after Save / onboard import.
            let icon_path = st
                .draft_venue_icon_path
                .clone()
                .or_else(|| st.venue_icon_path());
            let icon_hint = if st.draft_venue_icon_path.is_some() {
                st.t("icon_new_selected")
            } else if icon_path.is_some() {
                st.t("icon_custom")
            } else {
                st.t("icon_default")
            };
            let onboard_icon_hint = if icon_path.is_some() {
                st.t("logo_yours")
            } else {
                st.t("logo_default")
            };
            (
                title,
                header_title,
                server_id_short,
                icon_path,
                icon_hint,
                onboard_icon_hint,
                st.venue_title.clone(),
            )
        };
        self.ui
            .widget(cx, ids!(brand_title))
            .set_text(cx, &plain_display_text(&header_title));
        // Which cloud account (and cloud shop) the open shop is linked to — bare
        // identifiers, nothing to translate; empty and hidden when it is not.
        let linked = app_state()
            .lock()
            .unwrap()
            .store
            .as_ref()
            .map(|s| s.cloud_link_line())
            .unwrap_or_default();
        let linked_label = self.ui.widget(cx, ids!(lock_cloud_linked));
        linked_label.set_text(cx, &plain_display_text(&linked));
        linked_label.set_visible(cx, !linked.is_empty());
        for id in [ids!(setup_brand_title), ids!(lock_brand_title)] {
            self.ui
                .widget(cx, id)
                .set_text(cx, &plain_display_text(&title));
        }
        let id_label = server_id_short
            .as_ref()
            .map(|id| format!("({id})"))
            .unwrap_or_default();
        let id_visible = server_id_short.is_some();
        for id in [
            ids!(brand_server_id),
            ids!(setup_brand_server_id),
            ids!(lock_brand_server_id),
        ] {
            let w = self.ui.widget(cx, id);
            w.set_text(cx, &plain_display_text(&id_label));
            w.set_visible(cx, id_visible);
        }
        for id in [
            ids!(brand_mark),
            ids!(setup_brand_mark),
            ids!(lock_brand_mark),
            ids!(onboard_brand_mark),
        ] {
            let img = self.ui.image(cx, id);
            // Custom shop mark when on disk; else embedded default. Never leave a
            // visible empty Image (black square on Android when paths miss).
            let loaded = if let Some(ref path) = icon_path {
                load_brand_mark_at(cx, &img, path) || load_default_brand_mark(cx, &img)
            } else {
                load_default_brand_mark(cx, &img)
            };
            img.set_visible(cx, loaded);
        }
        self.ui
            .widget(cx, ids!(venue_icon_status))
            .set_text(cx, &plain_display_text(&icon_hint));
        self.ui
            .widget(cx, ids!(onboard_icon_status))
            .set_text(cx, &plain_display_text(&onboard_icon_hint));
        let field = self.ui.text_input(cx, ids!(venue_title_input));
        if !cx.has_key_focus(field.area()) {
            let shown = field.text();
            if shown != saved_title {
                field.set_text(cx, &saved_title);
            }
        }
        self.sync_printer_fields(cx);
    }

    /// Pool + routes draft, and the system printers found here.
    fn sync_printer_fields(&mut self, cx: &mut Cx) {
        let (route_rows, format_id) = {
            let st = app_state().lock().unwrap();
            let key = parse_courier_route_key(&st.printer_route_key);
            (
                courier_printer_route_rows(&st.printer_draft, &st.printer_route_key, |k| st.t(k)),
                st.printer_draft.format_id_for(key),
            )
        };
        // The saved printers with their papers (paint_printer_rows; the
        // old names-only list `printers_pool_label` stays hidden).
        self.paint_printer_rows(cx);
        self.set_report_rows(cx, ids!(printer_routes_label), route_rows);
        self.paint_choice_pair(
            cx,
            ids!(printer_mode_thermal),
            ids!(printer_mode_thermal_on),
            format_id == print_share::FORMAT_KOT,
        );
        self.paint_choice_pair(
            cx,
            ids!(printer_mode_standard),
            ids!(printer_mode_standard_on),
            format_id == print_share::FORMAT_STANDARD
                || format_id == print_share::FORMAT_STANDARD_PORTRAIT,
        );
        self.paint_choice_pair(
            cx,
            ids!(printer_mode_landscape),
            ids!(printer_mode_landscape_on),
            format_id == print_share::FORMAT_STANDARD_LANDSCAPE,
        );
        {
            let st = app_state().lock().unwrap();
            self.ui
                .widget(cx, ids!(h_printer_mode))
                .set_text(cx, &plain_display_text(&st.t("printer_mode_heading")));
            for path in [ids!(printer_mode_thermal), ids!(printer_mode_thermal_on)] {
                self.ui.button(cx, path).set_text(cx, &st.t("printer_mode_thermal_short"));
            }
            for path in [ids!(printer_mode_standard), ids!(printer_mode_standard_on)] {
                self.ui.button(cx, path).set_text(cx, &st.t("printer_mode_standard_short"));
            }
            for path in [ids!(printer_mode_landscape), ids!(printer_mode_landscape_on)] {
                self.ui.button(cx, path).set_text(cx, &st.t("printer_mode_landscape_short"));
            }
            self.ui
                .button(cx, ids!(printer_format_custom))
                .set_text(cx, &st.t("printer_format_custom"));
        }
        self.show_found_printers(cx);
        self.sync_job_format_ui(cx);
        // Receipt / AWB Label checklist faces — formats already save themselves.
        {
            let st = app_state().lock().unwrap();
            let receipt_n = st
                .printer_draft
                .route_for(print_share::RouteKey::Receipt)
                .len();
            let label_n = st
                .printer_draft
                .route_for(print_share::RouteKey::Label)
                .len();
            let receipt_face = if receipt_n == 0 {
                st.t("receipt_printers_dd")
            } else {
                st.t("receipt_printers_dd_n")
                    .replace("{n}", &receipt_n.to_string())
            };
            let label_face = if label_n == 0 {
                st.t("label_printers_dd")
            } else {
                st.t("label_printers_dd_n")
                    .replace("{n}", &label_n.to_string())
            };
            self.ui
                .button(cx, ids!(receipt_printers_dd))
                .set_text(cx, &receipt_face);
            self.ui
                .button(cx, ids!(label_printers_dd))
                .set_text(cx, &label_face);
        }
        let is_client = app_state().lock().unwrap().device_role == DeviceRole::Client;
        self.ui
            .widget(cx, ids!(printers_found_label))
            .set_visible(cx, !is_client);
        // Re-hide host-only discovery/assign after paint_choice_pair (Client).
        if is_client {
            for id in [
                ids!(find_printers_btn),
                ids!(printers_found_list),
                ids!(h_printers_pool),
                ids!(printers_pool_label),
                ids!(printer_label_input),
                ids!(printer_target_input),
                ids!(h_printer_mode),
                ids!(printer_mode_thermal),
                ids!(printer_mode_thermal_on),
                ids!(printer_mode_standard),
                ids!(printer_mode_standard_on),
                ids!(printer_mode_landscape),
                ids!(printer_mode_landscape_on),
                ids!(printer_format_custom),
                ids!(printer_add),
                ids!(printer_remove),
                ids!(h_printers_routes),
                ids!(printer_routes_label),
                ids!(h_route_pick),
                ids!(route_pick_receipt),
                ids!(route_pick_receipt_on),
                ids!(route_pick_label),
                ids!(route_pick_label_on),
                ids!(route_add_printer_input),
                ids!(route_add),
                ids!(route_up),
                ids!(route_down),
                ids!(route_remove),
                ids!(route_clear),
                ids!(printers_save),
                ids!(h_job_width),
                ids!(job_width_58),
                ids!(job_width_58_on),
                ids!(job_width_80),
                ids!(job_width_80_on),
                ids!(job_width_100),
                ids!(job_width_100_on),
                ids!(job_width_210),
                ids!(job_width_210_on),
                ids!(job_width_input),
                ids!(h_job_layout),
                ids!(job_layout_portrait),
                ids!(job_layout_portrait_on),
                ids!(job_layout_landscape),
                ids!(job_layout_landscape_on),
                ids!(h_job_delivery),
                ids!(job_deliv_os),
                ids!(job_deliv_os_on),
                ids!(job_deliv_escpos),
                ids!(job_deliv_escpos_on),
                ids!(h_job_size),
                ids!(job_size_input),
            ] {
                self.ui.widget(cx, id).set_visible(cx, false);
            }
        }
    }

    /// Settings → Printers: the saved printers as `name · paper`, the open
    /// one's Width / Length where it sits (docs/PRINTER.md § Paper and
    /// preview). Any number of printers; a printer with no paper yet has its
    /// driver asked (the answer fills it and paints again).
    fn paint_printer_rows(&mut self, cx: &mut Cx) {
        let (host, count, open_at, w, l, head_dots, reported, texts) = {
            let st = app_state().lock().unwrap();
            let printers = &st.printer_draft.printers;
            ask_drivers(printers);
            let open_at = st
                .printer_paper_open
                .as_deref()
                .and_then(|id| printers.iter().position(|p| p.id == id));
            let paper = open_at.and_then(|i| printers[i].virtual_paper());
            let w = paper.map(|p| os_paper::mm_text(p.width_mm)).unwrap_or_default();
            let l = paper
                .filter(|p| !p.is_roll())
                .map(|p| os_paper::mm_text(p.length_mm))
                .unwrap_or_default();
            // The head width as stored (a hand-edited nonsense value shows
            // too, so the owner can see and replace it).
            let head_dots = open_at
                .map(|i| printers[i].print_head_dots)
                .filter(|d| *d != 0)
                .map(|d| d.to_string())
                .unwrap_or_default();
            // What the printer's driver reports, read-only: its width and
            // length, or "N/A" when nothing reported them.
            let reported = match open_at.and_then(|i| printers[i].reported_paper()) {
                Some(r) => [os_paper::mm_text(r.width_mm), os_paper::mm_text(r.height_mm)],
                None => [st.t("na"), st.t("na")],
            };
            (
                st.device_role != DeviceRole::Client,
                printers.len(),
                open_at,
                w,
                l,
                head_dots,
                reported,
                [
                    st.t("print_head_dots"),
                    st.t("print_head_dots_help"),
                    st.t("paper_heading"),
                    st.t("printer_paper_help"),
                    st.t("virtual_width_mm"),
                    st.t("virtual_length_mm"),
                    st.t("reported_width_mm"),
                    st.t("reported_length_mm"),
                ],
            )
        };
        for (id, show) in [
            (ids!(printers_rows), host && count > 0),
            (ids!(printers_after_rows), host && open_at.is_some_and(|o| o + 1 < count)),
        ] {
            self.ui.widget(cx, id).set_visible(cx, show);
            self.ui.widget(cx, id).redraw(cx);
        }
        let open = host && open_at.is_some();
        self.ui.view(cx, ids!(printer_paper_editor)).set_visible(cx, open);
        if open {
            let [head_label, head_help, heading, help, w_label, l_label, reported_w_label, reported_l_label] = texts;
            let [reported_w, reported_l] = reported;
            self.ui
                .widget(cx, ids!(printer_paper_help))
                .as_info_help()
                .set_tip(&plain_display_text(&help));
            self.ui
                .widget(cx, ids!(printer_head_help))
                .as_info_help()
                .set_tip(&plain_display_text(&head_help));
            for (id, text) in [
                (ids!(h_printer_head), &head_label),
                (ids!(h_printer_paper), &heading),
                (ids!(h_printer_paper_w), &w_label),
                (ids!(h_printer_paper_l), &l_label),
                (ids!(h_printer_reported_w), &reported_w_label),
                (ids!(h_printer_reported_l), &reported_l_label),
                (ids!(printer_reported_w), &reported_w),
                (ids!(printer_reported_l), &reported_l),
            ] {
                self.ui.widget(cx, id).set_text(cx, &plain_display_text(text));
            }
            for (id, v) in [
                (ids!(printer_paper_w_input), &w),
                (ids!(printer_paper_l_input), &l),
                (ids!(printer_head_input), &head_dots),
            ] {
                let input = self.ui.text_input(cx, id);
                // Never under the owner's typing.
                if !cx.has_key_focus(input.area()) && input.text() != *v {
                    input.set_text(cx, v);
                }
            }
        }
        // The list is the rows above (no empty-state line: Find is beside it).
        self.ui.widget(cx, ids!(printers_pool_label)).set_visible(cx, false);
    }

    /// The focused job (receipt or AWB label) as it prints on the preview's
    /// printer: the dropdown face is `name · paper` of that printer (every
    /// saved printer can be picked; it changes the preview only), the ℹ says
    /// what the preview shows, the picture is the job's own sample on that
    /// paper — the one Test print sends (docs/PRINTER.md § Paper and preview).
    fn sync_job_preview(&mut self, cx: &mut Cx) {
        let (host, heading, tip, face, paper, format, text, lines) = {
            let st = app_state().lock().unwrap();
            let label = st.printer_route_key == "label";
            let key = parse_courier_route_key(&st.printer_route_key);
            let face = match st.preview_printer(label) {
                Some(p) => printer_paper_line(p, |k| st.t(k)),
                None => format!(
                    "{} · {}",
                    st.t("no_printer_assigned"),
                    st.t("paper_roll")
                        .replace("{w}", &os_paper::mm_text(print_share::DEFAULT_PAPER_WIDTH_MM))
                ),
            };
            let shop = st.venue_title.clone();
            let text = if label {
                labels::AwbLabel::sample(&shop).to_plain_text()
            } else {
                sample_receipt_text(&shop, &st.fiscal.format_now())
            };
            let paper = st.preview_paper(label);
            // The picked printer's two papers, read-only: what its driver
            // reports ("N/A" when nothing does) and the virtual paper the
            // picture is drawn on.
            let reported = match st.preview_printer(label) {
                Some(p) => reported_summary(p, |k| st.t(k)),
                None => st.t("na"),
            };
            let lines = [
                st.t("reported_paper").replace("{paper}", &reported),
                st.t("virtual_paper")
                    .replace("{paper}", &paper_text(paper.virtual_paper, |k| st.t(k))),
            ];
            (
                st.device_role != DeviceRole::Client,
                st.t("job_preview"),
                st.t("preview_help"),
                face,
                paper,
                st.printer_draft.format_for(key),
                text,
                lines,
            )
        };
        for id in [
            ids!(job_preview_head),
            ids!(job_preview_paper_dd),
            ids!(job_preview_reported),
            ids!(job_preview_virtual),
            ids!(job_place_grid),
            ids!(job_preview_card),
        ] {
            self.ui.widget(cx, id).set_visible(cx, host);
        }
        if !host {
            return;
        }
        let [reported, virtual_line] = lines;
        for (id, text) in [(ids!(job_preview_reported), &reported), (ids!(job_preview_virtual), &virtual_line)] {
            self.ui.widget(cx, id).set_text(cx, &plain_display_text(text));
        }
        // The nine squares are the paper: the focused job's place is lit —
        // the square is where the slip lands (left and right are the paper's
        // own sides in every language; docs/PRINTER.md § Paper and preview).
        for (down, row) in job_place_cells().into_iter().enumerate() {
            for (across, (idle, on)) in row.into_iter().enumerate() {
                let lit = format.place == os_paper::Place::new(down as u8, across as u8);
                self.paint_choice_pair(cx, idle, on, lit);
            }
        }
        self.ui
            .widget(cx, ids!(h_job_preview))
            .set_text(cx, &plain_display_text(&heading));
        self.ui
            .widget(cx, ids!(job_preview_help))
            .as_info_help()
            .set_tip(&plain_display_text(&tip));
        // A dropdown face is its value only; ComboField draws ˅ / ˄.
        let btn = self.ui.button(cx, ids!(job_preview_paper_dd));
        if btn.text() != face {
            btn.set_text(cx, &face);
        }
        if let Some(mut pic) = self
            .ui
            .widget(cx, ids!(job_preview))
            .borrow_mut::<SlipPicture>()
        {
            pic.show(cx, &format, &text, &paper);
        }
        self.ui.view(cx, ids!(job_preview_card)).redraw(cx);
    }

    /// Receipt and label each keep their own width, layout, delivery, and type size.
    fn sync_job_format_ui(&mut self, cx: &mut Cx) {
        let (fmt, test) = {
            let st = app_state().lock().unwrap();
            let label_job = st.printer_route_key == "label";
            let key = parse_courier_route_key(&st.printer_route_key);
            (
                st.printer_draft.format_for(key),
                st.t(if label_job {
                    "test_label_format"
                } else {
                    "test_receipt_format"
                }),
            )
        };
        self.ui.button(cx, ids!(job_format_test)).set_text(cx, &test);
        let mm = fmt.shown_content_width_mm();
        let width = self.ui.text_input(cx, ids!(job_width_input));
        if !cx.has_key_focus(width.area()) {
            width.set_text(cx, &mm.to_string());
        }
        let size = self.ui.text_input(cx, ids!(job_size_input));
        if !cx.has_key_focus(size.area()) {
            let shown = if (fmt.em - fmt.em.round()).abs() < 0.05 {
                format!("{}", fmt.em.round() as i32)
            } else {
                format!("{:.1}", fmt.em)
            };
            size.set_text(cx, &shown);
        }
        for (idle, on, choice) in [
            (ids!(job_width_58), ids!(job_width_58_on), 58u32),
            (ids!(job_width_80), ids!(job_width_80_on), 80),
            (ids!(job_width_100), ids!(job_width_100_on), 100),
            (ids!(job_width_210), ids!(job_width_210_on), 210),
        ] {
            self.paint_choice_pair(cx, idle, on, mm == choice);
        }
        self.paint_choice_pair(
            cx,
            ids!(job_layout_portrait),
            ids!(job_layout_portrait_on),
            !fmt.landscape,
        );
        self.paint_choice_pair(
            cx,
            ids!(job_layout_landscape),
            ids!(job_layout_landscape_on),
            fmt.landscape,
        );
        let del = fmt.delivery_id();
        self.paint_choice_pair(
            cx,
            ids!(job_deliv_os),
            ids!(job_deliv_os_on),
            del == print_share::DELIVERY_SYSTEM_SPOOLER || del.is_empty(),
        );
        self.paint_choice_pair(
            cx,
            ids!(job_deliv_escpos),
            ids!(job_deliv_escpos_on),
            del == print_share::DELIVERY_ESCPOS || del == print_share::DELIVERY_RAW_DEVICE,
        );
        self.sync_job_preview(cx);
    }

    /// Receipt / label format saves itself (owner, 2026-11-14: "every
    /// change is automatically saved"): the chips apply at once; a typed
    /// width or size restarts a short timer, and the timer — or leaving the
    /// screen — applies it, as the old Save button did.
    fn schedule_format_autosave(&mut self, cx: &mut Cx) {
        let mut st = app_state().lock().unwrap();
        st.format_save_job = true;
        if !st.format_save_timer.is_empty() {
            cx.stop_timer(st.format_save_timer);
        }
        st.format_save_timer = cx.start_timeout(FORMAT_AUTOSAVE_SECS);
    }

    /// Apply a typed width / size still waiting.
    fn flush_format_autosave(&mut self, cx: &mut Cx) {
        let job = {
            let mut st = app_state().lock().unwrap();
            if !st.format_save_timer.is_empty() {
                cx.stop_timer(st.format_save_timer);
                st.format_save_timer = Timer::empty();
            }
            std::mem::take(&mut st.format_save_job)
        };
        if !job {
            return;
        }
        let width_text = self.ui.text_input(cx, ids!(job_width_input)).text();
        let size_text = self.ui.text_input(cx, ids!(job_size_input)).text();
        let mm = width_text.trim().parse::<u32>().ok().filter(|n| (40..=210).contains(n));
        let em = size_text.trim().parse::<f32>().ok();
        if mm.is_none() && em.is_none() {
            return;
        }
        if let Err(e) = self.apply_focused_job(None, None, mm, em) {
            self.set_status(cx, e);
        }
    }

    fn apply_focused_job(
        &mut self,
        landscape: Option<bool>,
        delivery: Option<&str>,
        mm: Option<u32>,
        em: Option<f32>,
    ) -> Result<(), String> {
        let mut st = app_state().lock().unwrap();
        if st.device_role == DeviceRole::Client {
            return Err(st.t("printers_host_only"));
        }
        let label = st.printer_route_key == "label";
        let key = parse_courier_route_key(&st.printer_route_key);
        let cur = st.printer_draft.format_for(key);
        let land = landscape.unwrap_or(cur.landscape);
        let del = delivery.unwrap_or(cur.delivery_id()).to_string();
        st.printer_draft.set_job_drive(label, land, &del);
        if let Some(mm) = mm {
            st.printer_draft.set_content_width(label, mm);
        }
        if let Some(em) = em {
            st.printer_draft.set_type_size(label, em);
        }
        if let Some(base) = st.printers_base() {
            print_share::save_device_printers(&base, &st.printer_draft)?;
        }
        print_share::configure(st.printer_draft.clone());
        Ok(())
    }

    /// A square of the place grid was picked: the focused job (receipt or
    /// label) keeps the place with this device's printers, as it keeps
    /// portrait / landscape, and the preview draws it at once.
    fn apply_focused_job_place(&mut self, place: os_paper::Place) -> Result<(), String> {
        let mut st = app_state().lock().unwrap();
        if st.device_role == DeviceRole::Client {
            return Err(st.t("printers_host_only"));
        }
        let label = st.printer_route_key == "label";
        st.printer_draft.set_job_place(label, place);
        if let Some(base) = st.printers_base() {
            print_share::save_device_printers(&base, &st.printer_draft)?;
        }
        print_share::configure(st.printer_draft.clone());
        Ok(())
    }

    fn print_focused_job_sample(&mut self, cx: &mut Cx) {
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
            return;
        }
        let width_text = self.ui.text_input(cx, ids!(job_width_input)).text();
        let size_text = self.ui.text_input(cx, ids!(job_size_input)).text();
        let mm = width_text.trim().parse::<u32>().ok().filter(|n| (40..=210).contains(n));
        let em = size_text.trim().parse::<f32>().ok();
        if let Err(e) = self.apply_focused_job(None, None, mm, em) {
            self.set_status(cx, e);
            return;
        }
        let (label, shop, when, dir, key) = {
            let st = app_state().lock().unwrap();
            let label = st.printer_route_key == "label";
            let key = parse_courier_route_key(&st.printer_route_key);
            (
                label,
                st.venue_title.clone(),
                st.fiscal.format_now(),
                st.data_base.clone(),
                key,
            )
        };
        if print_share::printers().destinations_for(key).is_empty() {
            self.set_status(cx, app_t("test_print_no_printer"));
            self.sync_chrome(cx);
            return;
        }
        let text = if label {
            labels::AwbLabel::sample(&shop).to_plain_text()
        } else {
            sample_receipt_text(&shop, &when)
        };
        let kind = if label {
            print_share::PrintKind::Label
        } else {
            print_share::PrintKind::Receipt
        };
        match print_share::print_route(kind, key, &text, dir.as_deref()) {
            Ok(share) if share.opened => self.set_status(
                cx,
                app_t(if label {
                    "test_label_sent"
                } else {
                    "test_receipt_sent"
                }),
            ),
            Ok(_) => self.set_status(cx, app_t("test_print_no_printer")),
            Err(e) => self.set_status(cx, e),
        }
        self.sync_chrome(cx);
    }

    fn save_venue_brand(&mut self, cx: &mut Cx) {
        self.ensure_store(cx);
        let title = self.ui.text_input(cx, ids!(venue_title_input)).text();
        let outcome = (|| {
            let mut st = app_state().lock().unwrap();
            let actor = st
                .session
                .clone()
                .ok_or_else(|| "Unlock as Owner to change brand".to_string())?;
            if !actor.is_owner() {
                return Err("Only Owner can change in-app brand".to_string());
            }
            let (icon_filename, icon_bytes, draft_path) =
                if let Some(path) = st.draft_venue_icon_path.clone() {
                    let bytes = std::fs::read(&path)
                        .map_err(|e| format!("Could not read the icon: {e}"))?;
                    let filename = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("venue_icon.webp")
                        .to_string();
                    (filename, bytes, Some(path))
                } else {
                    (String::new(), Vec::new(), None)
                };
            let msg = st.books_op(BooksOp::SetVenueBrand {
                title: title.clone(),
                icon_filename,
                icon_bytes,
            })?;
            if let Some(path) = draft_path {
                if let Some(store) = st.store.as_ref() {
                    if let Ok(dir) = store.brand_images_dir() {
                        invalidate_image_loads_for_path(&dir.join("venue_icon.webp"));
                    }
                }
                invalidate_image_loads_for_path(&path);
                st.venue_icon_key = Some("custom:venue_icon.webp".into());
                st.draft_venue_icon_path = None;
            }
            st.venue_title = title.trim().to_string();
            Ok(msg)
        })();
        match outcome {
            Ok(msg) => self.set_status(cx, msg),
            Err(e) => self.set_status(cx, e),
        }
        self.sync_chrome(cx);
    }

    fn clear_venue_icon(&mut self, cx: &mut Cx) {
        self.ensure_store(cx);
        let outcome = (|| {
            let mut st = app_state().lock().unwrap();
            let actor = st
                .session
                .clone()
                .ok_or_else(|| "Unlock as Owner to change brand".to_string())?;
            if !actor.is_owner() {
                return Err("Only Owner can change in-app brand".to_string());
            }
            let msg = st.books_op(BooksOp::ClearVenueIcon)?;
            st.venue_icon_key = None;
            st.draft_venue_icon_path = None;
            Ok(msg)
        })();
        match outcome {
            Ok(msg) => self.set_status(cx, msg),
            Err(e) => self.set_status(cx, e),
        }
        self.sync_chrome(cx);
    }

    fn pick_venue_icon(&mut self, cx: &mut Cx) {
        {
            let st = app_state().lock().unwrap();
            match &st.session {
                Some(a) if a.is_owner() => {}
                Some(_) => {
                    drop(st);
                    self.set_status(cx, "Only Owner can change in-app brand");
                    return;
                }
                None => {
                    drop(st);
                    self.set_status(cx, "Unlock as Owner to change brand");
                    return;
                }
            }
        }
        let dialog = FileDialog::new()
            .set_title("Choose venue icon".into())
            .add_filter(
                "Images".into(),
                vec![
                    "webp".into(),
                    "png".into(),
                    "jpg".into(),
                    "jpeg".into(),
                    "gif".into(),
                    "bmp".into(),
                ],
            )
            .set_id(live_id!(venue_icon_pick));
        cx.open_select_file_dialog(dialog);
        self.set_status(cx, "Opening icon picker…");
    }

    /// Onboarding logo pick: same image dialog, but the chosen file is
    /// imported immediately (no draft/Save-brand step during setup).
    fn pick_onboard_icon(&mut self, cx: &mut Cx) {
        let dialog = FileDialog::new()
            .set_title("Choose shop logo".into())
            .add_filter(
                "Images".into(),
                vec![
                    "webp".into(),
                    "png".into(),
                    "jpg".into(),
                    "jpeg".into(),
                    "gif".into(),
                    "bmp".into(),
                ],
            )
            .set_id(live_id!(onboard_icon_pick));
        cx.open_select_file_dialog(dialog);
        self.set_status(cx, "Opening logo picker…");
    }

    /// Push history when `record_history` (both peer jumps and drill-downs).
    /// Entering or leaving Lock/Onboard clears stacks via `screen_keeps_history`
    /// so Back cannot return to setup after the main screen is open. During
    /// Onboard, nested Back still uses the explicit DeviceSetup parent pushed
    /// at owner-setup.
    fn set_screen(&mut self, st: &mut AppState, next: Screen, record_history: bool) {
        if st.screen == next {
            return;
        }
        if record_history && screen_keeps_history(st.screen) && screen_keeps_history(next) {
            st.nav_back.push(st.screen);
            if st.nav_back.len() > 32 {
                st.nav_back.remove(0);
            }
            st.nav_forward.clear();
        } else if !screen_keeps_history(next) || !screen_keeps_history(st.screen) {
            st.nav_back.clear();
            st.nav_forward.clear();
        }
        st.suggest_open = None;
        st.screen = next;
    }

    /// Drill-down under a peer (Settings → Sidebar settings, …).
    /// Pushes visit history; header ‹ shows when Back can run — see
    /// [`header_back_visible`].
    fn go(&mut self, cx: &mut Cx, screen: Screen) {
        self.go_with(cx, screen, false);
    }

    /// Chrome peer switch (bottom nav / side rail / shortcuts).
    /// Pushes visit history like a browser; header ‹ appears when `nav_back`
    /// is non-empty. Clears in-screen Settings layers so they cannot linger.
    /// Nested drill-downs use [`go`]. Platform Back/Forward: [`navigate_back`]
    /// / [`navigate_forward`].
    fn go_peer(&mut self, cx: &mut Cx, screen: Screen) {
        self.go_with(cx, screen, true);
    }

    /// `is_peer`: chrome tab jump (clear in-screen layers). Both paths record
    /// visit history when `screen_keeps_history` allows.
    /// A switch to a screen that took ≥ 1 s last time (slow device, big
    /// shop) first paints the loading screen and runs on the next frame, so
    /// the tap is answered at once (owner, 2026-11-13).
    fn go_with(&mut self, cx: &mut Cx, screen: Screen, is_peer: bool) {
        let elsewhere = app_state().lock().unwrap().screen != screen;
        if elsewhere && nav_was_slow(screen) {
            self.ui
                .widget(cx, ids!(nav_loading_label))
                .set_text(cx, &app_t("nav_loading"));
            self.ui.view(cx, ids!(nav_loading)).set_visible(cx, true);
            self.ui.redraw(cx);
            *nav_veil_pending().lock().unwrap() = Some((cx.new_next_frame(), screen, is_peer));
            return;
        }
        self.go_with_now(cx, screen, is_peer);
    }

    /// The loading screen's frame has painted: switch now, then take it down.
    fn finish_nav_veil(&mut self, cx: &mut Cx, e: &NextFrameEvent) {
        let due = {
            let mut pending = nav_veil_pending().lock().unwrap();
            match pending.as_ref() {
                Some((frame, _, _)) if e.set.contains(frame) => pending.take(),
                _ => None,
            }
        };
        if let Some((_, screen, is_peer)) = due {
            self.go_with_now(cx, screen, is_peer);
            self.ui.view(cx, ids!(nav_loading)).set_visible(cx, false);
            self.ui.redraw(cx);
        }
    }

    fn go_with_now(&mut self, cx: &mut Cx, screen: Screen, is_peer: bool) {
        // More hub removed — its destinations are chrome peers.
        let screen = if screen == Screen::More {
            Screen::Rates
        } else {
            screen
        };
        {
            let mut st = app_state().lock().unwrap();
            if st.must_confirm_device_role && screen != Screen::DeviceSetup {
                st.status = st.t("device_use_q");
                self.set_screen(&mut st, Screen::DeviceSetup, false);
            } else if st.awaiting_app_template && screen != Screen::DeviceSetup {
                st.status = st.t("app_template_status");
                self.set_screen(&mut st, Screen::DeviceSetup, false);
            } else if st.device_role == DeviceRole::Client
                && !st.client_paired
                && !matches!(
                    screen,
                    Screen::ClientPair | Screen::DeviceSetup | Screen::Lock
                )
            {
                st.status = "Pair this extra till to the shop device first".into();
                self.set_screen(&mut st, Screen::ClientPair, false);
            } else if st.session.is_none()
                && !matches!(
                    screen,
                    Screen::Lock | Screen::DeviceSetup | Screen::Onboard | Screen::ClientPair
                )
            {
                st.status = "Unlock first".into();
                self.set_screen(&mut st, Screen::Lock, false);
            } else if st.session.is_some()
                && st.owner_setup_complete
                && !st.onboarding_complete
                && st.device_role.is_host()
                && !matches!(screen, Screen::Onboard | Screen::DeviceSetup | Screen::Lock)
            {
                self.set_screen(&mut st, Screen::Onboard, false);
            } else {
                if is_peer {
                    // Clear Settings section so ‹ does not linger on the next
                    // peer. Keep nav_back / nav_forward for platform gestures.
                    st.settings_panel = None;
                }
                self.set_screen(&mut st, screen, true);
                if screen == Screen::Settings {
                    // Settings tab / peer opens on its hub. History Back into
                    // Settings (set_screen, not go_with) keeps the section.
                    st.settings_panel = None;
                }
                // A device opens each screen on the office's latest books.
                st.pull_from_server();
                // Person caps drive these screens on a Client till too —
                // shop writes go over `/books`. Do not demote capable people.
            }
        }
        // Do not auto-scan printers on Settings open — Find is explicit.
        diag::breadcrumb(
            if is_peer { "go_peer" } else { "go" },
            format!("{screen:?}"),
        );
        // Time this switch up to its first draw (`note_nav_draw`).
        let landed = app_state().lock().unwrap().screen;
        *nav_measure().lock().unwrap() = Some((landed, Instant::now()));
        self.sync_chrome(cx);
        // A Settings section nav item: its section, now that Settings is up.
        let panel = {
            let mut st = app_state().lock().unwrap();
            let p = st.settings_panel_after_go.take();
            p.filter(|_| st.screen == Screen::Settings)
        };
        if panel.is_some() {
            self.open_settings_panel(cx, panel);
        }
    }

    /// Open a chrome peer the way its sidebar / bottom-bar item does — rights
    /// checked, its data refreshed. Settings' sidebar rows call it too
    /// (owner, 2026-11-14: a row taps through to its screen).
    fn open_nav_tab(&mut self, cx: &mut Cx, tab: NavTab) {
        if let Some(panel) = nav_tab_settings_panel(tab) {
            // A Settings section: the Settings screen, then that section.
            cx.set_key_focus(Area::Empty);
            let allowed = app_state()
                .lock()
                .unwrap()
                .session
                .as_ref()
                .is_some_and(|s| s.can_access_settings());
            if allowed {
                app_state().lock().unwrap().settings_panel_after_go = Some(panel);
                self.go_peer(cx, Screen::Settings);
            } else {
                self.set_status(cx, "Not allowed");
            }
            return;
        }
        match Some(tab) {
            Some(NavTab::Books) => {
                // Drop leftover focus so the old Sell face cannot look selected.
                cx.set_key_focus(Area::Empty);
                self.go_peer(cx, Screen::Books);
            }
            Some(NavTab::Sell) => {
                cx.set_key_focus(Area::Empty);
                self.go_peer_if_allowed(cx, Screen::Pos, |s| s.can_access_sell());
            }
            Some(NavTab::Board) => {
                let result = (|| -> Result<(), String> {
                    let mut st = app_state().lock().unwrap();
                    st.refresh_today_board()
                })();
                if let Err(e) = result {
                    self.set_status(cx, e);
                } else {
                    cx.set_key_focus(Area::Empty);
                    self.go_peer_if_allowed(cx, Screen::Board, |s| s.can_access_sell());
                }
            }
            Some(NavTab::Buy) => {
                cx.set_key_focus(Area::Empty);
                self.go_peer_if_allowed(cx, Screen::Buy, |s| {
                    s.can_access_inventory() || s.can_access_sales() || s.is_owner()
                });
            }
            Some(NavTab::Rates) => {
                cx.set_key_focus(Area::Empty);
                self.go_peer_if_allowed(cx, Screen::Rates, |s| s.can_access_items());
            }
            Some(NavTab::Sales) => {
                cx.set_key_focus(Area::Empty);
                self.go_peer_if_allowed(cx, Screen::Sales, |s| s.can_access_sales());
            }
            Some(NavTab::Credit) => {
                cx.set_key_focus(Area::Empty);
                self.go_peer_if_allowed(cx, Screen::Credit, |s| s.can_access_credit());
            }
            Some(NavTab::Team) => {
                cx.set_key_focus(Area::Empty);
                self.go_peer_if_allowed(cx, Screen::Team, |s| {
                    s.can_manage_team() || s.can_change_own_credentials()
                });
            }
            Some(NavTab::Settings) => {
                cx.set_key_focus(Area::Empty);
                self.go_peer_if_allowed(cx, Screen::Settings, |s| s.can_open_settings_shell());
            }
            Some(NavTab::DayClose) => {
                let result = (|| -> Result<(), String> {
                    let mut st = app_state().lock().unwrap();
                    st.refresh_day_close_text()?;
                    Ok(())
                })();
                if let Err(e) = result {
                    self.set_status(cx, e);
                } else {
                    self.go_peer(cx, Screen::DayClose);
                }
            }
            Some(NavTab::Ops)
            | Some(NavTab::Cod)
            | Some(NavTab::Riders)
            | Some(NavTab::Reports) => {
                let focus = match Some(tab) {
                    Some(NavTab::Ops) => ReportsNav::Ops,
                    Some(NavTab::Cod) => ReportsNav::Cod,
                    Some(NavTab::Riders) => ReportsNav::Riders,
                    _ => ReportsNav::Bank,
                };
                let result = (|| -> Result<(), String> {
                    let mut st = app_state().lock().unwrap();
                    let actor = st.actor()?;
                    if !actor.is_owner() && !actor.can_access_sales() {
                        return Err("Not allowed".into());
                    }
                    st.reports_nav = focus;
                    st.refresh_reports_facet()?;
                    Ok(())
                })();
                if let Err(e) = result {
                    self.set_status(cx, e);
                } else {
                    self.go_peer(cx, Screen::Reports);
                }
            }
            Some(NavTab::Inventory) => {
                let result = (|| -> Result<(), String> {
                    let mut st = app_state().lock().unwrap();
                    let actor = st.actor()?;
                    if !actor.can_access_inventory() && !actor.is_owner() {
                        return Err("Not allowed for your role".into());
                    }
                    st.refresh_inventory_text()?;
                    Ok(())
                })();
                if let Err(e) = result {
                    self.set_status(cx, e);
                } else {
                    self.go_peer(cx, Screen::Inventory);
                }
            }
            Some(NavTab::Branches) => {
                let result = (|| -> Result<(), String> {
                    let mut st = app_state().lock().unwrap();
                    let actor = st.actor()?;
                    if !actor.can_access_branches() && !actor.is_owner() {
                        return Err("Not allowed for your role".into());
                    }
                    st.refresh_branches_text()?;
                    Ok(())
                })();
                if let Err(e) = result {
                    self.set_status(cx, e);
                } else {
                    self.go_peer(cx, Screen::Branches);
                }
            }
            Some(NavTab::Lock) => {
                self.clear_undo_snackbar(cx);
                let dest = {
                    let mut st = app_state().lock().unwrap();
                    if let Some(store) = st.store.as_ref() {
                        let _ = store.set_active_session_staff_id(None);
                    }
                    st.set_session(None);
                    st.clear_team_edit_selection();
                    st.pin_buffer.clear();
                    st.status = "Locked".into();
                    if st.must_confirm_device_role {
                        Screen::DeviceSetup
                    } else {
                        Screen::Lock
                    }
                };
                self.go_peer(cx, dest);
            }
            Some(_) | None => {}
        }
    }

    fn go_peer_if_allowed(
        &mut self,
        cx: &mut Cx,
        screen: Screen,
        allowed: impl Fn(&StaffMember) -> bool,
    ) {
        let ok = {
            let st = app_state().lock().unwrap();
            st.session.as_ref().map(allowed).unwrap_or(false)
        };
        if ok {
            self.go_peer(cx, screen);
        } else {
            self.set_status(cx, "Not allowed for your role");
        }
    }

    fn ensure_diag_ready(&self) {
        let base = app_state().lock().unwrap().data_base.clone();
        if let Some(base) = base {
            diag::ensure_ready(&base, store::APP_ID, env!("CARGO_PKG_VERSION"));
        } else if let Ok(dir) = store::data_dir() {
            diag::ensure_ready(&dir, store::APP_ID, env!("CARGO_PKG_VERSION"));
        }
    }

    fn sync_diag_panel(&mut self, cx: &mut Cx) {
        self.ensure_diag_ready();
        self.ui
            .widget(cx, ids!(diag_status_label))
            .set_text(cx, &plain_display_text(&diag::status_text()));
        let status = diag::status();
        // Never invent Info when diag is still down — that lied next to a warn toast.
        let level = status.as_ref().map(|s| s.min_level);
        let support = status.as_ref().is_some_and(|s| s.support_active);
        let approved = status.as_ref().is_some_and(|s| s.send_approval_ready);
        let approved_secs = status
            .as_ref()
            .map(|s| s.send_approval_remaining_secs)
            .unwrap_or(0);
        for (off, on, lv) in [
            (ids!(diag_level_error), ids!(diag_level_error_on), diag::Level::Error),
            (ids!(diag_level_warn), ids!(diag_level_warn_on), diag::Level::Warn),
            (ids!(diag_level_info), ids!(diag_level_info_on), diag::Level::Info),
            (ids!(diag_level_debug), ids!(diag_level_debug_on), diag::Level::Debug),
        ] {
            self.paint_choice_pair(cx, off, on, level == Some(lv));
        }
        self.paint_choice_pair(
            cx,
            ids!(diag_support_start),
            ids!(diag_support_start_on),
            !support,
        );
        self.paint_choice_pair(
            cx,
            ids!(diag_support_stop),
            ids!(diag_support_stop_on),
            support,
        );
        self.ui
            .button(cx, ids!(diag_approve_send_on))
            .set_text(cx, &format!("Approved · {approved_secs}s"));
        self.paint_choice_pair(
            cx,
            ids!(diag_approve_send),
            ids!(diag_approve_send_on),
            approved,
        );
    }

    fn handle_diag_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if app_state().lock().unwrap().screen != Screen::Settings {
            return;
        }
        for (id, level) in [
            (ids!(diag_level_error), diag::Level::Error),
            (ids!(diag_level_error_on), diag::Level::Error),
            (ids!(diag_level_warn), diag::Level::Warn),
            (ids!(diag_level_warn_on), diag::Level::Warn),
            (ids!(diag_level_info), diag::Level::Info),
            (ids!(diag_level_info_on), diag::Level::Info),
            (ids!(diag_level_debug), diag::Level::Debug),
            (ids!(diag_level_debug_on), diag::Level::Debug),
        ] {
            if self.ui.button(cx, id).clicked(actions) {
                self.ensure_diag_ready();
                diag::end_support_session();
                diag::set_min_level(level);
                self.sync_diag_panel(cx);
                let shown = diag::status()
                    .map(|s| s.min_level)
                    .unwrap_or(level);
                self.show_ok(cx, format!("Diagnostics level: {}", shown.as_str()));
                return;
            }
        }
        if self.choice_chip_clicked(
            cx,
            actions,
            ids!(diag_support_start),
            ids!(diag_support_start_on),
        ) {
            self.ensure_diag_ready();
            diag::start_support_session(None);
            self.sync_diag_panel(cx);
            if diag::status().is_some_and(|s| s.support_active) {
                self.show_ok(cx, app_t("diag_support_started"));
            } else {
                self.show_error(cx, "Diagnostics not ready");
            }
            return;
        }
        if self.choice_chip_clicked(
            cx,
            actions,
            ids!(diag_support_stop),
            ids!(diag_support_stop_on),
        ) {
            self.ensure_diag_ready();
            diag::end_support_session();
            self.sync_diag_panel(cx);
            if diag::status().is_some_and(|s| !s.support_active) {
                self.show_ok(cx, app_t("diag_support_ended"));
            } else {
                self.show_error(cx, "Diagnostics not ready");
            }
            return;
        }
        if self.ui.button(cx, ids!(diag_export_local)).clicked(actions) {
            if !diag_export_busy().load(std::sync::atomic::Ordering::SeqCst) {
                self.set_status(cx, "Exporting diagnostics…");
                self.paint_submit_busy_chrome(cx);
                diag_export_job(false);
            }
            return;
        }
        if self.ui.button(cx, ids!(diag_export_local_cancel)).clicked(actions)
            || self.ui.button(cx, ids!(diag_export_send_cancel)).clicked(actions)
        {
            request_books_job_cancel();
            self.paint_submit_busy_chrome(cx);
            return;
        }
        if self.choice_chip_clicked(
            cx,
            actions,
            ids!(diag_approve_send),
            ids!(diag_approve_send_on),
        ) {
            self.ensure_diag_ready();
            diag::approve_send();
            self.sync_diag_panel(cx);
            if diag::status().is_some_and(|s| s.send_approval_ready) {
                self.show_warn(cx, app_t("diag_send_approved"));
            } else {
                self.show_error(cx, "Diagnostics not ready");
            }
            return;
        }
        if self.ui.button(cx, ids!(diag_export_send)).clicked(actions) {
            if !diag_export_busy().load(std::sync::atomic::Ordering::SeqCst) {
                self.set_status(cx, "Creating share package…");
                self.paint_submit_busy_chrome(cx);
                diag_export_job(true);
            }
            return;
        }
        if self.ui.button(cx, ids!(diag_clear)).clicked(actions) {
            match diag::clear_logs() {
                Ok(()) => {
                    self.sync_diag_panel(cx);
                    self.show_ok(cx, app_t("diag_cleared"));
                }
                Err(e) => self.show_error(cx, e),
            }
        }
    }

    fn copy_text_to_clipboard(&mut self, cx: &mut Cx, text: &str) {
        // Makepad's clipboard op reaches Android's ClipboardManager, which
        // `arboard` cannot; the desktop call is the immediate-feedback path.
        cx.copy_to_clipboard(text);
        let desktop_ok = print_share::copy_text(text);
        println!("Kumkaj share:\n{text}");
        {
            let mut st = app_state().lock().unwrap();
            st.last_receipt = text.to_string();
            st.status = if desktop_ok || cfg!(target_os = "android") {
                "Copied to clipboard".into()
            } else {
                "Receipt in strip — use Print / share if clipboard unavailable".into()
            };
        }
        self.sync_chrome(cx);
    }

    fn print_or_share_receipt(&mut self, cx: &mut Cx, text: &str) {
        cx.copy_to_clipboard(text);
        let _ = print_share::copy_text(text);
        // Android: ACTION_SEND chooser, unless a network printer takes the
        // bill. Other platforms ignore this and open the file below.
        if !print_share::prints_here(print_share::PrintKind::Receipt) {
            cx.share_text(text);
        }
        let app_files = cx.get_data_dir().map(PathBuf::from);
        match print_share::print_text(print_share::PrintKind::Receipt, text, app_files.as_deref()) {
            Ok(share) => {
                let mut st = app_state().lock().unwrap();
                st.last_receipt = text.to_string();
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
                st.last_receipt = text.to_string();
                st.status = format!("Receipt copied · file not saved ({e})");
            }
        }
        self.sync_chrome(cx);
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
            ids!(venue_title_input),
            ids!(menu_tax_input),
            ids!(menu_category_input),
            ids!(menu_modifiers_input),
            ids!(inv_item_input),
            ids!(inv_qty_input),
            ids!(inv_note_input),
            ids!(inv_cost_input),
            ids!(inv_supplier_input),
            ids!(org_name_input),
            ids!(branch_name_input),
            ids!(branch_code_input),
            ids!(branch_switch_input),
            ids!(country_code_input),
            ids!(business_tax_id_input),
            ids!(service_bps_input),
            ids!(onboard_venue_input),
            ids!(onboard_org_input),
            ids!(client_host_input),
            ids!(client_code_input),
            ids!(client_name_input),
            ids!(server_name_input),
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
        let (cart_n, amend_n) = {
            let st = app_state().lock().unwrap();
            (st.cart.lines.len(), st.amend_cart.lines.len())
        };
        for (list_path, n) in [(ids!(cart_list), cart_n), (ids!(amend_cart_list), amend_n)] {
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
}

/// A screen switch that took at least this long (tap → first draw) shows the
/// loading screen first next time.
const NAV_VEIL_MS: f64 = 1000.0;

/// Last measured switch cost per screen (ms).
fn nav_costs() -> &'static Mutex<Vec<(Screen, f64)>> {
    static COSTS: OnceLock<Mutex<Vec<(Screen, f64)>>> = OnceLock::new();
    COSTS.get_or_init(|| Mutex::new(Vec::new()))
}

/// The switch being timed: target screen and when it started.
fn nav_measure() -> &'static Mutex<Option<(Screen, Instant)>> {
    static M: Mutex<Option<(Screen, Instant)>> = Mutex::new(None);
    &M
}

/// A deferred switch waiting for the loading screen's frame.
fn nav_veil_pending() -> &'static Mutex<Option<(NextFrame, Screen, bool)>> {
    static P: Mutex<Option<(NextFrame, Screen, bool)>> = Mutex::new(None);
    &P
}

fn nav_was_slow(screen: Screen) -> bool {
    // `KUMKAJ_NAV_VEIL_MS` lowers the bar to test the loading screen on a
    // fast machine.
    static LIMIT: OnceLock<f64> = OnceLock::new();
    let limit = *LIMIT.get_or_init(|| {
        std::env::var("KUMKAJ_NAV_VEIL_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(NAV_VEIL_MS)
    });
    let last = nav_costs()
        .lock()
        .unwrap()
        .iter()
        .find(|(s, _)| *s == screen)
        .map(|(_, ms)| *ms);
    match last {
        Some(ms) if ms >= limit => {
            makepad_widgets::log!("Kumkaj nav: loading screen for {screen:?} (last switch {ms:.0} ms)");
            true
        }
        _ => false,
    }
}

/// After a draw: if a screen switch was being timed, record what it cost.
fn note_nav_draw() {
    let Some((screen, started)) = nav_measure().lock().unwrap().take() else {
        return;
    };
    let ms = started.elapsed().as_secs_f64() * 1000.0;
    let mut costs = nav_costs().lock().unwrap();
    match costs.iter_mut().find(|(s, _)| *s == screen) {
        Some(entry) => entry.1 = ms,
        None => costs.push((screen, ms)),
    }
}

/// The 3 × 3 grid's buttons under the job preview's printer, by row (top,
/// middle, bottom) and column (left to right): idle and picked.
fn job_place_cells() -> [[(&'static [LiveId], &'static [LiveId]); 3]; 3] {
    [
        [
            (ids!(job_place_0_0), ids!(job_place_0_0_on)),
            (ids!(job_place_0_1), ids!(job_place_0_1_on)),
            (ids!(job_place_0_2), ids!(job_place_0_2_on)),
        ],
        [
            (ids!(job_place_1_0), ids!(job_place_1_0_on)),
            (ids!(job_place_1_1), ids!(job_place_1_1_on)),
            (ids!(job_place_1_2), ids!(job_place_1_2_on)),
        ],
        [
            (ids!(job_place_2_0), ids!(job_place_2_0_on)),
            (ids!(job_place_2_1), ids!(job_place_2_1_on)),
            (ids!(job_place_2_2), ids!(job_place_2_2_on)),
        ],
    ]
}
