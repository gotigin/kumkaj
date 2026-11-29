//! A ticket in a script receipt printers have no letters for — Gujarati,
//! Hindi, Tamil, Arabic, Thai… — goes to a network printer as a picture:
//! each line shaped with the app's own Noto fonts (rustybuzz; bidi order
//! for Arabic and Urdu), drawn 1-bit and sent as ESC/POS raster (`GS v 0`).
//! Chinese, Japanese and Korean are not drawn here (their font is 19 MB):
//! those letters print as "?"; a system printer's driver prints them.

use ab_glyph_rasterizer::{Point, Rasterizer, point};
use rustybuzz::ttf_parser::{GlyphId, OutlineBuilder};
use rustybuzz::{Direction, Face, UnicodeBuffer};
use unicode_bidi::BidiInfo;

/// Dots across 58 mm paper (8 dots/mm); an 80 mm printer prints it too.
pub const PAPER_DOTS: usize = 384;
/// Most bytes of picture data in one `GS v 0` band: strictly under 3 KB.
pub const BAND_PAYLOAD_MAX: usize = 3 * 1024 - 1;

/// Rows per `GS v 0` command: a tall picture is several `GS v 0` bands in
/// one job (standard ESC/POS raster), each band's picture data under 3 KB.
pub fn band_rows(row_bytes: usize) -> usize {
    (BAND_PAYLOAD_MAX / row_bytes.max(1)).max(1)
}
/// Coverage from which a dot is black (a little under half: thermal heads
/// print thin strokes faint).
const INK: f32 = 0.45;

/// Dots of the picture in one px. A px is the standard pixel, 1/96 inch —
/// what every app means by a px (owner, 2026-11-15: "30px means 30px"; 18 px
/// is ordinary reading text). The picture has 576 dots per 80 mm (7.2 per
/// mm), so a size is the same on every content width, on screen and paper.
pub const PX_DOTS: f32 = 576.0 / 80.0 * 25.4 / 96.0;

/// A size in px, in the picture's dots.
pub fn px_dots(px: f32) -> f32 {
    px * PX_DOTS
}

/// Letter size, line pitch, baseline, side margin, and content width (dots).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RasterMetrics {
    pub em: f32,
    pub line: usize,
    pub baseline: f32,
    pub side: f32,
    /// Dots across the content. [`PAPER_DOTS`] is a 58 mm content width.
    pub width_dots: usize,
}

impl RasterMetrics {
    /// Built-in Standard (bill / OS document) metrics — generic product default.
    pub const fn standard() -> Self {
        Self {
            em: 20.0,
            line: 32,
            baseline: 22.0,
            side: 16.0,
            width_dots: PAPER_DOTS,
        }
    }

    /// Built-in narrow-slip metrics (legacy thermal default).
    pub const fn kot() -> Self {
        Self {
            em: 24.0,
            line: 36,
            baseline: 26.0,
            side: 4.0,
            width_dots: PAPER_DOTS,
        }
    }

    /// Page width in dots, a multiple of 8 so each raster row is whole bytes.
    pub fn page_dots(self) -> usize {
        let dots = if self.width_dots == 0 {
            PAPER_DOTS
        } else {
            self.width_dots
        };
        dots.max(8) & !7
    }
}

/// How the slip is drawn: Standard (bills) vs KOT (kitchen tickets).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlipStyle {
    /// Bill / office-like: slightly wider side margin, tighter line pitch.
    Standard,
    /// Ops / label slip: larger type, taller line pitch.
    Kot,
}

fn metrics(style: SlipStyle) -> RasterMetrics {
    match style {
        SlipStyle::Standard => RasterMetrics::standard(),
        SlipStyle::Kot => RasterMetrics::kot(),
    }
}


/// Fonts tried in order for each letter: Latin/Cyrillic/Greek first, then
/// every script the app's 110 language packs are written in — a bill or KOT
/// in any of them prints its words, never an empty box
/// (`every_language_prints_with_the_receipt_fonts`, locale.rs).
const FONTS: &[&[u8]] = &[
    include_bytes!("../resources/fonts/NotoSans-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansDevanagari-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansGujarati-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansBengali-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansTamil-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansTelugu-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansKannada-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansMalayalam-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansGurmukhi-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansOriya-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansArabic-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansThai-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansHebrew-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansSinhala-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansMyanmar-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansKhmer-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansLao-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansTibetan-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansEthiopic-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansThaana-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansGeorgian-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansArmenian-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansMeeteiMayek-Regular.ttf"),
    include_bytes!("../resources/fonts/NotoSansOlChiki-Regular.ttf"),
    // Chinese, Japanese, Korean: the everyday characters of each (and the
    // language packs' own words) — scripts/site-cjk-font.sh apps/<app>. The
    // screen does not load these (AppCJK, not AppCJK): they are only here.
    // Order is which face a Han character two of them share is drawn from.
    include_bytes!("../resources/fonts/AppCJK-SC.otf"),
    include_bytes!("../resources/fonts/AppCJK-TC.otf"),
    include_bytes!("../resources/fonts/AppCJK-JP.otf"),
    include_bytes!("../resources/fonts/AppCJK-KR.otf"),
];

pub(crate) fn faces() -> Vec<Face<'static>> {
    FONTS.iter().filter_map(|f| Face::from_slice(f, 0)).collect()
}

/// The ESC/POS bytes that print `text` as a picture (kitchen / KOT metrics).
pub fn escpos_picture(text: &str) -> Vec<u8> {
    escpos_picture_style(text, SlipStyle::Kot)
}

/// Standard (bill) raster ESC/POS job.
pub fn escpos_picture_standard(text: &str) -> Vec<u8> {
    escpos_picture_style(text, SlipStyle::Standard)
}

/// KOT raster ESC/POS job (same as [`escpos_picture`]).
pub fn escpos_picture_kot(text: &str) -> Vec<u8> {
    escpos_picture_style(text, SlipStyle::Kot)
}

/// The ESC/POS bytes that print `text` as a picture: reset, the picture in
/// bands, a few blank lines, cut.
pub fn escpos_picture_style(text: &str, style: SlipStyle) -> Vec<u8> {
    escpos_picture_metrics(text, &metrics(style))
}

/// ESC/POS raster using explicit metrics (custom formats).
pub fn escpos_picture_metrics(text: &str, m: &RasterMetrics) -> Vec<u8> {
    let (rows, height) = draw_metrics(text, m);
    pack_escpos_picture((rows, height), m.page_dots())
}

/// Label picture: the slip text, then Code 128 bars for `awb`.
pub fn escpos_label(text: &str, awb: &str, m: &RasterMetrics) -> Vec<u8> {
    let drawn = draw_label(text, awb, m);
    pack_escpos_picture(drawn, m.page_dots())
}

/// ESC/POS raster of drawn 1-bit rows `width_dots` wide ([`draw_lines`],
/// [`draw_metrics`]).
pub fn escpos_from_drawn(drawn: (Vec<u8>, usize), width_dots: usize) -> Vec<u8> {
    pack_escpos_picture(drawn, width_dots)
}

/// Drawn 1-bit rows `width` dots wide, laid with their left edge at dot `x`
/// (negative: starting past the left) on a line `roll` dots wide and cut at
/// its edges — a format's place across a wider or narrower ESC/POS roll.
pub fn place_drawn(drawn: (Vec<u8>, usize), width: usize, roll: usize, x: i64) -> (Vec<u8>, usize) {
    let (rows, height) = drawn;
    let rb = (width.max(8) & !7) / 8;
    let ob = (roll.max(8) & !7) / 8;
    let mut out = vec![0u8; ob * height];
    for y in 0..height {
        for d in 0..rb * 8 {
            if rows.get(y * rb + d / 8).is_none_or(|b| b & (0x80 >> (d % 8)) == 0) {
                continue;
            }
            let t = x + d as i64;
            if t < 0 || t >= (ob * 8) as i64 {
                continue;
            }
            let t = t as usize;
            out[y * ob + t / 8] |= 0x80 >> (t % 8);
        }
    }
    (out, height)
}

fn pack_escpos_picture(drawn: (Vec<u8>, usize), width_dots: usize) -> Vec<u8> {
    let (rows, height) = drawn;
    let row_bytes = (width_dots.max(8) & !7) / 8;
    let band = band_rows(row_bytes);
    let mut out = vec![0x1B, 0x40]; // ESC @: reset
    for top in (0..height).step_by(band) {
        let h = band.min(height - top);
        // GS v 0, normal size, width in bytes, height in dots (little-endian).
        out.extend_from_slice(&[
            0x1D,
            0x76,
            0x30,
            0x00,
            (row_bytes & 0xFF) as u8,
            (row_bytes >> 8) as u8,
            (h & 0xFF) as u8,
            (h >> 8) as u8,
        ]);
        out.extend_from_slice(&rows[top * row_bytes..(top + h) * row_bytes]);
    }
    // LF only (never CR — overstrike). Then the most common full-cut form.
    out.extend_from_slice(b"\n\n\n\n\n");
    out.extend_from_slice(&[0x1D, 0x56, 0x00]); // GS V 0: full cut
    out
}




/// `text` drawn with kitchen metrics.
pub fn draw(text: &str) -> (Vec<u8>, usize) {
    draw_style(text, SlipStyle::Kot)
}

/// `text` drawn `PAPER_DOTS` wide with a built-in style.
pub fn draw_style(text: &str, style: SlipStyle) -> (Vec<u8>, usize) {
    draw_metrics(text, &metrics(style))
}

/// `text` drawn `PAPER_DOTS` wide: packed rows (leftmost dot in the high
/// bit, 1 = black) and the height in dots.
enum Drawn {
    Glyphs(Vec<Placed>),
    Rule,
}

fn is_rule_line(line: &str) -> bool {
    let t = line.trim();
    t.chars().count() >= 4 && t.chars().all(|c| matches!(c, '-' | '_' | '─'))
}

pub fn draw_metrics(text: &str, src: &RasterMetrics) -> (Vec<u8>, usize) {
    // Type size, line spacing and baseline are px; the side margin is dots.
    let m = &RasterMetrics {
        em: px_dots(src.em),
        line: ((src.line.max(1) as f32) * PX_DOTS).round().max(1.0) as usize,
        baseline: px_dots(src.baseline),
        ..*src
    };
    let width = m.page_dots();
    let faces = faces();
    let room = width as f32 - 2.0 * m.side;
    let lines: Vec<Drawn> = text
        .lines()
        .flat_map(|l| {
            if is_rule_line(l) {
                vec![Drawn::Rule]
            } else {
                wrap(&faces, l, room, m)
                    .into_iter()
                    .map(Drawn::Glyphs)
                    .collect()
            }
        })
        .collect();
    let height = lines.len().max(1) * m.line;
    let mut dots = vec![false; width * height];
    for (i, line) in lines.iter().enumerate() {
        let baseline = (i * m.line) as f32 + m.baseline;
        match line {
            Drawn::Glyphs(glyphs) => {
                for g in glyphs {
                    stamp(&faces[g.face], g, baseline, m, width, &mut dots);
                }
            }
            Drawn::Rule => {
                let y0 = (baseline as usize)
                    .saturating_sub(2)
                    .min(height.saturating_sub(1));
                let x0 = (m.side as usize).min(width);
                let x1 = width.saturating_sub(m.side as usize).max(x0);
                for y in y0..y0.saturating_add(2).min(height) {
                    for x in x0..x1 {
                        dots[y * width + x] = true;
                    }
                }
            }
        }
    }
    pack_rows(&dots, width, height)
}

/// Slip text plus a Code 128 band. Empty `awb` leaves the slip unchanged.
pub fn draw_label(text: &str, awb: &str, m: &RasterMetrics) -> (Vec<u8>, usize) {
    let (mut rows, height) = draw_metrics(text, m);
    let awb = awb.trim();
    if awb.is_empty() {
        return (rows, height);
    }
    let width = m.page_dots();
    let row_bytes = width / 8;
    let bits: Vec<bool> = crate::labels::code128_modules(awb)
        .chars()
        .map(|c| c == '1')
        .collect();
    if bits.is_empty() {
        return (rows, height);
    }
    let room = width.saturating_sub((m.side as usize).saturating_mul(2)).max(8);
    let mod_w = (room / bits.len()).clamp(1, 4);
    let ink_w = mod_w.saturating_mul(bits.len()).min(room);
    let x0 = (m.side as usize) + room.saturating_sub(ink_w) / 2;
    let bar_h = 72usize;
    let mut extra = vec![0u8; row_bytes * bar_h];
    for (i, on) in bits.iter().enumerate() {
        if !on {
            continue;
        }
        let start = x0 + i * mod_w;
        for x in start..(start + mod_w).min(width) {
            for y in 0..bar_h {
                extra[y * row_bytes + x / 8] |= 0x80 >> (x % 8);
            }
        }
    }
    rows.extend_from_slice(&extra);
    (rows, height + bar_h)
}

fn pack_rows(dots: &[bool], width: usize, height: usize) -> (Vec<u8>, usize) {
    let row_bytes = width / 8;
    let mut rows = vec![0u8; row_bytes * height];
    for (i, _) in dots.iter().enumerate().filter(|(_, on)| **on) {
        rows[i / 8] |= 0x80 >> (i % 8);
    }
    (rows, height)
}

/// Letters of `text` no bundled font has (they print as "?").
pub fn missing_letters(text: &str) -> Vec<char> {
    let faces = faces();
    text.chars().filter(|&c| !drawable(&faces, c)).collect()
}

/// Scale factor when turning the 1-bit slip into a PNG for Standard
/// (office / PrintManager) printers — same Noto glyphs as thermal raster.
const DOCUMENT_PNG_SCALE: u32 = 3;

/// PNG of `text` drawn with Standard metrics and bundled Noto fonts.
/// Used for **every** Standard document job (Linux / Windows / Android) so
/// dish names never depend on the printer driver's fonts.
pub fn png_document(text: &str) -> Result<Vec<u8>, String> {
    png_metrics(text, &RasterMetrics::standard())
}

/// PNG of `text` with explicit metrics (custom formats).
pub fn png_metrics(text: &str, m: &RasterMetrics) -> Result<Vec<u8>, String> {
    png_from_dots(draw_metrics(text, m), m.page_dots())
}

/// PNG of a label: slip text and Code 128 bars, at the label content width.
pub fn png_label(text: &str, awb: &str, m: &RasterMetrics) -> Result<Vec<u8>, String> {
    png_from_dots(draw_label(text, awb, m), m.page_dots())
}

fn png_from_dots(drawn: (Vec<u8>, usize), width_dots: usize) -> Result<Vec<u8>, String> {
    let (rows, height) = drawn;
    let width = width_dots.max(8) & !7;
    let scale = DOCUMENT_PNG_SCALE;
    let w = (width as u32).saturating_mul(scale);
    let h = (height as u32).saturating_mul(scale).max(scale);
    let row_bytes = width / 8;
    let mut rgba = vec![255u8; (w as usize) * (h as usize) * 4];
    for y in 0..height {
        for x in 0..width {
            let on = rows[y * row_bytes + x / 8] & (0x80 >> (x % 8)) != 0;
            if !on {
                continue;
            }
            for dy in 0..scale {
                for dx in 0..scale {
                    let i = (((y as u32 * scale + dy) * w + x as u32 * scale + dx) * 4) as usize;
                    rgba[i] = 0;
                    rgba[i + 1] = 0;
                    rgba[i + 2] = 0;
                }
            }
        }
    }
    let img = image::RgbaImage::from_raw(w, h, rgba)
        .ok_or_else(|| "could not build bill image".to_string())?;
    let mut buf = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut buf, image::ImageFormat::Png)
        .map_err(|e| format!("PNG encode failed: {e}"))?;
    Ok(buf.into_inner())
}

/// One glyph placed on a line: which font, which glyph, where (dots from
/// the left margin; `dy` up from the baseline).
struct Placed {
    face: usize,
    glyph: u16,
    x: f32,
    dy: f32,
}

fn drawable(faces: &[Face], c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{200c}' | '\u{200d}') || faces.iter().any(|f| f.glyph_index(c).is_some())
}

/// `line` laid out, broken at spaces into as many lines as `room` needs.
fn wrap(faces: &[Face], line: &str, room: f32, m: &RasterMetrics) -> Vec<Vec<Placed>> {
    let (placed, width) = layout(faces, line, m);
    if width <= room {
        return vec![placed];
    }
    let mut out = Vec::new();
    let mut current = String::new();
    for word in line.split(' ') {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if !current.is_empty() && layout(faces, &candidate, m).1 > room {
            out.push(layout(faces, &current, m).0);
            current = word.to_string();
        } else {
            current = candidate;
        }
    }
    out.push(layout(faces, &current, m).0);
    out
}

/// One line shaped left to right as it will be seen: bidi runs in visual
/// order, each split by font and shaped; returns the glyphs and the width.
fn layout(faces: &[Face], line: &str, m: &RasterMetrics) -> (Vec<Placed>, f32) {
    let line: String = line
        .chars()
        .map(|c| match c {
            '\t' => ' ',
            c if drawable(faces, c) => c,
            _ => '?',
        })
        .collect();
    let bidi = BidiInfo::new(&line, None);
    let runs: Vec<(std::ops::Range<usize>, bool)> = match bidi.paragraphs.first() {
        Some(para) if bidi.has_rtl() => {
            let (levels, runs) = bidi.visual_runs(para, para.range.clone());
            runs.into_iter()
                .map(|r| {
                    let rtl = levels[r.start].is_rtl();
                    (r, rtl)
                })
                .collect()
        }
        _ => vec![(0..line.len(), false)],
    };
    let mut placed = Vec::new();
    let mut pen = 0.0f32;
    let han = han_face_for(faces, &line);
    for (range, rtl) in runs {
        let mut pieces = font_runs(faces, &line[range], han);
        if rtl {
            pieces.reverse();
        }
        for (face, piece) in pieces {
            let mut buf = UnicodeBuffer::new();
            buf.push_str(piece);
            buf.set_direction(if rtl {
                Direction::RightToLeft
            } else {
                Direction::LeftToRight
            });
            buf.guess_segment_properties();
            let shaped = rustybuzz::shape(&faces[face], &[], buf);
            let scale = m.em / faces[face].units_per_em() as f32;
            for (info, pos) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
                placed.push(Placed {
                    face,
                    glyph: info.glyph_id as u16,
                    x: pen + pos.x_offset as f32 * scale,
                    dy: pos.y_offset as f32 * scale,
                });
                pen += pos.x_advance as f32 * scale;
            }
        }
    }
    (placed, pen)
}

/// The four CJK faces are the last four of `FONTS`: Simplified, Traditional,
/// Japanese, Korean (AppCJK-*.otf). A Han character the languages share is
/// one code point drawn with a different shape in each, so the face that
/// draws a line's Han characters follows the line: kana → Japanese, Hangul →
/// Korean, a character only Traditional has → Traditional, else Simplified
/// (the first face with the glyph, as before). `None` when the line has no
/// Han character or the chain carries no CJK faces.
fn han_face_for(faces: &[Face], line: &str) -> Option<usize> {
    let n = faces.len();
    if n < 4 || !line.chars().any(is_han) {
        return None;
    }
    let (tc, jp, kr) = (n - 3, n - 2, n - 1);
    if line.chars().any(|c| matches!(c, '\u{3040}'..='\u{30FF}')) {
        return Some(jp);
    }
    if line.chars().any(|c| matches!(c, '\u{1100}'..='\u{11FF}' | '\u{3130}'..='\u{318F}' | '\u{AC00}'..='\u{D7AF}')) {
        return Some(kr);
    }
    let sc = n - 4;
    if line.chars().any(|c| is_han(c) && faces[sc].glyph_index(c).is_none() && faces[tc].glyph_index(c).is_some()) {
        return Some(tc);
    }
    None
}

fn is_han(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}')
}

/// `text` cut into pieces each drawn by one font (logical order). Spaces
/// and joiners stay with the piece they are in. `han`: the face the line's
/// Han characters take when it has them ([`han_face_for`]).
fn font_runs<'s>(faces: &[Face], text: &'s str, han: Option<usize>) -> Vec<(usize, &'s str)> {
    let mut runs = Vec::new();
    let mut start = 0;
    let mut current: Option<usize> = None;
    for (i, c) in text.char_indices() {
        let neutral = c.is_whitespace() || matches!(c, '\u{200c}' | '\u{200d}');
        let face = han
            .filter(|&h| is_han(c) && faces[h].glyph_index(c).is_some())
            .or_else(|| current.filter(|&f| neutral || faces[f].glyph_index(c).is_some()))
            .or_else(|| faces.iter().position(|f| f.glyph_index(c).is_some()))
            .unwrap_or(0);
        match current {
            Some(f) if f != face => {
                runs.push((f, &text[start..i]));
                start = i;
                current = Some(face);
            }
            Some(_) => {}
            None => current = Some(face),
        }
    }
    if let Some(f) = current {
        runs.push((f, &text[start..]));
    }
    runs
}

enum Seg {
    Line(Point, Point),
    Quad(Point, Point, Point),
    Cubic(Point, Point, Point, Point),
}

/// A glyph's outline in dots on the page.
struct Outline {
    scale: f32,
    x: f32,
    y: f32,
    start: Point,
    last: Point,
    segs: Vec<Seg>,
}

impl Outline {
    fn at(&self, x: f32, y: f32) -> Point {
        point(self.x + x * self.scale, self.y - y * self.scale)
    }
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.start = self.at(x, y);
        self.last = self.start;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.at(x, y);
        self.segs.push(Seg::Line(self.last, p));
        self.last = p;
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (c, p) = (self.at(x1, y1), self.at(x, y));
        self.segs.push(Seg::Quad(self.last, c, p));
        self.last = p;
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (c1, c2, p) = (self.at(x1, y1), self.at(x2, y2), self.at(x, y));
        self.segs.push(Seg::Cubic(self.last, c1, c2, p));
        self.last = p;
    }
    fn close(&mut self) {
        if self.last != self.start {
            self.segs.push(Seg::Line(self.last, self.start));
        }
        self.last = self.start;
    }
}

/// Ink one glyph onto `dots` (`PAPER_DOTS` wide), clipped to the page.
fn stamp(face: &Face, g: &Placed, baseline: f32, m: &RasterMetrics, width: usize, dots: &mut [bool]) {
    let mut outline = Outline {
        scale: m.em / face.units_per_em() as f32,
        x: m.side + g.x,
        y: baseline - g.dy,
        start: point(0.0, 0.0),
        last: point(0.0, 0.0),
        segs: Vec::new(),
    };
    if face.outline_glyph(GlyphId(g.glyph), &mut outline).is_none() || outline.segs.is_empty() {
        return; // a space, or a glyph with no outline
    }
    let points = outline.segs.iter().flat_map(|s| match s {
        Seg::Line(a, b) => vec![*a, *b],
        Seg::Quad(a, b, c) => vec![*a, *b, *c],
        Seg::Cubic(a, b, c, d) => vec![*a, *b, *c, *d],
    });
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in points {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    let (left, top) = (x0.floor(), y0.floor());
    let (w, h) = ((x1.ceil() - left) as usize + 1, (y1.ceil() - top) as usize + 1);
    let shift = |p: &Point| point(p.x - left, p.y - top);
    let mut raster = Rasterizer::new(w, h);
    for s in &outline.segs {
        match s {
            Seg::Line(a, b) => raster.draw_line(shift(a), shift(b)),
            Seg::Quad(a, b, c) => raster.draw_quad(shift(a), shift(b), shift(c)),
            Seg::Cubic(a, b, c, d) => raster.draw_cubic(shift(a), shift(b), shift(c), shift(d)),
        }
    }
    if width == 0 || dots.is_empty() {
        return;
    }
    let height = dots.len() / width;
    raster.for_each_pixel_2d(|x, y, coverage| {
        let (px, py) = (left as i64 + x as i64, top as i64 + y as i64);
        if coverage >= INK && (0..width as i64).contains(&px) && (0..height as i64).contains(&py) {
            dots[py as usize * width + px as usize] = true;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ink(rows: &[u8]) -> u32 {
        rows.iter().map(|b| b.count_ones()).sum()
    }

    #[test]
    fn every_language_the_app_speaks_can_be_printed() {
        // A dish name or label in each script the shipped languages use —
        // Chinese, Japanese and Korean too (AppCJK-*.otf, 2026-11-28).
        for sample in [
            "Paneer Tikka x 2 — ₹480",
            "दाल मखनी",
            "ખીચડી કઢી",
            "মাছের ঝোল",
            "சாம்பார் சாதம்",
            "పులిహోర",
            "ಬಿಸಿ ಬೇಳೆ ಬಾತ್",
            "അവിയൽ",
            "ਸਰ੍ਹੋਂ ਦਾ ਸਾਗ",
            "ଦାଲମା",
            "چکن بریانی",
            "شاورما دجاج",
            "ข้าวผัด",
            "Борщ",
            "Phở bò",
            "Çay · Ağustos",
            "宫保鸡丁 炒饭",
            "宮保雞丁 炒飯",
            "かつ丼 ラーメン",
            "김치찌개 비빔밥",
            "שווארמה",
            "ጥብስ",
        ] {
            assert!(missing_letters(sample).is_empty(), "{sample}: {:?}", missing_letters(sample));
            let (rows, height) = draw(sample);
            // Type is px: whole lines of `line` px each (it may wrap).
            let line = ((metrics(SlipStyle::Kot).line as f32) * PX_DOTS).round() as usize;
            assert_eq!(height % line, 0, "{sample}: whole lines");
            assert!(ink(&rows) > 150, "{sample} left ink on the paper");
        }
        // What no font here holds is still reported, not drawn as a guess.
        assert_eq!(missing_letters("炒\u{13000}饭"), vec!['\u{13000}']);
    }

    #[test]
    fn a_long_line_wraps_inside_the_paper() {
        let line = "2 x ખીચડી કઢી with extra ghee and papad on the side, no onion";
        let (rows, height) = draw(line);
        let line_h = metrics(SlipStyle::Kot).line;
        assert!(height >= 2 * line_h, "wrapped onto more lines");
        // Nothing drawn in the last dot column: the text stayed inside.
        let row_bytes = PAPER_DOTS / 8;
        assert!((0..height).all(|y| rows[y * row_bytes + row_bytes - 1] & 1 == 0));
    }

    #[test]
    fn right_to_left_text_starts_at_the_left_margin_like_any_line() {
        // "Shawarma 2" in Arabic: read right to left, so the digit — last
        // in reading order — is drawn first, at the left margin.
        let faces = faces();
        let m = metrics(SlipStyle::Kot);
        let (placed, width) = layout(&faces, "شاورما 2", &m);
        assert!(width > 0.0);
        let arabic = faces.iter().position(|f| f.glyph_index('ش').is_some()).unwrap();
        assert_eq!(placed.first().map(|g| g.face), Some(0), "the digit, in the Latin font, comes first");
        assert!(placed.first().is_some_and(|g| g.x < 1.0));
        assert_eq!(placed.last().map(|g| g.face), Some(arabic));
    }

    #[test]
    fn every_script_a_bill_can_be_in_prints_real_glyphs_not_empty_boxes() {
        let faces = faces();
        let m = metrics(SlipStyle::Standard);
        for (script, line) in [
            ("Hebrew", "סך הכל 2 × שווארמה"),
            ("Sinhala", "මුළු එකතුව"),
            ("Burmese", "စုစုပေါင်း"),
            ("Khmer", "សរុប"),
            ("Lao", "ລວມທັງໝົດ"),
            ("Tibetan", "བསྡོམས་པ།"),
            ("Amharic", "ጠቅላላ"),
            ("Dhivehi", "ޖުމްލަ"),
            ("Georgian", "ჯამი"),
            ("Armenian", "Ընդամենը"),
            ("Meetei", "ꯀꯨꯝꯄꯥꯛ"),
            ("Santali", "ᱡᱷᱚᱛᱚ"),
            ("Chinese", "合计 宫保鸡丁"),
            ("Traditional", "合計 宮保雞丁"),
            ("Japanese", "合計 かつ丼 ラーメン"),
            ("Korean", "합계 김치찌개"),
        ] {
            let (placed, width) = layout(&faces, line, &m);
            assert!(width > 0.0, "{script}: nothing laid out");
            assert!(!placed.is_empty(), "{script}: no glyphs");
            assert!(
                placed.iter().all(|g| g.glyph != 0),
                "{script}: {line:?} has an empty-box glyph (.notdef)"
            );
        }
    }

    /// A Han character shared by Chinese, Japanese and Korean is one code
    /// point with a different shape in each: a line takes the CJK face of its
    /// own language (kana → Japanese, Hangul → Korean, a Traditional-only
    /// character → Traditional), not always the first face that has it.
    #[test]
    fn a_han_character_is_drawn_in_the_face_of_its_lines_language() {
        let faces = faces();
        let n = faces.len();
        let (sc, tc, jp, kr) = (n - 4, n - 3, n - 2, n - 1);
        assert_eq!(han_face_for(&faces, "Tea 2"), None);
        assert_eq!(han_face_for(&faces, "宫保鸡丁"), None, "Simplified: the first face, as before");
        assert_eq!(han_face_for(&faces, "宮保雞丁"), Some(tc));
        assert_eq!(han_face_for(&faces, "直 かつ丼"), Some(jp));
        assert_eq!(han_face_for(&faces, "김치 直"), Some(kr));
        let m = metrics(SlipStyle::Standard);
        let used = |line: &str| -> std::collections::BTreeSet<usize> {
            layout(&faces, line, &m).0.iter().map(|g| g.face).collect()
        };
        assert!(used("直 かつ丼").contains(&jp) && !used("直 かつ丼").contains(&sc), "{:?}", used("直 かつ丼"));
        assert!(used("直 炒饭").contains(&sc), "{:?}", used("直 炒饭"));
        assert!(used("宮保雞丁 直").contains(&tc));
    }

    /// Opt-in: draw a sample ticket to look at (`KUMKAJ_RASTER_OUT=x.pbm`).
    #[test]
    #[ignore]
    fn draw_a_sample_ticket_to_look_at() {
        let Some(out) = std::env::var_os("KUMKAJ_RASTER_OUT") else { return };
        let ticket = "KOT — KITCHEN ORDER\nKOT No: 12\nTable: D3 · By: Ramesh\n--------------------------------\n2 x ખીચડી કઢી\n1 x दाल मखनी (कम तीखा)\n3 x சாம்பார் சாதம்\n1 x চিকেন বিরিয়ানি\n2 x چکن بریانی\n1 x Paneer Tikka — ₹240\n--------------------------------";
        let (rows, height) = draw(ticket);
        let mut pbm = format!("P4\n{PAPER_DOTS} {height}\n").into_bytes();
        pbm.extend_from_slice(&rows);
        std::fs::write(out, pbm).unwrap();
    }

    #[test]
    fn document_png_embeds_indic_not_boxes() {
        let png = png_document("ખીચડી  1 x Rs.80\nTotal Rs.80\n").unwrap();
        assert!(png.starts_with(b"\x89PNG"), "must be a PNG");
        assert!(png.len() > 500, "expected real ink, got {} bytes", png.len());
    }

    #[test]
    fn the_picture_goes_in_bands_a_printer_can_hold() {
        let ticket = "ખીચડી\n".repeat(10);
        let (_, height) = draw(&ticket);
        let job = escpos_picture(&ticket);
        assert_eq!(&job[..2], &[0x1B, 0x40]);
        let headers = job.windows(4).filter(|w| *w == [0x1D, 0x76, 0x30, 0x00]).count();
        assert_eq!(headers, height.div_ceil(band_rows(PAPER_DOTS / 8)));
        assert!(job.ends_with(&[0x1D, 0x56, 0x00]));
        let row_bytes = PAPER_DOTS / 8;
        assert_eq!(job.len(), 2 + headers * 8 + height * row_bytes + 4 + 4);
    }

}
