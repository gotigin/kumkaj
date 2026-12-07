/// Settings full app-template import waiting on Owner wipe confirm.
#[derive(Clone, Debug)]
pub(crate) enum AppTemplateImportPending {
    Bundled { id: String, title: String },
    PackDir { dir: std::path::PathBuf, title: String },
}

/// A cloud sign-in made on the lock screen by an account this shop is not
/// linked to. Kept in memory only: the Owner's own PIN turns it into the
/// shop's link; any other unlock, a lock or a shop switch drops it
/// (`AppState::unlock`, `AppState::set_session`).
struct PendingCloudLink {
    /// The shop it was made for.
    books: PathBuf,
    bootstrap: cloud_api::CloudBootstrap,
    status_msg: String,
    at: std::time::Instant,
}

/// What a lock-screen cloud sign-in was started for, taken when Continue is
/// tapped (`AppState::start_cloud_sign_in`). Its answer is decided
/// (`cloud_auth::lock_sign_in`) only if, when it arrives, the same books are
/// open, nobody has been let in and the till has not locked since
/// (`lock_epoch`), and it is the latest sign-in started and was not
/// cancelled (`AppState::take_cloud_sign_in`). Otherwise nothing of it is
/// kept.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CloudSignInTicket {
    books: PathBuf,
    /// The request's number (`begin_cloud_auth_request`).
    seq: u64,
    lock_epoch: u64,
}

struct AppState {
    /// See [`PendingCloudLink`].
    pending_cloud_link: Option<PendingCloudLink>,
    /// The lock-screen cloud sign-in the screen waits for: the latest one
    /// started, until it is answered or cancelled ([`CloudSignInTicket`]).
    cloud_sign_in: Option<CloudSignInTicket>,
    /// Counts every unlock, lock and shop switch (`set_session`): a cloud
    /// sign-in's answer counts only in the lock period it was started in.
    lock_epoch: u64,
    /// The lock screen's cloud password is emptied at the next repaint: a
    /// sign-in ended (answered or cancelled), or someone was let in, or the
    /// till locked. The e-mail stays.
    lock_cloud_password_stale: bool,
    /// Another shop was opened: the lock screen's cloud fields (one set for the
    /// whole install) are emptied at the next repaint.
    lock_cloud_fields_stale: bool,
    store: Option<Store>,
    products: Vec<Product>,
    cart: Cart,
    /// Editable copy of the selected sale for owner/manager amend.
    amend_cart: Cart,
    amend_pay: PayMethod,
    sale_revisions: Vec<SaleRevision>,
    selected_customer_id: Option<String>,
    customers: Vec<Customer>,
    /// Parties → Guests & messages: which CRM segment is previewed.
    crm_segment: store::CrmSegment,
    /// Order till: loyalty points to redeem on Take payment (1 pt = ₹1).
    pending_loyalty_points: i64,
    /// Order till: wallet paise to spend on Take payment.
    pending_wallet_paise: i64,
    /// Order till: voucher code + paise to redeem on Take payment.
    pending_voucher_code: String,
    pending_voucher_paise: i64,
    recent_sales: Vec<Sale>,
    staff: Vec<StaffMember>,
    session: Option<StaffMember>,
    /// Lock screen: Owner PIN vs selected Staff PIN.
    lock_as_owner: bool,
    /// Selected non-owner staff id when unlocking as Staff.
    lock_staff_id: Option<String>,
    /// Hire card only: Job chips / Add staff / hire-copy (never edit selection).
    hire_staff_role: StaffRole,
    hire_features: StaffFeatures,
    /// Edit draft for the selected person (`team_staff_id`) — screens/rights/Save.
    draft_staff_role: StaffRole,
    draft_features: StaffFeatures,
    /// Staff id selected on Team for feature edits.
    team_staff_id: Option<String>,
    /// Whether this device holds the books (shop/server) or is an extra till.
    device_role: DeviceRole,
    /// True only until the owner picks shop or extra till once.
    must_confirm_device_role: bool,
    /// DeviceSetup / Settings: follow OS language vs a fixed catalogue pick.
    language_follow_platform: bool,
    /// DeviceSetup is showing the list of servers on this install.
    picking_server: bool,
    /// Brand-new server before Owner PIN — shop template offer.
    awaiting_app_template: bool,
    /// DeviceSetup offer: selected bundled template id.
    app_template_selected_id: Option<String>,
    /// Settings → Brand: selected bundled template id.
    settings_app_template_selected_id: Option<String>,
    /// Next folder dialog is for an app-template pack, not backup dir.
    folder_pick_for_app_template: bool,
    /// Settings import armed — Continue/Cancel before wipe + apply.
    app_template_wipe_pending: Option<AppTemplateImportPending>,
    /// Settings → Brand full app-template import in flight.
    app_template_settings_import: bool,
    /// Shops registered on this install (one books file each).
    local_servers: Vec<LocalServerInfo>,
    /// Settings → Backup wipe checkboxes (Owner; same categories as Windows uninstall).
    wipe_sel_trading: bool,
    wipe_sel_schema: bool,
    wipe_sel_ui: bool,
    /// Devices paired to this Server (Settings → Extra tills).
    lan_devices: Vec<store::LanDevice>,
    /// App data root (desktop `data_dir` or Android files dir).
    data_base: Option<PathBuf>,
    /// Settings → Printers: pool + routes being edited (saved on Save printers).
    printer_draft: print_share::DevicePrinters,
    /// Which route is focused: `bill`.
    printer_route_key: String,
    /// Settings hub: `None` = section list; `Some(id)` = that panel (printers, brand, …).
    settings_panel: Option<&'static str>,
    /// A Settings section nav item was tapped: open this section once the
    /// Settings screen is up (the switch may wait a frame for the loading veil).
    settings_panel_after_go: Option<&'static str>,
    /// Unlock lands as a tap on this nav item would (`unlocked_home_from`);
    /// `sync_chrome` runs it once.
    nav_tab_after_unlock: Option<NavTab>,
    /// Whose last selected nav item is written to the books, and which (a
    /// repaint does not write it again).
    last_nav_saved: Option<(String, NavTab)>,
    /// Settings → Printers: real printer selected (for new / edit virtual).
    printer_selected_id: Option<String>,
    /// The printer the Bill preview is drawn on (docs/PRINTER.md § Paper and
    /// preview); `None`: the bill's first printer.
    bill_preview_printer: Option<String>,
    /// Settings → Printers: the printer whose paper is open where it sits.
    printer_paper_open: Option<String>,
    /// Pool printers checked for "Print a test page" / "Test KOT" (multi-select).
    test_printer_ids: Vec<String>,
    /// Draft values for virtual printer create/edit (inline on the VP).
    printer_vp_landscape: bool,
    printer_vp_em: f32,
    printer_vp_line: u32,
    printer_vp_side: f32,
    printer_vp_delivery: String,
    /// Content width (mm) on the virtual printer being edited.
    printer_vp_paper_width_mm: u32,
    /// Settings → Printers: selected virtual printer id (edit/delete).
    virtual_printer_sel: Option<String>,
    /// Legacy place focus key (runtime routes); not shown on Printers screen.
    printer_route_sel: Option<String>,
    /// Shop device: extra tills may pair on LAN. Off for a new shop.
    extra_tills_allowed: bool,
    /// False until Owner finishes first-run PIN setup (Server shop).
    owner_setup_complete: bool,
    /// False until Fresh/Book onboarding finishes.
    onboarding_complete: bool,
    client_paired: bool,
    /// Book-import wizard step: 0=choose, 1=items hint, 2=credit opening.
    onboard_step: u8,
    /// Active start template id (`custom`, `kirano_restaurant`, …).
    entity_template_id: String,
    /// Bill type for the open cart (Tax invoice vs Cash memo).
    money_lane: MoneyLane,
    /// Buy tab: purchase posts to AP when true.
    buy_on_account: bool,
    day_close_text: String,
    /// Books home stat cards (filled with `day_close_text` in `refresh_books_overview`).
    books_cards: Option<domain::BooksOverview>,
    /// Till figure for the Books home card (same refresh as `books_cards`).
    till_balance_label: String,
    /// Inventory screen body (low stock + recent movements).
    ops_panel_text: String,
    /// Branches screen body (org, branch list, roll-up).
    branches_text: String,
    screen: Screen,
    status: String,
    last_receipt: String,
    /// Sale id eligible for the post-charge undo snackbar (cleared on dismiss/timeout/undo).
    undo_sale_id: Option<String>,
    undo_snack_text: String,
    undo_timer: Timer,
    /// General snackbar (info / success / warn / error) — separate from undo.
    snack_text: String,
    snack_kind: SnackKind,
    snack_timer: Timer,
    /// Auto-dismiss seconds for snacks (per signed-in user; default 10).
    snack_secs: f64,
    /// Keeps Sell live: every few seconds a Client till pulls the Server's
    /// books.
    live_timer: Timer,
    pin_buffer: String,
    /// When true, lock screen shows digits instead of bullets.
    pin_visible: bool,
    selected_sale_id: Option<String>,
    /// Last logged expense (for attaching bill photo/PDF).
    selected_expense_id: Option<String>,
    /// Pending file-dialog target for entry attachments.
    attach_pick: Option<AttachPickTarget>,
    locale: LocaleSettings,
    /// Country pack in force: tax wording and maths, pay-rail name, id label.
    fiscal: FiscalSettings,
    /// Code the seller is browsing with ‹ › on Settings, before they apply
    /// it. Empty means the hint describes the pack actually in force.
    country_browse: String,
    /// In-app venue name (empty → neutral "Your shop"). OS / package name stays Kumkaj.
    venue_title: String,
    /// `custom:…` under brand_images/, or None when no in-app mark is set.
    venue_icon_key: Option<String>,
    /// Sidebar / bottom-bar arrangement (drag to swap; saved in the books).
    nav_order: Vec<NavTab>,
    /// Chrome peers hidden from rail / bottom bar (Settings + Lock stay shown).
    nav_hidden: Vec<NavTab>,
    /// Top eye for the signed-in user (persisted, applies on every screen).
    /// Hidden → mask all money values except [`amount_keys_peek`].
    /// Visible → apply each figure’s [`amount_keys_hidden`].
    amounts_screen_hidden: bool,
    /// Keys this user hid while the screen eye is showing (persisted per user).
    amount_keys_hidden: Vec<String>,
    /// Keys this user keeps visible while the screen eye is hiding (persisted
    /// per user). Same list across screens for that user.
    amount_keys_peek: Vec<String>,
    /// Books home accordion: which section bodies are open (`today`, `bills`, …).
    books_sections_open: Vec<String>,
    /// Draft bill lines (preview and Test bill) before Save.
    bill_slip_draft: print_share::BillSlipFormat,
    /// Which bill line's show / size / weight / align is open.
    bill_style_field: print_share::BillStyleField,
    /// Which row of the bill print order is selected.
    bill_field_edit_idx: usize,
    /// DeviceSetup accordions (`language`, `role`). Default opens `role`.
    device_setup_sections_open: Vec<String>,
    /// Pending custom icon path from picker (before Save brand).
    draft_venue_icon_path: Option<PathBuf>,
    /// Android: a fresh backup waiting for "Save a backup copy" to be told
    /// where it goes.
    pending_backup_copy: Option<PathBuf>,
    /// Diagnostics single-file bundle waiting for Save (all platforms).
    pending_diag_export: Option<PathBuf>,
    /// None = auto-detect from name; Some(key) = built-in or custom:…
    draft_image_key: Option<String>,
    /// Expense form: how it was paid, one row per way (as many as it took).
    pay_parts: Vec<PayPart>,
    /// Shop categories for the Menu screen list (photo or initials avatar).
    categories: Vec<domain::Category>,
    /// Item-form picker under the name field: whether it is open, and the
    /// rows it lists for the typed name (see [`DishPick`]).
    dish_picker_open: bool,
    dish_picks: Vec<DishPick>,
    /// Bumped whenever `dish_picks` is rebuilt, so the list scrolls to the top.
    dish_picks_rev: u64,
    /// Category picker under the item form's Category field (same shape as
    /// the item picker: open/closed, rows, scroll-to-top revision).
    category_picker_open: bool,
    category_picks: Vec<CategoryPick>,
    category_picks_rev: u64,
    /// A shelf folder's photo waiting to become the photo of the category
    /// the item is filed under — kept with the name it belongs to, so it is
    /// dropped the moment the owner types a different category.
    form_category_photo: Option<(String, PathBuf)>,
    /// The Category field was filled by the app (from a picked dish), not
    /// typed — the next pick may replace it; a typed one is never replaced.
    form_category_auto: bool,
    /// Order desk search: name, alias or short code ("" = whole menu).
    menu_filter: String,
    /// Order desk: the menu dropdown under the search box is open.
    menu_pick_open: bool,
    /// Open Copy / Select all menu (selection_menu.rs), read at draw time.
    sel_menu: Option<SelMenuOpen>,
    /// Bumped when the dropdown's rows change, so it scrolls back to the top.
    menu_pick_rev: u64,
    /// The ticket line whose details (price, note, Cancel / NC / Move) are
    /// open. One at a time; every other line stays a single compact row.
    open_cart_line: Option<usize>,
    /// Order −/+ busy chrome: `(line_index, removing)`. Progress + Cancel
    /// replace the stepper until the deferred bump finishes or Cancel.
    cart_qty_busy: Option<(usize, bool)>,
    /// Applied on `cart_qty_timer` so Progress paints before books work.
    pending_cart_bump: Option<(usize, i64)>,
    cart_qty_timer: Timer,
    /// Bill format autosave: a short timer restarted by each edit; when it
    /// fires (or the person leaves the screen) the bill draft is written. No
    /// Save button to forget (owner, 2026-11-14).
    format_save_timer: Timer,
    format_save_bill: bool,
    /// The field whose "type or pick" list is open, and its rows.
    suggest_open: Option<SuggestField>,
    suggest_rows: Vec<suggest::SuggestRow>,
    /// Bumped on every refresh so the list scrolls back to the top.
    suggest_rev: u64,
    /// A staff name was picked from the list: select them on this pass.
    team_select_pending: bool,
    /// Hire form: copy setup from the named person on this pass.
    team_copy_hire_pending: bool,
    /// Edit form: copy setup from the named person onto the selected staff.
    team_copy_edit_pending: bool,
    pay_choice: PayChoice,
    /// Menu: "Import complete template" (full shelf) was tapped; asking to confirm.
    template_confirm: bool,
    /// Items: a named starter catalogue id pending confirm (`neighbourhood`, …).
    client_template_confirm: Option<String>,
    /// Which named client template the Menu card is showing (first if empty).
    client_template_id: String,
    /// Menu screen: the list's search ("Find in your menu").
    menu_list_filter: String,
    /// Menu screen: list only the dishes still at no price (the template
    /// imports every dish at 0 for the owner to price).
    menu_unpriced_only: bool,
    /// Item form: a good bought and sold as is (not a dish cooked here).
    form_resale: bool,
    /// Reorder levels the owner set (item id → whole units); others use
    /// [`store::DEFAULT_REORDER_AT`].
    reorder_levels: std::collections::HashMap<String, i64>,
    /// "Rice 0 kg, Paneer 1 kg" — what is at or below its reorder level.
    low_stock_line: String,
    /// Today's totals + credit outstanding for the header line, read at most
    /// every few seconds instead of on every repaint (the outstanding sum
    /// loads every customer). Cleared whenever the books are reloaded, so a
    /// sale or a waiter's payment shows at once.
    today_cache: std::cell::RefCell<Option<(std::time::Instant, domain::DayTotals, i64)>>,
    /// Order desk category chip (category id); `None` = all items;
    /// `Some(MENU_FREQUENT)` = Frequent strip.
    menu_category: Option<String>,
    /// Cached Frequent ranking (product ids, most sold first) + config.
    frequent_ids: Vec<String>,
    frequent_days: u32,
    frequent_limit: u32,
    /// Ticket's discount panel is open.
    discount_panel_open: bool,
    /// Last form FieldInput that held key focus (Tab chain; survives NavControl).
    form_tab_anchor: Option<LiveId>,
    /// Shop servers found on this Wi‑Fi (Connect screen → Find server).
    found_servers: Vec<net::FoundServer>,
    /// Category whose photo is being picked (file-dialog round trip).
    category_photo_id: Option<String>,
    /// Items taken off the menu (archived, not deleted). The Menu screen
    /// shows them with a Restore button so Remove is always reversible —
    /// the shelf's dishes are app-provided art that the app never removes.
    removed_products: Vec<domain::Product>,
    /// Category chosen via the Categories list's Use button: carried
    /// by UUID (identity), with the label it had when chosen. The
    /// form's text field is only a display of it — if the owner
    /// retypes the field, name resolution takes over again.
    form_category_id: Option<String>,
    form_category_label: String,
    /// Catalogue id loaded into the Items form. None means the form will add.
    editing_product_id: Option<String>,
    /// True from the moment a charge starts until it succeeds or fails. A
    /// double-tapped Cash button used to bill the cart twice.
    pay_in_flight: bool,
    /// A device's PIN is with the Server; a second OK waits for the answer.
    lan_sign_in_busy: bool,
    /// What the last pairing try said, on the pairing screen.
    pair_note: String,
    /// The link state the header last showed (redraw when it changes).
    lan_shown: phone::LinkState,
    /// Consecutive wrong PINs on this process. Reset by any success.
    failed_unlocks: u32,
    /// While set, unlock is refused — brute-forcing a short PIN should not be
    /// a matter of seconds. In memory only: the till is local, and a restart
    /// costing an attacker the shop's own downtime is fine.
    unlock_blocked_until: Option<std::time::Instant>,
    /// Owner must choose a new PIN before the till opens (post-migration reset).
    pin_reset_required: bool,
    /// Drill-down history (Settings → Team, …). Chrome peers use
    /// Visit history for Back / mouse / swipe / Android (`navigate_back`).
    /// Peer chrome and drill-downs push; Lock / first-run clear.
    nav_back: Vec<Screen>,
    nav_forward: Vec<Screen>,
    /// User-resized side rail width (css px). Clamped in `apply_shell_layout`.
    rail_width: f64,
    /// Tablet/desktop: side rail hidden (zero width). Bottom nav unchanged.
    rail_collapsed: bool,
    /// Which bank-books report chip is selected (must match `day_close_text` body).
    books_report_kind: BooksReportKind,
    /// Reports “Today” view lens (day-close vs midnight) — not shop meta.
    report_day_lens: ReportDayLens,
}

/// Wrong PINs tolerated before [`UNLOCK_BLOCK`] kicks in.
const UNLOCK_ATTEMPT_LIMIT: u32 = 5;
const UNLOCK_BLOCK: Duration = Duration::from_secs(30);
