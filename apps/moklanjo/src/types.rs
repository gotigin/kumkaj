#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    DeviceSetup,
    Lock,
    Onboard,
    ClientPair,
    /// Books home — today's position (money in/out, owed, cash vs bank).
    Books,
    Pos,
    /// Today's parked drafts + completed bookings (desk interrupt board).
    Board,
    /// Money out — purchase + expense.
    Buy,
    /// Rate cards / services (courier catalogue — not a food menu).
    Rates,
    More,
    Sales,
    Credit,
    Team,
    Settings,
    DayClose,
    Reports,
    Inventory,
    Branches,
}

/// Which chrome peer is selected. Former More hub items are first-class peers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NavTab {
    Books,
    Sell,
    Board,
    Buy,
    Rates,
    Ops,
    Cod,
    Riders,
    Sales,
    DayClose,
    Reports,
    Inventory,
    Branches,
    Credit,
    Team,
    Settings,
    Lock,
    // Settings sections are nav items too (Khaynjo owner, 2026-11-15): one
    // list on Settings, each can be shown on the rail / bottom bar.
    SetLanguage,
    SetCountry,
    SetBrand,
    SetPrinters,
    SetAwb,
    SetMeasures,
    SetUnits,
    SetDevices,
    SetAlerts,
    SetSms,
    SetBackup,
    SetDiag,
    SetPrivacy,
}

/// Checklist row that opens the Printers sheet when the pool is empty.
const FIND_PRINTERS_ROW: &str = "@find_printers";

/// Board status filter — open drafts vs today's booked sales.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum TodayBoardFilter {
    #[default]
    All,
    Draft,
    Booked,
}

/// One row on the Board peer (parked draft or a sale in the business day).
#[derive(Clone, Debug)]
struct TodayBoardCard {
    id: String,
    is_draft: bool,
    title: String,
    line2: String,
    line3: String,
    amount_paise: i64,
    at: String,
}

/// Column count for the Board grid, `board_w` px wide. The owner's pick
/// (2 / 3 / 4) wins. With none yet (`0`): two columns on a phone — three made
/// cards about 100 px wide there and the AWB broke over four lines
/// (2026-11-21) — and three on anything wider.
fn today_board_column_count(cols: u8, board_w: f64) -> usize {
    match cols {
        2 => 2,
        3 => 3,
        4 => 4,
        _ if board_w > 1.0 && board_w < 520.0 => 2,
        _ => 3,
    }
}

/// Width of the screen's content (window less rail and the 16 px side
/// padding), kept by `apply_shell_layout`.
fn content_width() -> &'static Mutex<f64> {
    static W: OnceLock<Mutex<f64>> = OnceLock::new();
    W.get_or_init(|| Mutex::new(760.0))
}

/// Columns the Board last drew with: taps go by the same count the cards
/// were laid out in.
fn today_board_drawn_cols() -> &'static Mutex<usize> {
    static COLS: OnceLock<Mutex<usize>> = OnceLock::new();
    COLS.get_or_init(|| Mutex::new(3))
}

/// Which Reports-screen facet is open (ops/COD/riders share `Screen::Reports`).
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum ReportsNav {
    #[default]
    Bank,
    Ops,
    Cod,
    Riders,
}

/// Bank-books sub-selection on the Reports screen (highlight must match body text).
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum BooksReportKind {
    #[default]
    Today,
    Month,
    Aging,
    BalanceSheet,
}

/// View-only Reports “Today” window — independent of shop `business_day_mode`.
/// Shop default still drives Day close / till; this only changes how Reports reads.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum ReportDayLens {
    /// From last day close until now (keeps going past midnight).
    #[default]
    ByDayClose,
    /// Local calendar midnight → next midnight.
    ByCalendarMidnight,
}

impl ReportDayLens {
    fn from_shop_mode(mode: business_day::BusinessDayMode) -> Self {
        match mode {
            business_day::BusinessDayMode::UntilDayClose => Self::ByDayClose,
            business_day::BusinessDayMode::CalendarMidnight
            | business_day::BusinessDayMode::AtHour(_) => Self::ByCalendarMidnight,
        }
    }

    fn as_mode(self) -> business_day::BusinessDayMode {
        match self {
            Self::ByDayClose => business_day::BusinessDayMode::UntilDayClose,
            Self::ByCalendarMidnight => business_day::BusinessDayMode::CalendarMidnight,
        }
    }
}

/// A field whose value is usually something the counter already has. Each
/// has a [`SuggestList`] right under its input (see `suggest.rs`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SuggestField {
    BookingDestination,
    BookingZone,
    BookingCarrier,
    BookingOrigin,
    CustomerName,
    MenuUnit,
    MenuZone,
    MenuCarrier,
    MenuParty,
    MenuTax,
    MenuCategory,
    BuyItem,
    BuySupplier,
    InvItem,
    InvSupplier,
    CreditParty,
    TeamPick,
    Country,
    ConvFrom,
    ConvTo,
    MeasureDim,
    MeasureWeight,
    PrinterTarget,
    RouteAddPrinter,
    AwbPoolCarrier,
    OpsRider,
    OpsCarrier,
    OpsParty,
    /// Riders desk: whose COD is being settled.
    SettleRider,
    /// Parties form: country / state / pincode for the address block.
    PartyCountry,
    PartyState,
    PartyPincode,
    /// Settings → Printers: the printer whose paper the job preview is drawn on.
    JobPreviewPaper,
    /// Settings → Printers: checklist for Receipt route printers.
    ReceiptPrinters,
    /// Settings → Printers: checklist for AWB Label route printers.
    LabelPrinters,
}

impl SuggestField {
    const ALL: [SuggestField; 35] = [
        SuggestField::BookingDestination,
        SuggestField::BookingZone,
        SuggestField::BookingCarrier,
        SuggestField::BookingOrigin,
        SuggestField::CustomerName,
        SuggestField::MenuUnit,
        SuggestField::MenuZone,
        SuggestField::MenuCarrier,
        SuggestField::MenuParty,
        SuggestField::MenuTax,
        SuggestField::MenuCategory,
        SuggestField::BuyItem,
        SuggestField::BuySupplier,
        SuggestField::InvItem,
        SuggestField::InvSupplier,
        SuggestField::CreditParty,
        SuggestField::TeamPick,
        SuggestField::Country,
        SuggestField::ConvFrom,
        SuggestField::ConvTo,
        SuggestField::MeasureDim,
        SuggestField::MeasureWeight,
        SuggestField::PrinterTarget,
        SuggestField::RouteAddPrinter,
        SuggestField::AwbPoolCarrier,
        SuggestField::OpsRider,
        SuggestField::OpsCarrier,
        SuggestField::OpsParty,
        SuggestField::SettleRider,
        SuggestField::PartyCountry,
        SuggestField::PartyState,
        SuggestField::PartyPincode,
        SuggestField::JobPreviewPaper,
        SuggestField::ReceiptPrinters,
        SuggestField::LabelPrinters,
    ];

    fn key(self) -> &'static str {
        match self {
            SuggestField::BookingDestination => "booking_destination",
            SuggestField::BookingZone => "booking_zone",
            SuggestField::BookingCarrier => "booking_carrier",
            SuggestField::BookingOrigin => "booking_origin",
            SuggestField::CustomerName => "customer_name",
            SuggestField::MenuUnit => "menu_unit",
            SuggestField::MenuZone => "menu_zone",
            SuggestField::MenuCarrier => "menu_carrier",
            SuggestField::MenuParty => "menu_party",
            SuggestField::MenuTax => "menu_tax",
            SuggestField::MenuCategory => "menu_category",
            SuggestField::BuyItem => "buy_item",
            SuggestField::BuySupplier => "buy_supplier",
            SuggestField::InvItem => "inv_item",
            SuggestField::InvSupplier => "inv_supplier",
            SuggestField::CreditParty => "credit_party",
            SuggestField::TeamPick => "team_pick",
            SuggestField::Country => "country",
            SuggestField::ConvFrom => "conv_from",
            SuggestField::ConvTo => "conv_to",
            SuggestField::MeasureDim => "measure_dim",
            SuggestField::MeasureWeight => "measure_weight",
            SuggestField::PrinterTarget => "printer_target",
            SuggestField::RouteAddPrinter => "route_add_printer",
            SuggestField::AwbPoolCarrier => "awb_pool_carrier",
            SuggestField::OpsRider => "ops_rider",
            SuggestField::OpsCarrier => "ops_carrier",
            SuggestField::OpsParty => "ops_party",
            SuggestField::SettleRider => "settle_rider",
            SuggestField::PartyCountry => "party_country",
            SuggestField::PartyState => "party_state",
            SuggestField::PartyPincode => "party_pincode",
            SuggestField::JobPreviewPaper => "job_preview_paper",
            SuggestField::ReceiptPrinters => "receipt_printers",
            SuggestField::LabelPrinters => "label_printers",
        }
    }

    fn input(self) -> &'static [LiveId] {
        match self {
            SuggestField::BookingDestination => ids!(booking_destination_input),
            SuggestField::BookingZone => ids!(booking_zone_input),
            SuggestField::BookingCarrier => ids!(booking_carrier_pick_input),
            SuggestField::BookingOrigin => ids!(booking_origin_name_input),
            SuggestField::CustomerName => ids!(customer_name_input),
            SuggestField::MenuUnit => ids!(menu_unit_input),
            SuggestField::MenuZone => ids!(menu_zone_input),
            SuggestField::MenuCarrier => ids!(menu_carrier_input),
            SuggestField::MenuParty => ids!(menu_party_input),
            SuggestField::MenuTax => ids!(menu_tax_input),
            SuggestField::MenuCategory => ids!(menu_category_input),
            SuggestField::BuyItem => ids!(buy_item_input),
            SuggestField::BuySupplier => ids!(buy_supplier_input),
            SuggestField::InvItem => ids!(inv_item_input),
            SuggestField::InvSupplier => ids!(inv_supplier_input),
            SuggestField::CreditParty => ids!(credit_limit_party),
            SuggestField::TeamPick => ids!(team_pick_input),
            SuggestField::Country => ids!(country_code_input),
            SuggestField::ConvFrom => ids!(conv_from_input),
            SuggestField::ConvTo => ids!(conv_to_input),
            SuggestField::MeasureDim => ids!(measure_dim_input),
            SuggestField::MeasureWeight => ids!(measure_weight_input),
            SuggestField::PrinterTarget => ids!(printer_target_input),
            SuggestField::RouteAddPrinter => ids!(route_add_printer_input),
            SuggestField::AwbPoolCarrier => ids!(awb_pool_carrier_input),
            SuggestField::OpsRider => ids!(ops_rider_input),
            SuggestField::OpsCarrier => ids!(ops_carrier_input),
            SuggestField::OpsParty => ids!(ops_party_input),
            SuggestField::SettleRider => ids!(settle_rider_input),
            SuggestField::PartyCountry => ids!(party_country_input),
            SuggestField::PartyState => ids!(party_state_input),
            SuggestField::PartyPincode => ids!(party_pincode_input),
            SuggestField::JobPreviewPaper => ids!(job_preview_paper_input),
            SuggestField::ReceiptPrinters => ids!(receipt_printers_input),
            SuggestField::LabelPrinters => ids!(label_printers_input),
        }
    }

    fn list(self) -> &'static [LiveId] {
        match self {
            SuggestField::BookingDestination => ids!(booking_destination_suggest),
            SuggestField::BookingZone => ids!(booking_zone_suggest),
            SuggestField::BookingCarrier => ids!(booking_carrier_suggest),
            SuggestField::BookingOrigin => ids!(booking_origin_suggest),
            SuggestField::CustomerName => ids!(customer_name_suggest),
            SuggestField::MenuUnit => ids!(menu_unit_suggest),
            SuggestField::MenuZone => ids!(menu_zone_suggest),
            SuggestField::MenuCarrier => ids!(menu_carrier_suggest),
            SuggestField::MenuParty => ids!(menu_party_suggest),
            SuggestField::MenuTax => ids!(menu_tax_suggest),
            SuggestField::MenuCategory => ids!(menu_category_suggest),
            SuggestField::BuyItem => ids!(buy_item_suggest),
            SuggestField::BuySupplier => ids!(buy_supplier_suggest),
            SuggestField::InvItem => ids!(inv_item_suggest),
            SuggestField::InvSupplier => ids!(inv_supplier_suggest),
            SuggestField::CreditParty => ids!(credit_party_suggest),
            SuggestField::TeamPick => ids!(team_pick_suggest),
            SuggestField::Country => ids!(country_suggest),
            SuggestField::ConvFrom => ids!(conv_from_suggest),
            SuggestField::ConvTo => ids!(conv_to_suggest),
            SuggestField::MeasureDim => ids!(measure_dim_suggest),
            SuggestField::MeasureWeight => ids!(measure_weight_suggest),
            SuggestField::PrinterTarget => ids!(printer_target_suggest),
            SuggestField::RouteAddPrinter => ids!(route_add_printer_suggest),
            SuggestField::AwbPoolCarrier => ids!(awb_pool_carrier_suggest),
            SuggestField::OpsRider => ids!(ops_rider_suggest),
            SuggestField::OpsCarrier => ids!(ops_carrier_suggest),
            SuggestField::OpsParty => ids!(ops_party_suggest),
            SuggestField::SettleRider => ids!(settle_rider_suggest),
            SuggestField::PartyCountry => ids!(party_country_suggest),
            SuggestField::PartyState => ids!(party_state_suggest),
            SuggestField::PartyPincode => ids!(party_pincode_suggest),
            SuggestField::JobPreviewPaper => ids!(job_preview_paper_suggest),
            SuggestField::ReceiptPrinters => ids!(receipt_printers_suggest),
            SuggestField::LabelPrinters => ids!(label_printers_suggest),
        }
    }

    /// The dropdown button that opens and closes this list, for a list a
    /// button opens rather than a type-in field. A press on it is inside the
    /// list: it toggles the list itself, so the outside-press rule must not
    /// close it first and let the button open it again.
    fn opener(self) -> Option<&'static [LiveId]> {
        match self {
            SuggestField::JobPreviewPaper => Some(ids!(job_preview_paper_dd)),
            SuggestField::ReceiptPrinters => Some(ids!(receipt_printers_dd)),
            SuggestField::LabelPrinters => Some(ids!(label_printers_dd)),
            _ => None,
        }
    }

    /// Printer route checklists (and Find printers when the pool is empty).
    fn is_printer_pick(self) -> bool {
        matches!(
            self,
            SuggestField::ReceiptPrinters | SuggestField::LabelPrinters
        )
    }
}

/// Every nav item — the Settings list and the rail / bottom bar (slots are
/// positions; which tab a slot shows comes from `AppState.nav_order`). The
/// app's own default order is the names in dictionary order
/// ([`default_nav_order`]); sections start hidden on the bars.
const NAV_TABS: [NavTab; 30] = [
    NavTab::SetLanguage,
    NavTab::SetCountry,
    NavTab::SetBrand,
    NavTab::SetPrinters,
    NavTab::SetAwb,
    NavTab::SetMeasures,
    NavTab::SetUnits,
    NavTab::SetDevices,
    NavTab::SetAlerts,
    NavTab::SetSms,
    NavTab::SetBackup,
    NavTab::SetDiag,
    NavTab::SetPrivacy,
    NavTab::Books,
    NavTab::Sell,
    NavTab::Board,
    NavTab::Buy,
    NavTab::Rates,
    NavTab::Ops,
    NavTab::Cod,
    NavTab::Riders,
    NavTab::Sales,
    NavTab::DayClose,
    NavTab::Reports,
    NavTab::Inventory,
    NavTab::Branches,
    NavTab::Credit,
    NavTab::Team,
    NavTab::Settings,
    NavTab::Lock,
];

/// The Settings section a nav item opens (`None` for screens).
fn nav_tab_settings_panel(tab: NavTab) -> Option<&'static str> {
    Some(match tab {
        NavTab::SetLanguage => "language",
        NavTab::SetCountry => "country",
        NavTab::SetBrand => "brand",
        NavTab::SetPrinters => "printers",
        NavTab::SetAwb => "awb",
        NavTab::SetMeasures => "measures",
        NavTab::SetUnits => "units",
        NavTab::SetDevices => "devices",
        NavTab::SetAlerts => "alerts",
        NavTab::SetSms => "sms",
        NavTab::SetBackup => "backup",
        NavTab::SetDiag => "diag",
        NavTab::SetPrivacy => "privacy",
        _ => return None,
    })
}

/// The nav item for a Settings section.
fn nav_tab_for_settings_panel(panel: &str) -> Option<NavTab> {
    NAV_TABS
        .iter()
        .copied()
        .find(|t| nav_tab_settings_panel(*t) == Some(panel))
}

/// Settings sections start hidden on the rail / bottom bar, so a shop's bars
/// look as before until the owner switches one on.
fn nav_tab_default_hidden(tab: NavTab) -> bool {
    nav_tab_settings_panel(tab).is_some()
}

/// A nav item's name on the Settings list (and the order's key).
fn nav_tab_label(tab: NavTab, lang: &str) -> String {
    let key = match tab {
        NavTab::Ops => return "Ops".into(),
        NavTab::Cod => return "COD".into(),
        NavTab::Books => "books",
        NavTab::Sell => "sell",
        NavTab::Board => "nav_board",
        NavTab::Buy => "buy",
        NavTab::Rates => "nav_items",
        NavTab::Riders => "riders",
        NavTab::Sales => "sales",
        NavTab::DayClose => "day_close",
        NavTab::Reports => "nav_reports",
        NavTab::Inventory => "inventory",
        NavTab::Branches => "branches",
        NavTab::Credit => "credit",
        NavTab::Team => "team",
        NavTab::Settings => "nav_settings",
        NavTab::Lock => "nav_lock",
        NavTab::SetLanguage => "language_currency",
        NavTab::SetCountry => "country_tax",
        NavTab::SetBrand => "your_brand",
        NavTab::SetPrinters => "printers_heading",
        NavTab::SetAwb => "awb_pools_heading",
        NavTab::SetMeasures => "booking_measures",
        NavTab::SetUnits => "units_heading",
        NavTab::SetDevices => "settings_sec_devices",
        NavTab::SetAlerts => "settings_sec_alerts",
        NavTab::SetSms => "settings_sec_sms",
        NavTab::SetBackup => "backup",
        NavTab::SetDiag => "settings_sec_diag",
        NavTab::SetPrivacy => "settings_sec_privacy",
    };
    locale::t(lang, key)
}

fn nav_tab_key(tab: NavTab) -> &'static str {
    match tab {
        NavTab::Books => "books",
        NavTab::Sell => "sell",
        NavTab::Board => "nav_board",
        NavTab::Buy => "buy",
        NavTab::Rates => "rates",
        NavTab::Ops => "ops",
        NavTab::Cod => "cod",
        NavTab::Riders => "riders",
        NavTab::Sales => "sales",
        NavTab::DayClose => "day_close",
        NavTab::Reports => "reports",
        NavTab::Inventory => "inventory",
        NavTab::Branches => "branches",
        NavTab::Credit => "credit",
        NavTab::Team => "team",
        NavTab::Settings => "settings",
        NavTab::Lock => "lock",
        NavTab::SetLanguage => "set_language",
        NavTab::SetCountry => "set_country",
        NavTab::SetBrand => "set_brand",
        NavTab::SetPrinters => "set_printers",
        NavTab::SetAwb => "set_awb",
        NavTab::SetMeasures => "set_measures",
        NavTab::SetUnits => "set_units",
        NavTab::SetDevices => "set_devices",
        NavTab::SetAlerts => "set_alerts",
        NavTab::SetSms => "set_sms",
        NavTab::SetBackup => "set_backup",
        NavTab::SetDiag => "set_diag",
        NavTab::SetPrivacy => "set_privacy",
    }
}

/// Bundled colored WebP for a nav tab (`resources/nav/<key>.webp`).
/// Makepad cannot paint Noto Color Emoji in colour — real images only.
fn nav_tab_icon_bytes(tab: NavTab) -> &'static [u8] {
    match tab {
        NavTab::Books => include_bytes!("../resources/nav/books.webp").as_slice(),
        NavTab::Sell => include_bytes!("../resources/nav/sell.webp").as_slice(),
        NavTab::Board => include_bytes!("../resources/nav/floor.webp").as_slice(),
        NavTab::Buy => include_bytes!("../resources/nav/buy.webp").as_slice(),
        NavTab::Rates => include_bytes!("../resources/nav/rates.webp").as_slice(),
        NavTab::Ops => include_bytes!("../resources/nav/ops.webp").as_slice(),
        NavTab::Cod => include_bytes!("../resources/nav/cod.webp").as_slice(),
        NavTab::Riders => include_bytes!("../resources/nav/riders.webp").as_slice(),
        NavTab::Sales => include_bytes!("../resources/nav/sales.webp").as_slice(),
        NavTab::DayClose => include_bytes!("../resources/nav/day_close.webp").as_slice(),
        NavTab::Reports => include_bytes!("../resources/nav/reports.webp").as_slice(),
        NavTab::Inventory => include_bytes!("../resources/nav/inventory.webp").as_slice(),
        NavTab::Branches => include_bytes!("../resources/nav/branches.webp").as_slice(),
        NavTab::Credit => include_bytes!("../resources/nav/credit.webp").as_slice(),
        NavTab::Team => include_bytes!("../resources/nav/team.webp").as_slice(),
        NavTab::Settings => include_bytes!("../resources/nav/settings.webp").as_slice(),
        NavTab::Lock => include_bytes!("../resources/nav/lock.webp").as_slice(),
        NavTab::SetLanguage => include_bytes!("../resources/settings/language.webp").as_slice(),
        NavTab::SetCountry => include_bytes!("../resources/settings/country.webp").as_slice(),
        NavTab::SetBrand => include_bytes!("../resources/settings/brand.webp").as_slice(),
        NavTab::SetPrinters => include_bytes!("../resources/settings/printers.webp").as_slice(),
        NavTab::SetAwb => include_bytes!("../resources/settings/awb.webp").as_slice(),
        NavTab::SetMeasures => include_bytes!("../resources/settings/measures.webp").as_slice(),
        NavTab::SetUnits => include_bytes!("../resources/settings/units.webp").as_slice(),
        NavTab::SetDevices => include_bytes!("../resources/settings/tills.webp").as_slice(),
        NavTab::SetAlerts => include_bytes!("../resources/settings/alerts.webp").as_slice(),
        NavTab::SetSms => include_bytes!("../resources/settings/sms.webp").as_slice(),
        NavTab::SetBackup => include_bytes!("../resources/settings/backup.webp").as_slice(),
        NavTab::SetDiag => include_bytes!("../resources/settings/diag.webp").as_slice(),
        NavTab::SetPrivacy => include_bytes!("../resources/settings/privacy.webp").as_slice(),
    }
}

/// Screen / nav label text. Colored mark sits in a sibling `Image`, not in the string
/// (emoji colour does not survive Makepad text).
fn nav_tab_caption(_tab: NavTab, label: &str) -> String {
    label.to_string()
}

/// The app's default order: every nav item by its name in the app language,
/// dictionary order ignoring case (Khaynjo owner, 2026-11-15). The owner
/// can still reorder; this is only where a list starts.
fn default_nav_order(lang: &str) -> Vec<NavTab> {
    let mut order = NAV_TABS.to_vec();
    order.sort_by_cached_key(|t| nav_tab_label(*t, lang).to_lowercase());
    order
}

/// The default the app shipped before the name order: a saved order equal
/// to it was never arranged by the owner, so it takes today's default.
const SHIPPED_NAV_ORDERS: [&str; 1] = [
    "books,sell,buy,rates,ops,cod,riders,sales,day_close,reports,inventory,branches,credit,team,settings,lock",
];

/// The owner's saved order wins; unknown keys are dropped and a tab missing
/// from the saved list takes its place in the default order: right after the
/// nearest tab before it there that the saved list has, or first when none
/// is. No saved order, or one the app shipped and the owner never changed:
/// the default order.
fn parse_nav_order(csv: Option<&str>, lang: &str) -> Vec<NavTab> {
    let default = default_nav_order(lang);
    let csv = csv.map(str::trim).filter(|c| !c.is_empty());
    let untouched = csv.is_none_or(|c| {
        let keys: String = c.split(',').map(str::trim).collect::<Vec<_>>().join(",");
        SHIPPED_NAV_ORDERS.contains(&keys.as_str())
    });
    if untouched {
        return default;
    }
    let mut order: Vec<NavTab> = Vec::with_capacity(NAV_TABS.len());
    for key in csv.unwrap_or("").split(',') {
        let key = key.trim();
        if let Some(tab) = NAV_TABS.iter().find(|t| nav_tab_key(**t) == key)
            && !order.contains(tab)
        {
            order.push(*tab);
        }
    }
    for (i, tab) in default.iter().enumerate() {
        if order.contains(tab) {
            continue;
        }
        let after = default[..i]
            .iter()
            .rev()
            .find_map(|prev| order.iter().position(|t| t == prev));
        order.insert(after.map_or(0, |p| p + 1), *tab);
    }
    order
}

/// Order and hidden tabs from the saved CSVs. A section not in the saved
/// order was never shown to this shop's owner — it is hidden, so an upgrade
/// adds no slots to the rail / bottom bar.
fn parse_nav_layout(
    order_csv: Option<&str>,
    hidden_csv: Option<&str>,
    lang: &str,
) -> (Vec<NavTab>, Vec<NavTab>) {
    let order = parse_nav_order(order_csv, lang);
    let mut hidden = parse_nav_hidden(hidden_csv);
    let saved: Vec<&str> = order_csv
        .map(|c| c.split(',').map(str::trim).collect())
        .unwrap_or_default();
    for tab in NAV_TABS {
        if nav_tab_default_hidden(tab) && !saved.contains(&nav_tab_key(tab)) && !hidden.contains(&tab) {
            hidden.push(tab);
        }
    }
    (order, hidden)
}

fn nav_order_csv(order: &[NavTab]) -> String {
    order
        .iter()
        .map(|t| nav_tab_key(*t))
        .collect::<Vec<_>>()
        .join(",")
}

/// Peers that must stay on the chrome (cannot be hidden in Sidebar settings).
fn nav_tab_always_visible(tab: NavTab) -> bool {
    matches!(tab, NavTab::Settings | NavTab::Lock)
}

fn parse_nav_hidden(csv: Option<&str>) -> Vec<NavTab> {
    let mut hidden = Vec::new();
    if let Some(csv) = csv {
        for key in csv.split(',') {
            let key = key.trim();
            if let Some(tab) = NAV_TABS.iter().find(|t| nav_tab_key(**t) == key)
                && !nav_tab_always_visible(*tab)
                && !hidden.contains(tab)
            {
                hidden.push(*tab);
            }
        }
    }
    hidden
}

fn nav_hidden_csv(hidden: &[NavTab]) -> String {
    hidden
        .iter()
        .filter(|t| !nav_tab_always_visible(**t))
        .map(|t| nav_tab_key(*t))
        .collect::<Vec<_>>()
        .join(",")
}

fn nav_tab_is_visible(hidden: &[NavTab], tab: NavTab) -> bool {
    nav_tab_always_visible(tab) || !hidden.contains(&tab)
}

/// Chrome slot order: `nav_order` with hidden peers removed.
fn nav_display_order(order: &[NavTab], hidden: &[NavTab]) -> Vec<NavTab> {
    order
        .iter()
        .copied()
        .filter(|t| nav_tab_is_visible(hidden, *t))
        .collect()
}

/// What the signed-in **person** may open in the chrome (job/screens/rights —
/// not DeviceRole). Client vs Server only changes how writes reach the books.
#[derive(Clone, Copy, Debug, Default)]
struct NavCaps {
    sell: bool,
    items: bool,
    sales: bool,
    credit: bool,
    team: bool,
    inventory: bool,
    branches: bool,
    is_owner: bool,
    /// Shop Settings sections (Printers, AWB pools, Backup, …).
    shop_settings: bool,
    /// Unlocked session — Settings / Team shell for My PIN even without shop admin.
    signed_in: bool,
    branch_count: usize,
}

impl NavCaps {
    fn from_session(session: Option<&StaffMember>, branch_count: usize) -> Self {
        match session {
            Some(s) => Self {
                sell: s.can_access_sell(),
                items: s.can_access_items(),
                sales: s.can_access_sales(),
                credit: s.can_access_credit(),
                // Team peer: hire/edit OR own PIN (admin block hidden for the latter).
                team: s.can_manage_team() || s.can_change_own_credentials(),
                inventory: s.can_access_inventory() || s.is_owner(),
                branches: s.can_access_branches() || s.is_owner(),
                is_owner: s.is_owner(),
                shop_settings: s.can_access_settings(),
                signed_in: true,
                branch_count,
            },
            None => Self {
                branch_count,
                ..Self::default()
            },
        }
    }

    fn books_ok(self) -> bool {
        self.sales || self.is_owner || self.items
    }

    fn buy_ok(self) -> bool {
        self.inventory || self.sales || self.is_owner
    }

    fn ops_ok(self) -> bool {
        self.sales || self.is_owner
    }
}

/// Day totals strip ("Today: …") — Owner and anyone with Sales access.
/// Counter staff without Sales never see the shop's day's business.
fn session_may_see_today(session: Option<&StaffMember>) -> bool {
    match session {
        Some(s) => s.is_owner() || s.can_access_sales(),
        None => false,
    }
}

/// True when this peer may appear for the signed-in person on this device.
fn nav_tab_permitted(tab: NavTab, caps: NavCaps) -> bool {
    match tab {
        NavTab::Lock => true,
        // Shop-admin rows stay gated inside Settings; chrome opens for My PIN too.
        NavTab::Settings => caps.signed_in,
        NavTab::Sell | NavTab::Board => caps.sell,
        NavTab::Books => caps.books_ok(),
        NavTab::Buy => caps.buy_ok(),
        NavTab::Rates => caps.items,
        NavTab::Ops | NavTab::Cod | NavTab::Riders => caps.ops_ok(),
        NavTab::Sales => caps.sales,
        NavTab::DayClose | NavTab::Reports => caps.sales || caps.is_owner,
        NavTab::Inventory => caps.inventory,
        NavTab::Branches => caps.branches && caps.branch_count > 1,
        NavTab::Credit => caps.credit,
        NavTab::Team => caps.team,
        NavTab::SetLanguage
        | NavTab::SetCountry
        | NavTab::SetBrand
        | NavTab::SetPrinters
        | NavTab::SetAwb
        | NavTab::SetMeasures
        | NavTab::SetUnits
        | NavTab::SetDevices
        | NavTab::SetAlerts
        | NavTab::SetSms
        | NavTab::SetBackup
        | NavTab::SetDiag
        | NavTab::SetPrivacy => caps.shop_settings,
    }
}

/// Chrome slots: preference order, minus user-hidden, minus no-access peers.
fn nav_chrome_order(order: &[NavTab], hidden: &[NavTab], caps: NavCaps) -> Vec<NavTab> {
    nav_display_order(order, hidden)
        .into_iter()
        .filter(|t| nav_tab_permitted(*t, caps))
        .collect()
}

/// Live chrome order for paint / click mapping (preference + rights).
fn current_nav_chrome_order() -> Vec<NavTab> {
    let st = app_state().lock().unwrap();
    nav_chrome_order_from(&st)
}

fn nav_caps_from(st: &AppState) -> NavCaps {
    let branch_count = st
        .store
        .as_ref()
        .and_then(|s| s.list_branches().ok())
        .map(|b| b.len())
        .unwrap_or(1);
    NavCaps::from_session(st.session.as_ref(), branch_count)
}

fn nav_chrome_order_from(st: &AppState) -> Vec<NavTab> {
    nav_chrome_order(&st.nav_order, &st.nav_hidden, nav_caps_from(st))
}

fn screen_for_nav_tab(tab: NavTab) -> Screen {
    match tab {
        NavTab::Books => Screen::Books,
        NavTab::Sell => Screen::Pos,
        NavTab::Board => Screen::Board,
        NavTab::Buy => Screen::Buy,
        NavTab::Rates => Screen::Rates,
        NavTab::Ops => Screen::Reports, // painted with ReportsNav::Ops
        NavTab::Cod => Screen::Reports,
        NavTab::Riders => Screen::Reports,
        NavTab::Sales => Screen::Sales,
        NavTab::DayClose => Screen::DayClose,
        NavTab::Reports => Screen::Reports,
        NavTab::Inventory => Screen::Inventory,
        NavTab::Branches => Screen::Branches,
        NavTab::Credit => Screen::Credit,
        NavTab::Team => Screen::Team,
        NavTab::Settings => Screen::Settings,
        NavTab::Lock => Screen::Lock,
        // Settings sections open on the Settings screen.
        _ => Screen::Settings,
    }
}

/// The nav item this person last had selected on this device, while they
/// may still open it: on the bar, or a Settings item they have the rights
/// for. Lock is never kept.
fn remembered_nav_tab(st: &AppState) -> Option<NavTab> {
    let user = st.session.as_ref().map(lan_key)?;
    let key = st.store.as_ref()?.last_nav_key(&user).ok().flatten()?;
    let tab = NAV_TABS
        .iter()
        .copied()
        .find(|t| nav_tab_key(*t) == key.trim())?;
    let open = nav_chrome_order_from(st).contains(&tab)
        || (nav_tab_default_hidden(tab) && nav_tab_permitted(tab, nav_caps_from(st)));
    (tab != NavTab::Lock && open).then_some(tab)
}

/// The first item this person may open: never Lock, never a Settings
/// section even when the owner put one first on the bar (staff
/// without Books rights must not land on Day book with every hub row) —
/// unless that is all they may open.
fn first_allowed_work_tab(st: &AppState) -> Option<NavTab> {
    let order = nav_chrome_order_from(st);
    let work = order
        .iter()
        .copied()
        .find(|t| *t != NavTab::Lock && !nav_tab_default_hidden(*t));
    work.or_else(|| order.iter().copied().find(|t| *t != NavTab::Lock))
}

/// The screen a nav item opens, with the Reports focus it shows.
fn land_on_nav_tab(st: &mut AppState, tab: NavTab) -> Screen {
    st.reports_nav = match tab {
        NavTab::Ops => ReportsNav::Ops,
        NavTab::Cod => ReportsNav::Cod,
        NavTab::Riders => ReportsNav::Riders,
        NavTab::Reports => ReportsNav::Bank,
        _ => return screen_for_nav_tab(tab),
    };
    Screen::Reports
}

/// Where Unlock lands: the nav item this person last had selected on this
/// device; the first time, the first item they may open. Never a fixed
/// screen — the owner sets the order, each person picks their item
/// (owner, 2026-11-15). `sync_chrome` then runs the landing as a tap on
/// that item would.
fn unlocked_home_from(st: &mut AppState) -> Screen {
    let tab = remembered_nav_tab(st).or_else(|| first_allowed_work_tab(st));
    st.nav_tab_after_unlock = tab;
    match tab {
        Some(tab) => land_on_nav_tab(st, tab),
        None => Screen::Lock,
    }
}

/// After roster sync updates session features: may they remain on `screen`?
/// Lock / DeviceSetup / Onboard / ClientPair are never bounced.
fn session_may_stay_on(screen: Screen, st: &AppState) -> bool {
    if matches!(
        screen,
        Screen::Lock | Screen::DeviceSetup | Screen::Onboard | Screen::ClientPair
    ) {
        return true;
    }
    let Some(session) = st.session.as_ref() else {
        return false;
    };
    let caps = nav_caps_from(st);
    match screen {
        Screen::Pos | Screen::Board => caps.sell,
        Screen::Rates | Screen::More => caps.items,
        Screen::Books => caps.books_ok(),
        Screen::Buy => caps.buy_ok(),
        Screen::Sales => caps.sales,
        Screen::DayClose | Screen::Reports => caps.sales || caps.is_owner,
        Screen::Inventory => caps.inventory,
        Screen::Branches => caps.branches && caps.branch_count > 1,
        Screen::Credit => caps.credit,
        Screen::Team => session.can_manage_team() || session.can_change_own_credentials(),
        Screen::Settings => session.can_open_settings_shell(),
        Screen::Lock | Screen::DeviceSetup | Screen::Onboard | Screen::ClientPair => true,
    }
}

/// First main work peer this session may open (Sell/Rates/…), or Lock if none.
fn first_allowed_work_screen(st: &mut AppState) -> Screen {
    match first_allowed_work_tab(st) {
        Some(tab) => land_on_nav_tab(st, tab),
        None => Screen::Lock,
    }
}
const OPS_BOARD_LIMIT: usize = 300;
