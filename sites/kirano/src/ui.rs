// kirano.shop — one Makepad 2 `script_mod!` (included from main.rs).
// Story: apps/kirano/docs/KIRANO_WEBSITE.md §2 (Phase 1 grocery counter).
// Palette: docs/DESIGN.md "Color tokens — Kirano".
// Copied from sites/khaynjo and diverged: warm cream ground, orange chrome,
// leaf-green accents, rounded Baloo type. No Floor / Kitchen / KOT / tables.
// One scrolling page (was a SlidesView deck); `page` is the selection root.
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    // ---- Tokens (Kirano icon / DESIGN.md) ---------------------------
    let Cream = #xFDF7EA
    let Well = #xFFFFFF
    let WellWarm = #xFCE1B4
    let WellDeep = #xF5D090
    let WellLine = #xE8CFA0
    let Ink = #x031303
    let Muted = #x1C460E
    let Hint = #x56575D
    let Orange = #xCD380E
    let OrangeHover = #xF96303
    let OrangeDeep = #xA82E0A
    let Accent = #xF96303
    let Leaf = #x1C460E
    let LeafSoft = #xA7A536
    let Paper = #xFFFDF8
    let BillFill = #xE8F5D8
    let BillLine = #x1C460E

    // ---- Type: Baloo 2, IBM Plex, Liberation Mono --------------------
    // English chrome only — Indic faces stay out of first paint.
    let DisplayFont = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/Baloo2-Variable.ttf") asc: 0.0 desc: 0.0 weight: 720.0}
        ui := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-SemiBold.ttf") asc: -0.1 desc: 0.0}
    }
    let StrongFont = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-SemiBold.ttf") asc: -0.1 desc: 0.0}
    }
    let TextFont = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
    }
    let TicketFont = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/LiberationMono-Regular.ttf") asc: 0.0 desc: 0.0}
        ui := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
    }
    // ---- Script faces for translated copy (sites/_shared/i18n/site_i18n.rs).
    // One family per script: the Latin UI face, then that script's Noto face.
    // Only the hidden prototypes below use them, so a family (and its files)
    // loads only when a visitor picks a language in that script; the walker
    // gives keyed widgets the family and restores their own for Latin.
    // Faces are cut to the packs' characters at stage time (subset-fonts.sh);
    // SiteCJK-*.otf come from scripts/site-cjk-font.sh.
    let UiCyrillic = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
    }
    let UiGreek = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
    }
    let UiDevanagari = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansDevanagari-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiBengali = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansBengali-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiGurmukhi = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansGurmukhi-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiGujarati = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansGujarati-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiOriya = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansOriya-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiTamil = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansTamil-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiTelugu = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansTelugu-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiKannada = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansKannada-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiMalayalam = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansMalayalam-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiSinhala = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansSinhala-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiArabic = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansArabic-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiHebrew = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansHebrew-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiThaana = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansThaana-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiTibetan = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSerifTibetan-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiOlChiki = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansOlChiki-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiMeetei = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansMeeteiMayek-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiThai = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansThai-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiLao = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansLao-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiKhmer = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansKhmer-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiMyanmar = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansMyanmar-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiEthiopic = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansEthiopic-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiArmenian = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansArmenian-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiGeorgian = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSansGeorgian-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    let UiCjkSc = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/SiteCJK-SC.otf") asc: 0.0 desc: 0.0}
    }
    let UiCjkTc = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/SiteCJK-TC.otf") asc: 0.0 desc: 0.0}
    }
    let UiCjkJp = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/SiteCJK-JP.otf") asc: 0.0 desc: 0.0}
    }
    let UiCjkKr = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/SiteCJK-KR.otf") asc: 0.0 desc: 0.0}
    }
    let UiLatinExt = FontFamily{
        latin := FontMember{res: crate_resource("self:resources/fonts/IBMPlexSans-Text.ttf") asc: -0.1 desc: 0.0}
        script := FontMember{res: crate_resource("self:resources/fonts/NotoSans-Regular.ttf") asc: 0.0 desc: 0.0}
    }
    // Top-bar language chip (EN / HI / UR …): opens the 115-language picker
    // (lang-nav.js via #lang); main.rs paints the code of the shown language.
    let LangChip = Button{
        width: Fit height: 40
        padding: Inset{left: 12. right: 12. top: 0. bottom: 0.}
        align: Align{x: 0.5 y: 0.5}
        grab_key_focus: false
        reset_hover_on_click: true
        label_walk: Walk{width: Fit height: Fit}
        icon_walk: Walk{width: 0. height: 0.}
        draw_bg +: {
            color: #xFFFFFF26
            color_hover: #xFFFFFF40
            color_down: #xFFFFFF1A
            color_focus: #xFFFFFF26
            color_2: #xFFFFFF26
            color_2_hover: #xFFFFFF40
            color_2_down: #xFFFFFF1A
            color_2_focus: #xFFFFFF26
            border_color: #xFFFFFFB3
            border_color_hover: #xFFFFFFFF
            border_color_down: #xFFFFFFB3
            border_color_focus: #xFFFFFFB3
            border_radius: 20.
            border_size: 1.
        }
        draw_text +: {
            color: #xFFFFFF
            color_hover: #xFFFFFF
            color_down: #xFFFFFF
            color_focus: #xFFFFFF
            text_style: theme.font_bold{font_family: StrongFont font_size: 13.}
        }
    }

    mod.widgets.Label.draw_text.sdf_luma_bias = 0.0
    mod.widgets.Button.draw_text.sdf_luma_bias = 0.0
    mod.widgets.Markdown.draw_text.sdf_luma_bias = 0.0

    mod.widgets.Label.draw_text.text_style.font_family = TextFont
    mod.widgets.Button.draw_text.text_style.font_family = TextFont
    mod.widgets.Markdown.text_style_normal.font_family = TextFont
    mod.widgets.Markdown.text_style_italic.font_family = TextFont
    mod.widgets.Markdown.text_style_bold.font_family = StrongFont
    mod.widgets.Markdown.text_style_bold_italic.font_family = StrongFont
    mod.widgets.TextFlow.text_style_normal.font_family = TextFont
    mod.widgets.TextFlow.text_style_italic.font_family = TextFont
    mod.widgets.TextFlow.text_style_bold.font_family = StrongFont
    mod.widgets.TextFlow.text_style_bold_italic.font_family = StrongFont

    // Selection band (#A7A536 / DESIGN.md — Kirano). draw_selection.color is
    // what TextFlow paints (not draw_block.selection_color).
    mod.widgets.TextFlow.draw_selection.color = #xA7A536FF
    mod.widgets.Markdown.draw_selection.color = #xA7A536FF
    // Text selection (DESIGN.md § Text selection & copy — same model as the
    // app): every Markdown block selects on its own; the `page` root adds
    // Ctrl/Cmd+A, Copy of all and the right-click Copy / Select all menu.
    // Tap targets (bill toy, buttons) and chrome labels keep `selectable: false`.
    mod.widgets.TextFlow.selectable = true
    mod.widgets.Markdown.selectable = true

    let Eyebrow = Markdown{
        selectable: true
        height: Fit
        paragraph_spacing: 0.
        pre_code_spacing: 0.
        draw_selection +: { color: #xA7A536FF }
        draw_block +: { selection_color: #xA7A536FF }
        width: Fill
        padding: 0.
        font_color: Accent
        font_size: 13.
        text_style_normal: theme.font_bold{font_family: StrongFont font_size: 13. line_spacing: 1.2}
        text_style_bold: theme.font_bold{font_family: StrongFont font_size: 13. line_spacing: 1.2}
        draw_text +: {
            color: Accent
            text_style: theme.font_bold{font_family: StrongFont font_size: 13. line_spacing: 1.2}
        }
    }
    let Headline = Markdown{
        selectable: true
        height: Fit
        paragraph_spacing: 0.
        pre_code_spacing: 0.
        draw_selection +: { color: #xA7A536FF }
        draw_block +: { selection_color: #xA7A536FF }
        width: Fill
        padding: 0.
        font_color: Leaf
        font_size: 48.
        text_style_normal: theme.font_bold{font_family: DisplayFont font_size: 48. line_spacing: 0.72}
        text_style_bold: theme.font_bold{font_family: DisplayFont font_size: 48. line_spacing: 0.72}
        draw_text +: {
            color: Leaf
            text_style: theme.font_bold{font_family: DisplayFont font_size: 48. line_spacing: 0.72}
        }
    }
    let Lede = Markdown{
        selectable: true
        height: Fit
        paragraph_spacing: 0.
        pre_code_spacing: 0.
        draw_selection +: { color: #xA7A536FF }
        draw_block +: { selection_color: #xA7A536FF }
        width: Fill
        padding: 0.
        font_color: Hint
        font_size: 19.
        text_style_normal: theme.font_regular{font_family: TextFont font_size: 19. line_spacing: 1.45}
        draw_text +: {
            color: Hint
            text_style: theme.font_regular{font_family: TextFont font_size: 19. line_spacing: 1.45}
        }
    }
    let Body = Markdown{
        selectable: true
        height: Fit
        paragraph_spacing: 0.
        pre_code_spacing: 0.
        draw_selection +: { color: #xA7A536FF }
        draw_block +: { selection_color: #xA7A536FF }
        width: Fill
        padding: 0.
        font_color: Hint
        font_size: 15.5
        text_style_normal: theme.font_regular{font_family: TextFont font_size: 15.5 line_spacing: 1.45}
        draw_text +: {
            color: Hint
            text_style: theme.font_regular{font_family: TextFont font_size: 15.5 line_spacing: 1.45}
        }
    }
    let Strong = Markdown{
        selectable: true
        height: Fit
        paragraph_spacing: 0.
        pre_code_spacing: 0.
        draw_selection +: { color: #xA7A536FF }
        draw_block +: { selection_color: #xA7A536FF }
        width: Fill
        padding: 0.
        font_color: Ink
        font_size: 16.
        text_style_normal: theme.font_bold{font_family: StrongFont font_size: 16. line_spacing: 1.25}
        text_style_bold: theme.font_bold{font_family: StrongFont font_size: 16. line_spacing: 1.25}
        draw_text +: {
            color: Ink
            text_style: theme.font_bold{font_family: StrongFont font_size: 16. line_spacing: 1.25}
        }
    }
    let Small = Markdown{
        selectable: true
        height: Fit
        paragraph_spacing: 0.
        pre_code_spacing: 0.
        draw_selection +: { color: #xA7A536FF }
        draw_block +: { selection_color: #xA7A536FF }
        width: Fill
        padding: 0.
        font_color: Hint
        font_size: 13.
        text_style_normal: theme.font_regular{font_family: TextFont font_size: 13. line_spacing: 1.4}
        draw_text +: {
            color: Hint
            text_style: theme.font_regular{font_family: TextFont font_size: 13. line_spacing: 1.4}
        }
    }
    let TicketRule = View{
        width: Fill height: 9
        show_bg: true
        draw_bg +: {
            pixel: fn() {
                let x = self.pos.x * self.rect_size.x
                let y = self.pos.y * self.rect_size.y
                let dash = step(0.45, fract(x / 7.0))
                let row = 1.0 - step(1.2, abs(y - 4.5))
                let a = dash * row * 0.75
                return vec4(vec3(0.012, 0.075, 0.012) * a, a)
            }
        }
    }
    let Ticket = Markdown{
        selectable: true
        height: Fit
        paragraph_spacing: 0.
        pre_code_spacing: 0.
        draw_selection +: { color: #xA7A536FF }
        draw_block +: { selection_color: #xA7A536FF }
        width: Fill
        padding: 0.
        font_color: Ink
        font_size: 14.
        text_style_normal: theme.font_regular{font_family: TicketFont font_size: 14. line_spacing: 1.35}
        draw_text +: {
            color: Ink
            text_style: theme.font_regular{font_family: TicketFont font_size: 14. line_spacing: 1.35}
        }
    }

    // Footer brand/product names: same face as Small on the deep band.
    let FooterBrandMark = Button{
        width: Fit height: Fit
        padding: 0.
        align: Align{x: 0.0 y: 0.5}
        grab_key_focus: false
        reset_hover_on_click: true
        label_walk: Walk{width: Fit height: Fit}
        icon_walk: Walk{width: 0. height: 0.}
        draw_bg +: {
            color: #x00000000
            color_hover: #x00000000
            color_down: #x00000000
            color_focus: #x00000000
            color_2: #x00000000
            color_2_hover: #x00000000
            color_2_down: #x00000000
            color_2_focus: #x00000000
            border_color: #x00000000
            border_radius: 0.
            border_size: 0.
        }
        draw_text +: {
            color: Hint
            color_hover: #xFFFFFF
            color_down: #xFFFFFF
            color_focus: Hint
            text_style: theme.font_regular{font_family: TextFont font_size: 13. line_spacing: 1.4}
        }
    }
    let FooterBrandSep = Markdown{
        selectable: false
        width: Fit height: Fit
        padding: 0.
        paragraph_spacing: 0.
        pre_code_spacing: 0.
        body: " · "
        font_color: Hint
        font_size: 13.
        text_style_normal: theme.font_regular{font_family: TextFont font_size: 13. line_spacing: 1.4}
        draw_text +: {
            color: Hint
            text_style: theme.font_regular{font_family: TextFont font_size: 13. line_spacing: 1.4}
        }
    }
    let GhostBtn = Button{
        width: Fit height: Fit
        padding: Inset{left: 16. right: 16. top: 10. bottom: 10.}
        align: Align{x: 0.5 y: 0.5}
        grab_key_focus: false
        reset_hover_on_click: true
        label_walk: Walk{width: Fit height: Fit margin: Inset{left: 2. right: 2.}}
        icon_walk: Walk{width: 0. height: 0.}
        draw_bg +: {
            color: #x00000000
            color_hover: WellDeep
            color_down: WellWarm
            color_focus: #x00000000
            color_2: #x00000000
            color_2_hover: WellDeep
            color_2_down: WellWarm
            color_2_focus: #x00000000
            border_color: WellLine
            border_color_hover: #xD9B878
            border_color_down: #xD9B878
            border_color_focus: WellLine
            border_radius: 10.
            border_size: 1.
        }
        draw_text +: {
            color: Ink
            color_hover: Ink
            color_down: Ink
            color_focus: Ink
            text_style: theme.font_bold{font_family: StrongFont font_size: 13.5}
        }
    }

    let PrimaryBtn = Button{
        width: Fit height: Fit
        padding: Inset{left: 22. right: 22. top: 14. bottom: 14.}
        align: Align{x: 0.5 y: 0.5}
        grab_key_focus: false
        reset_hover_on_click: true
        label_walk: Walk{width: Fit height: Fit margin: Inset{left: 2. right: 2.}}
        icon_walk: Walk{width: 0. height: 0.}
        draw_bg +: {
            color: Orange
            color_hover: OrangeHover
            color_down: OrangeDeep
            color_focus: Orange
            color_2: Orange
            color_2_hover: OrangeHover
            color_2_down: OrangeDeep
            color_2_focus: Orange
            border_color: Orange
            border_radius: 14.
            border_size: 0.
        }
        draw_text +: {
            color: #xFFFFFF
            color_hover: #xFFFFFF
            color_down: #xFFFFFF
            color_focus: #xFFFFFF
            text_style: theme.font_bold{font_family: StrongFont font_size: 15.5}
        }
    }
    let SecondaryBtn = Button{
        width: Fit height: Fit
        padding: Inset{left: 20. right: 20. top: 13. bottom: 13.}
        align: Align{x: 0.5 y: 0.5}
        grab_key_focus: false
        reset_hover_on_click: true
        label_walk: Walk{width: Fit height: Fit margin: Inset{left: 2. right: 2.}}
        icon_walk: Walk{width: 0. height: 0.}
        draw_bg +: {
            color: WellDeep
            color_hover: WellWarm
            color_down: #xE8C070
            color_focus: WellDeep
            color_2: WellDeep
            color_2_hover: WellWarm
            color_2_down: #xE8C070
            color_2_focus: WellDeep
            border_color: #xD9B878
            border_color_hover: #xD9B878
            border_color_down: #xD9B878
            border_color_focus: #xD9B878
            border_radius: 14.
            border_size: 1.
        }
        draw_text +: {
            color: Ink
            color_hover: Ink
            color_down: Ink
            color_focus: Ink
            text_style: theme.font_bold{font_family: StrongFont font_size: 15.5}
        }
    }
    let HitBtn = Button{
        width: Fill height: Fill
        padding: 0.
        text: ""
        grab_key_focus: false
        reset_hover_on_click: true
        label_walk: Walk{width: 0. height: 0.}
        icon_walk: Walk{width: 0. height: 0.}
        draw_bg +: {
            color: #x00000000
            color_hover: #x00000000
            color_down: #x00000000
            color_focus: #x00000000
            color_2: #x00000000
            color_2_hover: #x00000000
            color_2_down: #x00000000
            color_2_focus: #x00000000
            border_color: #x00000000
            border_size: 0.
        }
        draw_text +: {
            color: #x00000000
            color_hover: #x00000000
            color_down: #x00000000
            color_focus: #x00000000
        }
    }

    let Chapter = View{
        width: Fill height: Fit
        flow: Down
        spacing: 20
        align: Align{x: 0.0 y: 0.0}
        padding: Inset{left: 64. right: 64. top: 30. bottom: 36.}
        show_bg: true
        draw_bg +: {
            pixel: fn() {
                let aspect = self.rect_size.x / max(1.0, self.rect_size.y)
                let d = length(vec2((self.pos.x - 0.12) * aspect, self.pos.y - 0.0))
                let lamp = 1.0 - smoothstep(0.0, 1.25, d)
                let base = mix(vec3(0.992, 0.969, 0.918), vec3(0.973, 0.925, 0.820), self.pos.y)
                let warm = mix(base, vec3(0.988, 0.882, 0.706), lamp * 0.45)
                let y = (1.0 - self.pos.y) * self.rect_size.y
                let runner = 1.0 - step(5.0, y)
                return vec4(mix(warm, vec3(0.804, 0.220, 0.055), runner), 1.0)
            }
        }
    }

    let WarmCard = RoundedView{
        width: Fill height: Fit
        flow: Down
        spacing: 10
        padding: Inset{left: 20. right: 20. top: 18. bottom: 20.}
        draw_bg +: {
            color: Well
            border_color: WellLine
            border_size: 1.
            border_radius: 18.
        }
    }
    let ExampleTag = RoundedView{
        width: Fit height: Fit
        padding: Inset{left: 10. right: 10. top: 4. bottom: 5.}
        draw_bg +: {color: WellWarm border_radius: 10.}
        Markdown{
            selectable: true
            // Fit, like the pill around it: with no width the text took Fill
            // inside a Fit pill and collapsed to an empty sliver.
            width: Fit height: Fit
            paragraph_spacing: 0.
            pre_code_spacing: 0.
            draw_selection +: { color: #xA7A536FF }
            draw_block +: { selection_color: #xA7A536FF }
            padding: 0.
            font_color: Hint
            font_size: 12.
            body: "Example"
            draw_text +: {color: Hint text_style: theme.font_regular{font_family: TextFont font_size: 12.}}
        }
    }
    // The bullet dot is its own view beside the words (12 + 8 px, where the
    // words used to start at 20 px), so main.rs `mirror_page` moves it to
    // the right with them for a right-to-left language.
    let Point = View{
        width: Fill height: Fit
        flow: Right
        spacing: 8
        padding: Inset{left: 0. right: 0. top: 0. bottom: 2.}
        dot := View{
            width: 12 height: 22
            show_bg: true
            draw_bg +: {
                pixel: fn() {
                    let p = self.pos * self.rect_size
                    let d = length(p - vec2(6.0, 11.0))
                    let a = 1.0 - smoothstep(4.0, 5.2, d)
                    return vec4(vec3(0.655, 0.647, 0.212) * a, a)
                }
            }
        }
        words := View{
            width: Fill height: Fit
            flow: Down
            spacing: 3
            head := Strong{body: "Point"}
            line := Body{body: "Detail"}
        }
    }

    let BillLine = View{
        width: Fill height: Fit
        flow: Right
        spacing: 8
        name := Body{width: Fill body: "Item"}
        amt := Ticket{width: Fit body: "₹ 0"}
    }

    let NavTile = View{
        width: 22 height: 26
        flow: Overlay
        align: Align{x: 0.5 y: 0.5}
        idle := RoundedView{width: 14 height: 14 draw_bg +: {color: #xFFFFFF border_color: #xE8CFA0 border_size: 1.5 border_radius: 4.}}
        here := RoundedView{visible: false width: 20 height: 20 draw_bg +: {color: #xFFFFFF border_color: LeafSoft border_size: 3. border_radius: 5.}}
        hit := HitBtn{}
    }

    let CtaPair = View{
        width: Fill height: Fit
        flow: Down
        spacing: 10
        buttons := View{
            width: Fill height: Fit
            flow: Right
            spacing: 12
            download := PrimaryBtn{text: "Download free"}
            whatsapp := SecondaryBtn{text: "WhatsApp for a demo"}
        }
        note := Small{body: "Free on Android, Windows and Linux."}
    }

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Kirano — busy counter, no internet, still billing"
                window.inner_size: vec2(1280, 800)
                pass.clear_color: Cream
                body +: {
                    width: Fill
                    height: Fill
                    flow: Down

                    top_bar := RoundedView{
                        width: Fill height: 58
                        flow: Right
                        spacing: 12
                        align: Align{y: 0.5}
                        padding: Inset{left: 24. right: 20. top: 0. bottom: 0.}
                        draw_bg +: {color: Orange border_radius: 0.}
                        brand_mark := View{
                            width: Fit height: Fit
                            flow: Overlay
                            View{
                                width: Fit height: Fit
                                flow: Right
                                spacing: 10
                                align: Align{y: 0.5}
                                Image{
                                    width: 36 height: 36
                                    fit: ImageFit.Stretch
                                    src: crate_resource("self:resources/media/app-icon.webp")
                                }
                                brand_name := Label{
                                    width: Fit
                                    text: "Kirano"
                                    draw_text +: {color: Cream text_style: theme.font_bold{font_family: DisplayFont font_size: 25.}}
                                }
                            }
                            brand_hit := HitBtn{}
                        }
                        tagline := Label{
                            width: Fit
                            text: "the grocery counter"
                            draw_text +: {color: WellWarm text_style: theme.font_regular{font_family: TextFont font_size: 13.}}
                        }
                        View{width: Fill height: 1}
                        chapter_name := Label{
                            width: Fit
                            text: "Busy counter"
                            draw_text +: {color: #xFFE8C8 text_style: theme.font_regular{font_family: TextFont font_size: 13.}}
                        }
                        nav := View{
                            width: Fit height: Fit
                            flow: Right
                            spacing: 2
                            align: Align{y: 0.5}
                            n0 := NavTile{}
                            n1 := NavTile{here.draw_bg.color: WellWarm}
                            n2 := NavTile{here.draw_bg.color: BillFill}
                            n3 := NavTile{here.draw_bg.color: #xD4E8B8}
                            n4 := NavTile{here.draw_bg.color: LeafSoft}
                            n5 := NavTile{}
                            n6 := NavTile{}
                            n7 := NavTile{}
                        }
                        counter := Label{
                            width: Fit
                            text: "1 / 8"
                            draw_text +: {color: #xFFE8C8 text_style: theme.font_bold{font_family: StrongFont font_size: 12.5}}
                        }
                        go_github := View{
                            width: 44 height: 44
                            flow: Overlay
                            align: Align{x: 0.5 y: 0.5}
                            View{
                                width: Fill height: Fill
                                flow: Down
                                align: Align{x: 0.5 y: 0.5}
                                Image{
                                    width: 18 height: 18
                                    fit: ImageFit.Stretch
                                    src: crate_resource("self:resources/media/github-mark.webp")
                                }
                            }
                            open_nav_github := HitBtn{}
                        }
                        go_lang := LangChip{text: "EN"}
                    }

                    page := ScrollYView{
                        selection_root: true
                        select_from_gaps: true
                        width: Fill
                        height: Fill
                        flow: Down

                        // 1 — Brand + promise + counter bill toy
                        brand := Chapter{
                            brand_row := View{
                                width: Fill height: Fit
                                flow: Right
                                spacing: 24
                                align: Align{y: 0.5}
                                View{
                                    width: Fill height: Fit
                                    flow: Down
                                    spacing: 18
                                    Eyebrow{body: "KIRANO · THE GROCERY COUNTER"}
                                    Headline{body: "Busy counter. No internet. Still billing."}
                                    brand_lede := Lede{body: "Sell, khata, stock and the day book — on your own devices. Books · Sell · Buy · Items. No floor, no kitchen, no tables."}
                                    brand_cta := CtaPair{}
                                }
                                bill_card := WarmCard{
                                    width: 420
                                    spacing: 12
                                    View{
                                        width: Fill height: Fit
                                        flow: Right
                                        align: Align{y: 0.5}
                                        Strong{width: Fill body: "Tap the bill to walk a counter sale"}
                                        ExampleTag{}
                                    }
                                    bill := View{
                                        width: Fill height: Fit
                                        flow: Overlay
                                        RoundedView{
                                            width: Fill height: Fit
                                            flow: Down
                                            spacing: 8
                                            padding: Inset{left: 16. right: 16. top: 14. bottom: 14.}
                                            draw_bg +: {color: Paper border_color: WellLine border_size: 1. border_radius: 12.}
                                            View{
                                                width: Fill height: Fit
                                                flow: Right
                                                align: Align{y: 0.5}
                                                Strong{width: Fill body: "Cash memo"}
                                                RoundedView{
                                                    width: Fit height: Fit
                                                    padding: Inset{left: 8. right: 8. top: 3. bottom: 4.}
                                                    draw_bg +: {color: BillFill border_color: BillLine border_size: 1. border_radius: 8.}
                                                    status := Markdown{
                                                        padding: 0.
                                                        selectable: true
                                                        // Fit, like the pill around it: with no width the text took Fill
                                                        // inside a Fit pill and collapsed to an empty sliver.
                                                        width: Fit height: Fit
                                                        paragraph_spacing: 0.
                                                        pre_code_spacing: 0.
                                                        body: "Ready"
                                                        font_color: Ink
                                                        font_size: 12.
                                                        draw_selection +: { color: #xA7A536FF }
                                                        draw_block +: { selection_color: #xA7A536FF }
                                                        draw_text +: {color: Ink text_style: theme.font_bold{font_family: StrongFont font_size: 12.}}
                                                    }
                                                }
                                            }
                                            line1 := BillLine{visible: false}
                                            line2 := BillLine{visible: false}
                                            line3 := BillLine{visible: false}
                                            total_row := View{
                                                visible: false
                                                width: Fill height: Fit
                                                flow: Down
                                                spacing: 6
                                                TicketRule{}
                                                View{
                                                    width: Fill height: Fit
                                                    flow: Right
                                                    Strong{width: Fill body: "Total"}
                                                    total_amt := Ticket{width: Fit body: "₹ 0"}
                                                }
                                            }
                                            tender := Small{body: "Tap to add the first item"}
                                        }
                                        hit := HitBtn{}
                                    }
                                    bill_note := Small{body: "Example grocery lines, not a live till. Kirano follows the same path: sell → settle → day book."}
                                }
                            }
                        }

                        // 2 — Counter sell in three taps
                        sell := Chapter{
                            Eyebrow{body: "2 · COUNTER SELL"}
                            Headline{body: "Item, quantity, pay — three taps."}
                            sell_row := View{
                                width: Fill height: Fit
                                flow: Right
                                spacing: 28
                                align: Align{y: 0.5}
                                ticket := RoundedView{
                                    width: 330 height: Fit
                                    flow: Down
                                    spacing: 4
                                    padding: Inset{left: 20. right: 20. top: 18. bottom: 20.}
                                    draw_bg +: {color: Paper border_color: WellLine border_size: 1. border_radius: 4.}
                                    // The mono lines sit in their own View: main.rs steps their size
                                    // down under 360 px, where the paper is narrower than 25 columns.
                                    lines := View{
                                        width: Fill height: Fit
                                        flow: Down
                                        spacing: 4
                                        Ticket{body: "SELL · COUNTER"}
                                        Ticket{body: "Cash memo · 12:42"}
                                        TicketRule{}
                                        Ticket{body: "1  Atta 5 kg          280"}
                                        Ticket{body: "1  Sunflower oil 1 L  145"}
                                        Ticket{body: "1  Toor dal 1 kg      160"}
                                        TicketRule{}
                                        Ticket{body: "Total                585"}
                                        Ticket{body: "UPI QR ready"}
                                        TicketRule{}
                                    }
                                    Small{body: "Example bill"}
                                }
                                sell_points := View{
                                    width: Fill height: Fit
                                    flow: Down
                                    spacing: 16
                                    Point{words.head.body: "Search by name or short code" words.line.body: "Type atta, AT5 or an alias — the line lands on the bill."}
                                    Point{words.head.body: "kg, g, pc, L, ml" words.line.body: "Quantity in the unit the packet uses; price follows."}
                                    Point{words.head.body: "Cash, UPI or split" words.line.body: "Settle on the counter; the day book records the tender."}
                                }
                            }
                        }

                        // 3 — Khata
                        khata := Chapter{
                            Eyebrow{body: "3 · KHATA"}
                            Headline{body: "Credit without a CRM — put it on their khata."}
                            khata_row := View{
                                width: Fill height: Fit
                                flow: Right
                                spacing: 20
                                WarmCard{
                                    spacing: 8
                                    View{
                                        width: Fill height: Fit
                                        flow: Right
                                        align: Align{y: 0.5}
                                        Strong{width: Fill body: "Ramesh · Customer"}
                                        ExampleTag{}
                                    }
                                    View{width: Fill height: Fit flow: Right Body{width: Fill body: "Due from earlier"} Ticket{width: Fit body: "₹ 1,240"}}
                                    View{width: Fill height: Fit flow: Right Body{width: Fill body: "+ today's sale (Due)"} Ticket{width: Fit body: "₹ 585"}}
                                    RoundedView{width: Fill height: 1 draw_bg +: {color: WellLine border_radius: 0.}}
                                    View{width: Fill height: Fit flow: Right Strong{width: Fill body: "Balance"} Ticket{width: Fit body: "₹ 1,825"}}
                                    Small{body: "Settle later in Parties — part cash, part UPI, clear the line."}
                                }
                                khata_points := View{
                                    width: Fill height: Fit
                                    flow: Down
                                    spacing: 16
                                    Point{words.head.body: "Due on the bill" words.line.body: "What's left goes on the customer's khata — no separate ledger app."}
                                    Point{words.head.body: "One party, two roles" words.line.body: "Customer AR and supplier AP share the same party book."}
                                    Point{words.head.body: "Who, when, how much" words.line.body: "Every credit and settlement stays in the day book."}
                                }
                            }
                        }

                        // 4 — Buy → stock
                        buy := Chapter{
                            Eyebrow{body: "4 · BUY & STOCK"}
                            Headline{body: "Buy from the wholesaler — stock and who you owe update together."}
                            buy_row := View{
                                width: Fill height: Fit
                                flow: Right
                                spacing: 20
                                WarmCard{
                                    spacing: 8
                                    View{
                                        width: Fill height: Fit
                                        flow: Right
                                        align: Align{y: 0.5}
                                        Strong{width: Fill body: "Purchase · Sharma Wholesale"}
                                        ExampleTag{}
                                    }
                                    Strong{body: "Toor dal 50 kg"}
                                    Body{body: "Stock +50 kg · AP ₹ 7,200"}
                                    Strong{body: "Sunflower oil 12 × 1 L"}
                                    Body{body: "Stock +12 L · AP ₹ 1,560"}
                                    RoundedView{width: Fill height: 1 draw_bg +: {color: WellLine border_radius: 0.}}
                                    Small{body: "Resale stock — not kitchen raw. Optional batch and expiry on the buy."}
                                }
                                buy_points := View{
                                    width: Fill height: Fit
                                    flow: Down
                                    spacing: 16
                                    Point{words.head.body: "Buy creates stock" words.line.body: "Receive the goods; the catalogue quantity rises."}
                                    Point{words.head.body: "Who we owe" words.line.body: "Supplier balance sits on the same party as customer khata."}
                                    Point{words.head.body: "Low stock at a glance" words.line.body: "Inventory shows what is running out before the next rush."}
                                }
                            }
                        }

                        // 5 — Day book
                        daybook := Chapter{
                            Eyebrow{body: "5 · DAY BOOK"}
                            Headline{body: "Cash vs UPI, counted — and the difference named."}
                            day_row := View{
                                width: Fill height: Fit
                                flow: Right
                                spacing: 20
                                WarmCard{
                                    spacing: 6
                                    View{
                                        width: Fill height: Fit
                                        flow: Right
                                        align: Align{y: 0.5}
                                        Strong{width: Fill body: "Today's drawer"}
                                        ExampleTag{}
                                    }
                                    View{width: Fill height: Fit flow: Right Body{width: Fill body: "Opening float"} Ticket{width: Fit body: "  2,000"}}
                                    View{width: Fill height: Fit flow: Right Body{width: Fill body: "+ cash sales"} Ticket{width: Fit body: " 12,450"}}
                                    View{width: Fill height: Fit flow: Right Body{width: Fill body: "+ UPI sales"} Ticket{width: Fit body: "  8,320"}}
                                    View{width: Fill height: Fit flow: Right Body{width: Fill body: "− cash paid out"} Ticket{width: Fit body: "    600"}}
                                    RoundedView{width: Fill height: 1 draw_bg +: {color: WellLine border_radius: 0.}}
                                    View{width: Fill height: Fit flow: Right Strong{width: Fill body: "Expected cash"} Ticket{width: Fit body: "₹ 13,850"}}
                                    View{width: Fill height: Fit flow: Right Strong{width: Fill body: "Counted"} Ticket{width: Fit body: "₹ 13,800"}}
                                    View{width: Fill height: Fit flow: Right Strong{width: Fill draw_text.color: Orange body: "Short"} Ticket{width: Fit draw_text.color: Orange body: "₹ 50"}}
                                }
                                View{
                                    width: Fill height: Fit
                                    flow: Down
                                    spacing: 14
                                    Point{words.head.body: "Tenders stay separate" words.line.body: "Cash and UPI never mix into one mystery total."}
                                    Point{words.head.body: "Shift close" words.line.body: "Close the shift, print the slip, start the next one clean."}
                                    day_extra := Point{words.head.body: "GST-facing bills" words.line.body: "Tax invoice or cash memo — the day report carries both."}
                                    day_note := Small{body: "Books · Sell · Buy · Items — four screens, and no restaurant floor."}
                                }
                            }
                        }

                        // 6 — Extra till on shop Wi-Fi (LAN gated)
                        lan := Chapter{
                            // Offline is true today; the second till is a LAN-pilot claim.
                            // main.rs swaps in "6 · EXTRA TILL" / "Another till on the shop
                            // Wi-Fi." once LAN_PILOT_PASSED is true.
                            lan_eyebrow := Eyebrow{body: "6 · INTERNET DOWN?"}
                            lan_headline := Headline{body: "The internet drops. The counter keeps selling."}
                            lan_row := View{
                                width: Fill height: Fit
                                flow: Right
                                spacing: 20
                                WarmCard{
                                    spacing: 12
                                    View{
                                        width: Fill height: Fit
                                        flow: Right
                                        spacing: 10
                                        align: Align{y: 0.5}
                                        RoundedView{width: 12 height: 12 draw_bg +: {color: Orange border_radius: 6.}}
                                        Strong{width: Fill body: "Router: no internet"}
                                    }
                                    View{
                                        width: Fill height: Fit
                                        flow: Right
                                        spacing: 10
                                        align: Align{y: 0.5}
                                        RoundedView{width: 12 height: 12 draw_bg +: {color: BillLine border_radius: 6.}}
                                        Strong{width: Fill body: "Main counter: selling and settling"}
                                    }
                                    lan_devices := View{
                                        visible: false
                                        width: Fill height: Fit
                                        flow: Right
                                        spacing: 10
                                        align: Align{y: 0.5}
                                        RoundedView{width: 12 height: 12 draw_bg +: {color: BillLine border_radius: 6.}}
                                        Strong{width: Fill body: "Second till: joined on your own Wi-Fi"}
                                    }
                                }
                                View{
                                    width: Fill height: Fit
                                    flow: Down
                                    spacing: 14
                                    Point{words.head.body: "Books live on the shop devices" words.line.body: "When the internet drops mid-rush, nothing at the counter waits for it."}
                                    lan_extra := Point{visible: false words.head.body: "One Server, LAN Clients" words.line.body: "Extra tills share the same books over the shop network."}
                                }
                            }
                        }

                        // 7 — Free forever
                        free := Chapter{
                            Eyebrow{body: "7 · FREE FOREVER LOCALLY"}
                            Headline{body: "Free forever on your devices."}
                            free_row := View{
                                width: Fill height: Fit
                                flow: Right
                                spacing: 20
                                Point{words.head.body: "No per-bill charge" words.line.body: "No fee per sale, item, till or staff PIN on the local install."}
                                Point{words.head.body: "Android, Windows, Linux" words.line.body: "The same Kirano on the phone behind the counter and the desktop till."}
                                Point{words.head.body: "Optional Kumkaj Cloud" words.line.body: "Yearly Steady ₹6k · Swift ₹14k · Priority ₹28k ex-tax (or Custom quote). Shop at /shop."}
                            }
                        }

                        // 8 — Start / download
                        start := Chapter{
                            Eyebrow{body: "8 · START"}
                            Headline{body: "Put Kirano on the counter."}
                            Lede{body: "Download free, or WhatsApp for a walk-through with your shop type and city."}
                            close_cta := CtaPair{}
                            to_kumkaj := SecondaryBtn{text: "kumkaj.com  →"}
                        }

                        footer := View{
                            width: Fill height: Fit
                            flow: Down
                            spacing: 14
                            align: Align{x: 0.0 y: 0.0}
                            padding: Inset{left: 64. right: 64. top: 24. bottom: 36.}
                            show_bg: true
                            draw_bg +: {color: OrangeDeep}
                            footer_row := View{
                                width: Fill height: Fit
                                flow: Right
                                spacing: 12
                                align: Align{y: 0.5}
                                footer_links := View{
                                    width: Fit height: Fit
                                    flow: Right
                                    spacing: 10
                                    to_privacy := GhostBtn{text: "Privacy"}
                                    to_terms := GhostBtn{text: "Terms"}
                                    to_cancellation := GhostBtn{text: "Cancellation"}
                                    to_shop := GhostBtn{text: "Cloud shop"}
                                    to_account := GhostBtn{text: "Account"}
                                }
                            }
                            View{
                                width: Fill height: Fit
                                flow: Down
                                spacing: 2
                                foot_company := Small{body: "© 2026 GOTIGIN SOFTWARE & HARDWARE PRIVATE LIMITED"}
                                foot_mail := Small{body: "support@gotigin.com"}
                                View{
                                    width: Fit height: Fit
                                    flow: Right
                                    spacing: 0
                                    align: Align{y: 0.5}
                                    foot_gotigin := FooterBrandMark{text: "Gotigin"}
                                    FooterBrandSep{}
                                    foot_kumkaj := FooterBrandMark{text: "Kumkaj"}
                                    FooterBrandSep{}
                                    foot_product := FooterBrandMark{text: "Kirano"}
                                }
                            }
                                // Hidden font prototypes for translated copy (never drawn; see Ui* families).
                                i18n_fonts := View{
                                    visible: false
                                    width: 0 height: 0
                                    font_cyrillic := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiCyrillic}}}
                                    font_greek := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiGreek}}}
                                    font_devanagari := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiDevanagari}}}
                                    font_bengali := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiBengali}}}
                                    font_gurmukhi := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiGurmukhi}}}
                                    font_gujarati := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiGujarati}}}
                                    font_oriya := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiOriya}}}
                                    font_tamil := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiTamil}}}
                                    font_telugu := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiTelugu}}}
                                    font_kannada := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiKannada}}}
                                    font_malayalam := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiMalayalam}}}
                                    font_sinhala := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiSinhala}}}
                                    font_arabic := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiArabic}}}
                                    font_hebrew := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiHebrew}}}
                                    font_thaana := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiThaana}}}
                                    font_tibetan := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiTibetan}}}
                                    font_olchiki := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiOlChiki}}}
                                    font_meetei := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiMeetei}}}
                                    font_thai := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiThai}}}
                                    font_lao := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiLao}}}
                                    font_khmer := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiKhmer}}}
                                    font_myanmar := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiMyanmar}}}
                                    font_ethiopic := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiEthiopic}}}
                                    font_armenian := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiArmenian}}}
                                    font_georgian := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiGeorgian}}}
                                    font_cjk_sc := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiCjkSc}}}
                                    font_cjk_tc := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiCjkTc}}}
                                    font_cjk_jp := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiCjkJp}}}
                                    font_cjk_kr := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiCjkKr}}}
                                    font_latin_ext := Label{text: "" draw_text +: {text_style: theme.font_regular{font_family: UiLatinExt}}}
                                }
                        }
                    }
                }
            }
        }
    }
}
