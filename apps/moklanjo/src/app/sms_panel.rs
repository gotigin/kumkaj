// Settings → Local SMS: this desk's SMS phone (Wadhu SMS Gateway on the same
// Wi-Fi). Painting, the two buttons, and the pairing worker's answer. Pairing
// runs off the UI thread; the token is kept beside this shop's books
// (`sms_gateway`). With no phone paired, SMS stays queued and selling goes on.
impl App {
    /// Status line, the Allow-code field, Pair / Forget. A Client only reads.
    fn paint_sms_panel(&mut self, cx: &mut Cx) {
        let (title, help, hint, unpaired, paired_tpl, code_ph, pair, forget, is_client, view, allowed) = {
            let st = app_state().lock().unwrap();
            let view = st
                .store
                .as_ref()
                .map(|s| sms_gateway::view(s.db_path()))
                .unwrap_or(sms_gateway::SmsGatewayView {
                    paired: false,
                    base_url: String::new(),
                });
            let allowed = st
                .session
                .as_ref()
                .map(|m| m.is_owner() || m.can_access_settings())
                .unwrap_or(false);
            (
                st.t("settings_sec_sms"),
                st.t("sms_local_help"),
                st.t("sms_local_server_only"),
                st.t("sms_local_unpaired"),
                st.t("sms_local_paired"),
                st.t("sms_local_code_ph"),
                st.t("sms_local_pair"),
                st.t("sms_local_forget"),
                st.device_role == DeviceRole::Client,
                view,
                allowed,
            )
        };
        self.ui
            .widget(cx, ids!(h_sms))
            .set_text(cx, &plain_display_text(&title));
        {
            // On a Client the tip also says where pairing is done: an
            // instruction belongs in the ℹ, never a line on the page.
            let tip_text = if is_client { format!("{help}\n\n{hint}") } else { help };
            let tip = self.ui.widget(cx, ids!(h_sms_help)).as_info_help();
            tip.set_tip(&plain_display_text(&tip_text));
        }
        let status = if view.paired {
            paired_tpl.replace("{url}", &view.base_url)
        } else {
            unpaired
        };
        self.ui
            .widget(cx, ids!(sms_status_label))
            .set_text(cx, &plain_display_text(&status));
        let code = self.ui.text_input(cx, ids!(sms_code_input));
        code.set_empty_text(cx, code_ph);
        let editable = allowed && !is_client;
        code.set_visible(cx, editable);
        self.ui.button(cx, ids!(sms_pair_btn)).set_text(cx, &pair);
        self.ui.button(cx, ids!(sms_pair_btn)).set_visible(cx, editable);
        self.ui.button(cx, ids!(sms_forget_btn)).set_text(cx, &forget);
        self.ui
            .button(cx, ids!(sms_forget_btn))
            .set_visible(cx, editable && view.paired);
    }

    /// The open books, when this person may change the SMS pairing on this
    /// device; otherwise the refusal to show.
    fn sms_pairing_books() -> Result<PathBuf, String> {
        let st = app_state().lock().unwrap();
        if st.device_role == DeviceRole::Client {
            return Err(st.t("sms_local_server_only"));
        }
        let allowed = st
            .session
            .as_ref()
            .map(|m| m.is_owner() || m.can_access_settings())
            .unwrap_or(false);
        if !allowed {
            return Err(st.t("sms_local_not_allowed"));
        }
        st.store
            .as_ref()
            .map(|s| s.db_path().to_path_buf())
            .ok_or_else(|| "No store".to_string())
    }

    /// Pair phone / Forget phone.
    fn handle_sms_buttons(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(sms_pair_btn)).clicked(actions) {
            let typed = self.ui.text_input(cx, ids!(sms_code_input)).text();
            let ready = sms_gateway::normalize_allow_code(&typed)
                .ok_or_else(|| app_t("sms_local_bad_code"))
                .and_then(|code| Self::sms_pairing_books().map(|path| (path, code)));
            match ready {
                Ok((path, code)) => {
                    if sms_gateway::begin_pair(path, code) {
                        self.show_work_status(cx, app_t("sms_local_pairing"));
                    } else {
                        self.set_status(cx, app_t("sms_local_busy"));
                    }
                }
                Err(e) => self.show_refusal(cx, e),
            }
        }
        if self.ui.button(cx, ids!(sms_forget_btn)).clicked(actions) {
            match Self::sms_pairing_books() {
                Ok(path) => {
                    sms_gateway::clear_pair(&path);
                    self.clear_snack(cx);
                    self.set_status(cx, app_t("sms_local_forgotten"));
                }
                Err(e) => self.show_refusal(cx, e),
            }
            self.paint_sms_panel(cx);
        }
    }

    /// The pairing worker answered (checked on every `Event::Signal`).
    fn take_sms_pair_result(&mut self, cx: &mut Cx) {
        if !sms_gateway::pair_answer_ready() {
            return;
        }
        // An answer for a shop that is no longer the open one is dropped
        // unseen; the "pairing…" line goes either way.
        let open_books = app_state()
            .lock()
            .unwrap()
            .store
            .as_ref()
            .map(|s| s.db_path().to_path_buf());
        let result = sms_gateway::take_pair_result(open_books.as_deref());
        self.clear_stale_work_status(cx);
        match result {
            Some(Ok(_)) => {
                // A wrong code a moment ago is answered: its error would
                // otherwise outrank this line and stay up.
                self.clear_snack(cx);
                self.ui.text_input(cx, ids!(sms_code_input)).set_text(cx, "");
                self.set_status(cx, app_t("sms_local_paired_ok"));
                if app_state().lock().unwrap().settings_panel == Some("sms") {
                    self.paint_sms_panel(cx);
                }
            }
            // A text key from the pairing worker (any other error as it is).
            Some(Err(e)) => {
                let msg = app_t(&e);
                self.show_refusal(cx, msg);
            }
            None => {}
        }
    }
}
