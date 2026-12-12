//! moklanjo.com — Moklanjo's site as a fullpage Makepad 2 app (wasm in the
//! browser; the same crate runs native for previews and as an offline
//! presenter in a courier office). Story: apps/moklanjo/docs/MOKLANJO_WEBSITE.md.
//! Copied from sites/kumkaj, then diverged (copy-then-diverge; no shared
//! site engine).
//!
//! One scrolling page (was a nine-slide deck): sticky top bar with the
//! tracking-bead rail; chapters walk-in through start, then a footer.
//!
//! Native preview helpers (ignored in the browser):
//! - `SITE_PREVIEW=390x844:weigh` opens a 390×844 window scrolled to a
//!   section (chapter id, 1-based number, or nothing for the top).
//! - `SITE_LINKS=local` sends the kumkaj.com link to the local wasm server.
//!
//! In the browser, `#weigh` (or `#2`) scrolls to that section; a page served
//! from 127.0.0.1 / localhost links back to the local kumkaj.com (:8010).

pub use makepad_widgets;

use makepad_widgets::*;
use std::collections::{HashMap, HashSet};

mod weight;
use weight::{Parcel, DOMESTIC_DIVISOR, INTERNATIONAL_DIVISOR};

mod locale;

#[path = "../../_shared/i18n/site_i18n.rs"]
mod site_i18n;
use site_i18n::{FitSizes, ScriptGroup, SiteLang};

app_main!(App);

include!("ui.rs");

// ---- Owner switches (docs/WEBSITES.md §7 launch gates, §8 owner inputs) --

/// "A second counter and a rider phone stay joined over the office Wi‑Fi"
/// waits for the owner's real-hardware LAN pilot
/// (docs/PRODUCTION_STATE_FOR_OFFLINE_USAGE.md §3; `offline-lan` claim).
const LAN_PILOT_PASSED: bool = false;

/// Download links go live only after the installers pass a clean-machine
/// install. Until then the button says so instead of linking.
const DOWNLOADS_LIVE: bool = false;
/// Where "Download free" goes once `DOWNLOADS_LIVE` is true.
const DOWNLOAD_URL: &str = "https://moklanjo.com/download";

/// TODO(owner): Moklanjo's WhatsApp Business number — digits only, with the
/// country code (no "+", no spaces). Agents must not invent one. Until it
/// is set, the button says the demo line is coming and shows the message.
const WHATSAPP_NUMBER: Option<&str> = None;
const WHATSAPP_MESSAGE: &str = "Moklanjo demo — city, parcels a day";

/// Same-host legal pages (deploy-firebase.sh stages them next to the wasm).
/// Slashless, as the sitemap and canonicals: Hosting has `trailingSlash:
/// false`, so `/terms/` answered with a 301 to `/terms`.
const PRIVACY_PATH: &str = "/privacy";
const TERMS_PATH: &str = "/terms";
const CANCELLATION_PATH: &str = "/cancellation";
const SHOP_PATH: &str = "/shop";
const ACCOUNT_PATH: &str = "/account";
const PUBLIC_HOST: &str = "https://moklanjo.com";

// ---- Chapters ---------------------------------------------------------

/// Chapter ids (URL hash), widget path, and the rail bead name.
/// Top-rail bead captions (equal Fill columns — no per-bead fixed width).
const BEAD_LABELS: [&str; 9] = [
    "Walk-in",
    "Weigh",
    "Price",
    "Label",
    "Hand over",
    "Track",
    "COD",
    "Offline",
    "Start",
];
/// Tighter captions when the content column is narrow but labels stay visible.
const BEAD_LABELS_SHORT: [&str; 9] = [
    "Walk-in",
    "Weigh",
    "Price",
    "Label",
    "Hand",
    "Track",
    "COD",
    "Offln",
    "Start",
];

const CHAPTERS: [(&str, &str); 9] = [
    ("walkin", "Walk-in"),
    ("weigh", "Weigh it right"),
    ("price", "Price it"),
    ("labels", "Label it"),
    ("roads", "Hand over"),
    ("track", "Track and prove"),
    ("cod", "Money comes home"),
    ("offline", "Internet down"),
    ("start", "Start"),
];

const SECTIONS: [(&str, &[LiveId]); 9] = [
    ("walkin", ids!(walkin)),
    ("weigh", ids!(weigh)),
    ("price", ids!(price)),
    ("labels", ids!(labels)),
    ("roads", ids!(roads)),
    ("track", ids!(track)),
    ("cod", ids!(cod)),
    ("offline", ids!(offline)),
    ("start", ids!(start)),
];

/// Rail beads: [hit, ahead, passed, here, ring, parcel_chip, whole bead, name].
const BEADS: [[&[LiveId]; 8]; 9] = [
    [
        ids!(beads.b0.hit),
        ids!(beads.b0.col.dot_row.ahead),
        ids!(beads.b0.col.dot_row.passed),
        ids!(beads.b0.col.dot_row.here),
        ids!(beads.b0.col.dot_row.ring),
        ids!(beads.b0.col.dot_row.parcel_chip),
        ids!(beads.b0),
        ids!(beads.b0.col.name),
    ],
    [
        ids!(beads.b1.hit),
        ids!(beads.b1.col.dot_row.ahead),
        ids!(beads.b1.col.dot_row.passed),
        ids!(beads.b1.col.dot_row.here),
        ids!(beads.b1.col.dot_row.ring),
        ids!(beads.b1.col.dot_row.parcel_chip),
        ids!(beads.b1),
        ids!(beads.b1.col.name),
    ],
    [
        ids!(beads.b2.hit),
        ids!(beads.b2.col.dot_row.ahead),
        ids!(beads.b2.col.dot_row.passed),
        ids!(beads.b2.col.dot_row.here),
        ids!(beads.b2.col.dot_row.ring),
        ids!(beads.b2.col.dot_row.parcel_chip),
        ids!(beads.b2),
        ids!(beads.b2.col.name),
    ],
    [
        ids!(beads.b3.hit),
        ids!(beads.b3.col.dot_row.ahead),
        ids!(beads.b3.col.dot_row.passed),
        ids!(beads.b3.col.dot_row.here),
        ids!(beads.b3.col.dot_row.ring),
        ids!(beads.b3.col.dot_row.parcel_chip),
        ids!(beads.b3),
        ids!(beads.b3.col.name),
    ],
    [
        ids!(beads.b4.hit),
        ids!(beads.b4.col.dot_row.ahead),
        ids!(beads.b4.col.dot_row.passed),
        ids!(beads.b4.col.dot_row.here),
        ids!(beads.b4.col.dot_row.ring),
        ids!(beads.b4.col.dot_row.parcel_chip),
        ids!(beads.b4),
        ids!(beads.b4.col.name),
    ],
    [
        ids!(beads.b5.hit),
        ids!(beads.b5.col.dot_row.ahead),
        ids!(beads.b5.col.dot_row.passed),
        ids!(beads.b5.col.dot_row.here),
        ids!(beads.b5.col.dot_row.ring),
        ids!(beads.b5.col.dot_row.parcel_chip),
        ids!(beads.b5),
        ids!(beads.b5.col.name),
    ],
    [
        ids!(beads.b6.hit),
        ids!(beads.b6.col.dot_row.ahead),
        ids!(beads.b6.col.dot_row.passed),
        ids!(beads.b6.col.dot_row.here),
        ids!(beads.b6.col.dot_row.ring),
        ids!(beads.b6.col.dot_row.parcel_chip),
        ids!(beads.b6),
        ids!(beads.b6.col.name),
    ],
    [
        ids!(beads.b7.hit),
        ids!(beads.b7.col.dot_row.ahead),
        ids!(beads.b7.col.dot_row.passed),
        ids!(beads.b7.col.dot_row.here),
        ids!(beads.b7.col.dot_row.ring),
        ids!(beads.b7.col.dot_row.parcel_chip),
        ids!(beads.b7),
        ids!(beads.b7.col.name),
    ],
    [
        ids!(beads.b8.hit),
        ids!(beads.b8.col.dot_row.ahead),
        ids!(beads.b8.col.dot_row.passed),
        ids!(beads.b8.col.dot_row.here),
        ids!(beads.b8.col.dot_row.ring),
        ids!(beads.b8.col.dot_row.parcel_chip),
        ids!(beads.b8),
        ids!(beads.b8.col.name),
    ],
];

/// Rows that sit side by side only when the content column is at least
/// this wide (px), and stack otherwise — width-based, not tier-based: a
/// fixed prop beside a headline needs its own width plus a readable text
/// column whatever the device.
const ROWS: [(&[LiveId], f64); 11] = [
    (ids!(walkin.hero_row), 844.0),
    // "WhatsApp for a demo" + "Download free" need ~420px side-by-side;
    // WebKit at 400 CSS px still clipped the secondary label at 400.0.
    (ids!(walkin.hero_cta.buttons), 440.0),
    (ids!(weigh.weigh_row), 820.0),
    // "Try a box" beside the two chips needs the whole card.
    (ids!(weigh.toy_head), 400.0),
    (ids!(price.price_row), 820.0),
    (ids!(labels.label_row), 808.0),
    (ids!(roads.roads_row), 640.0),
    (ids!(track.track_facts), 760.0),
    (ids!(cod.cod_row), 820.0),
    (ids!(offline.offline_row), 640.0),
    (ids!(start.close_cta.buttons), 440.0),
    // The footer rows are measured instead (`fit_footer`): their width
    // depends on the language.
];
/// Footer links, in reading order (`fit_footer` measures them).
const FOOT_LINKS: [&[LiveId]; 6] = [
    ids!(footer.to_privacy),
    ids!(footer.to_terms),
    ids!(footer.to_cancellation),
    ids!(footer.to_shop),
    ids!(footer.to_account),
    ids!(footer.to_kumkaj),
];
/// `spacing` of `footer_links` and of `footer_row` in ui.rs.
const FOOT_LINK_SPACING: f64 = 4.0;
const FOOT_ROW_SPACING: f64 = 12.0;
/// The weigh toy's four steppers: the name sits above − value + when the
/// card has no room for a label column (under 340 px of content).
const STEPPERS: [&[LiveId]; 4] = [
    ids!(weigh.len),
    ids!(weigh.bre),
    ids!(weigh.hei),
    ids!(weigh.act),
];
const STEPPERS_ROW_FROM: f64 = 340.0;
/// The steppers' value cells ("30 cm", "1.2 kg": digits and a Latin unit in
/// every pack). They stay left to right, centred, in their mono face in
/// every language: right-to-left alignment inside the centred fixed-width
/// cell pushed the text past the cell's right edge, so Arabic and Hebrew
/// showed "cm 3" for 30 cm (2026-11-29 site test).
const STEPPER_VALUES: [&[LiveId]; 4] = [
    ids!(weigh.len.value),
    ids!(weigh.bre.value),
    ids!(weigh.hei.value),
    ids!(weigh.act.value),
];
/// Number columns of the rate card and the rider-cash table:
/// (path, desk width, phone width). Under 420 px of content they take the
/// phone width so the first column keeps whole words ("Within state ·
/// Express" broke inside "Express" at 360). The rider-cash amounts are
/// longer ("₹ 4,250"), so that table keeps 88.
const NUM_COLS: [(&[LiveId], f64, f64); 14] = [
    (ids!(price.rc_h1), 96.0, 72.0),
    (ids!(price.rc_h2), 100.0, 72.0),
    (ids!(price.rc_a1), 96.0, 72.0),
    (ids!(price.rc_a2), 100.0, 72.0),
    (ids!(price.rc_b1), 96.0, 72.0),
    (ids!(price.rc_b2), 100.0, 72.0),
    (ids!(price.rc_c1), 96.0, 72.0),
    (ids!(price.rc_c2), 100.0, 72.0),
    // Phone amount cols 80 (was 88): leaves room for "A · 14 drops" at 320 CSS px.
    (ids!(cod.cod_h1), 96.0, 80.0),
    (ids!(cod.cod_h2), 96.0, 80.0),
    (ids!(cod.cod_a1), 96.0, 80.0),
    (ids!(cod.cod_a2), 96.0, 80.0),
    (ids!(cod.cod_b1), 96.0, 80.0),
    (ids!(cod.cod_b2), 96.0, 80.0),
];
const NUM_COLS_FULL_FROM: f64 = 420.0;
/// Fixed-width props: (path, desk width, the min width of their row).
/// When the row stacks, the prop goes full width.
const PROPS: [(&[LiveId], f64, f64); 2] = [
    (ids!(walkin.loop_card), 360.0, 844.0),
    (ids!(labels.awb_label), 380.0, 808.0),
];

/// App layout floor: design for ≥320 CSS px (360 is the common Android phone width).
const MIN_WIDTH: f64 = 320.0;

const MAX_CONTENT: f64 = 1140.0;
const MAX_CONTENT_WIDE: f64 = 1320.0;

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

    /// Content never grows wider than this; wider windows get wider margins.
    fn max_content(self) -> f64 {
        if self == Self::Wide { MAX_CONTENT_WIDE } else { MAX_CONTENT }
    }

    fn type_scale(self, desk_size: f32) -> f32 {
        let (display, heading, body) = match self {
            Self::Phone => (0.56, 0.84, 0.94),
            Self::Narrow => (0.68, 0.9, 0.97),
            Self::Tablet => (0.82, 0.95, 1.0),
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

    /// (minimum side padding, vertical padding, chapter spacing)
    fn spacing(self) -> (f64, f64, f64) {
        match self {
            Self::Phone => (18.0, 14.0, 12.0),
            Self::Narrow => (26.0, 20.0, 14.0),
            Self::Tablet => (40.0, 26.0, 18.0),
            Self::Desk => (60.0, 30.0, 20.0),
            Self::Wide => (80.0, 44.0, 26.0),
        }
    }

    /// (rail bead row height, show caption under each dot).
    fn bead(self) -> (f64, bool) {
        match self {
            Self::Phone => (30.0, false),
            Self::Narrow => (30.0, false),
            Self::Tablet => (58.0, true),
            Self::Desk => (58.0, true),
            Self::Wide => (60.0, true),
        }
    }
}

/// Section to scroll to after layout (the Script derive wants plain types).
type PendingSection = Option<&'static str>;

/// How long a deep link (`#7`, `#l=kk&3`) or a language switch keeps its
/// section under the top bar while the page still changes beneath it: the
/// script faces and the language pack arrive over the network after the
/// first draws and reflow every section above it. The old hold let go once
/// the target had kept still for three frames (frames in which nothing new
/// had been drawn yet), and the link opened sections short. The visitor's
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
    #[rust]
    laid_out: Option<(Tier, i64, i64)>,
    #[rust]
    desk_font: Vec<f32>,
    #[rust]
    chapter: usize,
    #[rust]
    parcel: Option<Parcel>,
    /// Section held under the top bar (hash / preview / language switch,
    /// `hold_section`) and until when (`Cx::time_now`).
    #[rust]
    pending_section: PendingSection,
    #[rust]
    pending_until: f64,
    /// Optional ease when a rail bead jumps to a chapter (not used for wheel).
    #[rust]
    scroll_anim_from: f64,
    #[rust]
    scroll_anim_to: Option<f64>,
    /// NextFrame time when a bead jump started (0 = take next tick).
    #[rust]
    scroll_anim_t0: f64,
    #[rust]
    scroll_anim_frame: NextFrame,
    /// NextFrame token for chrome sync after layout catches up to scroll_pos.
    #[rust]
    chrome_sync_frame: NextFrame,
    /// True when a chrome sync was requested (avoid mid-Draw walk.width mutation).
    #[rust]
    chrome_sync_pending: bool,
    /// Language the page shows (`#l=` from lang-nav.js), its packs and which
    /// widget shows which `locale::EN` key.
    #[rust]
    lang: SiteLang,
    /// CTA note currently shown under the buttons (repainted on a language change).
    #[rust]
    cta_note_key: Option<String>,
    /// Size of the rail captions (`fit_bead_labels`; 0 = `BEAD_LABEL_PT`).
    #[rust]
    bead_label_size: f32,
    /// A right-to-left language is shown: the page is mirrored (`mirror_page`).
    #[rust]
    rtl: bool,
    /// Rows whose children `mirror_page` reversed.
    #[rust]
    mirrored_rows: HashSet<WidgetUid>,
    /// `align.x` of every view `mirror_page` touched, as ui.rs set it.
    #[rust]
    own_align_x: HashMap<WidgetUid, f64>,
    /// Padding of every Fact, as ui.rs set it (the bar side swaps).
    #[rust]
    own_padding: HashMap<WidgetUid, Inset>,
    /// Line spacing of every Markdown, as ui.rs set it (`space_tall_lines`).
    #[rust]
    own_line_spacing: HashMap<WidgetUid, f32>,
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

    /// `tr` without the RIGHT-TO-LEFT MARK `SiteLang::text` puts first in
    /// RTL copy: for values that read left to right in every language
    /// (`STEPPER_VALUES`; the mono face has no glyph for the mark either).
    fn tr_ltr(&self, key: &str) -> String {
        self.tr(key).replace('\u{200F}', "")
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

/// Labels moklanjo paints from code (their words come from `App::tr`); they
/// take the script font / RTL alignment of the shown language too. Not the
/// stepper values (`STEPPER_VALUES`), which stay left to right.
const CODE_TEXT: &[&[LiveId]] = &[
    ids!(step_name),
    ids!(walkin.hero_cta.note),
    ids!(start.close_cta.note),
    ids!(weigh.charge),
    ids!(weigh.working),
    ids!(weigh.actual),
    ids!(weigh.winner),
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
        let lang = self.lang.wanted.clone();
        let font = site_i18n::script_family(cx, &self.ui, site_i18n::script_group(&lang));
        let rtl = site_i18n::is_rtl(&lang);
        for bead in BEADS.iter() {
            let w = self.ui.widget(cx, bead[7]);
            self.lang.style_widget(&w, font.as_ref(), rtl);
        }
        self.rtl = rtl;
        self.mirror_page(cx);
        self.space_tall_lines(cx, site_i18n::script_group(&lang));
        let chapter = self.chapter;
        self.paint_chrome(cx, chapter);
        self.paint_weight(cx);
        if let Some(key) = self.cta_note_key.clone() {
            self.show_cta_note(cx, &key);
        }
        self.paint_lang_chip(cx);
        self.paint_account_link(cx);
        self.fit_frames = FIT_FRAMES;
        let _ = cx.new_next_frame();
        self.ui.redraw(cx);
    }
}

impl App {
    /// Mirror the page for a right-to-left language (`self.rtl`), at site
    /// level: Makepad lays rows out left to right only, and the i18n walker
    /// right-aligns the text alone, which left the page half flipped
    /// (buttons, card bars, the rail and the tracking line ran left to
    /// right). Every non-wrapping row lays its children out in reverse,
    /// every column and row mirrors its `align.x` (narrow children go to the
    /// right), the Fact bars move to the right edge, the chapters' speed
    /// streaks come in from the left, and the rail fills from the right
    /// (`rail_fill`). A row that stacks gets its reading order
    /// back, so call this after every flow change (`apply_responsive`,
    /// `fit_footer`). Never called mid-Draw.
    fn mirror_page(&mut self, cx: &mut Cx) {
        let rtl = self.rtl;
        if !rtl && self.mirrored_rows.is_empty() && self.own_align_x.is_empty() {
            return; // never mirrored: nothing to put back
        }
        // Our two trees only, not the window's own chrome (native caption bar).
        let mut views = Vec::new();
        for root in [ids!(top_bar), ids!(page)] {
            let root = self.ui.widget(cx, root);
            views.push(root.clone());
            collect_views(&root, &mut views);
        }
        for w in views {
            let uid = w.widget_uid();
            let Some(mut view) = w.borrow_mut::<View>() else {
                continue;
            };
            let row = matches!(view.layout.flow, Flow::Right { wrap: false, .. });
            if (rtl && row) != self.mirrored_rows.contains(&uid) {
                view.children.reverse();
                if !self.mirrored_rows.insert(uid) {
                    self.mirrored_rows.remove(&uid);
                }
            }
            // Overlays stack their children; the rail fill (an overlay
            // child) is placed by `rail_fill` instead.
            if !matches!(view.layout.flow, Flow::Overlay) {
                let own = *self.own_align_x.entry(uid).or_insert(view.layout.align.x);
                view.layout.align.x = if rtl { 1.0 - own } else { own };
            }
            let fact = [live_id!(head), live_id!(line)]
                .iter()
                .all(|id| view.children.iter().any(|(child, _)| child == id));
            if fact {
                let own = *self.own_padding.entry(uid).or_insert(view.layout.padding);
                view.layout.padding = if rtl {
                    Inset { left: own.right, right: own.left, ..own }
                } else {
                    own
                };
                view.draw_bg
                    .draw_vars
                    .set_dyn_instance(cx, live_id!(rtl), &[if rtl { 1.0 } else { 0.0 }]);
            }
        }
        // Every chapter's ground: its speed streaks come in from the other side.
        for (_, path) in SECTIONS {
            if let Some(mut view) = self.ui.view(cx, path).borrow_mut() {
                view.draw_bg
                    .draw_vars
                    .set_dyn_instance(cx, live_id!(rtl), &[if rtl { 1.0 } else { 0.0 }]);
            }
        }
        // The company line is no site copy, so the i18n walker leaves its
        // left alignment; wrapped beside the mirrored brand icon it reads
        // from the right like the rest of the column.
        let copy = self.ui.widget(cx, ids!(footer.copyright_wrap.copy_wrap));
        if let Some(mut md) = copy.borrow_mut::<Markdown>() {
            md.paragraph_align_x = if rtl { 1.0 } else { 0.0 };
        }
        self.ui.redraw(cx);
    }
}

/// Lines of copy in scripts that stack marks above and below the letters
/// (Tibetan, Burmese) are at least this far apart (× the font's line).
const TALL_LINE_SPACING: f32 = 1.35;

impl App {
    /// Open up the lines of a tall script: the headlines' Latin spacing
    /// (0.95) let Tibetan stacks touch the line below. Other scripts get
    /// ui.rs's own spacing back.
    fn space_tall_lines(&mut self, cx: &mut Cx, group: ScriptGroup) {
        let tall = matches!(group, ScriptGroup::Tibetan | ScriptGroup::Myanmar);
        if !tall && self.own_line_spacing.is_empty() {
            return; // never changed
        }
        let mut widgets = Vec::new();
        collect_views(&self.ui.widget(cx, ids!(page)), &mut widgets);
        for w in widgets {
            let uid = w.widget_uid();
            let Some(mut md) = w.borrow_mut::<Markdown>() else {
                continue;
            };
            let own = *self
                .own_line_spacing
                .entry(uid)
                .or_insert(md.text_style_normal.line_spacing);
            let spacing = if tall { own.max(TALL_LINE_SPACING) } else { own };
            md.draw_text.text_style.line_spacing = spacing;
            md.text_style_normal.line_spacing = spacing;
            md.text_style_bold.line_spacing = spacing;
            md.text_style_italic.line_spacing = spacing;
            md.text_style_bold_italic.line_spacing = spacing;
        }
    }
}

/// Every widget under `w`, depth first (`mirror_page` keeps the Views).
fn collect_views(w: &WidgetRef, out: &mut Vec<WidgetRef>) {
    w.children(&mut |_, child| {
        out.push(child.clone());
        collect_views(&child, out);
    });
}

/// Frames `fit_copy` keeps measuring after the language or the window changes
/// (script faces load a few frames after the switch).
const FIT_FRAMES: u16 = 120;
/// Rail caption size (`paint_chrome`); `fit_bead_labels` may make it smaller.
const BEAD_LABEL_PT: f32 = 12.5;
/// Rows of CTA buttons `fit_copy` fits to their width.
const CTA_ROWS: [&[LiveId]; 2] = [ids!(hero_cta.buttons), ids!(close_cta.buttons)];

impl App {
    /// Shrink translated copy that is wider than its place in the language in
    /// use (`site_i18n` § fitting): every headline by its widest word (German
    /// and Finnish compounds broke inside the word at 320 px) and the CTA
    /// buttons (Tibetan and Khmer labels ran off the screen). Measures on the
    /// frames after the language or the window changes: widths are known
    /// after a draw, and script faces arrive a few frames late.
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
        let mut changed = site_i18n::fit_headlines(cx, &page, fit, &mut sizes);
        for row in CTA_ROWS {
            let row = self.ui.widget(cx, row);
            changed |= site_i18n::fit_buttons_in(cx, &row, &mut sizes);
        }
        self.fit_sizes = sizes;
        changed |= self.fit_bead_labels(cx);
        changed |= self.fit_top_bar(cx);
        if self.fit_footer(cx) {
            // Rows changed flow: put them back in reading order / mirror them.
            self.mirror_page(cx);
            changed = true;
        }
        if changed {
            self.ui.redraw(cx);
        }
        if self.fit_frames > 0 {
            let _ = cx.new_next_frame();
        }
    }

    /// One size for every rail caption: the largest (up to `BEAD_LABEL_PT`)
    /// at which each fits its bead column. Equal columns clipped the longer
    /// translations ("Kliyan devan kontv" for Haitian at 1280; Greek and
    /// Mongolian lost their last letters too). True when the size changed.
    fn fit_bead_labels(&mut self, cx: &mut Cx) -> bool {
        let mut size = BEAD_LABEL_PT;
        for bead in BEADS.iter() {
            let name = self.ui.label(cx, bead[7]);
            if !name.visible() {
                return false; // phone rail: dots only
            }
            // The column's own padding is 2 px a side (ui.rs `Bead`).
            let avail = self.ui.view(cx, bead[6]).area().rect(cx).size.x - 4.0;
            if avail <= 1.0 {
                return false; // not laid out yet
            }
            let text = name.text();
            let Some(mut label) = name.borrow_mut() else {
                continue;
            };
            let shown = label.draw_text.text_style.font_size;
            label.draw_text.text_style.font_size = BEAD_LABEL_PT;
            let need = site_i18n::text_width(cx, &label.draw_text, &text);
            label.draw_text.text_style.font_size = shown;
            size = size.min(site_i18n::fit_size(BEAD_LABEL_PT, need, avail));
        }
        if (size - self.bead_label_size).abs() < 0.01 {
            return false;
        }
        self.bead_label_size = size;
        for bead in BEADS.iter() {
            if let Some(mut label) = self.ui.label(cx, bead[7]).borrow_mut() {
                label.draw_text.text_style.font_size = size;
            }
        }
        true
    }

    /// Top bar: the language chip must stay on screen. When the bar's items
    /// measure wider than the bar (320 px with a long code such as
    /// "ZH-HANT"), the GitHub mark goes; it comes back once the free space
    /// holds it again. True when it changed.
    fn fit_top_bar(&mut self, cx: &mut Cx) -> bool {
        let Some((row_w, pad, spacing)) = self
            .ui
            .view(cx, ids!(brand_row))
            .borrow()
            .map(|v| (v.area().rect(cx).size.x, v.layout.padding.left + v.layout.padding.right, v.layout.spacing))
        else {
            return false;
        };
        if row_w < 1.0 {
            return false;
        }
        let github = self.ui.view(cx, ids!(go_github));
        let github_w = match github.borrow().map(|v| v.walk.width) {
            Some(Size::Fixed(w)) => w,
            _ => 44.0,
        };
        // Everything but the Fill spacer, at its drawn width.
        let mut need = pad;
        let mut items = 0;
        for path in [ids!(brand_mark), ids!(tagline), ids!(step_pill), ids!(go_github), ids!(go_lang)] {
            let w = self.ui.widget(cx, path);
            if w.visible() {
                need += w.area().rect(cx).size.x;
                items += 1;
            }
        }
        // The spacer sits between them: one gap per item.
        need += spacing * items as f64;
        let shown = github.visible();
        let show = if shown {
            need <= row_w + 0.5
        } else {
            need + github_w + spacing <= row_w + 0.5
        };
        if show == shown {
            return false;
        }
        github.set_visible(cx, show);
        true
    }

    /// Footer: the brand beside the links, and the six links on one row,
    /// only when they measure into the content column. A fixed width
    /// threshold let longer rows run off the edge ("kumkaj.co" at 1280) and
    /// cannot know a translation's width. Stacked, the brand column takes
    /// the full width so the company line wraps (it was cut to "© 2026
    /// GOTIGIN SOFTWARE & HARDW" at 390). True when a flow changed.
    fn fit_footer(&mut self, cx: &mut Cx) -> bool {
        let avail = self.ui.view(cx, ids!(footer.footer_row)).area().rect(cx).size.x;
        if avail < 1.0 {
            return false;
        }
        // Each link is Fit, so its width does not depend on the flows.
        let mut links_w = FOOT_LINK_SPACING * (FOOT_LINKS.len() - 1) as f64;
        for path in FOOT_LINKS {
            let w = self.ui.button(cx, path).area().rect(cx).size.x;
            if w < 1.0 {
                return false;
            }
            links_w += w;
        }
        // The brand's natural width: icon + spacing + its widest line on one
        // row (the copyright measured as text: it may be the wrapping copy).
        const ICON_AND_GAP: f64 = 36.0 + 10.0; // ui.rs BrandIcon + footer_brand spacing
        let marks_w = self.ui.view(cx, ids!(footer.brand_marks)).area().rect(cx).size.x;
        let copy = self.ui.widget(cx, ids!(footer.copyright_line.copy));
        let text = copy.text();
        let copy_w = match copy.borrow_mut::<Markdown>() {
            Some(mut md) => {
                let saved = md.draw_text.text_style.clone();
                md.draw_text.text_style = md.text_style_normal.clone();
                let w = site_i18n::text_width(cx, &md.draw_text, &text);
                md.draw_text.text_style = saved;
                w
            }
            None => return false,
        };
        let brand_w = ICON_AND_GAP + copy_w.max(marks_w) + 2.0;
        let links_row = links_w <= avail;
        let side_by_side = links_row && brand_w + 2.0 * FOOT_ROW_SPACING + links_w <= avail;

        let mut changed = false;
        for (path, flow) in [
            (ids!(footer.footer_links), if links_row { Flow::right() } else { Flow::Down }),
            (ids!(footer.footer_row), if side_by_side { Flow::right() } else { Flow::Down }),
        ] {
            if let Some(mut view) = self.ui.view(cx, path).borrow_mut()
                && view.layout.flow != flow
            {
                view.layout.flow = flow;
                changed = true;
            }
        }
        // Stacked: Fill, so the wrapping copy of the company line has a width.
        let width = if side_by_side { Size::fit() } else { Size::fill() };
        for path in [ids!(footer.footer_brand), ids!(footer.brand_text)] {
            if let Some(mut view) = self.ui.view(cx, path).borrow_mut() {
                view.walk.width = width;
            }
        }
        self.ui
            .view(cx, ids!(footer.copyright_line))
            .set_visible(cx, side_by_side);
        self.ui
            .view(cx, ids!(footer.copyright_wrap))
            .set_visible(cx, !side_by_side);
        self.ui
            .view(cx, ids!(footer.footer_spacer))
            .set_visible(cx, side_by_side);
        changed
    }

    fn page(&self, cx: &mut Cx) -> ViewRef {
        self.ui.view(cx, ids!(page))
    }

    fn parcel(&self) -> Parcel {
        self.parcel.unwrap_or(Parcel::EXAMPLE)
    }

    /// Viewport mark used by scroll-spy (just under the sticky top bar).
    fn spy_mark(&self, cx: &Cx) -> f64 {
        let page = self.ui.view(cx, ids!(page));
        let bar = self.ui.view(cx, ids!(top_bar));
        if bar.area().is_valid(cx) {
            bar.area().rect(cx).pos.y + bar.area().rect(cx).size.y + 12.0
        } else if page.area().is_valid(cx) {
            page.area().rect(cx).pos.y + 72.0
        } else {
            72.0
        }
    }

    /// True when the user has scrolled to the bottom (short last chapter never
    /// crosses the spy mark). Must **not** fire before scroll metrics exist —
    /// `total ≈ visible` on first frames was wrongly treated as “end” and filled
    /// the whole orange rail while still on Walk-in.
    fn at_page_end(&self, cx: &Cx) -> bool {
        let page = self.ui.view(cx, ids!(page));
        if !page.area().is_valid(cx) {
            return false;
        }
        let total = page.get_scroll_view_total().y;
        let visible = page.get_scroll_view_visible().y;
        // Layout / scroll view not ready yet.
        if total < 32.0 || visible < 32.0 {
            return false;
        }
        let max = (total - visible).max(0.0);
        // Page still fits in one view — not "scrolled to end"; use geometry only.
        if max <= 4.0 {
            return false;
        }
        let y = page.get_scroll_pos().y;
        y >= max - 4.0
    }

    /// Section tops in document Y (same space as `spy_mark`).
    fn section_tops(&self, cx: &Cx) -> [f64; 9] {
        let mut tops = [0.0; 9];
        for (i, (_, path)) in SECTIONS.iter().enumerate() {
            let w = self.ui.widget(cx, path);
            tops[i] = if w.area().is_valid(cx) {
                w.area().rect(cx).pos.y
            } else {
                f64::NAN
            };
        }
        // Fill holes from the previous valid top so progress never jumps to 1.0
        // because every chapter collapsed to the same Y before layout.
        let mut last = tops[0];
        if !last.is_finite() {
            last = 0.0;
            tops[0] = 0.0;
        }
        for i in 1..tops.len() {
            if tops[i].is_finite() {
                last = tops[i];
            } else {
                tops[i] = last;
            }
        }
        tops
    }

    /// Continuous journey progress 0..=1 from scroll position (not discrete chapters).
    fn journey_progress(&self, cx: &Cx) -> f64 {
        let at_end = self.at_page_end(cx);
        let mark = self.spy_mark(cx);
        let tops = self.section_tops(cx);
        journey_progress_from(&tops, mark, at_end)
    }

    /// Schedule chrome sync on the next frame (after layout reflects scroll_pos).
    fn request_chrome_sync(&mut self, cx: &mut Cx) {
        self.chrome_sync_pending = true;
        self.chrome_sync_frame = cx.new_next_frame();
    }

    fn run_chrome_sync(&mut self, cx: &mut Cx) {
        if !self.chrome_sync_pending {
            return;
        }
        if self.scroll_animating() {
            // Keep pending; try again after the page-step settles.
            self.chrome_sync_frame = cx.new_next_frame();
            return;
        }
        self.chrome_sync_pending = false;
        self.paint_scroll_chrome(cx);
        self.ui.view(cx, ids!(track_row)).redraw(cx);
        self.ui.view(cx, ids!(step_pill)).redraw(cx);
    }

    fn track_width(&self, cx: &Cx) -> f64 {
        // Match ui.rs rail_track margins (left/right 44) inside the padded rail.
        const RAIL_SIDE: f64 = 44.0;
        let row = self.ui.view(cx, ids!(track_row));
        if row.area().is_valid(cx) {
            return (row.area().rect(cx).size.x - 2.0 * RAIL_SIDE).max(80.0);
        }
        let size = self.ui.window(cx, ids!(main_window)).get_inner_size(cx);
        if size.x < 1.0 {
            return 800.0;
        }
        let layout_w = size.x.max(MIN_WIDTH);
        let tier = Tier::from_size(layout_w, size.y);
        let (min_side, _, _) = tier.spacing();
        let side = min_side.max((layout_w - tier.max_content()) / 2.0);
        (layout_w - 2.0 * side - 2.0 * RAIL_SIDE - 40.0).max(80.0)
    }

    /// Orange fill for the journey progress: (width, left margin). It grows
    /// from the first bead: from the left, or from the right while the page
    /// is mirrored (`mirror_page` reverses the beads).
    fn rail_fill(&self, cx: &Cx) -> (f64, f64) {
        const RAIL_INSET: f64 = 44.0;
        let progress = self.journey_progress(cx);
        let track = self.track_width(cx);
        // Tiny stub at 0 so the first bead still has a glow tick; never a long
        // bar while progress is still at the start of the story.
        let width = if progress <= 0.001 {
            24.0
        } else {
            (track * progress).max(24.0)
        };
        let left = if self.rtl {
            RAIL_INSET + (track - width).max(0.0)
        } else {
            RAIL_INSET
        };
        (width, left)
    }

    /// True when the rail fill differs from `rail_fill` (what the last
    /// layout says it should be).
    fn rail_fill_stale(&self, cx: &Cx) -> bool {
        let (width, left) = self.rail_fill(cx);
        match self.ui.view(cx, ids!(track_row.rail_prog)).borrow() {
            Some(view) => {
                let cur = match view.walk.width {
                    Size::Fixed(w) => w,
                    _ => -1.0,
                };
                (cur - width).abs() > 0.5 || (view.walk.margin.left - left).abs() > 0.5
            }
            None => false,
        }
    }

    /// Snap the orange progress fill to scroll progress. No easing: a
    /// NextFrame width animation redraw loop smeared text on wasm.
    fn snap_rail_fill(&mut self, cx: &mut Cx) {
        if !self.rail_fill_stale(cx) {
            return;
        }
        let (width, left) = self.rail_fill(cx);
        if let Some(mut view) = self.ui.view(cx, ids!(track_row.rail_prog)).borrow_mut() {
            view.walk.width = Size::Fixed(width);
            view.walk.margin.left = left;
        }
    }

    fn max_scroll_y(&self, cx: &mut Cx) -> f64 {
        let page = self.page(cx);
        let total = page.get_scroll_view_total().y;
        let visible = page.get_scroll_view_visible().y;
        (total - visible).max(0.0)
    }

    fn viewport_step(&self, cx: &mut Cx) -> f64 {
        self.page(cx).get_scroll_view_visible().y.max(240.0) * 0.92
    }

    fn scroll_animating(&self) -> bool {
        self.scroll_anim_to.is_some()
    }

    fn scroll_to_y_now(&mut self, cx: &mut Cx, y: f64) {
        let y = y.clamp(0.0, self.max_scroll_y(cx));
        self.scroll_anim_to = None;
        self.scroll_anim_t0 = 0.0;
        self.page(cx).set_scroll_pos(cx, dvec2(0.0, y));
        self.paint_scroll_chrome(cx);
        // Layout lags scroll_pos by a frame — re-snap rail/chapter with fresh tops.
        self.request_chrome_sync(cx);
        self.ui.redraw(cx);
    }

    /// Bead / deep-link jump only — wheel and trackpad free-scroll the ScrollYView.
    fn animate_scroll_to_y(&mut self, cx: &mut Cx, y: f64) {
        let y = y.clamp(0.0, self.max_scroll_y(cx));
        let cur = self.page(cx).get_scroll_pos().y;
        if (y - cur).abs() < 1.0 {
            self.scroll_to_y_now(cx, y);
            return;
        }
        self.scroll_anim_from = cur;
        self.scroll_anim_to = Some(y);
        self.scroll_anim_t0 = 0.0;
        self.scroll_anim_frame = cx.new_next_frame();
        self.ui.redraw(cx);
    }

    fn tick_scroll_anim(&mut self, cx: &mut Cx, time: f64) {
        let Some(target) = self.scroll_anim_to else {
            return;
        };
        if self.scroll_anim_t0 <= 0.0 {
            self.scroll_anim_t0 = time;
        }
        const DUR: f64 = 0.4;
        let t = ((time - self.scroll_anim_t0) / DUR).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - t).powi(3);
        let y = self.scroll_anim_from + (target - self.scroll_anim_from) * ease;
        let page = self.page(cx);
        page.set_scroll_pos(cx, dvec2(0.0, y));
        // Mid-flight: orange fill only — no bead label rewrites (wasm smear).
        self.snap_rail_fill(cx);
        if t >= 1.0 {
            page.set_scroll_pos(cx, dvec2(0.0, target));
            self.scroll_anim_to = None;
            self.scroll_anim_t0 = 0.0;
            self.paint_scroll_chrome(cx);
            self.request_chrome_sync(cx);
            self.ui.redraw(cx);
            return;
        }
        self.scroll_anim_frame = cx.new_next_frame();
        self.ui.view(cx, ids!(page)).redraw(cx);
        self.ui.view(cx, ids!(track_row)).redraw(cx);
        self.ui.view(cx, ids!(step_pill)).redraw(cx);
    }

    fn scroll_by(&mut self, cx: &mut Cx, delta: f64) {
        let cur = self.page(cx).get_scroll_pos().y;
        self.scroll_to_y_now(cx, cur + delta);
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
        let top = self.ui.widget(cx, ids!(walkin)).area().rect(cx);
        Some((target.pos.y - top.pos.y).max(0.0))
    }

    fn scroll_to_section(&mut self, cx: &mut Cx, section: &'static str, animate: bool) {
        let Some(y) = self.section_y(cx, section) else {
            self.hold_section(Some(section));
            return;
        };
        if animate {
            self.animate_scroll_to_y(cx, y);
        } else {
            self.scroll_to_y_now(cx, y);
        }
    }

    /// Keep `section` under the top bar for `HOLD_SECTION_S` (`follow_section`).
    fn hold_section(&mut self, section: PendingSection) {
        self.pending_section = section;
        self.pending_until = Cx::time_now() + HOLD_SECTION_S;
    }

    /// The section at the top of the page now: the last one scrolled to or
    /// past (the last one when the page is at its end).
    fn section_in_view(&self, cx: &mut Cx) -> Option<&'static str> {
        let scroll = self.page(cx).get_scroll_pos().y;
        let end = self.max_scroll_y(cx);
        SECTIONS
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| self.section_y(cx, id).is_some_and(|y| y.min(end) <= scroll + 0.5))
            .last()
    }

    /// After each draw, put the held section back under the top bar if the
    /// page moved it. Scrolls on the next frame, never mid-Draw (wasm text
    /// smear; a redraw asked for while drawing is dropped).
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
        let end = self.max_scroll_y(cx);
        if (y.min(end) - self.page(cx).get_scroll_pos().y).abs() < 0.5 {
            return; // in place
        }
        if matches!(event, Event::NextFrame(_)) {
            self.scroll_to_section(cx, section, false);
        }
        let _ = cx.new_next_frame();
    }

    fn go_to(&mut self, cx: &mut Cx, chapter: usize) {
        let chapter = chapter.min(CHAPTERS.len() - 1);
        self.scroll_to_section(cx, CHAPTERS[chapter].0, true);
    }

    /// Which chapter owns the viewport (just under the top bar).
    fn active_chapter(&self, cx: &Cx) -> usize {
        let n = SECTIONS.len();
        let at_end = self.at_page_end(cx);
        let mark = self.spy_mark(cx);
        let tops = self.section_tops(cx);
        // Start + footer are shorter than the viewport, so Start's top often
        // never crosses the sticky spy mark. Promote once Start reaches the
        // mid-viewport, or when scroll is already at the end.
        let page = self.ui.view(cx, ids!(page));
        let last_promoted = if page.area().is_valid(cx) {
            let pr = page.area().rect(cx);
            tops[n - 1] <= pr.pos.y + pr.size.y * 0.55
        } else {
            false
        };
        active_chapter_from(&tops, mark, at_end, last_promoted)
    }

    fn paint_scroll_chrome(&mut self, cx: &mut Cx) {
        let active = self.active_chapter(cx);
        if active != self.chapter {
            self.paint_chrome(cx, active);
        } else {
            // Same chapter: still advance the orange fill with scroll.
            self.snap_rail_fill(cx);
        }
    }

    /// Rail: beads behind the parcel are passed (yellow), the current one is
    /// here (orange), the rest are ahead — like a docket's tracking line.
    fn paint_chrome(&mut self, cx: &mut Cx, chapter: usize) {
        self.chapter = chapter;
        let chapter_name = self.tr_en(CHAPTERS[chapter].1);
        self.ui.label(cx, ids!(step_name)).set_text(
            cx,
            &format!("{} / {} · {}", chapter + 1, CHAPTERS.len(), chapter_name),
        );
        let size = self.ui.window(cx, ids!(main_window)).get_inner_size(cx);
        let short_labels = if size.x >= 1.0 {
            let layout_w = size.x.max(MIN_WIDTH);
            let tier = Tier::from_size(layout_w, size.y);
            let (min_side, _, _) = tier.spacing();
            let side = min_side.max((layout_w - tier.max_content()) / 2.0);
            let content_w = layout_w - 2.0 * side;
            content_w < 820.0 && tier.bead().1
        } else {
            false
        };
        // Keep label font size constant while the parcel moves — resizing
        // glyphs reflowed the rail and jumped. Only the language or the
        // window changes it (`fit_bead_labels`).
        let label_size = if self.bead_label_size > 0.0 {
            self.bead_label_size
        } else {
            BEAD_LABEL_PT
        };
        for (i, [_, ahead, passed, here, ring, parcel_chip, _, name]) in BEADS.iter().enumerate() {
            self.ui.view(cx, ahead).set_visible(cx, i > chapter);
            self.ui.view(cx, passed).set_visible(cx, i < chapter);
            self.ui.view(cx, here).set_visible(cx, i == chapter);
            self.ui.view(cx, ring).set_visible(cx, i == chapter);
            self.ui.view(cx, parcel_chip).set_visible(cx, i == chapter);
            let caption = if short_labels {
                BEAD_LABELS_SHORT[i]
            } else {
                BEAD_LABELS[i]
            };
            let caption = self.tr_en(caption);
            self.ui.label(cx, name).set_text(cx, &caption);
            if let Some(mut label) = self.ui.label(cx, name).borrow_mut() {
                let hex = if i < chapter {
                    0xF7B043FFu32
                } else if i == chapter {
                    0xFFFFFFFFu32
                } else {
                    0x6F8AC4FFu32
                };
                label.draw_text.color = Vec4f::from_u32(hex);
                label.draw_text.text_style.font_size = label_size;
            }
        }
        self.snap_rail_fill(cx);
        self.ui.redraw(cx);
    }

    fn handle_scroll_keys(&mut self, cx: &mut Cx, ke: &KeyEvent) {
        if ke.modifiers.control || ke.modifiers.logo || ke.modifiers.alt {
            return;
        }
        // Shift+arrows stay available for text selection; plain arrows nudge.
        if ke.modifiers.shift
            && matches!(ke.key_code, KeyCode::ArrowUp | KeyCode::ArrowDown)
        {
            return;
        }
        match ke.key_code {
            KeyCode::ArrowDown => self.scroll_by(cx, 64.0),
            KeyCode::ArrowUp => self.scroll_by(cx, -64.0),
            KeyCode::PageDown | KeyCode::Space if !ke.modifiers.shift => {
                let step = self.viewport_step(cx);
                self.scroll_by(cx, step);
            }
            KeyCode::PageUp => {
                let step = self.viewport_step(cx);
                self.scroll_by(cx, -step);
            }
            KeyCode::Home => self.scroll_to_y_now(cx, 0.0),
            KeyCode::End => {
                let end = self.max_scroll_y(cx);
                self.scroll_to_y_now(cx, end);
            }
            _ => {}
        }
    }

    fn paint_weight(&mut self, cx: &mut Cx) {
        let p = self.parcel();
        let set = |cx: &mut Cx, ui: &WidgetRef, path: &[LiveId], text: &str| {
            ui.widget(cx, path).set_text(cx, text);
        };
        let cm = |n: u64| self.tr_ltr("weight_cm").replace("{n}", &n.to_string());
        let kg = |s: String| self.tr("weight_kg").replace("{kg}", &s);
        let kg_ltr = |s: String| self.tr_ltr("weight_kg").replace("{kg}", &s);
        let [len, bre, hei, act] = STEPPER_VALUES;
        set(cx, &self.ui, len, &cm(p.length_cm));
        set(cx, &self.ui, bre, &cm(p.breadth_cm));
        set(cx, &self.ui, hei, &cm(p.height_cm));
        set(cx, &self.ui, act, &kg_ltr(weight::fmt_kg_1(p.actual_g)));
        set(cx, &self.ui, ids!(weigh.charge), &kg(weight::fmt_kg_1(p.chargeable_g())));
        set(
            cx,
            &self.ui,
            ids!(weigh.working),
            &self
                .tr("weight_working")
                .replace("{l}", &p.length_cm.to_string())
                .replace("{b}", &p.breadth_cm.to_string())
                .replace("{h}", &p.height_cm.to_string())
                .replace("{d}", &p.divisor.to_string())
                .replace("{kg}", &weight::fmt_centi_kg(p.volumetric_centi_kg())),
        );
        set(
            cx,
            &self.ui,
            ids!(weigh.actual),
            &self
                .tr("weight_on_scale")
                .replace("{kg}", &weight::fmt_kg_1(p.actual_g)),
        );
        set(
            cx,
            &self.ui,
            ids!(weigh.winner),
            &if p.volumetric_wins() {
                self.tr_en("The box's size sets the charge.")
            } else {
                self.tr("weight_scale_wins")
            },
        );
        let international = p.divisor == INTERNATIONAL_DIVISOR;
        self.ui.view(cx, ids!(weigh.dom.on)).set_visible(cx, !international);
        self.ui.view(cx, ids!(weigh.dom.off)).set_visible(cx, international);
        self.ui.view(cx, ids!(weigh.intl.on)).set_visible(cx, international);
        self.ui.view(cx, ids!(weigh.intl.off)).set_visible(cx, !international);
        self.ui.redraw(cx);
    }

    fn handle_weight(&mut self, cx: &mut Cx, actions: &Actions) {
        let mut p = self.parcel();
        let before = p;
        // Box sides step 5 cm (5–150); the scale steps 0.1 kg (0.1–50 kg).
        let sides: [(&[LiveId], &[LiveId], fn(&mut Parcel) -> &mut u64); 3] = [
            (ids!(weigh.len.minus), ids!(weigh.len.plus), |p| &mut p.length_cm),
            (ids!(weigh.bre.minus), ids!(weigh.bre.plus), |p| &mut p.breadth_cm),
            (ids!(weigh.hei.minus), ids!(weigh.hei.plus), |p| &mut p.height_cm),
        ];
        for (minus, plus, side) in sides {
            if self.ui.button(cx, minus).clicked(actions) {
                let v = side(&mut p);
                *v = v.saturating_sub(5).max(5);
            }
            if self.ui.button(cx, plus).clicked(actions) {
                let v = side(&mut p);
                *v = (*v + 5).min(150);
            }
        }
        if self.ui.button(cx, ids!(weigh.act.minus)).clicked(actions) {
            p.actual_g = p.actual_g.saturating_sub(100).max(100);
        }
        if self.ui.button(cx, ids!(weigh.act.plus)).clicked(actions) {
            p.actual_g = (p.actual_g + 100).min(50_000);
        }
        if self.ui.button(cx, ids!(weigh.dom.hit)).clicked(actions) {
            p.divisor = DOMESTIC_DIVISOR;
        }
        if self.ui.button(cx, ids!(weigh.intl.hit)).clicked(actions) {
            p.divisor = INTERNATIONAL_DIVISOR;
        }
        if p != before {
            self.parcel = Some(p);
            self.paint_weight(cx);
        }
    }

    /// Note under both CTA rows (`locale::EN` key; repainted on a language change).
    fn show_cta_note(&mut self, cx: &mut Cx, key: &str) {
        self.cta_note_key = Some(key.to_string());
        let text = self.tr(key).replace("{message}", WHATSAPP_MESSAGE);
        for path in [ids!(walkin.hero_cta.note), ids!(start.close_cta.note)] {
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

    fn apply_gates(&mut self, cx: &mut Cx) {
        self.ui
            .widget(cx, ids!(offline.offline_lan))
            .set_visible(cx, LAN_PILOT_PASSED);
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
        for (path, min_w) in ROWS {
            if let Some(mut view) = self.ui.view(cx, path).borrow_mut() {
                view.layout.flow = if content_w >= min_w { Flow::right() } else { Flow::Down };
            }
        }
        for (path, desk_w, row_min_w) in PROPS {
            if let Some(mut view) = self.ui.view(cx, path).borrow_mut() {
                view.walk.width = if content_w >= row_min_w { Size::Fixed(desk_w) } else { Size::fill() };
            }
        }
        let stepper_row = content_w >= STEPPERS_ROW_FROM;
        for path in STEPPERS {
            if let Some(mut view) = self.ui.view(cx, path).borrow_mut() {
                view.layout.flow = if stepper_row { Flow::right() } else { Flow::Down };
                view.layout.spacing = if stepper_row { 10.0 } else { 6.0 };
            }
        }
        for (path, desk_w, phone_w) in NUM_COLS {
            if let Some(mut view) = self.ui.view(cx, path).borrow_mut() {
                view.walk.width =
                    Size::Fixed(if content_w >= NUM_COLS_FULL_FROM { desk_w } else { phone_w });
            }
        }
        for (_, path) in SECTIONS {
            if let Some(mut view) = self.ui.view(cx, path).borrow_mut() {
                view.layout.padding = Inset {
                    left: side,
                    right: side,
                    top: pad_v,
                    bottom: pad_v * 1.2,
                };
                view.layout.spacing = spacing;
            }
        }
        if let Some(mut view) = self.ui.view(cx, ids!(footer)).borrow_mut() {
            view.layout.padding = Inset {
                left: side,
                right: side,
                top: pad_v * 0.8,
                bottom: pad_v * 1.1,
            };
        }
        let track_diagram = content_w >= 520.0;
        self.ui
            .view(cx, ids!(track.timeline.track_line))
            .set_visible(cx, track_diagram);
        self.ui
            .widget(cx, ids!(track.timeline.track_compact))
            .set_visible(cx, !track_diagram);
        if tier_changed {
            // Phones: a tighter top bar, so the language chip stays on screen
            // at 320 px (it was cut at the right edge; `fit_top_bar` drops
            // the GitHub mark when even this is not enough).
            let phone = tier == Tier::Phone;
            if let Some(mut view) = self.ui.view(cx, ids!(brand_row)).borrow_mut() {
                let pad = if phone { 16.0 } else { 24.0 };
                view.layout.padding.left = pad;
                view.layout.padding.right = pad;
                view.layout.spacing = if phone { 10.0 } else { 12.0 };
            }
            if let Some(mut view) = self.ui.view(cx, ids!(go_github)).borrow_mut() {
                view.walk.width = Size::Fixed(if phone { 36.0 } else { 44.0 });
            }
            let (row_h, names) = tier.bead();
            for [_, _, _, _, _, _, bead, name] in BEADS {
                if let Some(mut view) = self.ui.view(cx, bead).borrow_mut() {
                    view.walk.width = Size::fill();
                    view.walk.height = Size::Fixed(if names { row_h } else { 30.0 });
                }
                self.ui.widget(cx, name).set_visible(cx, names);
            }
            const RAIL_INSET: f64 = 44.0;
            for path in [ids!(track_row.rail_track), ids!(track_row.rail_prog)] {
                if let Some(mut view) = self.ui.view(cx, path).borrow_mut() {
                    view.walk.margin.left = RAIL_INSET;
                    if path == ids!(track_row.rail_track) {
                        view.walk.margin.right = RAIL_INSET;
                    }
                }
            }
            self.ui
                .label(cx, ids!(rail_hint))
                .set_visible(cx, tier != Tier::Phone && tier != Tier::Narrow);
            self.ui
                .label(cx, ids!(tagline))
                .set_visible(cx, !matches!(tier, Tier::Phone | Tier::Narrow));
            self.ui
                .widget(cx, ids!(step_pill))
                .set_visible(cx, tier != Tier::Phone);
            let page = self.ui.widget(cx, ids!(page));
            if self.desk_font.is_empty() {
                collect_label_sizes(&page, &mut self.desk_font);
            }
            let mut next = 0;
            scale_labels(&page, tier, &self.desk_font, &mut next);
            self.paint_chrome(cx, self.chapter);
        }
        // Rows that changed flow: reading order back for stacks, mirrored rows
        // for a right-to-left language.
        self.mirror_page(cx);
        // First layout (and every reflow) — re-measure section tops so the rail
        // is not stuck full from a pre-layout snap.
        self.request_chrome_sync(cx);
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

fn collect_label_sizes(widget: &WidgetRef, out: &mut Vec<f32>) {
    widget.children(&mut |_, child| {
        if let Some(label) = child.borrow::<Label>() {
            out.push(label.draw_text.text_style.font_size);
        } else if let Some(md) = child.borrow::<Markdown>() {
            out.push(md.draw_text.text_style.font_size);
        }
        collect_label_sizes(&child, out);
    });
}

fn scale_labels(widget: &WidgetRef, tier: Tier, desk: &[f32], next: &mut usize) {
    widget.children(&mut |_, child| {
        if let Some(mut label) = child.borrow_mut::<Label>() {
            if let Some(&base) = desk.get(*next) {
                label.draw_text.text_style.font_size = base * tier.type_scale(base);
            }
            *next += 1;
        } else if let Some(mut md) = child.borrow_mut::<Markdown>() {
            if let Some(&base) = desk.get(*next) {
                let scaled = base * tier.type_scale(base);
                md.font_size = scaled;
                md.draw_text.text_style.font_size = scaled;
                md.text_style_normal.font_size = scaled;
                md.text_style_bold.font_size = scaled;
                md.text_style_italic.font_size = scaled;
                md.text_style_bold_italic.font_size = scaled;
            }
            *next += 1;
        }
        scale_labels(&child, tier, desk, next);
    });
}

/// True once the chapters have a layout: before it, every top collapses to
/// the same Y (0 when nothing has drawn yet), which is "past every mark".
fn tops_laid_out(tops: &[f64]) -> bool {
    match (tops.first(), tops.last()) {
        (Some(first), Some(last)) if tops.len() > 1 => {
            first.is_finite() && last.is_finite() && (last - first).abs() >= 80.0
        }
        _ => false,
    }
}

/// Continuous rail fill 0..=1 from section tops + spy mark.
/// `scroll_at_end` forces a full rail — short last chapters never cross the mark.
fn journey_progress_from(tops: &[f64], mark: f64, scroll_at_end: bool) -> f64 {
    let n = tops.len();
    // Chapters not laid out yet — stay at the start. Do not honor scroll_at_end
    // either: that flag was the bug that filled the rail on first paint.
    if !tops_laid_out(tops) {
        return 0.0;
    }
    if scroll_at_end {
        return 1.0;
    }
    let mut idx = 0usize;
    for (i, top) in tops.iter().enumerate() {
        if *top <= mark {
            idx = i;
        }
    }
    if idx >= n - 1 {
        return 1.0;
    }
    let a = tops[idx];
    let b = tops[idx + 1];
    let span = (b - a).max(1.0);
    let local = ((mark - a) / span).clamp(0.0, 1.0);
    (idx as f64 + local) / (n as f64 - 1.0)
}

/// Active chapter index from the same geometry as the rail fill.
fn active_chapter_from(
    tops: &[f64],
    mark: f64,
    scroll_at_end: bool,
    last_promoted: bool,
) -> usize {
    let n = tops.len();
    // Same guard as the fill: with no layout yet every top is 0, under the
    // mark, so the pill said "9 / 9 · Start" on Walk-in until a scroll.
    if !tops_laid_out(tops) {
        return 0;
    }
    if scroll_at_end || last_promoted {
        return n - 1;
    }
    let mut idx = 0usize;
    for (i, top) in tops.iter().enumerate() {
        if *top <= mark {
            idx = i;
        }
    }
    idx
}

/// `#weigh`, `#2` (1-based chapter number) → section id.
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

/// `390x844:weigh` → (Some((390, 844)), Some("weigh")); either half may be omitted.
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

/// Percent-encode a WhatsApp prefill (RFC 3986 unreserved stay as is).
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
        self.paint_weight(cx);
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
            open_link(cx, "https://github.com/gotigin/kumkaj/tree/main/apps/moklanjo");
        }
        if self.ui.button(cx, ids!(go_lang)).clicked(actions) {
            open_lang_picker(cx);
        }
        for (i, [hit, ..]) in BEADS.iter().enumerate() {
            if self.ui.button(cx, hit).clicked(actions) {
                self.go_to(cx, i);
            }
        }
        self.handle_weight(cx, actions);
        let download = self.ui.button(cx, ids!(walkin.hero_cta.download)).clicked(actions)
            || self.ui.button(cx, ids!(start.close_cta.download)).clicked(actions);
        if download {
            self.download(cx);
        }
        let whatsapp = self.ui.button(cx, ids!(walkin.hero_cta.whatsapp)).clicked(actions)
            || self.ui.button(cx, ids!(start.close_cta.whatsapp)).clicked(actions);
        if whatsapp {
            self.whatsapp(cx);
        }
        if self.ui.button(cx, ids!(to_kumkaj)).clicked(actions)
            || self.ui.button(cx, ids!(foot_kumkaj)).clicked(actions)
        {
            let url = self.kumkaj_url(cx);
            open_link(cx, &url);
        }
        if self.ui.button(cx, ids!(foot_gotigin)).clicked(actions) {
            open_link(cx, "https://gotigin.com/");
        }
        if self.ui.button(cx, ids!(foot_product)).clicked(actions) {
            let url = self.site_url(cx, "/");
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
            Event::KeyDown(ke) => self.handle_scroll_keys(cx, ke),
            // hashchange (lang-nav.js writes `#l=<code>`) arrives as Signal on web.
            Event::Signal => {
                self.sync_lang(cx);
                self.paint_account_link(cx);
            }
            // Free wheel / trackpad: ScrollYView owns the motion; keep the rail synced.
            Event::Scroll(_) => {
                if !self.scroll_animating() {
                    self.request_chrome_sync(cx);
                }
            }
            Event::NextFrame(ne) => {
                self.fit_copy(cx);
                if ne.set.contains(&self.scroll_anim_frame) {
                    self.tick_scroll_anim(cx, ne.time);
                }
                if ne.set.contains(&self.chrome_sync_frame) {
                    self.run_chrome_sync(cx);
                }
                if self.laid_out.is_none() {
                    self.apply_responsive(cx);
                }
                self.follow_section(cx, event);
            }
            Event::Draw(_) => {
                if self.laid_out.is_none() {
                    self.apply_responsive(cx);
                }
                // The page has just drawn, so the section tops are this
                // frame's. A sync asked for by the scroll event alone ran on
                // the NextFrame *before* this Draw, with the previous frame's
                // tops: the rail stayed a chapter or two behind, and read
                // "9 / 9 · Start" on first load until the visitor scrolled.
                // Compare the rail with this layout and repaint it on the
                // next frame when they differ (never mutate it mid-Draw:
                // wasm text smear).
                if !self.scroll_animating()
                    && !self.chrome_sync_pending
                    && (self.active_chapter(cx) != self.chapter || self.rail_fill_stale(cx))
                {
                    self.request_chrome_sync(cx);
                }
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
        assert_eq!(section_from_hash("#weigh"), Some("weigh"));
        assert_eq!(section_from_hash("#9"), Some("start"));
        assert_eq!(section_from_hash("#10"), None);
        assert_eq!(section_from_hash("#"), None);
    }

    #[test]
    fn preview_parses_section_id() {
        let (_, section) = parse_preview("390x844:weigh");
        assert_eq!(section, Some("weigh"));
    }

    #[test]
    fn whatsapp_prefill_is_percent_encoded() {
        assert_eq!(url_encode("Moklanjo demo"), "Moklanjo%20demo");
        // The em dash is three UTF-8 bytes.
        assert_eq!(url_encode("a — b"), "a%20%E2%80%94%20b");
    }

    #[test]
    fn owner_switches_ship_closed() {
        // Agents never invent a number or open downloads / LAN claims.
        assert!(WHATSAPP_NUMBER.is_none());
        assert!(!DOWNLOADS_LIVE);
        assert!(!LAN_PILOT_PASSED);
    }

    #[test]
    fn phone_layout_hides_rail_names() {
        assert_eq!(Tier::Phone.bead(), (30.0, false));
        assert!(Tier::Desk.bead().1);
    }

    #[test]
    fn rail_fill_tracks_mark_between_chapters() {
        // Nine chapter tops spaced 1000 px; spy mark halfway through chapter 0 → Weigh.
        let tops: [f64; 9] = std::array::from_fn(|i| i as f64 * 1000.0);
        let mid_walkin = 500.0;
        let p = journey_progress_from(&tops, mid_walkin, false);
        // (0 + 0.5) / 8 = 0.0625 — fill has left the first bead toward Weigh.
        assert!((p - 0.0625).abs() < 1e-9, "got {p}");
        assert_eq!(active_chapter_from(&tops, mid_walkin, false, false), 0);

        let into_weigh = 1000.0;
        let p2 = journey_progress_from(&tops, into_weigh, false);
        assert!((p2 - 0.125).abs() < 1e-9, "got {p2}");
        assert_eq!(active_chapter_from(&tops, into_weigh, false, false), 1);
    }

    #[test]
    fn rail_stays_empty_when_chapters_not_laid_out_yet() {
        // Before layout, tops often collapse to the same Y — must not fill the rail.
        let stacked = [100.0; 9];
        assert_eq!(journey_progress_from(&stacked, 120.0, false), 0.0);
        // And must not treat a false "at end" as full when geometry is unknown.
        assert_eq!(journey_progress_from(&stacked, 120.0, true), 0.0);
    }

    #[test]
    fn pill_says_walk_in_before_chapters_are_laid_out() {
        // Nothing drawn yet: every top is 0, under the spy mark. The pill
        // read "9 / 9 · Start" on first load (2026-11-29 site test).
        let unlaid = [0.0; 9];
        assert_eq!(active_chapter_from(&unlaid, 72.0, false, false), 0);
        assert_eq!(active_chapter_from(&unlaid, 72.0, true, true), 0);
        // Laid out, at the top: Walk-in.
        let tops: [f64; 9] = std::array::from_fn(|i| 150.0 + i as f64 * 900.0);
        assert_eq!(active_chapter_from(&tops, 160.0, false, false), 0);
    }

    #[test]
    fn rail_fill_completes_when_scroll_ends_even_if_last_top_misses_mark() {
        // Start sits below the spy mark forever (short last chapter + footer).
        let tops: [f64; 9] = std::array::from_fn(|i| i as f64 * 1000.0);
        let mark_still_on_offline = 7000.0; // Offline top = 7000, Start = 8000
        let stuck = journey_progress_from(&tops, mark_still_on_offline, false);
        assert!(stuck < 1.0, "without end flag fill must not claim complete: {stuck}");
        assert_eq!(
            active_chapter_from(&tops, mark_still_on_offline, false, false),
            7,
            "spy still on Offline"
        );

        let done = journey_progress_from(&tops, mark_still_on_offline, true);
        assert_eq!(done, 1.0);
        assert_eq!(
            active_chapter_from(&tops, mark_still_on_offline, true, false),
            8
        );
        assert_eq!(
            active_chapter_from(&tops, mark_still_on_offline, false, true),
            8,
            "mid-viewport promote lights Start"
        );
    }

    #[test]
    fn rail_fill_never_goes_backwards_across_a_chapter_boundary() {
        let tops: [f64; 9] = std::array::from_fn(|i| i as f64 * 1000.0);
        let mut prev = 0.0;
        for mark in (0..=8000).step_by(50) {
            let p = journey_progress_from(&tops, mark as f64, false);
            assert!(p + 1e-12 >= prev, "progress went backwards at mark={mark}: {p} < {prev}");
            prev = p;
        }
        assert_eq!(journey_progress_from(&tops, 8000.0, false), 1.0);
        assert_eq!(journey_progress_from(&tops, 9000.0, true), 1.0);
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

