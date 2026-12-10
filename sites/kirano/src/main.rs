//! kirano.shop — Kirano's site as a fullpage Makepad 2 app (wasm in the
//! browser; the same crate runs native for previews and as an offline
//! presenter at a grocery counter). Story: apps/kirano/docs/KIRANO_WEBSITE.md.
//! Copied from sites/khaynjo, then diverged (copy-then-diverge; no shared
//! site engine). Grocery counter story — no Floor / Kitchen / KOT / tables.
//!
//! One scrolling page: sticky top bar with chapter tiles; sections brand ·
//! sell · khata · buy · daybook · lan · free · start · footer.
//!
//! Native preview helpers (ignored in the browser):
//! - `SITE_PREVIEW=390x844:sell` opens a 390×844 window scrolled to a
//!   section (id, old chapter number, or nothing for the top).
//! - `SITE_LINKS=local` sends the kumkaj.com link to the local wasm server.
//!
//! In the browser, `#sell` or `#2` opens that section; a page served from
//! 127.0.0.1 / localhost links back to the local kumkaj.com (:8010).

pub use makepad_widgets;

use makepad_widgets::*;
use std::collections::HashMap;

mod counter;
use counter::BillStep;

mod locale;

#[path = "../../_shared/i18n/site_i18n.rs"]
mod site_i18n;
use site_i18n::{FitSizes, ScriptGroup, SiteLang};

app_main!(App);

include!("ui.rs");

// ---- Owner switches (docs/WEBSITES.md §7 launch gates, §8 owner inputs) --

/// The multi-device half of `offline-lan` waits for the owner's real-hardware
/// LAN pilot (docs/PRODUCTION_STATE_FOR_OFFLINE_USAGE.md §3).
const LAN_PILOT_PASSED: bool = false;

/// Download links go live only after the installers pass a clean-machine
/// install. Until then the button says so instead of linking.
const DOWNLOADS_LIVE: bool = false;
/// Where "Download free" goes once `DOWNLOADS_LIVE` is true.
const DOWNLOAD_URL: &str = "https://kirano.shop/download";

/// TODO(owner): Kirano's WhatsApp Business number — digits only, with the
/// country code (no "+", no spaces). Agents must not invent one. Until it
/// is set, the button says the demo line is coming and shows the message.
const WHATSAPP_NUMBER: Option<&str> = None;
const WHATSAPP_MESSAGE: &str = "Kirano demo — shop type, city";

/// Same-host legal pages (deploy-firebase.sh stages them next to the wasm).
/// Clean URLs with no trailing slash: firebase.json has `trailingSlash:
/// false`, so `/terms/` answers 301 → `/terms`.
const PRIVACY_PATH: &str = "/privacy";
const TERMS_PATH: &str = "/terms";
const CANCELLATION_PATH: &str = "/cancellation";
const SHOP_PATH: &str = "/shop";
const ACCOUNT_PATH: &str = "/account";
const PUBLIC_HOST: &str = "https://kirano.shop";

/// App layout floor: design for ≥320 CSS px (360 is the common Android phone width). Narrower viewports scroll
/// horizontally (web shell CSS); native still lays out at this width.
const MIN_WIDTH: f64 = 320.0;

// ---- Sections (KIRANO_WEBSITE.md §2 Phase 1) ---------------------------

const CHAPTERS: [(&str, &str); 8] = [
    ("brand", "Busy counter"),
    ("sell", "Counter sell"),
    ("khata", "Khata"),
    ("buy", "Buy & stock"),
    ("daybook", "Day book"),
    ("lan", if LAN_PILOT_PASSED { "Extra till" } else { "Offline" }),
    ("free", "Free forever"),
    ("start", "Start"),
];

const SECTIONS: [(&str, &[LiveId]); 8] = [
    ("brand", ids!(brand)),
    ("sell", ids!(sell)),
    ("khata", ids!(khata)),
    ("buy", ids!(buy)),
    ("daybook", ids!(daybook)),
    ("lan", ids!(lan)),
    ("free", ids!(free)),
    ("start", ids!(start)),
];

/// Top-bar tiles: [hit, idle, here].
const NAV: [[&[LiveId]; 3]; 8] = [
    [ids!(nav.n0.hit), ids!(nav.n0.idle), ids!(nav.n0.here)],
    [ids!(nav.n1.hit), ids!(nav.n1.idle), ids!(nav.n1.here)],
    [ids!(nav.n2.hit), ids!(nav.n2.idle), ids!(nav.n2.here)],
    [ids!(nav.n3.hit), ids!(nav.n3.idle), ids!(nav.n3.here)],
    [ids!(nav.n4.hit), ids!(nav.n4.idle), ids!(nav.n4.here)],
    [ids!(nav.n5.hit), ids!(nav.n5.idle), ids!(nav.n5.here)],
    [ids!(nav.n6.hit), ids!(nav.n6.idle), ids!(nav.n6.here)],
    [ids!(nav.n7.hit), ids!(nav.n7.idle), ids!(nav.n7.here)],
];

const BILL_LINES: [(&[LiveId], &str, u32); 3] = [
    (ids!(bill.line1), counter::LINES[0].0, counter::LINES[0].1),
    (ids!(bill.line2), counter::LINES[1].0, counter::LINES[1].1),
    (ids!(bill.line3), counter::LINES[2].0, counter::LINES[2].1),
];

/// Rows that sit side by side only when the content column is at least
/// this wide (px), and stack otherwise.
const ROWS: [(&[LiveId], f64); 11] = [
    (ids!(brand.brand_row), 1024.0),
    // Stack Download/WhatsApp before ~440 so the secondary label never clips
    // on 400 CSS-px WebKit (and similar phone content columns).
    (ids!(brand.brand_cta.buttons), 440.0),
    (ids!(sell.sell_row), 760.0),
    (ids!(khata.khata_row), 760.0),
    (ids!(buy.buy_row), 760.0),
    (ids!(daybook.day_row), 800.0),
    (ids!(lan.lan_row), 700.0),
    (ids!(free.free_row), 700.0),
    (ids!(start.close_cta.buttons), 440.0),
    (ids!(footer.footer_row), 900.0),
    // Five legal/shop pills overflow a phone content column when kept on one row.
    (ids!(footer.footer_links), 900.0),
];
const PROPS: [(&[LiveId], f64, f64); 2] = [
    (ids!(brand.bill_card), 420.0, 1024.0),
    (ids!(sell.ticket), 330.0, 760.0),
];

const SECTION_WRAPS: [&[LiveId]; 9] = [
    ids!(brand),
    ids!(sell),
    ids!(khata),
    ids!(buy),
    ids!(daybook),
    ids!(lan),
    ids!(free),
    ids!(start),
    ids!(footer),
];

/// The eight top-bar tiles (their width shrinks on the narrowest phones).
const NAV_TILES: [&[LiveId]; 8] = [
    ids!(nav.n0),
    ids!(nav.n1),
    ids!(nav.n2),
    ids!(nav.n3),
    ids!(nav.n4),
    ids!(nav.n5),
    ids!(nav.n6),
    ids!(nav.n7),
];

const MAX_CONTENT: f64 = 1160.0;
const MAX_CONTENT_WIDE: f64 = 1320.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tier {
    Phone,
    Narrow,
    Tablet,
    Desk,
    Wide,
}

impl Tier {
    fn from_size(w: f64, h: f64) -> Self {
        let by_width = if w < 480.0 {
            Self::Phone
        } else if w < 720.0 {
            Self::Narrow
        } else if w < 1024.0 {
            Self::Tablet
        } else if w >= 1600.0 && h >= 900.0 {
            Self::Wide
        } else {
            Self::Desk
        };
        let steps_down = if h < 480.0 {
            2
        } else if h < 660.0 {
            1
        } else {
            0
        };
        (0..steps_down).fold(by_width, |t, _| t.smaller())
    }

    fn smaller(self) -> Self {
        match self {
            Self::Wide => Self::Desk,
            Self::Desk => Self::Tablet,
            Self::Tablet => Self::Narrow,
            _ => Self::Phone,
        }
    }

    fn max_content(self) -> f64 {
        if self == Self::Wide {
            MAX_CONTENT_WIDE
        } else {
            MAX_CONTENT
        }
    }

    fn stacked(self) -> bool {
        matches!(self, Self::Phone | Self::Narrow)
    }

    fn type_scale(self, desk_size: f32) -> f32 {
        let (display, heading, body) = match self {
            Self::Phone => (0.6, 0.86, 0.94),
            Self::Narrow => (0.7, 0.9, 0.97),
            Self::Tablet => (0.84, 0.95, 1.0),
            Self::Desk => (1.0, 1.0, 1.0),
            Self::Wide => (1.18, 1.08, 1.04),
        };
        if desk_size >= 40.0 {
            display
        } else if desk_size >= 19.0 {
            heading
        } else if desk_size >= 15.0 {
            body
        } else {
            1.0
        }
    }

    fn spacing(self) -> (f64, f64, f64) {
        match self {
            // pad_v was 14 — section heads sat flush under the sticky bar
            // when scrolled (phone evidence 2026-11-22: "wholesaler" eaten).
            Self::Phone => (16.0, 36.0, 14.0),
            Self::Narrow => (26.0, 20.0, 14.0),
            Self::Tablet => (40.0, 26.0, 18.0),
            Self::Desk => (60.0, 30.0, 20.0),
            Self::Wide => (80.0, 44.0, 26.0),
        }
    }
}

type PendingSection = Option<&'static str>;

/// How long a deep link (`#4`, `#l=ko&4`), a language switch or a chapter
/// click keeps its section under the top bar while the page still changes
/// beneath it: the script faces and the language pack arrive over the network
/// after the first draws and reflow every section above it. The old hold let
/// go once the target had kept still for three frames (frames in which nothing
/// new had been drawn yet), and the link opened sections short. The visitor's
/// own scroll, touch, click or key ends the hold sooner.
const HOLD_SECTION_S: f64 = 10.0;

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    /// Font sizes `fit_copy` works from and set (see `site_i18n::FitSizes`).
    #[rust]
    fit_sizes: FitSizes,
    /// Frames left in which `fit_copy` measures again.
    #[rust]
    fit_frames: u16,
    /// The page has been drawn since anything `fit_copy` measures last
    /// changed (a fit, a language, a window size), so drawn widths are current.
    #[rust]
    fit_fresh: bool,
    #[rust]
    laid_out: Option<(Tier, i64, i64)>,
    /// Desk-tier font size of every Label / Markdown under `page`, by widget
    /// (not by position: `mirror_page` reverses rows for right-to-left).
    #[rust]
    desk_font: HashMap<WidgetUid, f32>,
    /// The content column is wide enough for buttons side by side (`ROWS`);
    /// `stack_if_too_wide` still stacks a pair whose words are wider than its row.
    #[rust]
    cta_across: bool,
    /// Top-bar parts `fit_top_bar` shows: [tagline, chapter name, counter,
    /// wordmark, GitHub, tiles].
    #[rust]
    bar_fit: Option<[bool; 6]>,
    /// Per view under `page`: its own `align.x` and whether its children
    /// are drawn in reverse order now (`mirror_page`).
    #[rust]
    mirrored: HashMap<WidgetUid, (f64, bool)>,
    /// Own line spacing of every display-size Markdown (headlines), put back
    /// when a script that needs more room is no longer shown.
    #[rust]
    headline_spacing: HashMap<WidgetUid, f32>,
    #[rust]
    chapter: usize,
    #[rust]
    bill: Option<BillStep>,
    /// Section held under the top bar (hash / preview / language switch /
    /// chapter click, `hold_section`) and until when (`Cx::time_now`).
    #[rust]
    pending_section: PendingSection,
    #[rust]
    pending_until: f64,
    /// Language the page shows (`#l=` from lang-nav.js), its packs and which
    /// widget shows which `locale::EN` key.
    #[rust]
    lang: SiteLang,
    /// CTA note currently shown under the buttons (repainted on a language change).
    #[rust]
    cta_note_key: Option<String>,
    /// Signed-in initials from `#auth=XX` (firebase-init.js), or None.
    #[rust]
    auth_chip_label: Option<String>,
}

/// Font files that draw a script's copy (crate-relative) — the `Ui*`
/// families in `ui.rs`. `locale::tests::every_translation_draws_with_the_site_fonts`
/// checks every pack against them. Latin languages keep each widget's own
/// family.
pub fn script_font_files(group: ScriptGroup) -> Vec<&'static str> {
    const PLEX: &str = "resources/fonts/IBMPlexSans-Text.ttf";
    let script = match group {
        ScriptGroup::Latin | ScriptGroup::Cyrillic | ScriptGroup::Greek => None,
        ScriptGroup::Devanagari => Some("resources/fonts/NotoSansDevanagari-Regular.ttf"),
        ScriptGroup::Bengali => Some("resources/fonts/NotoSansBengali-Regular.ttf"),
        ScriptGroup::Gurmukhi => Some("resources/fonts/NotoSansGurmukhi-Regular.ttf"),
        ScriptGroup::Gujarati => Some("resources/fonts/NotoSansGujarati-Regular.ttf"),
        ScriptGroup::Oriya => Some("resources/fonts/NotoSansOriya-Regular.ttf"),
        ScriptGroup::Tamil => Some("resources/fonts/NotoSansTamil-Regular.ttf"),
        ScriptGroup::Telugu => Some("resources/fonts/NotoSansTelugu-Regular.ttf"),
        ScriptGroup::Kannada => Some("resources/fonts/NotoSansKannada-Regular.ttf"),
        ScriptGroup::Malayalam => Some("resources/fonts/NotoSansMalayalam-Regular.ttf"),
        ScriptGroup::Sinhala => Some("resources/fonts/NotoSansSinhala-Regular.ttf"),
        ScriptGroup::Arabic => Some("resources/fonts/NotoSansArabic-Regular.ttf"),
        ScriptGroup::Hebrew => Some("resources/fonts/NotoSansHebrew-Regular.ttf"),
        ScriptGroup::Thaana => Some("resources/fonts/NotoSansThaana-Regular.ttf"),
        ScriptGroup::Tibetan => Some("resources/fonts/NotoSerifTibetan-Regular.ttf"),
        ScriptGroup::OlChiki => Some("resources/fonts/NotoSansOlChiki-Regular.ttf"),
        ScriptGroup::MeeteiMayek => Some("resources/fonts/NotoSansMeeteiMayek-Regular.ttf"),
        ScriptGroup::Thai => Some("resources/fonts/NotoSansThai-Regular.ttf"),
        ScriptGroup::Lao => Some("resources/fonts/NotoSansLao-Regular.ttf"),
        ScriptGroup::Khmer => Some("resources/fonts/NotoSansKhmer-Regular.ttf"),
        ScriptGroup::Myanmar => Some("resources/fonts/NotoSansMyanmar-Regular.ttf"),
        ScriptGroup::Ethiopic => Some("resources/fonts/NotoSansEthiopic-Regular.ttf"),
        ScriptGroup::Armenian => Some("resources/fonts/NotoSansArmenian-Regular.ttf"),
        ScriptGroup::Georgian => Some("resources/fonts/NotoSansGeorgian-Regular.ttf"),
        ScriptGroup::CjkSc => Some("resources/fonts/SiteCJK-SC.otf"),
        ScriptGroup::CjkTc => Some("resources/fonts/SiteCJK-TC.otf"),
        ScriptGroup::CjkJp => Some("resources/fonts/SiteCJK-JP.otf"),
        ScriptGroup::CjkKr => Some("resources/fonts/SiteCJK-KR.otf"),
        ScriptGroup::LatinExt => Some("resources/fonts/NotoSans-Regular.ttf"),
    };
    let mut files = vec![PLEX];
    files.extend(script);
    files
}

// ---- Language (sites/_shared/i18n/site_i18n.rs) -------------------------

impl App {
    /// Site copy for `key` in the language the page shows.
    fn tr(&self, key: &str) -> String {
        self.lang.text(key, locale::en(key))
    }

    /// Site copy whose English is `english` (code tables such as chapter
    /// names); text with no `EN` key is shown as it is.
    fn tr_en(&self, english: &str) -> String {
        match locale::key_for(english) {
            Some(key) => self.tr(key),
            None => english.to_string(),
        }
    }

    /// Language named by the URL hash (`#l=hi`, written by lang-nav.js), or
    /// `SITE_LANG=hi` for a native preview.
    fn hash_lang(cx: &Cx) -> Option<&'static str> {
        if let OsType::Web(page) = cx.os_type() {
            return site_i18n::lang_from_hash(&page.hash);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::env::var("SITE_LANG")
                .ok()
                .and_then(|c| site_i18n::language_by_code(&c))
                .map(|l| l.code)
        }
        #[cfg(target_arch = "wasm32")]
        {
            None
        }
    }

    /// Startup / hashchange: follow the picker's choice.
    fn sync_lang(&mut self, cx: &mut Cx) {
        let want = Self::hash_lang(cx).unwrap_or("en");
        if self.lang.last_hash_lang.as_deref() == Some(want) {
            return;
        }
        self.lang.last_hash_lang = Some(want.to_string());
        if let Some(table) = self.lang.want(want) {
            self.fetch_pack(cx, table);
        } else {
            self.apply_lang(cx);
        }
        self.paint_lang_chip(cx);
    }

    /// `/i18n/<code>.tsv` next to the wasm (staged from `translations/`);
    /// native reads the crate's file.
    fn fetch_pack(&mut self, cx: &mut Cx, table: String) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("translations")
                .join(format!("{table}.tsv"));
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    self.lang.insert_pack(&table, &text);
                    self.apply_lang(cx);
                }
                Err(err) => log!("site i18n: {}: {err}", path.display()),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let id = LiveId::unique();
            cx.http_request(
                id,
                HttpRequest::new(site_i18n::pack_web_path(&table), HttpMethod::GET),
            );
            self.lang.set_pending(id, table);
        }
    }

    fn handle_lang_responses(&mut self, cx: &mut Cx, responses: &NetworkResponsesEvent) {
        for response in responses {
            let (request_id, body) = match response {
                NetworkResponse::HttpResponse { request_id, response } => (
                    *request_id,
                    (200..300)
                        .contains(&response.status_code)
                        .then(|| response.body.clone())
                        .flatten(),
                ),
                NetworkResponse::HttpError { request_id, .. } => (*request_id, None),
                _ => continue,
            };
            if self.lang.take_response(request_id, body.as_deref()) {
                self.apply_lang(cx);
            }
        }
    }

    /// Footer account link, one control either way: "Account" while signed
    /// out; the visitor's initials while firebase-init.js keeps `#auth=XX` in
    /// the hash (signed in) — a click then opens auth-nav.js's Account /
    /// Sign out menu (`#authmenu`). Never the word and the initials together.
    fn paint_account_link(&mut self, cx: &mut Cx) {
        let next = read_auth_chip_label(cx);
        let changed = next != self.auth_chip_label;
        self.auth_chip_label = next.clone();
        let label = next.unwrap_or_else(|| self.tr("account"));
        self.ui.button(cx, ids!(to_account)).set_text(cx, &label);
        if changed {
            // The footer link changed width: the footer measures again.
            self.fit_frames = FIT_FRAMES;
            let _ = cx.new_next_frame();
            self.ui.redraw(cx);
        }
    }

    fn paint_lang_chip(&mut self, cx: &mut Cx) {
        let code = if self.lang.wanted.is_empty() {
            "en".to_string()
        } else {
            self.lang.wanted.clone()
        };
        self.ui
            .button(cx, ids!(go_lang))
            .set_text(cx, &code.to_uppercase());
    }

    /// Walk the page with the wanted language and give the labels painted
    /// from code (`code_text`) the script font / RTL alignment. Returns
    /// false while the pack is still loading.
    fn walk_lang(&mut self, cx: &mut Cx, code_text: &[&[LiveId]]) -> bool {
        let lang = self.lang.wanted.clone();
        if lang.is_empty() || !self.lang.has_pack(&lang) {
            return false;
        }
        let group = site_i18n::script_group(&lang);
        let font = site_i18n::script_family(cx, &self.ui, group);
        let rtl = site_i18n::is_rtl(&lang);
        let skip = std::collections::HashSet::new();
        let ui = self.ui.clone();
        self.lang
            .apply(cx, &ui, &lang, &locale::key_for, &locale::en, font.as_ref(), &skip);
        for path in code_text {
            let w = self.ui.widget(cx, path);
            self.lang.style_widget(&w, font.as_ref(), rtl);
        }
        let page = self.ui.widget(cx, ids!(page));
        if self.desk_font.is_empty() {
            // A pack read before the first layout (native SITE_LANG): the
            // sizes are still the desk tier's.
            collect_label_sizes(&page, &mut self.desk_font);
        }
        let min = headline_line_spacing(group);
        space_headlines(&page, min, &self.desk_font, &mut self.headline_spacing);
        true
    }
}

/// Line spacing headlines need in `group`'s script, where the display
/// face's own (0.72, tuned for Baloo) is too tight: Burmese vowel signs and
/// medials below one line touched the marks above the next. None keeps
/// each headline's own spacing.
fn headline_line_spacing(group: ScriptGroup) -> Option<f32> {
    match group {
        ScriptGroup::Myanmar => Some(0.95),
        _ => None,
    }
}

/// Give every headline (a Markdown of display size at the desk tier, `desk`)
/// under `root` at least `min` line spacing, or its own back (`own` keeps it).
fn space_headlines(
    root: &WidgetRef,
    min: Option<f32>,
    desk: &HashMap<WidgetUid, f32>,
    own: &mut HashMap<WidgetUid, f32>,
) {
    root.children(&mut |_, child| {
        let uid = child.widget_uid();
        let headline = desk.get(&uid).is_some_and(|&size| size >= 40.0);
        if let Some(mut md) = child.borrow_mut::<Markdown>() {
            if headline {
                let base = *own.entry(uid).or_insert(md.text_style_normal.line_spacing);
                let spacing = min.map_or(base, |m| base.max(m));
                md.text_style_normal.line_spacing = spacing;
                md.text_style_bold.line_spacing = spacing;
                md.draw_text.text_style.line_spacing = spacing;
            }
            return;
        }
        space_headlines(&child, min, desk, own);
    });
}

/// `#<action>` for the HTML chrome (`lang` picker) that keeps the page's
/// `l=` (language) segment.
#[cfg(target_arch = "wasm32")]
fn bridge_hash(cx: &Cx, action: &str) -> String {
    let mut url = format!("#{action}");
    if let OsType::Web(page) = cx.os_type() {
        if let Some(lang) = site_i18n::lang_from_hash(&page.hash) {
            url.push_str(&format!("&l={lang}"));
        }
    }
    url
}

/// Language chip → `#lang`: lang-nav.js opens the 115-language picker.
fn open_lang_picker(cx: &mut Cx) {
    #[cfg(target_arch = "wasm32")]
    {
        let url = bridge_hash(cx, "lang");
        cx.open_url(&url, OpenUrlInPlace::Yes);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = cx;
        log!("language picker is web-only");
    }
}

/// Signed-in account link → `#authmenu`: auth-nav.js opens Account / Sign out
/// at the click. `auth=` stays in the hash so the link keeps the initials.
fn open_auth_menu(cx: &mut Cx) {
    #[cfg(target_arch = "wasm32")]
    {
        let mut url = bridge_hash(cx, "authmenu");
        if let Some(label) = read_auth_chip_label(cx) {
            url.push_str("&auth=");
            for b in label.bytes() {
                if b.is_ascii_alphanumeric() {
                    url.push(b as char);
                } else {
                    url.push_str(&format!("%{b:02X}"));
                }
            }
        }
        cx.open_url(&url, OpenUrlInPlace::Yes);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = cx;
        log!("account menu is web-only");
    }
}

/// Labels the page paints from code (their words come from `App::tr`); they
/// take the script font / RTL alignment of the shown language too. So do
/// the footer's company and address lines (names, never translated), so
/// they sit on the same side as the mirrored footer links.
const CODE_TEXT: &[&[LiveId]] = &[
    ids!(chapter_name),
    ids!(bill.status),
    ids!(bill.tender),
    ids!(brand.brand_cta.note),
    ids!(start.close_cta.note),
    ids!(lan.lan_eyebrow),
    ids!(lan.lan_headline),
    ids!(footer.foot_company),
    ids!(footer.foot_mail),
];

impl App {
    /// Show the wanted language everywhere once its pack is here.
    fn apply_lang(&mut self, cx: &mut Cx) {
        // The new words reflow the page: hold the deep link still on its way,
        // else the section the visitor is on (positions are the old draw's).
        let held = self.pending_section.or_else(|| self.section_in_view(cx));
        if !self.walk_lang(cx, CODE_TEXT) {
            return;
        }
        self.hold_section(held);
        self.mirror_page(cx);
        // The chip and chapter names change width with the language.
        self.bar_fit = None;
        self.apply_gates(cx);
        let chapter = self.chapter;
        self.paint_chrome(cx, chapter);
        self.paint_bill(cx);
        if let Some(key) = self.cta_note_key.clone() {
            self.show_cta_note(cx, &key);
        }
        self.paint_lang_chip(cx);
        self.paint_account_link(cx);
        self.fit_frames = FIT_FRAMES;
        self.fit_fresh = false;
        let _ = cx.new_next_frame();
        self.ui.redraw(cx);
    }
}


/// Frames `fit_copy` keeps measuring after the language or the window changes
/// (script faces load a few frames after the switch).
const FIT_FRAMES: u16 = 120;
/// Rows of CTA buttons `fit_copy` fits to their width.
const CTA_ROWS: [&[LiveId]; 2] = [ids!(brand_cta.buttons), ids!(close_cta.buttons)];

impl App {
    /// Shrink translated copy that is wider than its place in the language in
    /// use (`site_i18n` § fitting): every headline by its widest word (German
    /// and Finnish compounds broke inside the word at 320 px) and the CTA
    /// buttons (Tibetan and Khmer labels ran off the screen). Measures on the
    /// frames after the language or the window changes: widths are known
    /// after a draw, and script faces arrive a few frames late.
    ///
    /// Only after a draw: a button's fit reads the width it last drew at
    /// against its current size, so a pass in a NextFrame between a change
    /// and its draw read stale widths, and the Uzbek and Tajik WhatsApp
    /// labels swung between too big (cut at the screen edge) and the
    /// smallest size for seconds before they settled.
    fn fit_copy(&mut self, cx: &mut Cx) {
        if self.fit_frames == 0 {
            return;
        }
        if !self.fit_fresh {
            let _ = cx.new_next_frame();
            return;
        }
        self.fit_frames -= 1;
        let mut sizes = std::mem::take(&mut self.fit_sizes);
        let fit = if site_i18n::writes_without_spaces(&self.lang.wanted) {
            site_i18n::Fit::Restore
        } else {
            site_i18n::Fit::Words
        };
        let page = self.ui.widget(cx, ids!(page));
        let mut changed = site_i18n::fit_headlines(cx, &page, fit, &mut sizes);
        let mut restacked = false;
        for row in CTA_ROWS {
            let row = self.ui.widget(cx, row);
            if self.cta_across {
                restacked |= stack_if_too_wide(cx, &row, &sizes);
            }
            changed |= site_i18n::fit_buttons_in(cx, &row, &mut sizes);
        }
        self.fit_sizes = sizes;
        if restacked {
            // A stacked row reads top to bottom: put its order back.
            self.mirror_page(cx);
        }
        self.fit_top_bar(cx);
        if changed || restacked {
            self.fit_fresh = false;
            self.ui.redraw(cx);
        }
        if self.fit_frames > 0 {
            let _ = cx.new_next_frame();
        }
    }

    /// Lay the page out right to left while an RTL language is shown: rows
    /// (`Flow::Right`) draw their children in reverse order and every view
    /// aligns what it holds to the right. The language walker only
    /// right-aligns text (`site_i18n` § Right to left): the khata and
    /// day-book amounts stayed on the right edge, where the right-aligned
    /// labels end, and ran into them, and the bullet dots stayed on the
    /// left. Runs after a language change and whenever rows change flow: a
    /// stacked row keeps its order (it reads top to bottom). The top bar
    /// keeps its order, like the HTML pages' bars.
    fn mirror_page(&mut self, cx: &mut Cx) {
        let rtl = site_i18n::is_rtl(self.lang.code());
        if !rtl && self.mirrored.is_empty() {
            return; // never mirrored: nothing to put back
        }
        let page = self.ui.widget(cx, ids!(page));
        mirror_views(&page, rtl, &mut self.mirrored);
        self.ui.redraw(cx);
    }

    /// Hide top-bar parts, least needed first, until the bar fits the
    /// window: the tagline, the chapter name, the "1 / 8" counter (the tiles
    /// say the same), the wordmark (the icon carries the name and stays the
    /// home link), the GitHub mark, and only then the chapter tiles. The
    /// language chip always stays: it is the page's only way to the
    /// language picker, and fixed sizes had pushed it off every phone
    /// screen once the GitHub mark joined the bar. Widths are measured in
    /// the faces the parts draw with, so this holds for every language and
    /// for the widest chapter name. Redraws only when the choice changes.
    fn fit_top_bar(&mut self, cx: &mut Cx) {
        let size = self.ui.window(cx, ids!(main_window)).get_inner_size(cx);
        if size.x < 1.0 || size.y < 1.0 {
            return;
        }
        let layout_w = size.x.max(MIN_WIDTH);
        let tier = Tier::from_size(layout_w, size.y);
        let bar = BarLayout::new(tier, layout_w);
        let chapters: Vec<String> = CHAPTERS.iter().map(|(_, name)| self.tr_en(name)).collect();
        let ui = self.ui.clone();
        // A Label's width: its text plus its padding (theme mspace_1, 3 px a side).
        let label_w = |cx: &mut Cx, path: &[LiveId], text: &str| -> f64 {
            match ui.label(cx, path).borrow() {
                Some(label) => site_i18n::text_width(cx, &label.draw_text, text) + 6.0,
                None => 0.0,
            }
        };
        let name = ui.widget(cx, ids!(brand_name)).text();
        let name_w = label_w(cx, ids!(brand_name), &name);
        let tagline = ui.widget(cx, ids!(tagline)).text();
        let tagline_w = label_w(cx, ids!(tagline), &tagline);
        let chapter_w = chapters
            .iter()
            .map(|c| label_w(cx, ids!(chapter_name), c))
            .fold(0.0, f64::max);
        let counter_w = label_w(cx, ids!(counter), &format!("{0} / {0}", CHAPTERS.len()));
        let chip = ui.widget(cx, ids!(go_lang)).text();
        // LangChip: 12 px padding a side and a 1 px border.
        let chip_w = match ui.button(cx, ids!(go_lang)).borrow() {
            Some(b) => site_i18n::text_width(cx, &b.draw_text, &chip) + 26.0,
            None => 60.0,
        };
        let tiles_w = NAV_TILES.len() as f64 * bar.tile_w
            + (NAV_TILES.len() as f64 - 1.0) * bar.nav_spacing;
        // [tagline, chapter name, counter, wordmark, GitHub, tiles], in the
        // bar's order: brand, tagline, spacer, chapter name, tiles, counter,
        // GitHub, chip.
        let need = |show: [bool; 6]| -> f64 {
            let mut parts = vec![36.0 + if show[3] { 10.0 + name_w } else { 0.0 }];
            if show[0] {
                parts.push(tagline_w);
            }
            parts.push(0.0); // the Fill spacer
            if show[1] {
                parts.push(chapter_w);
            }
            if show[5] {
                parts.push(tiles_w);
            }
            if show[2] {
                parts.push(counter_w);
            }
            if show[4] {
                parts.push(44.0);
            }
            parts.push(chip_w);
            bar.edge_left + bar.edge_right
                + parts.iter().sum::<f64>()
                + bar.spacing * (parts.len() as f64 - 1.0)
        };
        let stacked = tier.stacked();
        let mut show = [!stacked, !stacked, tier != Tier::Phone, true, true, true];
        for part in 0..show.len() {
            if need(show) <= layout_w {
                break;
            }
            show[part] = false;
        }
        if self.bar_fit == Some(show) {
            return;
        }
        // A redraw asked for while drawing is dropped: choose again next frame.
        self.bar_fit = if cx.in_draw_event() { None } else { Some(show) };
        let [tagline, chapter_name, counter, wordmark, github, tiles] = show;
        self.ui.widget(cx, ids!(tagline)).set_visible(cx, tagline);
        self.ui.widget(cx, ids!(chapter_name)).set_visible(cx, chapter_name);
        self.ui.widget(cx, ids!(counter)).set_visible(cx, counter);
        self.ui.widget(cx, ids!(brand_name)).set_visible(cx, wordmark);
        self.ui.widget(cx, ids!(go_github)).set_visible(cx, github);
        self.ui.widget(cx, ids!(nav)).set_visible(cx, tiles);
        self.ui.redraw(cx);
    }

    fn page(&self, cx: &mut Cx) -> ViewRef {
        self.ui.view(cx, ids!(page))
    }

    /// Scroll offset that puts `section` under the top bar, from the last
    /// draw (None before the page has a layout or while the section is hidden).
    fn section_y(&self, cx: &mut Cx, section: &str) -> Option<f64> {
        let (_, path) = SECTIONS.iter().find(|(sid, _)| *sid == section)?;
        if self.page(cx).area().rect(cx).size.y <= 0.0 {
            return None;
        }
        let target = self.ui.widget(cx, path).area();
        if !target.is_valid(cx) {
            return None; // hidden, or not drawn yet
        }
        let target = target.rect(cx);
        let top = self.ui.widget(cx, ids!(brand)).area().rect(cx);
        // Leave a little previous-band peek so the heading is not flush
        // against the sticky top bar (scroll-margin under chrome).
        Some((target.pos.y - top.pos.y - 20.0).max(0.0))
    }

    /// Scroll the page so `section` sits under the top bar.
    fn scroll_to(&mut self, cx: &mut Cx, section: &'static str) {
        let Some(y) = self.section_y(cx, section) else {
            self.hold_section(Some(section));
            return;
        };
        self.page(cx).set_scroll_pos(cx, dvec2(0.0, y));
        if let Some(i) = CHAPTERS.iter().position(|(cid, _)| *cid == section) {
            self.paint_chrome(cx, i);
        }
        self.ui.redraw(cx);
    }

    /// Keep `section` under the top bar for `HOLD_SECTION_S` (`follow_section`).
    fn hold_section(&mut self, section: PendingSection) {
        self.pending_section = section;
        self.pending_until = Cx::time_now() + HOLD_SECTION_S;
    }

    /// The section at the top of the page now: the last one scrolled to or
    /// past (the last one when the page is at its end).
    fn section_in_view(&self, cx: &mut Cx) -> Option<&'static str> {
        let page = self.page(cx);
        let scroll = page.get_scroll_pos().y;
        let end = (page.get_scroll_view_total().y - page.get_scroll_view_visible().y).max(0.0);
        SECTIONS
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| self.section_y(cx, id).is_some_and(|y| y.min(end) <= scroll + 0.5))
            .last()
    }

    /// After each draw, put the held section back under the top bar if the
    /// page moved it. Scrolls on the next frame: a redraw asked for while
    /// drawing is dropped (Cx::redraw_list).
    fn follow_section(&mut self, cx: &mut Cx, event: &Event) {
        let Some(section) = self.pending_section else {
            return;
        };
        if Cx::time_now() > self.pending_until {
            self.pending_section = None;
            return;
        }
        let Some(y) = self.section_y(cx, section) else {
            let _ = cx.new_next_frame(); // no layout yet
            return;
        };
        let page = self.page(cx);
        let end = (page.get_scroll_view_total().y - page.get_scroll_view_visible().y).max(0.0);
        if (y.min(end) - page.get_scroll_pos().y).abs() < 0.5 {
            return; // in place
        }
        if matches!(event, Event::NextFrame(_)) {
            self.scroll_to(cx, section);
        }
        let _ = cx.new_next_frame();
    }

    fn go_to(&mut self, cx: &mut Cx, chapter: usize) {
        let chapter = chapter.min(CHAPTERS.len() - 1);
        // Pin chrome to the clicked chapter until scroll settles — otherwise
        // paint_scroll_chrome's spy overwrites the highlight mid-scroll.
        self.hold_section(Some(CHAPTERS[chapter].0));
        self.scroll_to(cx, CHAPTERS[chapter].0);
    }

    fn paint_chrome(&mut self, cx: &mut Cx, chapter: usize) {
        self.chapter = chapter;
        let chapter_name = self.tr_en(CHAPTERS[chapter].1);
        self.ui
            .label(cx, ids!(chapter_name))
            .set_text(cx, &chapter_name);
        self.ui
            .label(cx, ids!(counter))
            .set_text(cx, &format!("{} / {}", chapter + 1, CHAPTERS.len()));
        for (i, [_, idle, here]) in NAV.iter().enumerate() {
            self.ui.view(cx, idle).set_visible(cx, i != chapter);
            self.ui.view(cx, here).set_visible(cx, i == chapter);
        }
    }

    /// Vertical scroll cannot go further (short last chapter never crosses the spy).
    fn at_page_end(&self, cx: &Cx) -> bool {
        let page = self.ui.view(cx, ids!(page));
        if !page.area().is_valid(cx) {
            return false;
        }
        let max = (page.get_scroll_view_total().y - page.get_scroll_view_visible().y).max(0.0);
        let y = page.get_scroll_pos().y;
        max <= 1.0 || y >= max - 4.0
    }

    fn active_chapter(&self, cx: &Cx) -> usize {
        let page = self.ui.view(cx, ids!(page));
        if !page.area().is_valid(cx) {
            return self.chapter;
        }
        let n = SECTIONS.len();
        if n == 0 {
            return self.chapter;
        }
        if self.at_page_end(cx) {
            return n - 1;
        }
        let bar = self.ui.view(cx, ids!(top_bar));
        let mark = if bar.area().is_valid(cx) {
            bar.area().rect(cx).pos.y + bar.area().rect(cx).size.y + 12.0
        } else {
            page.area().rect(cx).pos.y + 72.0
        };
        let page_rect = page.area().rect(cx);
        let promote_y = page_rect.pos.y + page_rect.size.y * 0.55;
        let mut idx = 0usize;
        for (i, (_, path)) in SECTIONS.iter().enumerate() {
            let w = self.ui.widget(cx, path);
            if !w.area().is_valid(cx) {
                continue;
            }
            let top = w.area().rect(cx).pos.y;
            if top <= mark {
                idx = i;
            }
            if i == n - 1 && top <= promote_y {
                return n - 1;
            }
        }
        idx
    }

    fn paint_scroll_chrome(&mut self, cx: &mut Cx) {
        if self.pending_section.is_some() {
            return;
        }
        let active = self.active_chapter(cx);
        if active != self.chapter {
            self.paint_chrome(cx, active);
        }
    }

    fn paint_bill(&mut self, cx: &mut Cx) {
        let step = self.bill.unwrap_or(BillStep::Ready);
        let shown = step.lines_shown();
        self.ui
            .widget(cx, ids!(bill.status))
            .set_text(cx, &self.tr_en(step.word()));
        for (i, (path, name, amount)) in BILL_LINES.iter().enumerate() {
            let visible = i < shown;
            let row = self.ui.widget(cx, path);
            row.set_visible(cx, visible);
            if visible {
                row.widget(cx, ids!(name)).set_text(cx, name);
                row.widget(cx, ids!(amt))
                    .set_text(cx, &format!("₹ {}", counter::rupees(*amount)));
            }
        }
        let total = step.total();
        let total_visible = shown > 0 || step == BillStep::Settling || step == BillStep::Paid;
        self.ui
            .widget(cx, ids!(bill.total_row))
            .set_visible(cx, total_visible);
        self.ui
            .widget(cx, ids!(bill.total_amt))
            .set_text(cx, &format!("₹ {}", counter::rupees(total)));
        self.ui
            .widget(cx, ids!(bill.tender))
            .set_text(cx, &self.tr_en(step.tender_line()));
        self.ui.redraw(cx);
    }

    fn handle_bill(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(bill.hit)).clicked(actions) {
            let next = self.bill.unwrap_or(BillStep::Ready).next();
            self.bill = Some(next);
            self.paint_bill(cx);
        }
    }

    /// Note under both CTA rows (`locale::EN` key; repainted on a language change).
    fn show_cta_note(&mut self, cx: &mut Cx, key: &str) {
        self.cta_note_key = Some(key.to_string());
        let text = self.tr(key).replace("{message}", WHATSAPP_MESSAGE);
        for path in [ids!(brand.brand_cta.note), ids!(start.close_cta.note)] {
            self.ui.widget(cx, path).set_text(cx, &text);
        }
        self.ui.redraw(cx);
    }

    fn download(&mut self, cx: &mut Cx) {
        if DOWNLOADS_LIVE {
            open_link(cx, DOWNLOAD_URL);
        } else {
            self.show_cta_note(cx, "cta_installers_note");
        }
    }

    fn whatsapp(&mut self, cx: &mut Cx) {
        match WHATSAPP_NUMBER {
            Some(number) => {
                let url = format!("https://wa.me/{number}?text={}", url_encode(WHATSAPP_MESSAGE));
                open_link(cx, &url);
            }
            None => self.show_cta_note(cx, "cta_whatsapp_soon"),
        }
    }

    fn kumkaj_url(&self, cx: &Cx) -> String {
        if let OsType::Web(page) = cx.os_type() {
            if page.hostname == "127.0.0.1" || page.hostname == "localhost" {
                return format!("{}//{}:8010/", page.protocol, page.hostname);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if std::env::var("SITE_LINKS").as_deref() == Ok("local") {
            return "http://127.0.0.1:8010/".to_string();
        }
        "https://kumkaj.com/".to_string()
    }

    fn site_url(&self, cx: &Cx, path: &str) -> String {
        if matches!(cx.os_type(), OsType::Web(_)) {
            path.to_string()
        } else {
            format!("{PUBLIC_HOST}{path}")
        }
    }

    fn apply_gates(&mut self, cx: &mut Cx) {
        for path in [ids!(lan.lan_extra), ids!(lan.lan_devices)] {
            self.ui.widget(cx, path).set_visible(cx, LAN_PILOT_PASSED);
        }
        // The chapter's own title is part of the gated claim.
        if LAN_PILOT_PASSED {
            self.ui
                .widget(cx, ids!(lan.lan_eyebrow))
                .set_text(cx, &self.tr("lan_eyebrow"));
            self.ui
                .widget(cx, ids!(lan.lan_headline))
                .set_text(cx, &self.tr("lan_title"));
        }
    }

    fn section_from_page(&self, cx: &Cx) -> Option<&'static str> {
        let OsType::Web(page) = cx.os_type() else {
            return None;
        };
        section_from_hash(&page.hash)
    }

    /// Receipt lines are up to 25 columns of a mono face. Under 360 px the
    /// paper is narrower than that at desk size (each line broke before its
    /// amount at 320), so the lines step down and stay whole.
    fn fit_ticket_lines(&mut self, cx: &mut Cx, layout_w: f64) {
        let size: f32 = if layout_w < 360.0 { 12.0 } else { 14.0 };
        let lines = self.ui.widget(cx, ids!(sell.ticket.lines));
        lines.children(&mut |_, child| {
            if let Some(mut md) = child.borrow_mut::<Markdown>() {
                md.font_size = size;
                md.draw_text.text_style.font_size = size;
                md.text_style_normal.font_size = size;
                md.text_style_bold.font_size = size;
            }
        });
    }

    fn apply_responsive(&mut self, cx: &mut Cx) {
        let size = self.ui.window(cx, ids!(main_window)).get_inner_size(cx);
        if size.x < 1.0 || size.y < 1.0 {
            return;
        }
        let layout_w = size.x.max(MIN_WIDTH);
        let tier = Tier::from_size(layout_w, size.y);
        let key = (tier, layout_w.round() as i64, size.y.round() as i64);
        if self.laid_out == Some(key) {
            return;
        }
        let tier_changed = self.laid_out.map(|(t, _, _)| t) != Some(tier);
        self.laid_out = Some(key);
        self.fit_frames = FIT_FRAMES;
        self.fit_fresh = false;
        let _ = cx.new_next_frame();

        let (min_side, pad_v, spacing) = tier.spacing();
        let side = min_side.max((layout_w - tier.max_content()) / 2.0);
        let content_w = layout_w - 2.0 * side;
        for (path, min_w) in ROWS {
            if let Some(mut view) = self.ui.view(cx, path).borrow_mut() {
                view.layout.flow = if content_w >= min_w {
                    Flow::right()
                } else {
                    Flow::Down
                };
            }
        }
        for (path, desk_w, row_min_w) in PROPS {
            if let Some(mut view) = self.ui.view(cx, path).borrow_mut() {
                view.walk.width = if content_w >= row_min_w {
                    Size::Fixed(desk_w)
                } else {
                    Size::fill()
                };
            }
        }
        let across = |row: &[LiveId]| {
            ROWS.iter()
                .find(|(path, _)| *path == row)
                .is_some_and(|(_, min_w)| content_w >= *min_w)
        };
        let brand_across = across(ids!(brand.brand_row));
        self.cta_across = across(ids!(brand.brand_cta.buttons));
        self.ui
            .widget(cx, ids!(brand.brand_lede))
            .set_visible(cx, brand_across || (size.y >= 900.0 && !tier.stacked()));
        for path in SECTION_WRAPS {
            let band = self.ui.view(cx, path);
            if let Some(mut view) = band.borrow_mut() {
                let footer = path == ids!(footer);
                view.layout.padding = Inset {
                    left: side,
                    right: side,
                    top: if footer {
                        pad_v * 0.8
                    } else {
                        pad_v
                    },
                    bottom: if footer {
                        pad_v * 1.1
                    } else {
                        pad_v * 1.2 + 6.0
                    },
                };
                if !footer {
                    view.layout.spacing = spacing;
                }
            }
        }
        let bar = BarLayout::new(tier, layout_w);
        if let Some(mut view) = self.ui.view(cx, ids!(top_bar)).borrow_mut() {
            view.layout.padding.left = bar.edge_left;
            view.layout.padding.right = bar.edge_right;
            view.layout.spacing = bar.spacing;
        }
        if let Some(mut nav) = self.ui.view(cx, ids!(nav)).borrow_mut() {
            nav.layout.spacing = bar.nav_spacing;
        }
        if let Some(mut name) = self.ui.label(cx, ids!(brand_name)).borrow_mut() {
            name.draw_text.text_style.font_size = bar.wordmark_pt;
        }
        for path in NAV_TILES {
            if let Some(mut tile) = self.ui.view(cx, path).borrow_mut() {
                tile.walk.width = Size::Fixed(bar.tile_w);
            }
        }
        // Which bar parts fit this width (the language chip always does).
        self.bar_fit = None;
        self.fit_top_bar(cx);
        if tier_changed {
            let page = self.ui.widget(cx, ids!(page));
            if self.desk_font.is_empty() {
                collect_label_sizes(&page, &mut self.desk_font);
            }
            scale_labels(&page, tier, &self.desk_font);
        }
        self.fit_ticket_lines(cx, layout_w);
        // Rows may have changed flow: mirror them again for RTL.
        self.mirror_page(cx);
        self.ui.redraw(cx);
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn apply_native_preview(&mut self, cx: &mut Cx) {
        let Ok(spec) = std::env::var("SITE_PREVIEW") else {
            return;
        };
        let (size, section) = parse_preview(&spec);
        if let Some((w, h)) = size {
            self.ui
                .window(cx, ids!(main_window))
                .resize(cx, dvec2(w, h));
        }
        if section.is_some() {
            self.hold_section(section);
        }
    }
}

fn collect_label_sizes(widget: &WidgetRef, out: &mut HashMap<WidgetUid, f32>) {
    widget.children(&mut |_, child| {
        let uid = child.widget_uid();
        if let Some(label) = child.borrow::<Label>() {
            out.insert(uid, label.draw_text.text_style.font_size);
        } else if let Some(md) = child.borrow::<Markdown>() {
            out.insert(uid, md.draw_text.text_style.font_size);
        }
        collect_label_sizes(&child, out);
    });
}

fn scale_labels(widget: &WidgetRef, tier: Tier, desk: &HashMap<WidgetUid, f32>) {
    widget.children(&mut |_, child| {
        let base = desk.get(&child.widget_uid()).copied();
        if let Some(mut label) = child.borrow_mut::<Label>() {
            if let Some(base) = base {
                label.draw_text.text_style.font_size = base * tier.type_scale(base);
            }
        } else if let Some(mut md) = child.borrow_mut::<Markdown>() {
            if let Some(base) = base {
                let scaled = base * tier.type_scale(base);
                md.font_size = scaled;
                md.draw_text.text_style.font_size = scaled;
                md.text_style_normal.font_size = scaled;
                md.text_style_bold.font_size = scaled;
                md.text_style_italic.font_size = scaled;
                md.text_style_bold_italic.font_size = scaled;
            }
        }
        scale_labels(&child, tier, desk);
    });
}

/// `mirror_page` for every view under `w`: reverse a row's children while
/// `rtl` (a stacked row keeps its order) and align to the right; put both
/// back for a left-to-right language. `state` holds each view's own align
/// and whether its children are reversed now.
fn mirror_views(w: &WidgetRef, rtl: bool, state: &mut HashMap<WidgetUid, (f64, bool)>) {
    w.children(&mut |_, child| {
        let uid = child.widget_uid();
        if let Some(mut view) = child.borrow_mut::<View>() {
            let (own_align, reversed) = state.entry(uid).or_insert((view.layout.align.x, false));
            let want = rtl && matches!(view.layout.flow, Flow::Right { .. });
            if *reversed != want {
                view.children.reverse();
                *reversed = want;
            }
            view.layout.align.x = if rtl { 1.0 - *own_align } else { *own_align };
        }
        mirror_views(&child, rtl, state);
    });
}

/// Stack a CTA row whose buttons, at the size the page asked for, are wider
/// side by side than the row, and put it back across when they fit. `ROWS`
/// goes by the content column, but the hero row sits in a narrower column
/// (Tamil and Malayalam cut the WhatsApp button at 1280 px), and
/// `fit_buttons_in` fits each button to the whole row, so it cannot fix two
/// side by side. True when the row changed flow.
fn stack_if_too_wide(cx: &mut Cx, row: &WidgetRef, sizes: &FitSizes) -> bool {
    let row_w = row.area().rect(cx).size.x;
    if row_w < 1.0 {
        return false;
    }
    let mut buttons = Vec::new();
    row.children(&mut |_, child| {
        if child.borrow::<Button>().is_some() {
            buttons.push(child);
        }
    });
    let mut need = 0.0;
    for button in &buttons {
        let w = natural_button_w(cx, button, sizes);
        if w <= 0.0 {
            return false; // not drawn yet
        }
        need += w;
    }
    let Some(mut view) = row.borrow_mut::<View>() else {
        return false;
    };
    need += view.layout.spacing * (buttons.len() as f64 - 1.0).max(0.0);
    let flow = if need <= row_w { Flow::right() } else { Flow::Down };
    if view.layout.flow == flow {
        return false;
    }
    view.layout.flow = flow;
    true
}

/// Width `w` (a Button) takes at the size the page asked for, before any fit
/// pass shrank it (`site_i18n::FitSizes`): what it drew beyond its text, plus
/// its text at that size.
fn natural_button_w(cx: &mut Cx, w: &WidgetRef, sizes: &FitSizes) -> f64 {
    let drawn = w.area().rect(cx).size.x;
    if drawn <= 0.0 {
        return 0.0;
    }
    let text = w.text();
    let uid = w.widget_uid();
    let Some(mut b) = w.borrow_mut::<Button>() else {
        return 0.0;
    };
    let current = b.draw_text.text_style.font_size;
    let base = match sizes.get(&uid) {
        Some(&(base, applied)) if (applied - current).abs() < 0.01 => base,
        _ => current,
    };
    let chrome = (drawn - site_i18n::text_width(cx, &b.draw_text, &text)).max(0.0);
    b.draw_text.text_style.font_size = base;
    let need = chrome + site_i18n::text_width(cx, &b.draw_text, &text);
    b.draw_text.text_style.font_size = current;
    need
}

/// The top bar's sizes for a window: `apply_responsive` sets them and
/// `fit_top_bar` budgets with them.
struct BarLayout {
    edge_left: f64,
    edge_right: f64,
    spacing: f64,
    nav_spacing: f64,
    tile_w: f64,
    wordmark_pt: f32,
}

impl BarLayout {
    fn new(tier: Tier, layout_w: f64) -> Self {
        let (min_side, _, _) = tier.spacing();
        let side = min_side.max((layout_w - tier.max_content()) / 2.0);
        let edge = if tier.stacked() {
            16.0
        } else {
            side.min(40.0).max(20.0)
        };
        let phone = tier == Tier::Phone;
        let compact = layout_w < 360.0;
        Self {
            edge_left: edge,
            edge_right: edge - 4.0,
            // Phone: drop the gaps.
            spacing: if phone { 6.0 } else { 12.0 },
            nav_spacing: if phone { 0.0 } else { 2.0 },
            // Narrower tiles and a smaller wordmark on the narrowest phones
            // (eight 22 px tiles cut the last one off at 320).
            tile_w: if compact {
                16.0
            } else if layout_w < 400.0 {
                18.0
            } else {
                22.0
            },
            wordmark_pt: if compact { 22.0 } else { 25.0 },
        }
    }
}

/// `#sell`, `#2` (1-based chapter number) → section id.
fn section_from_hash(hash: &str) -> Option<&'static str> {
    // `#l=hi` (language bridge) and `#lang` are not sections.
    let key = site_i18n::hash_segments(hash)
        .find(|part| !site_i18n::is_bridge_segment(part))
        .unwrap_or("")
        .to_ascii_lowercase();
    if key.is_empty() {
        return None;
    }
    if let Some((id, _)) = CHAPTERS.iter().find(|(id, _)| *id == key) {
        return Some(id);
    }
    let n: usize = key.parse().ok()?;
    CHAPTERS
        .get(n.checked_sub(1)?)
        .map(|(id, _)| *id)
}

#[cfg(any(test, not(target_arch = "wasm32")))]
fn parse_preview(spec: &str) -> (Option<(f64, f64)>, Option<&'static str>) {
    let (size_part, section_part) = match spec.split_once(':') {
        Some((s, c)) => (s, Some(c)),
        None if spec.contains('x') => (spec, None),
        None => ("", Some(spec)),
    };
    let size = size_part.split_once('x').and_then(|(w, h)| {
        let w = w.trim().parse::<f64>().ok()?;
        let h = h.trim().parse::<f64>().ok()?;
        (w >= 200.0 && h >= 200.0).then_some((w, h))
    });
    let section = section_part.and_then(section_from_hash);
    (size, section)
}

fn url_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn open_link(cx: &mut Cx, url: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        cx.open_url(url, OpenUrlInPlace::No);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = cx;
        #[cfg(target_os = "windows")]
        let spawned = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
        #[cfg(target_os = "macos")]
        let spawned = std::process::Command::new("open").arg(url).spawn();
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let spawned = std::process::Command::new("xdg-open").arg(url).spawn();
        if let Err(err) = spawned {
            log!("could not open {url}: {err}");
        }
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.apply_gates(cx);
        self.paint_bill(cx);
        self.paint_chrome(cx, 0);
        self.page(cx).set_key_focus(cx);
        self.hold_section(self.section_from_page(cx));
        #[cfg(not(target_arch = "wasm32"))]
        self.apply_native_preview(cx);
        // `#l=<code>` from lang-nav.js (or SITE_LANG natively): fetch that pack.
        self.sync_lang(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(open_nav_github)).clicked(actions) {
            open_link(cx, "https://github.com/gotigin/kumkaj/tree/main/apps/kirano");
        }
        if self.ui.button(cx, ids!(go_lang)).clicked(actions) {
            open_lang_picker(cx);
        }
        if self.ui.button(cx, ids!(brand_mark.brand_hit)).clicked(actions) {
            self.go_to(cx, 0);
        }
        for (i, [hit, _, _]) in NAV.iter().enumerate() {
            if self.ui.button(cx, hit).clicked(actions) {
                self.go_to(cx, i);
            }
        }
        self.handle_bill(cx, actions);
        let download = self.ui.button(cx, ids!(brand.brand_cta.download)).clicked(actions)
            || self.ui.button(cx, ids!(start.close_cta.download)).clicked(actions);
        if download {
            self.download(cx);
        }
        let whatsapp = self.ui.button(cx, ids!(brand.brand_cta.whatsapp)).clicked(actions)
            || self.ui.button(cx, ids!(start.close_cta.whatsapp)).clicked(actions);
        if whatsapp {
            self.whatsapp(cx);
        }
        if self.ui.button(cx, ids!(start.to_kumkaj)).clicked(actions)
            || self.ui.button(cx, ids!(foot_kumkaj)).clicked(actions)
        {
            let url = self.kumkaj_url(cx);
            open_link(cx, &url);
        }
        if self.ui.button(cx, ids!(to_privacy)).clicked(actions) {
            let url = self.site_url(cx, PRIVACY_PATH);
            open_link(cx, &url);
        }
        if self.ui.button(cx, ids!(to_terms)).clicked(actions) {
            let url = self.site_url(cx, TERMS_PATH);
            open_link(cx, &url);
        }
        if self.ui.button(cx, ids!(to_cancellation)).clicked(actions) {
            let url = self.site_url(cx, CANCELLATION_PATH);
            open_link(cx, &url);
        }
        if self.ui.button(cx, ids!(to_shop)).clicked(actions) {
            let url = self.site_url(cx, SHOP_PATH);
            open_link(cx, &url);
        }
        if self.ui.button(cx, ids!(to_account)).clicked(actions) {
            if self.auth_chip_label.is_some() {
                open_auth_menu(cx);
            } else {
                let url = self.site_url(cx, ACCOUNT_PATH);
                open_link(cx, &url);
            }
        }
        if self.ui.button(cx, ids!(foot_gotigin)).clicked(actions) {
            open_link(cx, "https://gotigin.com/");
        }
        if self.ui.button(cx, ids!(foot_product)).clicked(actions) {
            let url = self.site_url(cx, "/");
            open_link(cx, &url);
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        crate::makepad_widgets::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        if let Event::NetworkResponses(responses) = event {
            self.handle_lang_responses(cx, responses);
        }
        // The visitor scrolls, touches, clicks or types: the page is theirs.
        if matches!(
            event,
            Event::Scroll(_) | Event::TouchUpdate(_) | Event::MouseDown(_) | Event::KeyDown(_)
        ) {
            self.pending_section = None;
        }
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
        match event {
            Event::Startup => {
                self.apply_responsive(cx);
                self.paint_account_link(cx);
            }
            Event::WindowGeomChange(_) => self.apply_responsive(cx),
            Event::Scroll(_) => self.paint_scroll_chrome(cx),
            // hashchange (lang-nav.js writes `#l=<code>`) arrives as Signal on web.
            Event::Signal => {
                self.sync_lang(cx);
                self.paint_account_link(cx);
            }
            Event::Draw(_) | Event::NextFrame(_) => {
                if matches!(event, Event::Draw(_)) {
                    // Drawn just now (ui.handle_event above): widths are
                    // current. Fit on the next frame: a redraw asked for
                    // while drawing is dropped (Cx::redraw_list).
                    self.fit_fresh = true;
                    if self.fit_frames > 0 {
                        let _ = cx.new_next_frame();
                    }
                }
                if self.laid_out.is_none() {
                    self.apply_responsive(cx);
                }
                if matches!(event, Event::NextFrame(_)) {
                    self.fit_copy(cx);
                }
                self.paint_scroll_chrome(cx);
                self.follow_section(cx, event);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_opens_a_section_by_id_or_number() {
        assert_eq!(section_from_hash("#sell"), Some("sell"));
        assert_eq!(section_from_hash("#1"), Some("brand"));
        assert_eq!(section_from_hash("#8"), Some("start"));
        assert_eq!(section_from_hash("#9"), None);
        assert_eq!(section_from_hash("#0"), None);
        assert_eq!(section_from_hash(""), None);
        assert_eq!(section_from_hash("#nope"), None);
    }

    #[test]
    fn preview_spec_parses_size_and_section() {
        assert_eq!(
            parse_preview("390x844:sell"),
            (Some((390.0, 844.0)), Some("sell"))
        );
        assert_eq!(parse_preview("1280x800"), (Some((1280.0, 800.0)), None));
        assert_eq!(parse_preview("khata"), (None, Some("khata")));
        assert_eq!(parse_preview("10x10:2"), (None, Some("sell")));
    }

    #[test]
    fn owner_switches_ship_closed() {
        assert!(WHATSAPP_NUMBER.is_none());
        assert!(!DOWNLOADS_LIVE);
        assert!(!LAN_PILOT_PASSED);
    }

    #[test]
    fn whatsapp_prefill_is_percent_encoded() {
        assert_eq!(
            url_encode(WHATSAPP_MESSAGE),
            "Kirano%20demo%20%E2%80%94%20shop%20type%2C%20city"
        );
    }

    #[test]
    fn download_url_is_kirano_shop() {
        assert!(DOWNLOAD_URL.contains("kirano.shop"));
        assert!(!DOWNLOAD_URL.contains("kirano.com"));
    }

    #[test]
    fn public_host_is_kirano_shop() {
        assert_eq!(PUBLIC_HOST, "https://kirano.shop");
    }

    #[test]
    fn min_width_matches_app_floor() {
        assert_eq!(MIN_WIDTH, 320.0);
        assert_eq!(Tier::from_size(MIN_WIDTH, 800.0), Tier::Phone);
    }
}

/// Hash segments (`#l=hi`, `#auth=XX`, `#l=hi&auth=XX`). `auth=` is the
/// signed-in bridge from firebase-init.js (Makepad cannot use web-sys).
fn hash_segments(hash: &str) -> impl Iterator<Item = &str> {
    hash.trim_start_matches('#')
        .split('&')
        .map(str::trim)
        .filter(|p| !p.is_empty())
}

/// Initials / label from `#auth=XX` (set by firebase-init.js).
fn auth_label_from_hash(hash: &str) -> Option<String> {
    for part in hash_segments(hash) {
        let Some(raw) = part
            .strip_prefix("auth=")
            .or_else(|| part.strip_prefix("AUTH="))
        else {
            continue;
        };
        let label = percent_decode(raw);
        let label = label.trim().to_string();
        if !label.is_empty() {
            return Some(label);
        }
    }
    None
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h = |c: u8| -> Option<u8> {
                match c {
                    b'0'..=b'9' => Some(c - b'0'),
                    b'a'..=b'f' => Some(c - b'a' + 10),
                    b'A'..=b'F' => Some(c - b'A' + 10),
                    _ => None,
                }
            };
            if let (Some(a), Some(b)) = (h(bytes[i + 1]), h(bytes[i + 2])) {
                out.push((a << 4) | b);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn read_auth_chip_label(cx: &Cx) -> Option<String> {
    let OsType::Web(page) = cx.os_type() else {
        return None;
    };
    auth_label_from_hash(&page.hash)
}

