//! kumkaj.com — the Kumkaj brand house as a fullpage Makepad 2 app
//! (wasm in the browser; the same crate runs native for previews and as an
//! offline presenter). Story and rules: docs/WEBSITES.md.
//!
//! One scrolling page: sticky top bar with chapter dots; sections hero ·
//! trade · books · offline · free · languages · gotigin · footer.
//!
//! Native preview helpers (ignored in the browser):
//! - `SITE_PREVIEW=390x844:trade` opens a 390×844 window scrolled to a
//!   section (id, old chapter number, or nothing for the top).
//! - `SITE_LINKS=local` sends product links to the local wasm servers.
//!
//! In the browser, `#trade` or `#2` in the URL opens that section, and a
//! page served from 127.0.0.1 / localhost links to the local product sites
//! (moklanjo :8011, khaynjo :8012, kirano :8013, tabiyat :8014) instead of
//! the public domains.

pub use makepad_widgets;

use makepad_widgets::*;
use std::collections::{HashMap, HashSet};

mod locale;

#[path = "../../_shared/i18n/site_i18n.rs"]
mod site_i18n;
use site_i18n::{FitSizes, ScriptGroup, SiteLang};

mod auth_face;
use auth_face::AuthFace;

app_main!(App);

include!("ui.rs");

/// Multi-device sentences ("extra counters and tablets join over your own
/// Wi-Fi") stay hidden until the owner's real-hardware LAN pilot passes
/// (docs/PRODUCTION_STATE_FOR_OFFLINE_USAGE.md §3, the `lan-pilot` gate in
/// both product website docs). The owner flips this; agents do not.
const LAN_PILOT_PASSED: bool = false;

/// Same-host legal pages (deploy-firebase.sh stages them next to the wasm).
/// No trailing slash: with `trailingSlash: false` Firebase answers `/terms/`
/// with a 301 to `/terms`.
const PRIVACY_PATH: &str = "/privacy";
const TERMS_PATH: &str = "/terms";
const CANCELLATION_PATH: &str = "/cancellation";
const SHOP_PATH: &str = "/shop";
const ACCOUNT_PATH: &str = "/account";
const PUBLIC_HOST: &str = "https://kumkaj.com";

/// App layout floor: design for ≥320 CSS px (360 is the common Android phone width). Narrower viewports scroll
/// horizontally (web shell CSS); native still lays out at this width.
const MIN_WIDTH: f64 = 320.0;

/// Chapter ids (URL hash) and the names shown in the top bar.
const CHAPTERS: [(&str, &str); 7] = [
    ("hero", "The promise"),
    ("trade", "Built for your trade"),
    ("books", "Your books"),
    ("offline", "Try it offline"),
    ("free", "Price"),
    ("languages", "Languages"),
    ("gotigin", "Who makes it"),
];

/// Page sections in order: (hash id, widget path).
const SECTIONS: [(&str, &[LiveId]); 7] = [
    ("hero", ids!(hero)),
    ("trade", ids!(trade)),
    ("books", ids!(books)),
    ("offline", ids!(offline)),
    ("free", ids!(free)),
    ("languages", ids!(languages)),
    ("gotigin", ids!(gotigin)),
];

const DOTS: [[&[LiveId]; 3]; 7] = [
    [ids!(dots.d0.hit), ids!(dots.d0.idle), ids!(dots.d0.on)],
    [ids!(dots.d1.hit), ids!(dots.d1.idle), ids!(dots.d1.on)],
    [ids!(dots.d2.hit), ids!(dots.d2.idle), ids!(dots.d2.on)],
    [ids!(dots.d3.hit), ids!(dots.d3.idle), ids!(dots.d3.on)],
    [ids!(dots.d4.hit), ids!(dots.d4.idle), ids!(dots.d4.on)],
    [ids!(dots.d5.hit), ids!(dots.d5.idle), ids!(dots.d5.on)],
    [ids!(dots.d6.hit), ids!(dots.d6.idle), ids!(dots.d6.on)],
];

/// The seven dot slots themselves (their width shrinks on a phone).
const DOT_SLOTS: [&[LiveId]; 7] = [
    ids!(dots.d0),
    ids!(dots.d1),
    ids!(dots.d2),
    ids!(dots.d3),
    ids!(dots.d4),
    ids!(dots.d5),
    ids!(dots.d6),
];

/// Rows that sit side by side only when the content column is at least
/// this wide (px), and stack otherwise — width-based, not tier-based: a
/// fixed prop beside a headline needs its own width plus a readable text
/// column whatever the device.
/// The hero buttons and the footer row are not here: `fit_ctas` and
/// `fit_footer` measure their words instead.
const ROWS: [(&[LiveId], f64); 8] = [
    (ids!(hero.hero_row), 848.0),
    // `trade.cards` stays Down (two pairs). Targeting it used to lay the
    // pairs side by side, and the unnamed pair rows never stacked on a phone.
    (ids!(trade.cards.pair_top), 640.0),
    (ids!(trade.cards.pair_bot), 640.0),
    (ids!(books.tiles), 720.0),
    (ids!(offline.toy_head), 420.0),
    // Cloud copy + Planned pill: stack before the pill clips on landscape.
    (ids!(free.prices.cloud_row), 520.0),
    (ids!(gotigin.product_row_1), 640.0),
    (ids!(gotigin.product_row_2), 640.0),
];

/// The hero's two buttons may sit side by side only in a content column at
/// least this wide (and only when both labels fit it, see `fit_ctas`).
const CTAS_SIDE_BY_SIDE_FROM: f64 = 480.0;

/// Footer link chips, in reading order. The fifth is the account control's
/// slot, which holds its link and — shown in the link's stead — the profile
/// photo's place (`paint_account_face`).
const FOOTER_LINKS: [&[LiveId]; 5] = [
    ids!(to_privacy),
    ids!(to_terms),
    ids!(to_cancellation),
    ids!(to_shop),
    ids!(to_account_slot),
];
/// `to_account_face` in ui.rs: the width of the profile photo's place.
const ACCOUNT_PHOTO_PLACE_W: f64 = 44.0;
/// Width the footer's brand block (logo, © line, Gotigin · Kumkaj) needs
/// beside the link chips; narrower, the chips go under it.
const FOOTER_BRAND_MIN: f64 = 320.0;

/// Section 07: the director's address, after the translated job title.
const DIRECTOR_EMAIL: &str = "mearaj@gmail.com";

/// One top-bar layout `fit_top_bar` can choose. The GitHub mark and the
/// language chip are in every one.
#[derive(Clone, Copy, PartialEq, Debug)]
struct BarFit {
    /// Chapter name (tiers that do not stack only).
    chapter: bool,
    /// "n / 7" counter (tiers that do not stack only).
    counter: bool,
    /// Width of each chapter-dot slot; 0 hides the dots.
    dot_w: f64,
    /// Wordmark size; 0 hides the wordmark (the logo stays).
    name_pt: f32,
}

/// How the hero's two buttons sit (`fit_ctas`).
#[derive(Clone, Copy, PartialEq, Debug)]
struct CtaFit {
    side_by_side: bool,
    /// Per button: the full-width face that wraps its label instead.
    trade_wraps: bool,
    offline_wraps: bool,
}

/// Where the footer's link chips go (`fit_footer`).
#[derive(Clone, Copy, PartialEq, Debug)]
struct FooterFit {
    /// On the brand's row (else under it).
    beside: bool,
    /// More than one row of chips.
    wrap: bool,
}

/// Desk (DSL) font size of every label, by widget (`collect_label_sizes`).
type DeskFonts = HashMap<WidgetUid, f32>;
/// Each mirrored view's own `align.x` (`App::mirror_view`).
type MirrorAlign = HashMap<WidgetUid, f64>;
/// Views whose children are in reverse order now (`App::mirror_view`).
type MirrorReversed = HashSet<WidgetUid>;

/// Fixed-width props: (path, desk width, the min width of their row).
/// When the row stacks, the prop goes full width.
const PROPS: [(&[LiveId], f64, f64); 1] = [
    (ids!(hero.status_card), 360.0, 848.0),
];

const MAX_CONTENT: f64 = 1160.0;
const MAX_CONTENT_WIDE: f64 = 1320.0;

/// Section padding targets (every chapter band plus the footer).
const SECTION_WRAPS: [&[LiveId]; 8] = [
    ids!(hero),
    ids!(trade),
    ids!(books),
    ids!(offline),
    ids!(free),
    ids!(languages),
    ids!(gotigin),
    ids!(footer),
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tier {
    Phone,
    Narrow,
    Tablet,
    Desk,
    /// Large monitors and TVs (≥ 1600 × 900): type steps up.
    Wide,
}

impl Tier {
    /// Width picks the tier (the apps' 480 / 720 / 1024 switch points); a
    /// short window (landscape phone, small laptop) steps down so a chapter
    /// still fits one screen.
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
        } else if h < 640.0 {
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

    /// Content never grows wider than this; wider windows get wider margins.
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

    /// Display type shrinks most, body text barely, small print never.
    fn type_scale(self, desk_size: f32) -> f32 {
        let (display, heading, body) = match self {
            Self::Phone => (0.58, 0.8, 0.93),
            Self::Narrow => (0.7, 0.88, 0.97),
            Self::Tablet => (0.84, 0.94, 1.0),
            Self::Desk => (1.0, 1.0, 1.0),
            Self::Wide => (1.18, 1.08, 1.04),
        };
        if desk_size >= 40.0 {
            display
        } else if desk_size >= 22.0 {
            heading
        } else if desk_size >= 15.0 {
            body
        } else {
            1.0
        }
    }

    /// (minimum side padding, vertical padding, chapter spacing)
    fn spacing(self) -> (f64, f64, f64) {
        match self {
            Self::Phone => (20.0, 18.0, 14.0),
            Self::Narrow => (28.0, 24.0, 16.0),
            Self::Tablet => (44.0, 30.0, 20.0),
            Self::Desk => (64.0, 36.0, 22.0),
            Self::Wide => (80.0, 44.0, 26.0),
        }
    }
}

#[derive(Clone, Copy)]
enum Product {
    Moklanjo,
    Khaynjo,
    Kirano,
    Tabiyat,
}

impl Product {
    fn domain(self) -> &'static str {
        match self {
            Self::Moklanjo => "moklanjo.com",
            Self::Khaynjo => "khaynjo.com",
            Self::Kirano => "kirano.shop",
            Self::Tabiyat => "tabiyat.shop",
        }
    }

    /// Ports the local run scripts serve each site on.
    fn local_port(self) -> u16 {
        match self {
            Self::Moklanjo => 8011,
            Self::Khaynjo => 8012,
            Self::Kirano => 8013,
            Self::Tabiyat => 8014,
        }
    }
}

/// Section to scroll to after layout (the Script derive wants plain types).
type PendingSection = Option<&'static str>;

/// How long a deep link (`#7`, `#l=ko&4`) or a language switch keeps its
/// section under the top bar while the page still changes beneath it: the
/// display and script faces and the language pack arrive over the network
/// after the first draws and reflow every section above it. The old hold let
/// go once the target had kept still for three frames (frames in which
/// nothing new had been drawn yet), and the link opened two or three sections
/// short. The visitor's own scroll, touch, click or key ends the hold sooner.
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
    /// Last laid-out (tier, width, height); re-layout only when it changes.
    #[rust]
    laid_out: Option<(Tier, i64, i64)>,
    /// Desk (DSL) font size of every label per page, so tier changes never
    /// compound. Keyed by widget, not tree order: `mirror_view` reverses rows.
    #[rust]
    desk_font: DeskFonts,
    /// Width of the content column (window minus side margins).
    #[rust]
    content_w: f64,
    /// Top-bar layout in use (`fit_top_bar`).
    #[rust]
    bar_fit: Option<BarFit>,
    /// Hero buttons' layout in use (`fit_ctas`).
    #[rust]
    cta_fit: Option<CtaFit>,
    /// Footer chips' layout in use (`fit_footer`).
    #[rust]
    footer_fit: Option<FooterFit>,
    /// Right-to-left mirroring state (`mirror_view`).
    #[rust]
    mirror_align: MirrorAlign,
    #[rust]
    mirror_reversed: MirrorReversed,
    /// Names and addresses on the page (`note_untranslated`).
    #[rust]
    untranslated: Vec<WidgetRef>,
    /// A layout pass changed the page during a draw: redraw on the next
    /// frame (`redraw_fitted`).
    #[rust]
    redraw_next_frame: bool,
    #[rust]
    chapter: usize,
    #[rust]
    internet_cut: bool,
    /// Section held under the top bar (hash / preview / language switch,
    /// `hold_section`) and until when (`Cx::time_now`).
    #[rust]
    pending_section: PendingSection,
    #[rust]
    pending_until: f64,
    /// Language the page shows (`#l=` from lang-nav.js), its packs and which
    /// widget shows which `locale::EN` key.
    #[rust]
    lang: SiteLang,
    /// Who is signed in (`#auth=`, firebase-init.js) and their profile photo
    /// (`#ap=`, auth-nav.js): the footer's account control shows one face of
    /// it — "Account", the initials or the photo (`auth_face`).
    #[rust]
    auth: AuthFace,
    /// The fetch of the profile photo's PNG that is under way.
    #[rust]
    auth_photo_request: Option<LiveId>,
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
        ScriptGroup::Tibetan => Some("resources/fonts/NotoSansTibetan-Regular.ttf"),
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

    /// Footer account control, one face at a time (`auth_face`): the
    /// `to_account` link saying "Account" (signed out) or the visitor's
    /// initials (signed in, no profile photo to draw), or — in the link's
    /// stead, in the same place — the visitor's profile photo
    /// (`to_account_face`). Never two of them, and the photo is never laid
    /// over the link: the one not shown is hidden (`paint_account_face`).
    /// firebase-init.js keeps `#auth=XX` in the hash while someone is signed
    /// in and auth-nav.js hands over the photo (`#ap=`); a click on the
    /// signed-in control opens auth-nav.js's Account / Sign out menu
    /// (`#authmenu`).
    fn paint_account_link(&mut self, cx: &mut Cx) {
        let initials = read_auth_chip_label(cx);
        let photo = match cx.os_type() {
            OsType::Web(page) => auth_face::photo_signal(&page.hash),
            _ => auth_face::PhotoSignal::Unchanged,
        };
        let before = self.auth.face();
        match self.auth.take(initials, photo) {
            auth_face::Next::Fetch(png_url) => {
                let id = LiveId::unique();
                cx.http_request(id, HttpRequest::new(png_url, HttpMethod::GET));
                self.auth_photo_request = Some(id);
            }
            auth_face::Next::Forget => {
                self.auth_photo_request = None;
                self.ui
                    .image(cx, ids!(to_account_photo))
                    .set_texture(cx, None);
            }
            auth_face::Next::Nothing => {}
        }
        forget_photo_segment(cx);
        let changed = self.auth.face() != before;
        // Always: a language change puts the link's own word back.
        self.paint_account_face(cx);
        if changed {
            self.account_face_changed(cx);
        }
    }

    /// Show the account control's one face: the link with its text, or the
    /// photo's place — and hide the other.
    fn paint_account_face(&mut self, cx: &mut Cx) {
        let face = self.auth.face();
        let account = self.tr("account");
        let text = face.text(&account);
        if let Some(text) = text {
            self.ui.button(cx, ids!(to_account)).set_text(cx, text);
        }
        self.ui
            .button(cx, ids!(to_account))
            .set_visible(cx, text.is_some());
        self.ui
            .view(cx, ids!(to_account_face))
            .set_visible(cx, face.photo_place());
        self.ui
            .widget(cx, ids!(to_account_photo))
            .set_visible(cx, face.photo());
    }

    /// The account control changed width: the footer measures again.
    fn account_face_changed(&mut self, cx: &mut Cx) {
        self.fit_frames = FIT_FRAMES;
        let _ = cx.new_next_frame();
        self.ui.redraw(cx);
    }

    /// The profile photo's PNG is here (or could not be fetched): it goes
    /// into the account control's photo place, or the control falls back to
    /// the initials.
    fn handle_auth_photo_response(&mut self, cx: &mut Cx, responses: &NetworkResponsesEvent) {
        let Some(wanted) = self.auth_photo_request else {
            return;
        };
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
            if request_id != wanted {
                continue;
            }
            self.auth_photo_request = None;
            let photo = self.ui.image(cx, ids!(to_account_photo));
            let drawn = body.is_some_and(|png| photo.load_png_from_data(cx, &png).is_ok())
                && photo.has_texture();
            self.auth.photo_fetched(drawn);
            self.paint_account_face(cx);
            self.account_face_changed(cx);
            return;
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
        // `ZH-HANT` is far wider than `EN`: make room for it.
        self.fit_top_bar(cx);
    }

    /// Walk the page with the wanted language and give the labels painted
    /// from code (`code_text`) the script font / RTL alignment. Returns
    /// false while the pack is still loading.
    fn walk_lang(&mut self, cx: &mut Cx, code_text: &[&[LiveId]]) -> bool {
        let lang = self.lang.wanted.clone();
        if lang.is_empty() || !self.lang.has_pack(&lang) {
            return false;
        }
        let font = site_i18n::script_family(cx, &self.ui, site_i18n::script_group(&lang));
        let rtl = site_i18n::is_rtl(&lang);
        let skip = std::collections::HashSet::new();
        let ui = self.ui.clone();
        self.lang
            .apply(cx, &ui, &lang, &locale::key_for, &locale::en, font.as_ref(), &skip);
        for path in code_text {
            let w = self.ui.widget(cx, path);
            self.lang.style_widget(&w, font.as_ref(), rtl);
        }
        true
    }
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

/// Labels the page paints from code (their words come from `App::tr_en`);
/// they take the script font / RTL alignment of the shown language too.
const CODE_TEXT: &[&[LiveId]] = &[
    ids!(chapter_name),
    ids!(offline.toggle),
    ids!(offline.net_state),
    ids!(offline.verdict),
    ids!(gotigin.director),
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
        let chapter = self.chapter;
        self.paint_chrome(cx, chapter);
        self.paint_toy(cx);
        self.paint_company(cx);
        self.paint_lang_chip(cx);
        self.paint_account_link(cx);
        self.mirror_page(cx);
        self.fit_frames = FIT_FRAMES;
        let _ = cx.new_next_frame();
        self.ui.redraw(cx);
    }

    /// Redraw after a layout pass changed the page. A redraw asked for while
    /// the page draws (`Event::Draw`, where the fit passes measure) is dropped
    /// by Makepad (`Cx::redraw_list` returns early in a draw event): the
    /// change then stayed off screen until something else redrew — the hero
    /// button was clipped in some runs and fine after a scroll. So redraw on
    /// the next frame as well.
    fn redraw_fitted(&mut self, cx: &mut Cx) {
        self.ui.redraw(cx);
        self.redraw_next_frame = true;
        let _ = cx.new_next_frame();
    }

    /// Section 07's director line: the job title in the language in use, then
    /// the address (no pack carries it).
    fn paint_company(&mut self, cx: &mut Cx) {
        let line = format!("{} · {DIRECTOR_EMAIL}", self.tr("director"));
        self.ui
            .widget(cx, ids!(gotigin.director))
            .set_text(cx, &line);
    }

    /// Mirror the page for a right-to-left language, as `dir="rtl"` does on
    /// the web (only the page: the top bar keeps its place). The product
    /// cards' "—" markers, the status rows' dots, the hero and footer buttons
    /// stayed at the left while the text beside them was right-aligned.
    /// Back in a left-to-right language everything is put back.
    fn mirror_page(&mut self, cx: &mut Cx) {
        let rtl = site_i18n::is_rtl(self.lang.code());
        if !rtl && self.mirror_align.is_empty() {
            return; // never mirrored
        }
        let links = self.ui.widget(cx, ids!(footer.footer_links)).widget_uid();
        let mut views = Vec::new();
        collect_views(&self.ui.widget(cx, ids!(page)), &mut views);
        for view in &views {
            // The footer chips wrap by rows: `order_footer_links` orders them.
            let reorder = view.widget_uid() != links;
            self.mirror_view(view, rtl, reorder);
        }
        // Names and addresses (no translation, so the language walker leaves
        // them alone) align with the translated copy around them.
        for w in self.untranslated.clone() {
            let uid = w.widget_uid();
            if let Some(mut md) = w.borrow_mut::<Markdown>() {
                let own_x = *self.mirror_align.entry(uid).or_insert(md.paragraph_align_x);
                md.paragraph_align_x = if rtl { 1.0 - own_x } else { own_x };
            }
        }
        self.redraw_fitted(cx);
    }

    /// One view of `mirror_page`: its horizontal alignment flips, and (with
    /// `reorder`) a one-line row (`Flow::Right` without wrap) lays its parts
    /// out from the right. A wrapping row only aligns right; a column
    /// (`Flow::Down`, a row stacked on a narrow screen) keeps its order — so
    /// call this again after a view's flow changes.
    fn mirror_view(&mut self, w: &WidgetRef, rtl: bool, reorder: bool) {
        let uid = w.widget_uid();
        let Some(mut view) = w.borrow_mut::<View>() else {
            return;
        };
        if !rtl && !self.mirror_align.contains_key(&uid) {
            return;
        }
        let own_x = *self.mirror_align.entry(uid).or_insert(view.layout.align.x);
        view.layout.align.x = if rtl { 1.0 - own_x } else { own_x };
        if !reorder {
            return;
        }
        let reverse = rtl && matches!(view.layout.flow, Flow::Right { wrap: false, .. });
        if reverse != self.mirror_reversed.contains(&uid) {
            view.children.reverse();
            if reverse {
                self.mirror_reversed.insert(uid);
            } else {
                self.mirror_reversed.remove(&uid);
            }
        }
    }

    /// Page copy the language walker leaves alone (names, addresses: text
    /// with no `EN` key, and not painted from code), noted while the page is
    /// still English, for `mirror_page`.
    fn note_untranslated(&mut self, cx: &mut Cx) {
        let code: HashSet<WidgetUid> = CODE_TEXT
            .iter()
            .map(|path| self.ui.widget(cx, path).widget_uid())
            .collect();
        let mut found = Vec::new();
        site_i18n::walk(&self.ui.widget(cx, ids!(page)), &mut |w| {
            if w.borrow::<Markdown>().is_some()
                && !code.contains(&w.widget_uid())
                && locale::key_for(&w.text()).is_none()
            {
                found.push(w.clone());
            }
        });
        self.untranslated = found;
    }

    /// Order the footer chips for the language in use: as written, or from
    /// the right in a right-to-left language — on a wrapped phone footer row
    /// by row, as drawn (Makepad wraps from the left; reversing the chips of
    /// one row keeps that row's width, so the rows stay the same).
    fn order_footer_links(&mut self, cx: &mut Cx) {
        let rtl = site_i18n::is_rtl(self.lang.code());
        let wrap = self.footer_fit.is_some_and(|fit| fit.wrap);
        // (row, place in that row) of each chip in reading order.
        let mut slots: Vec<(i64, i64, LiveId)> = Vec::with_capacity(FOOTER_LINKS.len());
        for (i, path) in FOOTER_LINKS.iter().enumerate() {
            let Some(&id) = path.last() else { continue };
            let row = if wrap {
                self.ui.widget(cx, path).area().rect(cx).pos.y.round() as i64
            } else {
                0
            };
            let place = if rtl { -(i as i64) } else { i as i64 };
            slots.push((row, place, id));
        }
        slots.sort();
        let want: Vec<LiveId> = slots.iter().map(|&(_, _, id)| id).collect();
        let links = self.ui.widget(cx, ids!(footer.footer_links));
        let Some(mut view) = links.borrow_mut::<View>() else {
            return;
        };
        let now: Vec<LiveId> = view.children.iter().map(|(id, _)| *id).collect();
        if now == want || now.len() != want.len() {
            return;
        }
        view.children
            .sort_by_key(|(id, _)| want.iter().position(|w| w == id).unwrap_or(usize::MAX));
        drop(view);
        self.redraw_fitted(cx);
    }

    /// Choose the roomiest top-bar layout whose parts fit the window in the
    /// language in use: the chapter name and counter go first, then the dots
    /// narrow and the wordmark steps down, then the dots go, then the
    /// wordmark. The GitHub mark and the language chip always stay — the chip
    /// is the only way to change language on this page, and it was pushed off
    /// phones up to 390 px wide (`ZH-HANT` even wider), and off a tablet by a
    /// long Tamil chapter name. Widths are measured in the font each part
    /// draws with; runs on draws (script faces arrive late), on chapter and
    /// language changes, and redraws only when the choice changes.
    fn fit_top_bar(&mut self, cx: &mut Cx) {
        let size = self.ui.window(cx, ids!(main_window)).get_inner_size(cx);
        if size.x < 1.0 || size.y < 1.0 {
            return;
        }
        let layout_w = size.x.max(MIN_WIDTH);
        let tier = Tier::from_size(layout_w, size.y);
        let (pad, gap) = match self.ui.view(cx, ids!(top_bar)).borrow() {
            Some(bar) => (
                bar.layout.padding.left + bar.layout.padding.right,
                bar.layout.spacing,
            ),
            None => return,
        };
        let ui = self.ui.clone();
        // (width of the text as it draws now, its font size); the labels'
        // 6 px side padding (ui.rs) is added below.
        let label_w = |cx: &mut Cx, path: &[LiveId]| -> (f64, f32) {
            let text = ui.widget(cx, path).text();
            match ui.label(cx, path).borrow() {
                Some(l) => (
                    site_i18n::text_width(cx, &l.draw_text, &text),
                    l.draw_text.text_style.font_size,
                ),
                None => (0.0, 1.0),
            }
        };
        const LABEL_PAD: f64 = 12.0;
        let (name_w, name_pt) = label_w(cx, ids!(brand_name));
        let (chapter_w, _) = label_w(cx, ids!(chapter_name));
        let (counter_w, _) = label_w(cx, ids!(counter));
        let lang_w = {
            let text = ui.widget(cx, ids!(go_lang)).text();
            match ui.button(cx, ids!(go_lang)).borrow() {
                // LangChip: 12 px padding each side (its border is inside).
                Some(b) => site_i18n::text_width(cx, &b.draw_text, &text) + 24.0,
                None => 0.0,
            }
        };
        let need = |fit: BarFit| -> f64 {
            // Logo (36) and wordmark with their 10 px gap; then the Fill spacer.
            let name = if fit.name_pt > 0.0 {
                10.0 + LABEL_PAD + name_w * f64::from(fit.name_pt / name_pt.max(1.0))
            } else {
                0.0
            };
            let mut parts = vec![36.0 + name, 0.0];
            if fit.chapter {
                parts.push(chapter_w + LABEL_PAD);
            }
            if fit.dot_w > 0.0 {
                parts.push(fit.dot_w * DOT_SLOTS.len() as f64);
            }
            if fit.counter {
                parts.push(counter_w + LABEL_PAD);
            }
            parts.push(44.0); // GitHub mark
            parts.push(lang_w);
            pad + parts.iter().sum::<f64>() + gap * (parts.len() as f64 - 1.0) + 2.0
        };
        let dots = if tier == Tier::Phone { 13.0 } else { 20.0 };
        let bar = |chapter, counter, dot_w, name_pt| BarFit {
            chapter,
            counter,
            dot_w,
            name_pt,
        };
        let mut fits = Vec::with_capacity(7);
        if !tier.stacked() {
            fits.push(bar(true, true, dots, 21.0));
            fits.push(bar(false, true, dots, 21.0));
        }
        fits.push(bar(false, false, dots, 21.0));
        fits.push(bar(false, false, 12.0, 16.0));
        // Keeps the dots on a 360 px phone (the most common Android width).
        fits.push(bar(false, false, 10.0, 16.0));
        fits.push(bar(false, false, 0.0, 21.0));
        fits.push(bar(false, false, 0.0, 16.0));
        let fit = fits
            .into_iter()
            .find(|fit| need(*fit) <= layout_w)
            .unwrap_or(bar(false, false, 0.0, 0.0));
        if self.bar_fit == Some(fit) {
            return;
        }
        self.bar_fit = Some(fit);
        self.ui.widget(cx, ids!(chapter_name)).set_visible(cx, fit.chapter);
        self.ui.widget(cx, ids!(counter)).set_visible(cx, fit.counter);
        self.ui.widget(cx, ids!(dots)).set_visible(cx, fit.dot_w > 0.0);
        if fit.dot_w > 0.0 {
            for path in DOT_SLOTS {
                if let Some(mut dot) = self.ui.view(cx, path).borrow_mut() {
                    dot.walk.width = Size::Fixed(fit.dot_w);
                }
            }
            // The active pill (16 px) would touch its neighbours' dots in
            // 10 px slots.
            let pill_w = if fit.dot_w >= 12.0 { 16.0 } else { fit.dot_w + 1.0 };
            for [_, _, on] in DOTS {
                if let Some(mut pill) = self.ui.view(cx, on).borrow_mut() {
                    pill.walk.width = Size::Fixed(pill_w);
                }
            }
        }
        self.ui.widget(cx, ids!(brand_name)).set_visible(cx, fit.name_pt > 0.0);
        if fit.name_pt > 0.0
            && let Some(mut name) = self.ui.label(cx, ids!(brand_name)).borrow_mut()
        {
            name.draw_text.text_style.font_size = fit.name_pt;
        }
        self.redraw_fitted(cx);
    }

    /// Lay out the hero's two buttons for the words of the language in use:
    /// side by side when both fit the column, else one under the other; and a
    /// label wider than the column takes the full-width face that wraps it
    /// onto more lines. Tamil and Armenian ran past the column at 1280 px;
    /// Azerbaijani, Guarani and Sinhala past a 390 px screen, where shrinking
    /// the font stopped at its floor and its result hung on which frame had
    /// measured. Widths are measured in the font each label draws with (no
    /// font changes, so no frame-to-frame drift); runs on draws so late
    /// script faces count, and redraws only when the choice changes.
    fn fit_ctas(&mut self, cx: &mut Cx) {
        let row = self.ui.widget(cx, ids!(hero.hero_ctas));
        let row_w = row.area().rect(cx).size.x;
        if row_w < 1.0 {
            return;
        }
        let ui = self.ui.clone();
        let face_w = |cx: &mut Cx, path: &[LiveId], chrome: f64| -> f64 {
            let text = ui.widget(cx, path).text();
            match ui.button(cx, path).borrow() {
                Some(b) => site_i18n::text_width(cx, &b.draw_text, &text) + chrome,
                None => 0.0,
            }
        };
        // Label plus side padding and label margins: PrimaryBtn 22 + 22 +
        // 2 + 2, GhostBtn 20 + 20 + 2 + 2 (its 1.5 px border is inside).
        let trade_w = face_w(cx, ids!(hero.to_trade), 48.0);
        let offline_w = face_w(cx, ids!(hero.to_offline), 44.0);
        let spacing = row
            .borrow::<View>()
            .map_or(12.0, |view| view.layout.spacing);
        let fit = CtaFit {
            side_by_side: self.content_w >= CTAS_SIDE_BY_SIDE_FROM
                && trade_w + spacing + offline_w <= row_w,
            trade_wraps: trade_w > row_w,
            offline_wraps: offline_w > row_w,
        };
        if self.cta_fit == Some(fit) {
            return;
        }
        self.cta_fit = Some(fit);
        if let Some(mut view) = row.borrow_mut::<View>() {
            view.layout.flow = if fit.side_by_side {
                Flow::right()
            } else {
                Flow::Down
            };
        }
        for (path, show) in [
            (ids!(hero.to_trade), !fit.trade_wraps),
            (ids!(hero.to_trade_wrap), fit.trade_wraps),
            (ids!(hero.to_offline), !fit.offline_wraps),
            (ids!(hero.to_offline_wrap), fit.offline_wraps),
        ] {
            self.ui.widget(cx, path).set_visible(cx, show);
        }
        let rtl = site_i18n::is_rtl(self.lang.code());
        self.mirror_view(&row, rtl, true);
        self.redraw_fitted(cx);
    }

    /// Put the footer's link chips beside the brand when they fit there, else
    /// under it across the full width, on more rows when one is not enough.
    /// At phone width "Cloud shop" and "Account" were off the screen (the
    /// page's only links to them) and, in German, Tamil or Malayalam, even
    /// "Cancellation". Measured like `fit_ctas`.
    fn fit_footer(&mut self, cx: &mut Cx) {
        let row = self.ui.widget(cx, ids!(footer.footer_row));
        let row_w = row.area().rect(cx).size.x;
        if row_w < 1.0 {
            return;
        }
        let ui = self.ui.clone();
        let links = ui.widget(cx, ids!(footer.footer_links));
        let spacing = links
            .borrow::<View>()
            .map_or(10.0, |view| view.layout.spacing);
        let mut links_w = -spacing;
        for path in FOOTER_LINKS {
            // The fifth chip is the account control's slot: as wide as the
            // face it shows — the profile photo's place, or the link.
            let slot = path.last() == ids!(to_account_slot).last();
            if slot && self.auth.face().photo_place() {
                links_w += ACCOUNT_PHOTO_PLACE_W + spacing;
                continue;
            }
            let path = if slot { ids!(to_account) } else { path };
            let text = ui.widget(cx, path).text();
            if let Some(b) = ui.button(cx, path).borrow() {
                // GhostBtn: label plus 20 + 20 padding and 2 + 2 margins.
                links_w += site_i18n::text_width(cx, &b.draw_text, &text) + 44.0 + spacing;
            }
        }
        let row_spacing = row.borrow::<View>().map_or(14.0, |view| view.layout.spacing);
        let beside = links_w + row_spacing + FOOTER_BRAND_MIN <= row_w;
        let fit = FooterFit {
            beside,
            wrap: !beside && links_w > row_w,
        };
        if self.footer_fit == Some(fit) {
            // Settled: the chips stand in the rows this draw made.
            self.order_footer_links(cx);
            return;
        }
        self.footer_fit = Some(fit);
        if let Some(mut view) = row.borrow_mut::<View>() {
            view.layout.flow = if fit.beside {
                Flow::right()
            } else {
                Flow::Down
            };
        }
        if let Some(mut view) = links.borrow_mut::<View>() {
            view.walk.width = if fit.beside { Size::fit() } else { Size::fill() };
            view.layout.flow = if fit.wrap {
                Flow::right_wrap()
            } else {
                Flow::right()
            };
        }
        let rtl = site_i18n::is_rtl(self.lang.code());
        self.mirror_view(&row, rtl, true);
        self.mirror_view(&links, rtl, false);
        self.redraw_fitted(cx);
    }
}

/// Frames `fit_copy` keeps measuring after the language or the window changes
/// (script faces load a few frames after the switch).
const FIT_FRAMES: u16 = 120;

impl App {
    /// Shrink translated copy that is wider than its place in the language in
    /// use (`site_i18n` § fitting): every headline by its widest word (German
    /// and Finnish compounds broke inside the word at 320 px). The hero
    /// buttons are laid out by `fit_ctas` instead. Measures on the frames
    /// after the language or the window changes: widths are known after a
    /// draw, and script faces arrive a few frames late.
    fn fit_copy(&mut self, cx: &mut Cx) {
        if self.fit_frames == 0 {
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
        let changed = site_i18n::fit_headlines(cx, &page, fit, &mut sizes);
        self.fit_sizes = sizes;
        if changed {
            self.redraw_fitted(cx);
        }
        if self.fit_frames > 0 {
            let _ = cx.new_next_frame();
        }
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
        let top = self.ui.widget(cx, ids!(hero)).area().rect(cx);
        Some((target.pos.y - top.pos.y).max(0.0))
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
    /// drawing is dropped (`redraw_fitted`).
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
        for (i, [_, idle, on]) in DOTS.iter().enumerate() {
            self.ui.view(cx, idle).set_visible(cx, i != chapter);
            self.ui.view(cx, on).set_visible(cx, i == chapter);
        }
        // A long chapter name may no longer fit beside the dots.
        self.fit_top_bar(cx);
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

    /// Which content section owns the viewport (just under the top bar).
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
        let active = self.active_chapter(cx);
        if active != self.chapter {
            self.paint_chrome(cx, active);
        }
    }

    fn paint_toy(&mut self, cx: &mut Cx) {
        let cut = self.internet_cut;
        let toggle = self.tr_en(if cut {
            "Bring the internet back"
        } else {
            "Cut the internet"
        });
        self.ui.button(cx, ids!(offline.toggle)).set_text(cx, &toggle);
        let state = self.ui.widget(cx, ids!(offline.net_state));
        state.set_text(
            cx,
            &self.tr_en(if cut { "Internet: off" } else { "Internet: on" }),
        );
        let color = Vec4f::from_u32(if cut { 0xF2846FFF } else { 0x6CCB94FF });
        if let Some(mut md) = state.borrow_mut::<Markdown>() {
            md.font_color = color;
            md.draw_text.color = color;
        } else if let Some(mut label) = state.borrow_mut::<Label>() {
            label.draw_text.color = color;
        }
        let verdict = self.tr_en(if cut {
            "Internet off — and nothing on the counter changed."
        } else {
            "The internet is on — and the counter isn't using it."
        });
        self.ui
            .widget(cx, ids!(offline.verdict))
            .set_text(cx, &verdict);
        self.ui.redraw(cx);
    }

    /// Claims gated on owner steps (docs/WEBSITES.md §1 rule 3).
    fn apply_gates(&mut self, cx: &mut Cx) {
        self.ui
            .widget(cx, ids!(books.books_lan))
            .set_visible(cx, LAN_PILOT_PASSED);
    }

    fn product_url(&self, cx: &Cx, product: Product) -> String {
        if let OsType::Web(page) = cx.os_type() {
            if page.hostname == "127.0.0.1" || page.hostname == "localhost" {
                return format!(
                    "{}//{}:{}/",
                    page.protocol,
                    page.hostname,
                    product.local_port()
                );
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if std::env::var("SITE_LINKS").as_deref() == Ok("local") {
            return format!("http://127.0.0.1:{}/", product.local_port());
        }
        format!("https://{}/", product.domain())
    }

    fn open_product(&mut self, cx: &mut Cx, product: Product) {
        let url = self.product_url(cx, product);
        open_link(cx, &url);
    }

    fn site_url(&self, cx: &Cx, path: &str) -> String {
        if matches!(cx.os_type(), OsType::Web(_)) {
            path.to_string()
        } else {
            format!("{PUBLIC_HOST}{path}")
        }
    }

    fn section_from_page(&self, cx: &Cx) -> Option<&'static str> {
        let OsType::Web(page) = cx.os_type() else {
            return None;
        };
        section_from_hash(&page.hash)
    }

    /// Re-lay the page for this window: tier type sizes, stacking, margins.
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
        let _ = cx.new_next_frame();

        let (min_side, pad_v, spacing) = tier.spacing();
        let side = min_side.max((layout_w - tier.max_content()) / 2.0);
        let content_w = layout_w - 2.0 * side;
        self.content_w = content_w;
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
        for path in SECTION_WRAPS {
            let band = self.ui.view(cx, path);
            if let Some(mut view) = band.borrow_mut() {
                let footer = path == ids!(footer);
                view.layout.padding = Inset {
                    left: side,
                    right: side,
                    top: if footer { pad_v * 0.8 } else { pad_v },
                    bottom: if footer { pad_v * 1.1 } else { pad_v * 1.2 },
                };
                if !footer {
                    view.layout.spacing = spacing;
                }
            }
        }
        let bar = self.ui.view(cx, ids!(top_bar));
        if let Some(mut view) = bar.borrow_mut() {
            let edge = if tier.stacked() {
                16.0
            } else {
                side.min(40.0).max(20.0)
            };
            view.layout.padding.left = edge;
            view.layout.padding.right = edge - 4.0;
            // Tighter gaps on a phone; fit_top_bar picks which parts show.
            view.layout.spacing = if tier == Tier::Phone { 6.0 } else { 14.0 };
        }
        self.fit_top_bar(cx);
        if tier_changed {
            let page = self.ui.widget(cx, ids!(page));
            if self.desk_font.is_empty() {
                collect_label_sizes(&page, &mut self.desk_font);
            }
            scale_labels(&page, tier, &self.desk_font);
        }
        // Rows may have stacked or unstacked: lay them out from the right
        // again in a right-to-left language.
        self.mirror_page(cx);
        self.redraw_fitted(cx);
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

/// Every label/Markdown DSL (desk) font size under `widget`, by widget.
fn collect_label_sizes(widget: &WidgetRef, out: &mut DeskFonts) {
    widget.children(&mut |_, child| {
        let uid = child.widget_uid();
        if let Some(label) = child.borrow::<Label>() {
            out.entry(uid).or_insert(label.draw_text.text_style.font_size);
        } else if let Some(md) = child.borrow::<Markdown>() {
            out.entry(uid).or_insert(md.draw_text.text_style.font_size);
        }
        collect_label_sizes(&child, out);
    });
}

/// Size every label/Markdown under `widget` for the tier from its desk size.
fn scale_labels(widget: &WidgetRef, tier: Tier, desk: &DeskFonts) {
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

/// Every View under `widget` (depth first), for `App::mirror_page`.
fn collect_views(widget: &WidgetRef, out: &mut Vec<WidgetRef>) {
    widget.children(&mut |_, child| {
        if child.borrow::<View>().is_some() {
            out.push(child.clone());
        }
        collect_views(&child, out);
    });
}

/// `#trade`, `#2` (1-based chapter number) → section id.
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

/// `390x844:trade` → (Some((390, 844)), Some("trade")); either half may be omitted.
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

/// Open a link the platform's way: the browser tab in wasm, the system
/// browser on desktop (Makepad's `open_url` is not implemented on Linux).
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
        self.paint_toy(cx);
        self.paint_chrome(cx, 0);
        self.page(cx).set_key_focus(cx);
        self.hold_section(self.section_from_page(cx));
        #[cfg(not(target_arch = "wasm32"))]
        self.apply_native_preview(cx);
        // While the page is still English (before any pack): what has no key.
        self.note_untranslated(cx);
        // `#l=<code>` from lang-nav.js (or SITE_LANG natively): fetch that pack.
        self.sync_lang(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(open_nav_github)).clicked(actions) {
            open_link(cx, "https://github.com/gotigin/kumkaj");
        }
        if self.ui.button(cx, ids!(go_lang)).clicked(actions) {
            open_lang_picker(cx);
        }
        for (i, [hit, _, _]) in DOTS.iter().enumerate() {
            if self.ui.button(cx, hit).clicked(actions) {
                self.go_to(cx, i);
            }
        }
        if self.ui.button(cx, ids!(hero.to_trade)).clicked(actions)
            || self.ui.button(cx, ids!(hero.to_trade_wrap)).clicked(actions)
        {
            self.go_to(cx, 1);
        }
        if self.ui.button(cx, ids!(hero.to_offline)).clicked(actions)
            || self.ui.button(cx, ids!(hero.to_offline_wrap)).clicked(actions)
        {
            self.go_to(cx, 3);
        }
        if self.ui.button(cx, ids!(offline.toggle)).clicked(actions) {
            self.internet_cut = !self.internet_cut;
            self.paint_toy(cx);
        }
        let moklanjo = self.ui.button(cx, ids!(trade.to_moklanjo)).clicked(actions)
            || self.ui.button(cx, ids!(gotigin.close_moklanjo)).clicked(actions);
        if moklanjo {
            self.open_product(cx, Product::Moklanjo);
        }
        let khaynjo = self.ui.button(cx, ids!(trade.to_khaynjo)).clicked(actions)
            || self.ui.button(cx, ids!(gotigin.close_khaynjo)).clicked(actions);
        if khaynjo {
            self.open_product(cx, Product::Khaynjo);
        }
        let kirano = self.ui.button(cx, ids!(trade.to_kirano)).clicked(actions)
            || self.ui.button(cx, ids!(gotigin.close_kirano)).clicked(actions);
        if kirano {
            self.open_product(cx, Product::Kirano);
        }
        let tabiyat = self.ui.button(cx, ids!(trade.to_tabiyat)).clicked(actions)
            || self.ui.button(cx, ids!(gotigin.close_tabiyat)).clicked(actions);
        if tabiyat {
            self.open_product(cx, Product::Tabiyat);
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
        // Either face of the account control (the link, or the profile photo).
        if self.ui.button(cx, ids!(to_account)).clicked(actions)
            || self.ui.button(cx, ids!(open_account_face)).clicked(actions)
        {
            if self.auth.signed_in() {
                open_auth_menu(cx);
            } else {
                let url = self.site_url(cx, ACCOUNT_PATH);
                open_link(cx, &url);
            }
        }
        if self.ui.button(cx, ids!(foot_gotigin)).clicked(actions) {
            open_link(cx, "https://gotigin.com/");
        }
        if self.ui.button(cx, ids!(foot_kumkaj)).clicked(actions) {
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
            self.handle_auth_photo_response(cx, responses);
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
                if matches!(event, Event::NextFrame(_)) && self.redraw_next_frame {
                    self.redraw_next_frame = false;
                    self.ui.redraw(cx);
                }
                if self.laid_out.is_none() {
                    self.apply_responsive(cx);
                }
                // After every draw (widths are known then, and script faces
                // arrive late); each redraws only when its choice changes.
                if matches!(event, Event::Draw(_)) {
                    self.fit_top_bar(cx);
                    self.fit_ctas(cx);
                    self.fit_footer(cx);
                }
                self.fit_copy(cx);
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
        assert_eq!(section_from_hash("#trade"), Some("trade"));
        assert_eq!(section_from_hash("#1"), Some("hero"));
        assert_eq!(section_from_hash("#7"), Some("gotigin"));
        assert_eq!(section_from_hash("#8"), None);
        assert_eq!(section_from_hash("#0"), None);
        assert_eq!(section_from_hash(""), None);
        assert_eq!(section_from_hash("#nope"), None);
    }

    #[test]
    fn preview_spec_parses_size_and_section() {
        assert_eq!(
            parse_preview("390x844:trade"),
            (Some((390.0, 844.0)), Some("trade"))
        );
        assert_eq!(parse_preview("1280x800"), (Some((1280.0, 800.0)), None));
        assert_eq!(parse_preview("free"), (None, Some("free")));
        assert_eq!(parse_preview("10x10:2"), (None, Some("trade")));
    }

    #[test]
    fn short_windows_step_down_a_tier() {
        assert_eq!(Tier::from_size(1280.0, 800.0), Tier::Desk);
        assert_eq!(Tier::from_size(1280.0, 600.0), Tier::Tablet);
        assert_eq!(Tier::from_size(844.0, 390.0), Tier::Phone);
        assert_eq!(Tier::from_size(390.0, 844.0), Tier::Phone);
        assert_eq!(Tier::from_size(600.0, 900.0), Tier::Narrow);
    }

    #[test]
    fn display_type_shrinks_more_than_body_on_phones() {
        let display = Tier::Phone.type_scale(54.0);
        let body = Tier::Phone.type_scale(15.5);
        assert!(display < body);
        assert_eq!(Tier::Phone.type_scale(13.0), 1.0);
        assert_eq!(Tier::Desk.type_scale(54.0), 1.0);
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

/// Take the `ap=` segment (the profile photo's PNG, `auth_face`) out of the
/// address once it is read: it is not kept, shared or reloaded.
fn forget_photo_segment(cx: &mut Cx) {
    let OsType::Web(page) = cx.os_type() else {
        return;
    };
    let Some(hash) = auth_face::hash_without_photo(&page.hash) else {
        return;
    };
    let address = format!("{}{}{}", page.pathname, page.search, hash);
    cx.browser_update_url(&address, true);
}

