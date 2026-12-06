//! Locale: languages, currencies and number styles for the whole world.
//!
//! Every catalogue language ships the whole static UI translated: English
//! is `en` below, every other language is `translations/<code>.tsv` in this
//! crate (see `t`). Tests fail on any untranslated key, broken placeholder
//! or character the shipped fonts cannot draw.
//!
//! **New UI string:** add it to `en()`, then
//! `./scripts/scaffold-ui-translations.sh --app tabiyat --standin-english`
//! then write the real translations into the new rows and run `./scripts/check-ui-translations.sh --app tabiyat`
//! (see `docs/DEV.md` § Languages). Never ship a label only in English.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocaleSettings {
    pub language: String,
    pub currency: String,
}

impl Default for LocaleSettings {
    fn default() -> Self {
        Self {
            language: "en".into(),
            currency: "INR".into(),
        }
    }
}

/// Where the UI language comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LanguageSource {
    /// Always match the OS / device language.
    Platform,
    /// Fixed catalogue language chosen by the user.
    User,
}

impl LanguageSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Platform => "platform",
            Self::User => "user",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim() {
            "platform" => Self::Platform,
            _ => Self::User,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LanguageInfo {
    pub code: &'static str,
    pub name_en: &'static str,
    pub native_name: &'static str,
    pub region: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct CurrencyInfo {
    pub code: &'static str,
    pub symbol: &'static str,
    pub name_en: &'static str,
    pub decimals: u8,
}

/// Worldwide language catalogue — every entry is fully translated (`t`).
pub const LANGUAGES: &[LanguageInfo] = &[
    // ——— English ———
    LanguageInfo { code: "en", name_en: "English", native_name: "English", region: "World" },
    // ——— India: scheduled + widely used ———
    LanguageInfo { code: "hi", name_en: "Hindi", native_name: "हिन्दी", region: "India" },
    LanguageInfo { code: "bn", name_en: "Bengali", native_name: "বাংলা", region: "India" },
    LanguageInfo { code: "te", name_en: "Telugu", native_name: "తెలుగు", region: "India" },
    LanguageInfo { code: "mr", name_en: "Marathi", native_name: "मराठी", region: "India" },
    LanguageInfo { code: "ta", name_en: "Tamil", native_name: "தமிழ்", region: "India" },
    LanguageInfo { code: "ur", name_en: "Urdu", native_name: "اردو", region: "India" },
    LanguageInfo { code: "gu", name_en: "Gujarati", native_name: "ગુજરાતી", region: "India" },
    LanguageInfo { code: "kn", name_en: "Kannada", native_name: "ಕನ್ನಡ", region: "India" },
    LanguageInfo { code: "ml", name_en: "Malayalam", native_name: "മലയാളം", region: "India" },
    LanguageInfo { code: "or", name_en: "Odia", native_name: "ଓଡ଼ିଆ", region: "India" },
    LanguageInfo { code: "pa", name_en: "Punjabi", native_name: "ਪੰਜਾਬੀ", region: "India" },
    LanguageInfo { code: "as", name_en: "Assamese", native_name: "অসমীয়া", region: "India" },
    LanguageInfo { code: "mai", name_en: "Maithili", native_name: "मैथिली", region: "India" },
    LanguageInfo { code: "sa", name_en: "Sanskrit", native_name: "संस्कृतम्", region: "India" },
    LanguageInfo { code: "ks", name_en: "Kashmiri", native_name: "كٲشُر", region: "India" },
    LanguageInfo { code: "ne", name_en: "Nepali", native_name: "नेपाली", region: "India" },
    LanguageInfo { code: "sd", name_en: "Sindhi", native_name: "سنڌي", region: "India" },
    LanguageInfo { code: "kok", name_en: "Konkani", native_name: "कोंकणी", region: "India" },
    LanguageInfo { code: "doi", name_en: "Dogri", native_name: "डोगरी", region: "India" },
    LanguageInfo { code: "mni", name_en: "Manipuri", native_name: "ꯃꯤꯇꯩꯂꯣꯟ", region: "India" },
    LanguageInfo { code: "sat", name_en: "Santali", native_name: "ᱥᱟᱱᱛᱟᱲᱤ", region: "India" },
    LanguageInfo { code: "brx", name_en: "Bodo", native_name: "बर'", region: "India" },
    // ——— India: additional widely spoken ———
    LanguageInfo { code: "bho", name_en: "Bhojpuri", native_name: "भोजपुरी", region: "India" },
    LanguageInfo { code: "awa", name_en: "Awadhi", native_name: "अवधी", region: "India" },
    LanguageInfo { code: "mag", name_en: "Magahi", native_name: "मगही", region: "India" },
    LanguageInfo { code: "hne", name_en: "Chhattisgarhi", native_name: "छत्तीसगढ़ी", region: "India" },
    LanguageInfo { code: "raj", name_en: "Rajasthani", native_name: "राजस्थानी", region: "India" },
    LanguageInfo { code: "tcy", name_en: "Tulu", native_name: "ತುಳು", region: "India" },
    LanguageInfo { code: "trp", name_en: "Kokborok", native_name: "ককবরক", region: "India" },
    LanguageInfo { code: "lus", name_en: "Mizo", native_name: "Mizo ṭawng", region: "India" },
    LanguageInfo { code: "kha", name_en: "Khasi", native_name: "Khasi", region: "India" },
    LanguageInfo { code: "gom", name_en: "Goan Konkani", native_name: "गोंयची कोंकणी", region: "India" },
    LanguageInfo { code: "bo", name_en: "Tibetan", native_name: "བོད་སྐད་", region: "India" },
    // ——— South Asia neighbours ———
    LanguageInfo { code: "si", name_en: "Sinhala", native_name: "සිංහල", region: "South Asia" },
    LanguageInfo { code: "dv", name_en: "Dhivehi", native_name: "ދިވެހި", region: "South Asia" },
    LanguageInfo { code: "ps", name_en: "Pashto", native_name: "پښتو", region: "South Asia" },
    LanguageInfo { code: "fa", name_en: "Persian", native_name: "فارسی", region: "Middle East" },
    // ——— East / Southeast Asia ———
    LanguageInfo { code: "zh", name_en: "Chinese (Simplified)", native_name: "中文", region: "East Asia" },
    LanguageInfo { code: "zh-Hant", name_en: "Chinese (Traditional)", native_name: "繁體中文", region: "East Asia" },
    LanguageInfo { code: "yue", name_en: "Cantonese", native_name: "粵語", region: "East Asia" },
    LanguageInfo { code: "ja", name_en: "Japanese", native_name: "日本語", region: "East Asia" },
    LanguageInfo { code: "ko", name_en: "Korean", native_name: "한국어", region: "East Asia" },
    LanguageInfo { code: "vi", name_en: "Vietnamese", native_name: "Tiếng Việt", region: "Southeast Asia" },
    LanguageInfo { code: "th", name_en: "Thai", native_name: "ไทย", region: "Southeast Asia" },
    LanguageInfo { code: "id", name_en: "Indonesian", native_name: "Bahasa Indonesia", region: "Southeast Asia" },
    LanguageInfo { code: "ms", name_en: "Malay", native_name: "Bahasa Melayu", region: "Southeast Asia" },
    LanguageInfo { code: "fil", name_en: "Filipino", native_name: "Filipino", region: "Southeast Asia" },
    LanguageInfo { code: "my", name_en: "Burmese", native_name: "မြန်မာ", region: "Southeast Asia" },
    LanguageInfo { code: "km", name_en: "Khmer", native_name: "ខ្មែរ", region: "Southeast Asia" },
    LanguageInfo { code: "lo", name_en: "Lao", native_name: "ລາວ", region: "Southeast Asia" },
    // ——— Middle East / Central Asia ———
    LanguageInfo { code: "ar", name_en: "Arabic", native_name: "العربية", region: "Middle East" },
    LanguageInfo { code: "he", name_en: "Hebrew", native_name: "עברית", region: "Middle East" },
    LanguageInfo { code: "tr", name_en: "Turkish", native_name: "Türkçe", region: "Middle East" },
    LanguageInfo { code: "az", name_en: "Azerbaijani", native_name: "Azərbaycan", region: "Central Asia" },
    LanguageInfo { code: "kk", name_en: "Kazakh", native_name: "Қазақша", region: "Central Asia" },
    LanguageInfo { code: "uz", name_en: "Uzbek", native_name: "Oʻzbekcha", region: "Central Asia" },
    LanguageInfo { code: "ky", name_en: "Kyrgyz", native_name: "Кыргызча", region: "Central Asia" },
    LanguageInfo { code: "tg", name_en: "Tajik", native_name: "Тоҷикӣ", region: "Central Asia" },
    LanguageInfo { code: "tk", name_en: "Turkmen", native_name: "Türkmençe", region: "Central Asia" },
    LanguageInfo { code: "mn", name_en: "Mongolian", native_name: "Монгол", region: "East Asia" },
    // ——— Europe ———
    LanguageInfo { code: "es", name_en: "Spanish", native_name: "Español", region: "Europe" },
    LanguageInfo { code: "fr", name_en: "French", native_name: "Français", region: "Europe" },
    LanguageInfo { code: "pt", name_en: "Portuguese", native_name: "Português", region: "Europe" },
    LanguageInfo { code: "de", name_en: "German", native_name: "Deutsch", region: "Europe" },
    LanguageInfo { code: "it", name_en: "Italian", native_name: "Italiano", region: "Europe" },
    LanguageInfo { code: "ru", name_en: "Russian", native_name: "Русский", region: "Europe" },
    LanguageInfo { code: "uk", name_en: "Ukrainian", native_name: "Українська", region: "Europe" },
    LanguageInfo { code: "pl", name_en: "Polish", native_name: "Polski", region: "Europe" },
    LanguageInfo { code: "nl", name_en: "Dutch", native_name: "Nederlands", region: "Europe" },
    LanguageInfo { code: "ro", name_en: "Romanian", native_name: "Română", region: "Europe" },
    LanguageInfo { code: "hu", name_en: "Hungarian", native_name: "Magyar", region: "Europe" },
    LanguageInfo { code: "cs", name_en: "Czech", native_name: "Čeština", region: "Europe" },
    LanguageInfo { code: "sk", name_en: "Slovak", native_name: "Slovenčina", region: "Europe" },
    LanguageInfo { code: "bg", name_en: "Bulgarian", native_name: "Български", region: "Europe" },
    LanguageInfo { code: "sr", name_en: "Serbian", native_name: "Српски", region: "Europe" },
    LanguageInfo { code: "hr", name_en: "Croatian", native_name: "Hrvatski", region: "Europe" },
    LanguageInfo { code: "bs", name_en: "Bosnian", native_name: "Bosanski", region: "Europe" },
    LanguageInfo { code: "sl", name_en: "Slovenian", native_name: "Slovenščina", region: "Europe" },
    LanguageInfo { code: "el", name_en: "Greek", native_name: "Ελληνικά", region: "Europe" },
    LanguageInfo { code: "sv", name_en: "Swedish", native_name: "Svenska", region: "Europe" },
    LanguageInfo { code: "no", name_en: "Norwegian", native_name: "Norsk", region: "Europe" },
    LanguageInfo { code: "da", name_en: "Danish", native_name: "Dansk", region: "Europe" },
    LanguageInfo { code: "fi", name_en: "Finnish", native_name: "Suomi", region: "Europe" },
    LanguageInfo { code: "is", name_en: "Icelandic", native_name: "Íslenska", region: "Europe" },
    LanguageInfo { code: "ga", name_en: "Irish", native_name: "Gaeilge", region: "Europe" },
    LanguageInfo { code: "cy", name_en: "Welsh", native_name: "Cymraeg", region: "Europe" },
    LanguageInfo { code: "ca", name_en: "Catalan", native_name: "Català", region: "Europe" },
    LanguageInfo { code: "eu", name_en: "Basque", native_name: "Euskara", region: "Europe" },
    LanguageInfo { code: "gl", name_en: "Galician", native_name: "Galego", region: "Europe" },
    LanguageInfo { code: "lt", name_en: "Lithuanian", native_name: "Lietuvių", region: "Europe" },
    LanguageInfo { code: "lv", name_en: "Latvian", native_name: "Latviešu", region: "Europe" },
    LanguageInfo { code: "et", name_en: "Estonian", native_name: "Eesti", region: "Europe" },
    LanguageInfo { code: "mt", name_en: "Maltese", native_name: "Malti", region: "Europe" },
    LanguageInfo { code: "sq", name_en: "Albanian", native_name: "Shqip", region: "Europe" },
    LanguageInfo { code: "mk", name_en: "Macedonian", native_name: "Македонски", region: "Europe" },
    LanguageInfo { code: "be", name_en: "Belarusian", native_name: "Беларуская", region: "Europe" },
    LanguageInfo { code: "ka", name_en: "Georgian", native_name: "ქართული", region: "Europe" },
    LanguageInfo { code: "hy", name_en: "Armenian", native_name: "Հայերեն", region: "Europe" },
    // ——— Africa ———
    LanguageInfo { code: "sw", name_en: "Swahili", native_name: "Kiswahili", region: "Africa" },
    LanguageInfo { code: "am", name_en: "Amharic", native_name: "አማርኛ", region: "Africa" },
    LanguageInfo { code: "ha", name_en: "Hausa", native_name: "Hausa", region: "Africa" },
    LanguageInfo { code: "yo", name_en: "Yoruba", native_name: "Yorùbá", region: "Africa" },
    LanguageInfo { code: "ig", name_en: "Igbo", native_name: "Igbo", region: "Africa" },
    LanguageInfo { code: "zu", name_en: "Zulu", native_name: "isiZulu", region: "Africa" },
    LanguageInfo { code: "xh", name_en: "Xhosa", native_name: "isiXhosa", region: "Africa" },
    LanguageInfo { code: "af", name_en: "Afrikaans", native_name: "Afrikaans", region: "Africa" },
    LanguageInfo { code: "so", name_en: "Somali", native_name: "Soomaali", region: "Africa" },
    LanguageInfo { code: "rw", name_en: "Kinyarwanda", native_name: "Ikinyarwanda", region: "Africa" },
    LanguageInfo { code: "mg", name_en: "Malagasy", native_name: "Malagasy", region: "Africa" },
    // ——— Americas ———
    LanguageInfo { code: "pt-BR", name_en: "Portuguese (Brazil)", native_name: "Português (Brasil)", region: "Americas" },
    LanguageInfo { code: "es-MX", name_en: "Spanish (Mexico)", native_name: "Español (México)", region: "Americas" },
    LanguageInfo { code: "ht", name_en: "Haitian Creole", native_name: "Kreyòl ayisyen", region: "Americas" },
    LanguageInfo { code: "qu", name_en: "Quechua", native_name: "Runa Simi", region: "Americas" },
    LanguageInfo { code: "gn", name_en: "Guarani", native_name: "Avañe'ẽ", region: "Americas" },
];

pub const CURRENCIES: &[CurrencyInfo] = &[
    CurrencyInfo { code: "INR", symbol: "₹", name_en: "Indian Rupee", decimals: 2 },
    CurrencyInfo { code: "USD", symbol: "$", name_en: "US Dollar", decimals: 2 },
    CurrencyInfo { code: "EUR", symbol: "€", name_en: "Euro", decimals: 2 },
    CurrencyInfo { code: "GBP", symbol: "£", name_en: "British Pound", decimals: 2 },
    CurrencyInfo { code: "JPY", symbol: "¥", name_en: "Japanese Yen", decimals: 0 },
    CurrencyInfo { code: "CNY", symbol: "¥", name_en: "Chinese Yuan", decimals: 2 },
    CurrencyInfo { code: "AED", symbol: "د.إ", name_en: "UAE Dirham", decimals: 2 },
    CurrencyInfo { code: "SAR", symbol: "﷼", name_en: "Saudi Riyal", decimals: 2 },
    CurrencyInfo { code: "QAR", symbol: "ر.ق", name_en: "Qatari Riyal", decimals: 2 },
    CurrencyInfo { code: "KWD", symbol: "د.ك", name_en: "Kuwaiti Dinar", decimals: 3 },
    CurrencyInfo { code: "BHD", symbol: ".د.ب", name_en: "Bahraini Dinar", decimals: 3 },
    CurrencyInfo { code: "OMR", symbol: "ر.ع.", name_en: "Omani Rial", decimals: 3 },
    CurrencyInfo { code: "SGD", symbol: "S$", name_en: "Singapore Dollar", decimals: 2 },
    CurrencyInfo { code: "AUD", symbol: "A$", name_en: "Australian Dollar", decimals: 2 },
    CurrencyInfo { code: "CAD", symbol: "C$", name_en: "Canadian Dollar", decimals: 2 },
    CurrencyInfo { code: "NZD", symbol: "NZ$", name_en: "New Zealand Dollar", decimals: 2 },
    CurrencyInfo { code: "CHF", symbol: "CHF", name_en: "Swiss Franc", decimals: 2 },
    CurrencyInfo { code: "HKD", symbol: "HK$", name_en: "Hong Kong Dollar", decimals: 2 },
    CurrencyInfo { code: "TWD", symbol: "NT$", name_en: "New Taiwan Dollar", decimals: 2 },
    CurrencyInfo { code: "KRW", symbol: "₩", name_en: "South Korean Won", decimals: 0 },
    CurrencyInfo { code: "MYR", symbol: "RM", name_en: "Malaysian Ringgit", decimals: 2 },
    CurrencyInfo { code: "THB", symbol: "฿", name_en: "Thai Baht", decimals: 2 },
    CurrencyInfo { code: "IDR", symbol: "Rp", name_en: "Indonesian Rupiah", decimals: 0 },
    CurrencyInfo { code: "PHP", symbol: "₱", name_en: "Philippine Peso", decimals: 2 },
    CurrencyInfo { code: "VND", symbol: "₫", name_en: "Vietnamese Dong", decimals: 0 },
    CurrencyInfo { code: "BRL", symbol: "R$", name_en: "Brazilian Real", decimals: 2 },
    CurrencyInfo { code: "MXN", symbol: "MX$", name_en: "Mexican Peso", decimals: 2 },
    CurrencyInfo { code: "ARS", symbol: "AR$", name_en: "Argentine Peso", decimals: 2 },
    CurrencyInfo { code: "CLP", symbol: "CL$", name_en: "Chilean Peso", decimals: 0 },
    CurrencyInfo { code: "COP", symbol: "CO$", name_en: "Colombian Peso", decimals: 2 },
    CurrencyInfo { code: "PEN", symbol: "S/", name_en: "Peruvian Sol", decimals: 2 },
    CurrencyInfo { code: "ZAR", symbol: "R", name_en: "South African Rand", decimals: 2 },
    CurrencyInfo { code: "NGN", symbol: "₦", name_en: "Nigerian Naira", decimals: 2 },
    CurrencyInfo { code: "KES", symbol: "KSh", name_en: "Kenyan Shilling", decimals: 2 },
    CurrencyInfo { code: "GHS", symbol: "GH₵", name_en: "Ghanaian Cedi", decimals: 2 },
    CurrencyInfo { code: "EGP", symbol: "E£", name_en: "Egyptian Pound", decimals: 2 },
    CurrencyInfo { code: "MAD", symbol: "د.م.", name_en: "Moroccan Dirham", decimals: 2 },
    CurrencyInfo { code: "TRY", symbol: "₺", name_en: "Turkish Lira", decimals: 2 },
    CurrencyInfo { code: "RUB", symbol: "₽", name_en: "Russian Ruble", decimals: 2 },
    CurrencyInfo { code: "UAH", symbol: "₴", name_en: "Ukrainian Hryvnia", decimals: 2 },
    CurrencyInfo { code: "PLN", symbol: "zł", name_en: "Polish Zloty", decimals: 2 },
    CurrencyInfo { code: "CZK", symbol: "Kč", name_en: "Czech Koruna", decimals: 2 },
    CurrencyInfo { code: "SEK", symbol: "kr", name_en: "Swedish Krona", decimals: 2 },
    CurrencyInfo { code: "NOK", symbol: "kr", name_en: "Norwegian Krone", decimals: 2 },
    CurrencyInfo { code: "DKK", symbol: "kr", name_en: "Danish Krone", decimals: 2 },
    CurrencyInfo { code: "HUF", symbol: "Ft", name_en: "Hungarian Forint", decimals: 0 },
    CurrencyInfo { code: "RON", symbol: "lei", name_en: "Romanian Leu", decimals: 2 },
    CurrencyInfo { code: "ILS", symbol: "₪", name_en: "Israeli Shekel", decimals: 2 },
    CurrencyInfo { code: "PKR", symbol: "₨", name_en: "Pakistani Rupee", decimals: 2 },
    CurrencyInfo { code: "BDT", symbol: "৳", name_en: "Bangladeshi Taka", decimals: 2 },
    CurrencyInfo { code: "LKR", symbol: "Rs", name_en: "Sri Lankan Rupee", decimals: 2 },
    CurrencyInfo { code: "NPR", symbol: "रू", name_en: "Nepalese Rupee", decimals: 2 },
    CurrencyInfo { code: "MVR", symbol: "Rf", name_en: "Maldivian Rufiyaa", decimals: 2 },
    CurrencyInfo { code: "BTN", symbol: "Nu.", name_en: "Bhutanese Ngultrum", decimals: 2 },
    CurrencyInfo { code: "AFN", symbol: "؋", name_en: "Afghan Afghani", decimals: 2 },
    CurrencyInfo { code: "MMK", symbol: "K", name_en: "Myanmar Kyat", decimals: 0 },
    CurrencyInfo { code: "KHR", symbol: "៛", name_en: "Cambodian Riel", decimals: 0 },
    CurrencyInfo { code: "LAK", symbol: "₭", name_en: "Lao Kip", decimals: 0 },
];

/// Languages written right-to-left. Makepad shapes and bidi-orders the
/// glyphs itself; the app uses this to right-align static text (labels,
/// help prose, input fields) while a right-to-left language is active.
pub fn is_rtl(lang: &str) -> bool {
    let primary = lang
        .split(['-', '_'])
        .next()
        .unwrap_or(lang)
        .to_ascii_lowercase();
    matches!(
        primary.as_str(),
        "ar" | "ur" | "fa" | "he" | "dv" | "ps" | "sd" | "ks" | "yi" | "ckb" | "ug"
    )
}

const RLM: char = '\u{200F}';

/// Copy for a right-to-left language, marked for Makepad's text layout.
///
/// A RIGHT-TO-LEFT MARK starts every paragraph, so Makepad lays it out right
/// to left on every row (vendor patch `rtl_paragraph_direction`). Same rules as
/// `sites/_shared/i18n/site_i18n.rs` `rtl_marks` — block markers stay first.
pub fn rtl_marks(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 3 * (1 + text.matches('\n').count()));
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let at = block_marker_len(line);
        out.push_str(&line[..at]);
        if !line.trim().is_empty() && !line[at..].starts_with(RLM) {
            out.push(RLM);
        }
        out.push_str(&line[at..]);
    }
    out
}

/// Bytes of `line` taken by Markdown block markers (`# `, `> `, `- `, `+ `,
/// `* `, `1. `, `1) `) with their indentation, nested ones included; 0 when
/// the line starts with none.
fn block_marker_len(line: &str) -> usize {
    let bytes = line.as_bytes();
    let (mut at, mut end) = (0, 0);
    loop {
        while bytes.get(at) == Some(&b' ') {
            at += 1;
        }
        let rest = &line[at..];
        let marker = match rest.bytes().next() {
            Some(b'#') => rest.bytes().take_while(|&b| b == b'#').count(),
            Some(b'>' | b'-' | b'+' | b'*') => 1,
            Some(b'0'..=b'9') => {
                let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
                if rest[digits..].starts_with(['.', ')']) {
                    digits + 1
                } else {
                    0
                }
            }
            _ => 0,
        };
        if marker == 0 || !rest[marker..].starts_with(' ') {
            return end;
        }
        at += marker + 1;
        end = at;
    }
}

fn rtl_locale_text(lang: &str, text: String) -> String {
    if is_rtl(lang) {
        rtl_marks(&text)
    } else {
        text
    }
}

pub fn language_by_code(code: &str) -> Option<&'static LanguageInfo> {
    LANGUAGES.iter().find(|l| l.code == code)
}

pub fn currency_by_code(code: &str) -> Option<&'static CurrencyInfo> {
    CURRENCIES.iter().find(|c| c.code == code)
}

/// Map a BCP-47 / POSIX locale tag (e.g. `hi_IN.UTF-8`, `zh-TW`) onto a
/// catalogue language code. Unknown tags fall back to `en`.
pub fn match_language_tag(tag: &str) -> String {
    let cleaned = tag.trim();
    if cleaned.is_empty()
        || cleaned.eq_ignore_ascii_case("C")
        || cleaned.eq_ignore_ascii_case("POSIX")
    {
        return "en".into();
    }
    // Strip encoding / modifier: `en_IN.UTF-8` → `en_IN`, `sr@latin` → `sr`.
    let no_encoding = cleaned.split(['.', '@']).next().unwrap_or(cleaned);
    let normalized = no_encoding.replace('_', "-");
    if let Some(info) = language_by_code(&normalized) {
        return info.code.into();
    }
    if let Some(info) = LANGUAGES
        .iter()
        .find(|l| l.code.eq_ignore_ascii_case(&normalized))
    {
        return info.code.into();
    }
    let lower = normalized.to_ascii_lowercase();
    if lower.starts_with("zh-hant")
        || lower.starts_with("zh-tw")
        || lower.starts_with("zh-hk")
        || lower.starts_with("zh-mo")
    {
        return "zh-Hant".into();
    }
    if lower.starts_with("zh") {
        return "zh".into();
    }
    let primary = lower.split('-').next().unwrap_or("en");
    // Other names for catalogue languages: Tagalog, Norwegian Bokmål /
    // Nynorsk, and the legacy ISO codes older Android still reports.
    let primary = match primary {
        "tl" => "fil",
        "nb" | "nn" => "no",
        "iw" => "he",
        "in" => "id",
        "ji" => "yi",
        "mo" => "ro",
        "sh" => "sr",
        other => other,
    };
    if let Some(info) = language_by_code(primary) {
        return info.code.into();
    }
    "en".into()
}

/// Best-effort language from the OS (Android / desktop locale, else `LANG`).
pub fn detect_platform_language() -> String {
    let tag = sys_locale::get_locale()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| std::env::var("LC_ALL").ok())
        .or_else(|| std::env::var("LC_MESSAGES").ok())
        .or_else(|| std::env::var("LANG").ok())
        .unwrap_or_else(|| "en".into());
    match_language_tag(&tag)
}

/// Money in the shop's own number style: `₹1,234.50`, `1.234,50 €`-style
/// separators, Swiss `1'234.50`, or no grouping at all.
pub fn format_money_ex(
    minor_units: i64,
    currency_code: &str,
    decimal_sep: &str,
    thousands_sep: &str,
) -> String {
    let info = currency_by_code(currency_code).unwrap_or(&CURRENCIES[0]);
    let decimal_sep = if decimal_sep.is_empty() { "." } else { decimal_sep };
    let sign = if minor_units < 0 { "-" } else { "" };
    let abs = minor_units.abs();
    let factor = 10i64.pow(info.decimals as u32);
    let major = group_thousands(abs / factor, thousands_sep);
    if info.decimals == 0 {
        return format!("{sign}{}{major}", info.symbol);
    }
    let width = info.decimals as usize;
    let minor = abs % factor;
    format!(
        "{sign}{}{major}{decimal_sep}{minor:0width$}",
        info.symbol,
        minor = minor,
        width = width
    )
}

/// Default number style (`.` decimal, `,` groups) — used wherever no fiscal
/// settings are at hand.
pub fn format_money(minor_units: i64, currency_code: &str) -> String {
    format_money_ex(minor_units, currency_code, ".", ",")
}

/// Three-digit grouping. An empty separator leaves the digits untouched.
fn group_thousands(major: i64, sep: &str) -> String {
    let digits = major.to_string();
    if sep.is_empty() || digits.len() <= 3 {
        return digits;
    }
    let bytes = digits.as_bytes();
    let head = bytes.len() % 3;
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 * sep.len());
    if head > 0 {
        out.push_str(&digits[..head]);
    }
    for (i, chunk) in bytes[head..].chunks(3).enumerate() {
        if i > 0 || head > 0 {
            out.push_str(sep);
        }
        out.push_str(std::str::from_utf8(chunk).unwrap_or_default());
    }
    out
}

/// Major-unit string for editable price fields (no currency symbol).
pub fn format_major_input(minor_units: i64, currency_code: &str) -> String {
    format_major_input_ex(minor_units, currency_code, ".")
}

/// Same, written with the shop's decimal mark. Never grouped: grouping marks
/// in an edit field are noise the seller has to delete.
pub fn format_major_input_ex(
    minor_units: i64,
    currency_code: &str,
    decimal_sep: &str,
) -> String {
    let decimal_sep = if decimal_sep.is_empty() { "." } else { decimal_sep };
    let decimals = currency_by_code(currency_code)
        .map(|c| c.decimals)
        .unwrap_or(2);
    let sign = if minor_units < 0 { "-" } else { "" };
    let abs = minor_units.abs();
    if decimals == 0 {
        return format!("{sign}{abs}");
    }
    let factor = 10i64.pow(decimals as u32);
    let major = abs / factor;
    let minor = abs % factor;
    if minor == 0 {
        format!("{sign}{major}")
    } else {
        let frac = format!("{minor:0width$}", width = decimals as usize);
        let frac = frac.trim_end_matches('0');
        format!("{sign}{major}{decimal_sep}{frac}")
    }
}

/// Parse a seller-typed major amount into minor units.
///
/// Works whatever keyboard and habit the seller has: `50`, `13.5`, `13,5`,
/// `1,234.50`, `1.234,50`, `1 234,50`, `1'234.50`. When both marks appear the
/// *last* one is the decimal; a lone mark is the decimal unless it sits
/// exactly three digits from the end, which is grouping the world over.
pub fn parse_major_input(text: &str, currency_code: &str) -> Result<i64, String> {
    use rust_decimal::Decimal;
    use std::str::FromStr;

    let decimals = currency_by_code(currency_code)
        .map(|c| c.decimals)
        .unwrap_or(2) as u32;
    let text = normalize_major_input(text.trim(), decimals as usize);
    if text.is_empty() {
        return Err("Amount required".into());
    }
    let negative = text.starts_with('-');
    let text = text.trim_start_matches('+').trim_start_matches('-');
    if text.is_empty() || !text.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return Err("Invalid amount".into());
    }
    if text.matches('.').count() > 1 {
        return Err("Invalid amount".into());
    }
    let major = Decimal::from_str(text).map_err(|_| "Invalid amount".to_string())?;
    if major.fract() != Decimal::ZERO {
        let scale = major.normalize().scale();
        if scale > decimals {
            return Err("Too many decimal places".into());
        }
    }
    let mut minor = crate::precise::major_to_minor(major.abs(), decimals)?;
    if negative {
        minor = minor
            .checked_neg()
            .ok_or_else(|| "Amount overflow".to_string())?;
    }
    Ok(minor)
}

/// Percent typed by a seller (`10`, `12.5`, `10,5`, `10 %`) as basis points.
/// A percentage carries two decimals, so hundredths of a percent *are* bps.
pub fn parse_percent_bps(text: &str) -> Result<i64, String> {
    let text = text.trim().trim_end_matches('%').trim();
    if text.is_empty() {
        return Ok(0);
    }
    let bps = parse_major_input(text, "USD").map_err(|_| "Invalid percent".to_string())?;
    if !(0..=10_000).contains(&bps) {
        return Err("Percent must be between 0 and 100".into());
    }
    Ok(bps)
}

/// `1_250` → `12.5`, written with the shop's decimal mark. Empty at zero, so
/// the edit field shows its placeholder instead of a meaningless 0.
pub fn format_percent_bps(bps: i64, decimal_sep: &str) -> String {
    if bps <= 0 {
        return String::new();
    }
    format_major_input_ex(bps, "USD", decimal_sep)
}

/// Rewrite a typed amount into plain `-1234.50` form: group marks gone and a
/// single `.` decimal, whichever local convention the seller used.
fn normalize_major_input(text: &str, decimals: usize) -> String {
    // Spaces and apostrophes only ever group, never separate decimals.
    let stripped: String = text
        .chars()
        .filter(|c| !matches!(c, ' ' | '\u{00a0}' | '\u{202f}' | '\''))
        .collect();
    let decimal_at = match (stripped.rfind('.'), stripped.rfind(',')) {
        (Some(dot), Some(comma)) => Some(dot.max(comma)),
        (Some(dot), None) => decimal_or_group(&stripped, '.', dot, decimals),
        (None, Some(comma)) => decimal_or_group(&stripped, ',', comma, decimals),
        (None, None) => None,
    };
    stripped
        .char_indices()
        .filter_map(|(i, c)| match c {
            '.' | ',' if Some(i) == decimal_at => Some('.'),
            '.' | ',' => None,
            other => Some(other),
        })
        .collect()
}

/// A lone mark is the decimal unless it sits exactly three digits from the
/// end — `1,234` and `1.234` are thousands everywhere except in the handful
/// of currencies that really do carry three decimals.
fn decimal_or_group(text: &str, mark: char, at: usize, decimals: usize) -> Option<usize> {
    if text.matches(mark).count() > 1 {
        return None;
    }
    let after = text.len() - at - mark.len_utf8();
    if after == 3 && decimals != 3 {
        return None;
    }
    Some(at)
}

fn en(key: &str) -> String {
    match key {

        "barcode_ph" => "Barcode / EAN",
        "composition_ph" => "Salt / composition (searchable)",
        "schedule_h_off" => "Schedule H — off (owner flag)",
        "schedule_h_on" => "Schedule H — on (owner flag)",
        "rx_expected_off" => "Rx expected — off (owner flag)",
        "rx_expected_on" => "Rx expected — on (owner flag)",
        "rx_note_ph" => "Prescription note (optional — your wording)",
        "batch_ph" => "Batch no.",
        "expiry_ph" => "Expiry (YYYY-MM-DD)",
        "expiry_alerts" => "Expiry alerts (next 7 days)",
        "expiry_none" => "No batches expiring in the next 7 days.",
        "rx_nudge" => "Owner flagged Rx / Schedule H — add a note if needed.",
        "unlock" => "Unlock",
        "sell" => "Sell",
        "buy" => "Buy",
        "books" => "Day book",
        "books_help" => "Today’s position. Sell = money in. Buy = purchases & expenses. Parties = credit customers & suppliers.",
        "buy_help" => "Expense vouchers and supplier bills (money out). On-account stays on the party ledger.",
        "sell_money_in" => "Sell medicines",
        "buy_money_out" => "Expense / supplier bill",
        "record_purchase" => "Record purchase",
        "add_expense" => "Expense voucher",
        "bank_book" => "Bank book",
        "credit_help" => "Party id is unique (names may repeat). A Customer runs a khata tab (owes us); a Supplier sells us stock (we owe them); both is fine. Ledgers stay separate; reports show net.",
        "party_kind_ph" => "Roles (Customer, Supplier…)",
        "reports_help" => "Day book, debtors & creditors, bank book, expense vouchers, profit & loss.",
        "reports_today" => "Today",
        "reports_month" => "This month",
        "reports_aging" => "Outstanding",
        "reports_balance_sheet" => "Balance",
        "reports" => "Bank book & P&L",
        "undo" => "Undo",
        "stock_minus" => "− Stock",
        "stock_plus" => "+ Stock",
        "settle_cash" => "Settle cash",
        "settle_card" => "Settle card",
        "items" => "Medicines",
        // Short bottom-nav / rail chrome — never the long page title.
        "nav_items" => "Medicines",
        "items_help" => "Tap an item to edit it. New item clears the form. Search by name or short code, set a price (0 is fine), then Add. Sales already recorded keep the name they were charged with.",
        "add_item" => "Add item",
        "new_item" => "New item",
        "adding_item" => "Adding a new item",
        "editing_item" => "Editing",
        "save" => "Save",
        "remove" => "Remove",
        // Remove archives: these rows are the items taken off the menu, and
        // Restore puts one back exactly as it was.
        "removed_items" => "Removed items",
        "removed_help" => "Restore puts the item back in Items exactly as it was — price, photo and category.",
        "restore_item" => "Restore",
        "empty_catalog" => "No medicines yet.",
        "total" => "Total",
        "cash" => "Cash",
        "upi" => "UPI",
        "card" => "Card",
        "credit" => "Parties",
        "clear" => "Clear",
        "today_prefix" => "Today",
        "owed" => "outstanding",
        "back" => "Back",
        "sold_out" => "Unavailable",
        "restock" => "Restock",
        "not_tracked" => "Not tracked",
        "in_stock" => "in stock",
        "marked_sold_out" => "Marked unavailable",
        "qty" => "Wt/Qty",
        "actual" => "Actual",
        "applied" => "Applied",
        "note_ph" => "Note (optional)",
        "rounded" => "ROUNDED",
        "split" => "Split",
        "bill_item_layout" => "Item layout",
        "bill_item_layout_columns" => "Columns",
        "bill_item_layout_stacked" => "Stacked",
        "bill_item_header" => "Column headers",
        "bill_item_name" => "Medicine name",
        "bill_item_qty" => "Qty",
        "bill_item_price" => "Price",
        "bill_item_amount" => "Amount",
        "bill_item_note" => "Rx / sale note",
        "bill_item_col_sep" => "Column rules",
        "slip_col_width" => "Width (mm)",
        "paper_heading" => "Virtual paper",
        "paper_size" => "{w} × {h} mm",
        "paper_roll" => "{w} mm roll",
        "paper_not_set" => "paper not known yet",
        "na" => "N/A",
        "virtual_width_mm" => "Virtual width (mm)",
        "virtual_length_mm" => "Virtual length (mm)",
        "reported_width_mm" => "Reported width (mm)",
        "reported_length_mm" => "Reported length (mm)",
        "print_head_dots" => "Print head width (dots)",
        "print_head_dots_help" => "Dots across the thermal head — 384 on most 58 mm printers, 576 on most 80 mm, 832 on some 104 mm (see its manual). ESC/POS only. A wider slip is cut at the head's edge, not wrapped onto the next line. Blank: sent as drawn.",
        "reported_paper" => "Reported: {paper}",
        "virtual_paper" => "Virtual: {paper}",
        "printer_paper_help" => "Reported is the paper this printer's driver is set to; the app only reads it, and N/A means there is no driver to ask. Virtual is the paper you say is really in the printer, in mm; a blank length is a roll. The printer prints on its own paper; the virtual paper tells the app how much of it is real paper, for the preview, the page length and the place of the slip. Find printers fills a blank virtual paper and never changes one you set.",
        "preview_help" => "This slip as it prints on the printer picked below, at real size on its virtual paper. White is where it prints, grey paper is out of the printer's reach, and faded ink is cut off. The nine squares are the paper: tap where the slip should sit. A long slip goes on more pages. Picking a printer changes the preview only.",
        "slip_col_start" => "Start space (px)",
        "slip_col_end" => "End space (px)",
        "slip_columns" => "Columns",
        "slip_col_header" => "Header",
        "slip_columns_help" => "Each column’s width includes its start and end space. Text wraps inside its column; what lies past the content width is cut, on paper and in the preview.",
        "bill_total_qty_label" => "Total qty label",
        "bill_total_subtotal_label" => "Sub total label",
        "bill_total_grand_label" => "Grand total label",
        "bill_total_paid_label" => "Paid total label",
        "bill_meta_pair" => "Share line with",
        "bill_pair_alone" => "Alone",
        "bill_item_piece_on" => "On",
        "bill_item_piece_off" => "Off",
        "bill_total_qty" => "Total qty",
        "bill_total_subtotal" => "Sub total",
        "bill_total_grand" => "Grand total",
        "bill_total_number_under" => "Number under",
        "bill_total_caption_under" => "Caption under",
        "bill_total_own_line" => "Own line",
        "bill_total_caption_with" => "With the number",
        "bill_total_caption_none" => "No caption",
        "bill_total_place_help" => "Own line prints this total by itself. Under a column, its number is printed in that item column, in this line's size and weight; totals share a row until a column is taken, then a new row starts. The caption goes with the number, under another column, or is left out. Tax, service, rounding and payment lines follow Sub total.",
        // Send slip outcomes (shop device) — the counter reads these mid-rush, in
        // the staff's language; the snack kind is set in code, not guessed
        // from English words (`kot_sent_status`).
        // Client till: queued for the Server, which prints.
        "kot_unassigned" => "Unassigned",
        "settings_hub_help" => "Open one area at a time — less scrolling, clearer choices.",
        "settings_sec_language" => "Language & currency",
        "settings_sec_country" => "Country & tax",
        // Owner language (not "LAN" / "Server/Client" jargon). DeviceSetup
        // still says Server Mode / Client Mode for the one-time choice.
        "settings_sec_tills" => "Other devices",
        "settings_sec_brand" => "Your brand",
        "settings_sec_units" => "Units & conversions",
        "settings_sec_pickers" => "Tax rates",
        "settings_sec_printers" => "Printers",
        "settings_sec_bill" => "Bill & Slip format",
        "settings_sec_selling" => "Schemes & sales",
        "settings_sec_alerts" => "Alerts",
        "settings_sec_sms" => "Local SMS",
        "sms_local_help" => "On the phone: SMS Gateway, Allow a new app, then type that 6-digit code here. Same Wi-Fi. With no phone paired, SMS stays queued and the counter keeps working.",
        "sms_local_code_ph" => "6-digit Allow code",
        "sms_local_pair" => "Pair phone",
        "sms_local_forget" => "Forget phone",
        "sms_local_unpaired" => "No phone paired — SMS stays queued",
        "sms_local_paired" => "Paired · {url}",
        "sms_local_server_only" => "Pair the SMS phone on the shop device",
        "sms_local_pairing" => "Looking for the phone on Wi-Fi…",
        "sms_local_paired_ok" => "Phone paired. Queued SMS will send.",
        "sms_local_forgotten" => "SMS phone forgotten. Queued messages stay queued.",
        "sms_local_bad_code" => "Enter the 6-digit code from SMS Gateway",
        "sms_local_busy" => "Already looking for the phone",
        "sms_local_not_allowed" => "Not allowed to change SMS pairing",
        "alerts_help" => "How long status messages stay on screen for you (this login).",
        "snack_secs_ph" => "Seconds (3–60, default 10)",
        "snack_secs_save" => "Save alert time",
        "snack_secs_saved" => "Alert time saved — {n} seconds",
        "settings_sec_backup" => "Backup & restore",
        "settings_sec_diag" => "Diagnostics",
        "diag_privacy_help" => "Logs stay on this device. Secrets (PIN, passwords) are never stored. Sharing a package off the device needs your explicit approval each time — never sold or given to third parties.",
        "diag_level" => "Detail level",
        "diag_level_error" => "Errors",
        "diag_level_warn" => "Warnings",
        "diag_level_info" => "Info",
        "diag_level_debug" => "Debug",
        "diag_support_start" => "Start 30-min support session",
        "diag_support_stop" => "End support session",
        "diag_support_started" => "Support session on — Debug detail for 30 minutes",
        "diag_support_ended" => "Support session ended",
        "diag_export_local" => "Export local copy",
        "diag_export_local_done" => "Local diagnostics ready at {path} — pick where to save a copy",
        "diag_approve_send" => "Approve share off this device",
        "diag_send_help" => "Approval is one package, then expires. Temporary — used only to fix or improve the product. Not shared with third parties. Works on Linux, Windows, macOS, and Android.",
        "diag_send_approved" => "Share approved for one package (expires soon)",
        "diag_export_send" => "Create share package (needs approval)",
        "diag_export_send_done" => "Share package ready at {path} — pick where to save, then send only to Kumkaj support",
        "diag_save_bundle" => "Save diagnostics copy",
        "diag_bundle_saved" => "Diagnostics copy saved to {path}",
        "diag_bundle_failed" => "Could not save the diagnostics copy — try again",
        "diag_clear" => "Clear diagnostic logs",
        "diag_cleared" => "Diagnostic logs cleared",
        "sidebar_settings" => "Sidebar",
        "sidebar_settings_help" => "Same icons as the side rail. Use ↑ ↓ to reorder. Flip the switch to show or hide. Settings and Lock always stay on the bar.",
        "sidebar_always_on_short" => "Always on",
        "sidebar_menu_items" => "Items",
        "sidebar_enable_all" => "Enable All",
        "sidebar_disable_all" => "Disable All",
        "sidebar_order_saved" => "Sidebar order saved",
        "sidebar_visibility_saved" => "Sidebar visibility saved",
        "sales" => "Sales",
        "day_close" => "Day close",
        "reports_expenses" => "Bank book & P&L",
        "nav_reports" => "Reports",
        "nav_settings" => "Settings",
        "nav_lock" => "Lock",
        "all_items" => "All items",
        "frequent" => "Frequent",
        "added_items" => "Added Item(s)",
        "added_items_empty" => "Nothing on this bill yet — add an item from All items or a category.",
        "frequent_config_help" => "Most sold items from completed bills. Set how many days to look at and how many items to show.",
        "frequent_days_ph" => "Days (1)",
        "frequent_limit_ph" => "Items (24)",
        "frequent_apply" => "Apply",
        "frequent_saved" => "Frequent: last {d} day(s), top {n} — {c} items",
        "frequent_empty" => "No completed sales in this period yet — settle a bill (₹0 allowed when Settings says so) and they show here.",
        "zero_sales" => "Zero-value sales",
        "zero_sales_help" => "Allow items priced ₹0 and bills settled at ₹0 (complimentary / owner wish). On by default so free covers still appear in Frequent and day books.",
        "zero_sales_on" => "Allow ₹0",
        "zero_sales_off" => "Require price",
        "zero_sales_saved_on" => "Zero-value sales allowed",
        "zero_sales_saved_off" => "Sales must have a price above ₹0",
        "added" => "Added",
        "owes_word" => "owes",
        "selected_word" => "Selected",
        "chip_clear_credit" => "clear — Credit or take advance",
        "chip_missing_customer" => "Selected customer missing — pick again",
        "chip_no_customer" => "No customer yet — type a name, then tap Credit",
        "credit_summary_fmt" => "{} customers · open credit {} · advances held {}",
        "recent_label" => "Recent:",
        "inventory" => "Inventory",
        "branches" => "Branches",
        "credit_customers" => "Parties (khata & suppliers)",
        "customer_name_ph" => "Party name",
        "new_customer_ph" => "New party name",
        "item_price_ph" => "Price",
        "start_template" => "Product",

        "team" => "Team",
        "team_pins" => "Team & PINs",
        "my_pin_settings" => "My PIN",
        "settings_hub_help_my_pin" => "Change the unlock PIN for the person signed in on this device.",
        "team_self_help" => "One sign-in: a new PIN, a new password, or both. Leave a box blank to keep what you have. Ask the Owner if you need different screens or rights.",
        "pick" => "Pick",
        "advance" => "Advance",
        "owner" => "Owner",
        "staff" => "Staff",
        "photo" => "Photo",
        "ok" => "OK",
        "this_shop" => "Server",
        "extra_till" => "Client",
        "off" => "Off",
        "server" => "Server",
        "client" => "Client",
        "language_currency" => "Language & currency",
        "language" => "Language",
        "language_setup_hint" => "Follow this device’s language, or pick one yourself.",
        "lang_follow_platform" => "Device language",
        "lang_pick_user" => "Choose language",
        "lang_platform_now" => "Device language now",
        "selected_language" => "Selected",
        "this_device" => "THIS DEVICE",
        "device_use_q" => "How will this device be used?",
        "choose_server" => "Choose a server",
        "choose_server_hint" => "Open an existing server, or create one for another business.",
        "create_new_server" => "Create new server",
        "open_server" => "Open",
        "new_server_name_ph" => "New server name (optional)",
        "server_remove_pin_ph" => "Owner PIN to remove a server",
        "only_owner_remove_server" => "Only the Owner can remove a server",
        "owner_pin_remove_server" => "Owner PIN required to remove this server",
        "device_setup_help" => "This device can be the shop (Server) or an extra till (Client). Opening one does not erase the other. A paired Client remembers the shop — no pairing code on every restart. With no Server yet, Restore backup opens books from a file you pick (same checks as Settings restore).",
        "currency" => "Currency",
        "backup" => "Backup",
        "use" => "Use",
        "dont_use" => "Don't use",
        "add_branch" => "Add branch",
        "add_conversion" => "Add conversion",
        "add_dishes_items" => "Add items",
        "add_item_plain" => "Add item",
        "add_note" => "Add note",
        "add_opening_balance" => "Add opening balance",
        "add_staff" => "Add staff",
        "add_unit" => "Add unit",
        "add_use_name" => "Add / use this name",
        "allow_extra_tills" => "Allow extra tills",
        "amend" => "Amend",
        "apply_country_pack" => "Apply country pack",
        "datetime_appearance" => "Date & time appearance",
        "datetime_appearance_help" => "Books keep year-first RFC3339 inside.\n\nThese only change how dates and clocks look on bills, reports, and the screen.",
        "datetime_example" => "Example now: {ex}",
        "date_order" => "Date order",
        "date_order_dmy" => "D/M/Y",
        "date_order_mdy" => "M/D/Y",
        "date_order_ymd" => "Y-M-D",
        "time_format" => "Clock",
        "time_format_24h" => "24-hour",
        "time_format_12h" => "12-hour",
        "attach_bill_photo" => "Attach bill photo",
        "attach_pdf" => "Attach PDF",
        "attach_photo" => "Attach photo",
        "attachments_last_expense" => "Attachments (last expense)",
        "bank" => "Bank",
        "bank_in" => "Bank in",
        "bank_out" => "Bank out",
        "bank_reconciliation" => "Bank reconciliation",
        "bank_to_till" => "Bank → till",
        "book_add_dish" => "Book — add item / item",
        "book_opening_credit" => "Book — opening credit",
        "branch_name_sell_ph" => "Branch name to sell from",
        "bring_my_book" => "Bring my book",
        "business_tax_id_ph" => "Business tax id",
        "caption_bank" => "BANK",
        "caption_bills" => "BILLS",
        "caption_outstanding" => "OUTSTANDING",
        "caption_payments_today" => "PAYMENTS TODAY",
        "caption_today" => "TODAY",
        "card_amount_ph" => "Card amount",
        "cash_amount_ph" => "Cash amount",
        "cash_memo" => "Cash memo",
        "choose_icon" => "Choose icon",
        "choose_logo" => "Choose logo",
        "clear_icon" => "Clear icon",
        "clear_photo" => "Clear photo",
        "copy_day_book_csv" => "Copy day book CSV",
        "copy_day_close" => "Copy day close",
        "copy_items_csv" => "Copy items CSV",
        "copy_outstanding_csv" => "Copy outstanding CSV",
        "copy_parties_csv" => "Copy parties CSV",
        "copy_party_ledger_csv" => "Copy party ledger CSV",
        "copy_receipt" => "Copy receipt",
        "share_whatsapp" => "Share WhatsApp",
        "lan_pages_heading" => "Customer pages on Wi‑Fi",
        "lan_pages_help" => "On this shop’s Wi‑Fi, customer pages work for the display board and feedback. People on mobile data need Cloud later. A card terminal or payment link is optional and never blocks the counter.",
        "diag_send_heading" => "Share off this device",
        "crm_heading" => "Customers & messages",
        "crm_help" => "Birthday, loyalty, inactive and top guests — queue SMS or WhatsApp intents. Use {name} and {points} in the message. Owner taps send; nothing blasts by itself.",
        "crm_queue_sms" => "Queue SMS",
        "crm_queue_wa" => "Queue WhatsApp",
        "crm_seg_bday_week" => "Birthday week",
        "crm_seg_bday_month" => "Birthday month",
        "crm_seg_phone" => "With phone",
        "crm_seg_loyalty" => "Loyalty",
        "crm_seg_inactive" => "Inactive",
        "crm_seg_top" => "Top spenders",
        "birthday_ph" => "Birthday (MM-DD)",
        "crm_message_ph" => "Birthday message ({name}, {points}…)",
        "till_apply_redeem" => "Apply on bill",
        "till_clear_redeem" => "Clear redeem",
        "till_wallet_topup" => "Top up wallet",
        "till_issue_voucher" => "Issue voucher",
        "till_points_ph" => "Points to redeem",
        "till_wallet_ph" => "Wallet amount to spend",
        "till_voucher_code_ph" => "Voucher code",
        "till_voucher_amt_ph" => "Voucher amount (blank = all)",
        "till_wallet_topup_ph" => "Top-up wallet amount",
        "till_voucher_issue_amt_ph" => "Issue voucher amount",
        "till_voucher_issue_code_ph" => "New voucher code",
        "bulk_price_apply" => "Apply bulk price",
        "copy_report" => "Copy report",
        "counted_cash_ph" => "Counted cash in drawer",
        "country_tax" => "Country & tax",
        "create_backup" => "Create backup",
        "credit_limit_heading" => "Credit limit (selected / named party)",
        "delete_party" => "Delete selected party",
        "done_open_books" => "Done — open books",
        "drawer_count" => "Drawer count (optional)",
        "expense_heading" => "Expense",
        "export_day" => "Export day",
        "extra_note_bill_ph" => "Extra note on this bill",
        "extra_tills_heading" => "Extra tills",
        "other_devices_help_heading" => "Set up other devices",
        "other_devices_help" => "On this device (Server): Other devices → Allow extra tills. Note the pairing code and Wi‑Fi address. Tap Allow other devices to connect if it appears. On a computer, tap Start with this computer. On each other device: install the app, choose Client Mode, Find the shop's server (or type the address), enter the pairing code, Pair now. Orders wait on the device if Wi‑Fi drops and go when the Server answers again. Extra printers are set on the Server (Settings → Printers) — extra tills send bills there.",
        "forget_shop" => "Forget this shop",
        "goods_received" => "Goods received",
        "import_day" => "Import day",
        "import_items_csv_plain" => "Import items CSV…",
        "import_parties_csv" => "Import parties CSV…",
        "item_name" => "Item name",
        "login_id_ph" => "Username",
        "mark_cleared" => "Mark cleared",
        "new_party_clear" => "New party (clear form)",
        "new_party_kind_supplier_ph" => "New party kind (Supplier)",
        "next_order" => "Next order (clear desk)",
        "note_gstin_ph" => "Note / GSTIN / reminder",
        "notes_attach_party" => "Notes & attachments (selected party)",
        "notes_attach_sale" => "Notes & attachments (selected sale)",
        "on_account_ap" => "On account (AP)",
        "org_optional_ph" => "Organization (optional)",
        "paid_by" => "Paid by",
        "paid_now" => "Paid now",
        "pair_now" => "Pair now",
        "pairing_code_ph" => "Pairing code",
        "party_name_selected_ph" => "Party name (or use selected)",
        "password_ph" => "Password",
        "pay_ap_card" => "Pay AP card",
        "pay_ap_cash" => "Pay AP cash",
        "pay_ap_heading" => "Pay what we owe them (AP)",
        "pay_ap_upi" => "Pay AP UPI",
        "pay_selected_heading" => "Pay selected (settle debt / take advance)",
        "print_open" => "Print / open",
        "reason_amend_ph" => "Reason (amend / void / refund)",
        "reason_note_ph" => "Reason / note (wastage…)",
        "record_day_close" => "Record day close",
        "business_day" => "When does Today reset?",
        "business_day_help" => "Until Day close keeps Day book going past midnight until you record day close. Calendar midnight cuts at 12:00 am local.",
        "biz_day_until_close" => "Until Day close",
        "biz_day_midnight" => "Calendar midnight",
        "business_day_saved" => "Business day saved",
        "report_day_lens" => "View Today as",
        "report_day_lens_help" => "View only — does not change when Day close resets Today. By Day close follows the last day close; By midnight cuts at local 12:00 am.",
        "report_lens_day_close" => "By Day close",
        "report_lens_midnight" => "By midnight",
        "refresh_from_shop" => "Refresh from shop",
        "refund" => "Refund",
        "remove_selected" => "Remove selected",
        "request_bill" => "Request bill",
        "restaurant_name_ph" => "Shop name (optional)",
        "restore_backup" => "Restore backup",
        "role_both" => "Both",
        "role_admin" => "Admin",
        "role_cashier" => "Cashier",
        "role_customer" => "Customer",
        "role_manager" => "Manager",
        "history_retention" => "Trading history",
        "history_retention_help" => "Auto-clear old sales and old tickets. Medicines, staff, and settings stay. Clear now wipes all trading rows and keeps setup.",
        "history_off" => "Keep",
        "history_day_close" => "On day close",
        "history_after_hours" => "After hours",
        "history_hours_ph" => "Hours (1–168, default 4)",
        "history_hours_save" => "Save hours",
        "history_clear_now" => "Clear history now",
        "history_hours_saved" => "History hours saved",
        "rollup" => "Roll-up",
        "save_brand" => "Save brand",
        "save_business_id" => "Save business id",
        "save_features" => "Save",
        "save_features_named" => "Save {name}",
        "save_features_ok" => "Saved setup for {name}",
        "save_names" => "Save names",
        "second_way" => "Second way",
        "server_ip_ph" => "Server IP (e.g. 192.168.1.10)",
        "set_credit_limit" => "Apply limit to party",
        "set_login_selected" => "Apply login to selected",
        "set_login_named" => "Apply login to {name}",
        "shop" => "Shop",
        "show" => "Show",
        "spreadsheet_csv" => "Spreadsheet (CSV)",
        "start_fresh" => "Start fresh",
        "stop_extra_tills" => "Stop extra tills",
        "backup_auto" => "Backed up automatically every day · last {when} · the last 14 days are kept in {dir}.",
        "backup_auto_none" => "Backed up automatically every day — the first one runs in a moment.",
        "backup_copy_to" => "Copies also go to {dir}.",
        "backup_copy_btn" => "Also copy backups to a folder…",
        "autostart_off" => "Start with this computer",
        "autostart_on" => "Starts with this computer ✓ — tap to stop",
        "autostart_done_on" => "This computer now opens the app when it starts — the shop's server is back after a power cut.",
        "autostart_done_off" => "This computer no longer opens the app when it starts.",
        "device_forgotten" => "The shop forgot this device — pair it again with the shop's current code. Orders waiting on it are kept.",
        "lan_offline" => "Shop server unreachable",
        "forget_device" => "Forget",
        "last_seen" => "seen",
        "copy_pair_code" => "Copy pairing code",
        "new_pair_code" => "New pairing code",
        "pair_finishing" => "Finishing pair… applying the shop's books",
        "pair_opening" => "Opening the till…",
        "lan_offline_waiting" => "Shop server unreachable · {n} waiting",
        "lan_connecting" => "Connecting to shop…",
        "lan_live" => "Live",
        "lan_sending" => "{n} sending",
        "lan_sign_in_to_send" => "Sign in again to send {n}",
        "lan_pair_again" => "Pair this device again",
        "lan_update_app" => "Update the app — this device and the shop's server have different versions",
        "allow_firewall" => "Allow other devices to connect",
        "firewall_blocked" => "This computer's firewall is blocking other devices — tap Allow other devices to connect.",
        "firewall_waiting" => "Waiting for the admin prompt…",
        "lan_join_help" => "On the other device: Client Mode → Find the shop's server (or type {addr}) → pairing code {code}.",
        "lan_pair_status" => "Wi‑Fi {addr}",
        "lan_join_help_no_addr" => "Connect this device to Wi‑Fi for an address.",
        "lan_not_listening" => "Not accepting devices (port {port} busy). Restart the app.",
        "lan_tills_off" => "Extra tills are off. Allow them to let another device join.",
        "paired_with" => "Paired · {url}",
        "not_paired" => "Not paired",
        "choose_device_use" => "Choose Server or Client.",
        "paired_note" => "Paired. Unlock to sell, or Refresh for the latest.",
        "last_update_at" => "Last update: {time}.",
        "pair_intro" => "Find the server, or type its address and pairing code.",
        "queue_waiting" => "Waiting to reach the shop ({n}):",
        "queue_tries" => "Tried {n} times · last answer: {e}",
        "save_backup_copy" => "Save a backup copy…",
        "backup_copy_saved" => "Backup copy saved — keep it off this device (a USB stick or another device)",
        "backup_copy_overdue" => "No backup copy has left this device for {n} days — Settings → Backup",
        "backup_copy_failed" => "The backup copy could not be saved there — pick another place",
        "clock_off" => "This device's clock is {min} min off the shop's server — set the right time on this device",
        "printers_heading" => "Printers",
        "printers_help" => "Find printers, tap one to select it, then Print a test page on that device only. Bill printers: Bill & Slip format → Bill.",
        "printers_host_only" => "Printers are set on the shop device (Server). This till sends bills and old tickets there — Find / add / assign stay on the Server. Test page and bill print size go to the Server.",
        "printers_find_heading" => "Find printers",
        "printers_find_tip" => "Find scans this device and keeps the list up to date.",
        "printers_pool_empty" => "(none yet — tap Find)",
        "printer_assign_dd" => "Real printer: {place}",
        "printer_assign_pick" => "Select real printer",
        "printer_profile_heading" => "Layout",
        "vp_delivery_heading" => "Delivery",
        "vp_delivery_help" => "How this virtual printer sends jobs — OS document, raw bytes, or ESC/POS. Slip content (type size, wrap, margins) is decided by the bill / Slip format, not here.",
        "vp_delivery_spooler" => "OS document (system spooler)",
        "vp_delivery_escpos" => "ESC/POS thermal commands",
        "virtual_printer_new" => "New virtual printer",
        "virtual_printer_selected" => "Editing “{name}” — tap another in the list to switch",
        "config_layout_portrait" => "Portrait",
        "config_layout_landscape" => "Landscape",
        "config_send_os" => "System spooler",
        "config_send_escpos" => "ESC/POS",
        "virtual_printers_heading" => "Virtual printers",
        "virtual_printers_empty" => "No virtual printers yet — set values below, then Save. After you have some, tap one in the list to edit.",
        "virtual_printer_name_ph" => "Virtual printer name",
        "virtual_printer_create" => "Create virtual printer",
        "virtual_printer_save" => "Save virtual printer",
        "virtual_printer_delete" => "Delete virtual printer",
        "virtual_printer_created" => "Virtual printer “{name}” created",
        "virtual_printer_deleted" => "Deleted virtual printer “{name}”",
        "virtual_printer_updated" => "Virtual printer updated",
        "virtual_printer_updated_named" => "Virtual printer “{name}” updated",
        "virtual_draft_layout" => "Values set for next virtual printer",
        "virtual_need_real" => "Select a real printer first",
        "virtual_need_select" => "Select a virtual printer to delete",
        "real_printer_selected" => "Selected: {name}",
        "route_editing" => "Editing: {name}",
        "route_cleared" => "Cleared {name}",
        "route_tap_selected" => "selected",
        "printer_target_ph" => "Printer name or host:9100",
        "printer_target_default" => "this computer's usual printer (blank address)",
        "route_bill" => "Bill",
        "station_print_pick_first" => "Pick a dispensary section first",
        "bill_printers_dd" => "Printers for the bill",
        "bill_printers_dd_n" => "{n} printer(s) for the bill · tap to change",
        "printer_mode_first" => "First that works",
        "printer_mode_all" => "Print on all",
        "station_vp_attached" => "Printer attached",
        "station_vp_detached" => "Printer removed from station",
        "print_test_page" => "Print a test page",
        "no_printer_assigned" => "No printer",
        "test_page_pick_first" => "Pick printer(s) for a test page first — then Print a test page",
        "test_printers_dd" => "Printers for a test page",
        "test_printers_dd_n" => "{n} printer(s) for a test page · tap to change",
        "test_printer_picked" => "Test on: {name}",
        "test_printer_cleared" => "Not testing on: {name}",
        "test_page_sent_n" => "Test page sent to {n} printer(s)",
        "printers_saved" => "Saved",
        "test_page_sent_one" => "Test page sent to {name} — check that printer",
        "printers_found" => "Found {n}: {list}",
        "printers_find_synced" => "Found {n} — {new} new",
        "printer_already_added" => "already added",
        "printer_already_saved" => "Already saved: {name}",
        "find_printers" => "Find printers",
        "printers_looking" => "Looking…",
        "saving_printer" => "Adding printer…",
        "cancelled" => "Cancelled",
        "press_back_again_exit" => "Press back again to exit",
        "printers_tap_find" => "Tap Find to list printers this device can use.",
        "printers_none_found" => "None found — type a system printer name or an IP (e.g. 192.168.1.50).",
        "printer_from_find" => "Added {name}",
        "queue_refused" => "Not accepted by the shop ({n}) — check each one at the counter:",
        "clear_not_accepted" => "Checked — clear this list",
        "device_name_ph" => "This device's name",
        "lan_last_update" => "last update {time}",
        "lan_not_accepted" => "{n} not accepted",
        "connected_now" => "connected now",
        "backup_failed" => "The last automatic backup failed: {e}",
        "backup_overdue" => "No backup for {n} days — keep the app open on this device so it can back up.",
        "disk_low" => "Only {mb} MB free on this device — backups will soon fail. Free up some space.",
        "connection_to_shop" => "Connection to the shop",
        "supplier_name_ph" => "Supplier name (or party)",
        "supplier_ph" => "Supplier",
        "switch_device" => "Switch this device",
        "take_payment" => "Take payment",
        "tax_added_till" => "{tax} exclusive",
        "tax_inside_price" => "{tax} inclusive",
        "tax_invoice" => "Tax invoice",
        "till_to_bank" => "Till → bank",
        "units_heading" => "Units",
        "unlock_after_pairing" => "Enter PIN",
        "unlock_with_login" => "Unlock with login",
        "unmark" => "Unmark",
        "update_my_password" => "Update my password",
        "update_my_pin" => "Update my sign-in",
        "duress_heading" => "Emergency unlock PIN (Owner only)",
        "duress_help" => "Offline Server/Client LAN only — not a cloud feature. Off by default: Owner turns it on once by saving this PIN (Team, including on a Client till). If this PIN is typed at unlock instead of a real staff PIN, books entries are wiped on the Server and the till opens as Owner looking normal — medicines, prices, counters, staff and settings stay. Schema and config are not deleted. Never the same as anyone's PIN. Turn off with the clear button.",
        "duress_pin_ph" => "Emergency PIN (4–12 digits)",
        "duress_confirm_ph" => "Type again to confirm",
        "save_duress_pin" => "Save emergency PIN",
        "clear_duress_pin" => "Turn off emergency PIN",
        "duress_on" => "Emergency unlock PIN is on",
        "duress_off" => "Emergency unlock PIN is off",
        "duress_saved" => "Emergency unlock PIN saved",
        "duress_cleared" => "Emergency unlock PIN turned off",
        "upi_amount_ph" => "UPI amount",
        "void" => "Void",
        "write_off_ap" => "Write off AP",
        "write_off_heading" => "Write off (clear without payment)",
        "write_off_nil" => "Write off / nil balance",
        "your_brand" => "Your brand (in-app)",
        "your_categories" => "Your categories",
        "account_kind" => "Account kind (tap one)",
        "actual_total_cap" => "ACTUAL TOTAL",
        "amend_help" => "Select a sale to amend, void, or refund. Amendments keep full history. Rounded Total starts equal to Applied — edit only to round. Void and refund may need an Owner or Manager PIN (typed above; recorded with your name).",
        "applied_total_cap" => "APPLIED TOTAL",
        "bank_balance" => "Bank balance",
        "bank_net_today" => "Bank net today",
        "branch_export_help" => "Export writes branch_snapshot_CODE_DATE.json into the backups folder and copies it to the clipboard. To import another outlet's day, save its file as import_branch_snapshot.json in the same folder, then tap Import.",
        "brand_shown_help" => "Shown on screens inside the app. The installed app name and icon on this device stay as the platform listing.",
        "app_icon" => "App icon",
        "logo_help" => "Optional shop mark on screens in the app.",
        "onboard_layout" => "What you get",
        "item_photo_help" => "Optional. Without a photo we show initials from the item name.",
        "stamp_heading" => "Stamp",
        "stamp_image_help" => "Optional stamp image on printed bills and the customer display.",
        "payment_qr_heading" => "Payment QR",
        "payment_qr_image_help" => "Static QR on bills and customer display; otherwise paying uses a dynamic UPI QR from the VPA above.",
        "cash_in_hand" => "Cash in hand (till)",
        "change_my_pin_heading" => "My sign-in",
        "connect_to_server" => "Connect to the Server",
        "counter_locked" => "Counter 01 · Locked",
        "country_pack_help" => "A country pack sets the tax name and maths, the instant-pay rail, and the business id printed on bills. Kumkaj does not file taxes or issue government e-invoices anywhere.",
        "currency_use_help" => "Scroll and tap Use for any supported currency.",
        "day_close_help" => "Recording a day close saves this summary (and drawer variance if counted) to the audit log. It does not stop selling.",
        "expenses_word" => "Expenses",
        "feature_access_help" => "What they can open — optional; the job above already sets a default",
        "fresh_book_tabiyat" => "Fresh = empty catalogue (add items later). Book = type opening stock and who owes you below.",
        "fresh_selected" => "Fresh selected — catalogue stays empty. Tap Done when ready.",
        "gross_word" => "Gross",
        "how_start" => "How do you want to start?",
        "later_country_pack" => "Later: Settings → apply your country pack for tax and pay labels.",
        "local_badge" => "LOCAL",
        "mix_type_hint_tabiyat" => "Split across cash / UPI / card / credit if needed. Credit needs a customer above.",
        "money_in_sales" => "Money in (sales)",
        "net_word" => "Net",
        "offline_badge" => "OFFLINE",
        "optional_login_help" => "Optional login (id + password). Owner sets once; only the user can change password later.",
        "or_unlock_login" => "Or unlock with login",
        "or_unlock_shop_login" => "Or unlock with shop login",
        "shop_login_help" => "Optional: unlock with this shop's staff username and password instead of PIN (works offline).",
        "cloud_account_title" => "Tabiyat account",
        "cloud_account_help" => "Register or sign in with the same account as tabiyat.shop/account. Creates your cloud id and free plan.",
        "cloud_name_ph" => "Name (optional)",
        "cloud_email_ph" => "Email",
        "cloud_password_ph" => "Password",
        "cloud_continue" => "Continue",
        "cloud_forgot" => "Forgot password?",
        "cloud_web_methods" => "Google and other methods on the website",
        "cloud_signing_in" => "Signing in…",
        "cloud_sending_reset" => "Sending reset link…",
        "cloud_forgot_sent" => "If that email has an account, a reset link is on the way.",
        "cloud_welcome" => "Signed in as {user} · {plan}",
        "cloud_created" => "Account created. Check your email to verify when you can.",
        "cloud_cancel" => "Cancel",
        "permission_preset" => "Job",
        "product_only_tabiyat" => "Tabiyat is the pharmacy operating system: medicine sell, batch/expiry bookkeeping, credit and books — offline on your devices. Schedule H / Rx flags are owner notes, not compliance.",
        "purchases_cogs" => "Purchases (COGS)",
        "restore_help" => "Restore: pick a backup. The books open as they were then; the books as they are now are saved first, so this can be undone.",
        "wipe_data_heading" => "Delete local data",
        "wipe_data_help" => "Owner only — same choices as Windows uninstall. Business records clears trading history but keeps items and setup (like the emergency unlock PIN). Shop setup removes the books database. Screen preferences clears window/language. Confirm with the Owner PIN. The emergency unlock PIN on Team is separate (covert wipe at unlock).",
        "wipe_trading" => "Business records",
        "wipe_schema" => "Shop setup",
        "wipe_ui" => "Screen preferences",
        "wipe_owner_pin_ph" => "Owner PIN to delete",
        "wipe_delete_selected" => "Delete selected",
        "wipe_owner_only" => "Only the Owner can delete local data.",
        "restore_owner_only" => "Only the Owner can restore a backup.",
        "wipe_owner_pin_needed" => "Enter the Owner PIN to delete local data.",
        "wipe_nothing_selected" => "Choose what to delete first.",
        "wipe_done" => "Selected local data deleted.",
        "wipe_schema_done" => "Shop setup wiped — choose Server or Client to continue.",
        "rounded_total" => "Rounded Total",
        "setup_app_tabiyat" => "Set up Tabiyat",
        "shop_logo_optional" => "Shop logo (optional)",
        "stock_type_help" => "Type the item name (part of it is enough), a quantity, then adjust. Items that are not counted yet need Start tracking once.",
        "team_owner_help" => "Leave the person blank to add someone: name, job, username, PIN, and an optional password, then Add. Pick a person to edit that same kind of form — name, username, password, screens, and rights — then Save. Your own PIN and password are one sign-in at the bottom. The Owner does not change anyone else's PIN.",
        "staff_name_ph" => "Staff name",
        "staff_copy_hire_ph" => "Copy setup from (optional)",
        "staff_copy_hire" => "Use this person's setup",
        "staff_edit_name_ph" => "Display name",
        "staff_rename" => "Save name",
        "staff_copy_edit_ph" => "Copy setup from someone",
        "staff_copy_edit" => "Copy their setup onto selected",
        "staff_copy_edit_onto" => "Copy their setup onto {name}",
        "staff_deactivate_named" => "Remove {name}",
        "staff_renamed" => "Name saved",
        "staff_setup_copied_hire" => "Setup copied from {name} — set a new name and PIN, then Add staff",
        "staff_setup_copied_edit" => "Copied {from}'s setup onto {to}",
        "staff_copy_need_selected" => "Select who to edit first",
        "staff_copy_same" => "That is the same person — pick someone else",
        "staff_rename_need_selected" => "Select who to rename first",
        "team_pick_hint" => "Pick who to edit — screens, money rights, and stations appear for that person only.",
        "team_features_changed" => "Screens changed — Save setup for this person",
        "team_rights_changed" => "Rights changed — Save setup for this person",
        "they_owe_us" => "They owe us",
        "unit_at_cap" => "Unit @",
        "units_help" => "Codes for item labels (kg, piece, bag). Every unit must link — directly or through other units — to a standard (kg · cm · ml · pc), e.g. 1 crate = 2 box and 1 box = 20 cm. Conversions: 1 from = factor to. Currencies are never units.",
        "units_picker_help" => "Tap On/Off to show a unit in Buy and Items pickers. Off units still convert.",
        "unit_picker_on" => "On",
        "unit_picker_off" => "Off",
        "we_owe_them" => "We owe them",
        "who_unlocking" => "Who is unlocking?",
        "locked_word" => "Locked",
        "set_owner_pin" => "SET OWNER PIN",
        "enter_owner_passcode" => "ENTER OWNER PIN",
        "enter_staff_passcode" => "ENTER STAFF PIN",
        "pin_hint_choose" => "Choose 4–12 digits · Enter or Unlock to save",
        "pin_hint_new" => "New 4–12 digit Owner PIN · Enter or Unlock",
        "pin_hint_shop_code" => "Shop device · pairing code {}",
        "pin_hint_books" => "This device holds the books",
        "pin_hint_paired" => "Extra till paired — unlock to sell",
        "pin_hint_pair_first" => "Extra till — pair to the shop device first",
        "unlock_to_continue" => "Unlock to continue",
        "no_staff_yet" => "No staff yet — unlock as Owner, then Team",
        "icon_new_selected" => "Icon: new file selected — tap Save brand",
        "icon_custom" => "Icon: custom venue mark",
        "icon_default" => "Icon: Kumkaj mark (default) — choose a custom one",
        "logo_yours" => "Logo: your shop logo — shown on screens and receipts",
        "logo_default" => "Logo: Kumkaj mark (default) — choose your own if you have one",
        "setup_complete" => "Setup complete",
        "onboard_fresh_tmpl" => "Fresh · {} — catalogue starts empty; add items in Items, then Done.",
        "onboard_book_tmpl" => "Book · {} — add items and opening credit, then Done.",
        "tmpl_blurb" => "Pharmacy counter: medicines, batch/expiry, khata, books.",
        "reports_facet_title" => "Reports",
        "reports_facet_help" => "Day books, party aging, bank posts, and period P&L.",
        "against_bill_ph" => "Against bill # (optional)",
        "aliases_ph" => "Aliases (other names)",
        "amount_blank_full_ph" => "Amount (blank = full balance)",
        "amount_owed_ph" => "Amount owed",
        "amount_ph" => "Amount",
        "amount_received_ph" => "Amount received",
        "amount_we_pay_ph" => "Amount we pay",
        "business_name_ph" => "Business name",
        "code_bag_ph" => "Code (bag)",
        "conv_factor_ph" => "Factor (25 = 1 bag → 25 kg)",
        "country_code_ph" => "Country code (IN, GB…)",
        "credit_khata_amount_ph" => "Credit / khata amount",
        "credit_limit_ph" => "Credit limit (0 = none)",
        "from_code_ph" => "From code (bag)",
        "login_id_opt_ph" => "Username (required, unique)",
        "manager_pin_ph" => "Manager PIN (if required)",
        "new_branch_name_ph" => "New branch name",
        "new_password_ph" => "New password (optional)",
        "new_pin_ph" => "New PIN (4–12 digits)",
        "note_bank_ph" => "Note (deposit, withdrawal, …)",
        "note_buy_expense_ph" => "Note (fuel, rent, …)",
        "options_tabiyat_ph" => "Options (Size*: Small=199, Large=399…)",
        "phone_ph" => "Phone",
        "place_name_ph" => "Name of this place",
        "qty_example_ph" => "Qty (e.g. 1.5 for kg)",
        "quantity_ph" => "Quantity",
        "reason_required_ph" => "Reason (required)",
        "service_pct_ph" => "Service % (0 / 10 / 12)",
        "short_code_ph" => "Short code (MG02)",
        "starting_password_ph" => "Starting password (optional)",
        "starting_pin_ph" => "Starting PIN (4–12 digits)",
        "tax_rate_ph" => "Tax rate or % (e.g. 5, 18)",
        "to_code_ph" => "To code (kg)",
        "uncleared_no_ph" => "Uncleared # above",
        "unit_cost_ph" => "Unit cost",
        "unit_name_bag_ph" => "Name (Bag)",
        "unit_plate_ph" => "Unit (blank = each)",
        "pay_credit" => "Credit",
        "book_kind_today" => "Today books",
        "book_kind_month" => "This month books",
        "book_kind_aging" => "Outstanding / debit-credit",
        "book_kind_balance" => "Balance sheet",
        "order_help" => "Tap an item to add it.",
        "categories_help" => "Tap Use to file the item above under that category. Photo gives the category a picture; without one it shows its initials.",
        "dish_search_ph" => "Item name",
        "sizes_as_items_ph" => "Sizes (Half=120, Full=200)",
        "dish_group_ph" => "Pack group (optional)",
        "discount" => "Discount",
        "remove_discount" => "Remove discount",
        "apply_discount" => "Apply discount",
        "save_opening_cash" => "Save opening cash",
        "close_shift_print" => "Close shift and print slip",
        "discount_ph" => "10% or 50",
        "discount_reason_ph" => "Reason (regular guest, late…)",
        "opening_float_ph" => "Opening cash in the drawer",
        "shift_counted_ph" => "Cash counted at handover",
        "opening_float" => "Opening cash (float)",
        "shift_handover" => "Shift handover",
        "shift_since" => "This shift since",
        "expected_in_drawer" => "Expected in drawer",
        "right_discount" => "Give a discount",
        "new_category_row" => "New category — created when you save the item",
        "your_category" => "Your category",
        "suggested_category" => "Suggested — from our items",
        "category_search_ph" => "Category",
        "cancel_item_short" => "Cancel",
        "return_to_customer" => "Return to customer",
        "short_by" => "Short by",
        "tip_not_sale" => "Tip (staff's, not a sale)",
        "right_settle" => "Take payment",
        "right_allowed" => "Allowed",
        "right_with_approval" => "With approval",
        "right_denied" => "Not allowed",
        "editing_staff" => "Editing",
        "finding_server" => "Looking for the shop's server on this Wi‑Fi…",
        "no_server_found" => "None found. On the Server: Settings → Other devices → Allow extra tills (same Wi‑Fi). Or type the IP shown there.",
        "servers_found_pick" => "Tap the shop you want to connect to.",
        "server_host_selected" => "Using {host} — enter the pairing code, then Pair now.",
        "approval_pin_ph" => "Manager PIN (only if asked)",
        "menu_search_ph" => "Search item or short code",
        "customer_paid_ph" => "Customer paid",
        "tip_ph" => "Tip",
        "find_server" => "Find the shop's server",
        "bill_format" => "Bill format",
        "bill_header_ph" => "Address | phone",
        "fssai_ph" => "Drug licence no. (optional — your wording)",
        "bill_footer_ph" => "Footer (e.g. Thank you)",
        "kot_field_on" => "show",
        "kot_field_off" => "hide",
        "kot_field_show" => "Show",
        "kot_field_hide" => "Hide",
        "bill_line_logo" => "Logo",
        "bill_line_shop" => "Shop",
        "bill_line_address" => "Address",
        "bill_line_fssai" => "FSSAI",
        "bill_line_title" => "Title",
        "bill_line_customer" => "Customer",
        "bill_line_bill_no" => "Bill no",
        "bill_line_time" => "Time",
        "bill_line_cashier" => "Cashier",
        "bill_line_items" => "Items",
        "bill_line_total" => "Total",
        "bill_line_footer" => "Footer",
        "bill_line_upi" => "UPI",
        "bill_logo_picture" => "Picture",
        "bill_logo_help" => "Width and Height in px. Blank follows the picture: one blank keeps its shape, both blank use its own size; both set fit it inside, never stretched. No picture: a shown Logo keeps its Height as blank space; Hide removes it.",
        "bill_logo_choose" => "Choose picture",
        "bill_logo_remove" => "Remove picture",
        "bill_logo_none" => "No picture",
        "bill_logo_unreadable" => "Not a picture this app can read",
        "bill_logo_width" => "Width (px)",
        "bill_logo_height" => "Height (px)",
        "bill_logo_tones" => "Greys",
        "bill_logo_tones_help" => "Solid: each dot black or white, for crisp logos. Shaded: greys become fine dot patterns, for photos and soft shading.",
        "bill_logo_solid" => "Solid",
        "bill_logo_shaded" => "Shaded",
        "kot_weight_light" => "Light",
        "bill_kot_panel_help" => "Bill layout and content width. Cashier is who issued or settled the bill — the full sale story stays in the books.",
        "std_size_ph" => "e.g. 18, 20, 26…",
        "kot_weight_regular" => "Regular",
        "kot_weight_bold" => "Bold",
        "kot_align_start" => "Start",
        "kot_align_center" => "Center",
        "kot_align_end" => "End",
        "content_width_bill" => "Bill content width (mm)",
        "content_width_ph" => "Content width 40–210 mm",
        "content_width_bill_help" => "How wide the customer bill prints. Default 210 mm (page). 58 mm narrow slip, 80 mm wide slip, 112 mm 4-inch, 210 mm A4-wide. Type any value from 40 to 210. Tickets have their own width on the slip tab.",
        "vp_paper_width" => "Content width (mm)",
        "vp_paper_width_ph" => "Content width 40–210 mm",
        "vp_paper_width_help" => "Content width is set under Bill & Slip format — separately for the bill (default 210 mm) and the ticket (default 80 mm).",
        "std_size" => "Font size",
        "kot_copies" => "Copies",
        "kot_copies_1" => "1",
        "kot_copies_2" => "2",
        "kot_copies_3" => "3",
        "test_bill_format" => "Test bill",
        "test_bill_sent" => "Bill preview sent",
        "test_print_no_printer" => "No printer for that job — choose one on this screen",
        "std_print" => "Bill print size",
        "std_print_help" => "Font size for Standard Portrait and Landscape bill jobs on OS / document printers (enter points — not Small/Normal/Large). Same size on both orientations.",
        "save_std_print" => "Save bill print size",
        "std_print_saved" => "Bill print size saved",
        "print_brand_kit" => "Print brand kit",
        "print_brand_kit_help" => "Optional stamp and payment QR images on bill faces and the LAN customer display. Dynamic UPI QR from the VPA above still works when no payment QR image is set.",
        "choose_stamp" => "Choose stamp",
        "clear_stamp" => "Clear stamp",
        "stamp_set" => "Stamp: on file — shown on customer display and named on printed bills",
        "stamp_none" => "Stamp: none",
        "choose_payment_qr" => "Choose payment QR",
        "clear_payment_qr" => "Clear payment QR",
        "payment_qr_set" => "Payment QR: on file — shown on customer display (replaces amount UPI QR there)",
        "payment_qr_none" => "Payment QR: none — amount QR from UPI ID when paying",
        "team_pick_ph" => "Staff to edit (name or username)",
        "select_staff" => "Select this staff",
        "rights_help" => "Money actions for this person — tap to cycle: Allowed → Needs boss PIN → Not allowed. Print bill again is bills only; sections are the checklist below.",
        "own_item_name" => "Use this as your own item name",
        "on_your_menu" => "In the medicine list",
        "edit" => "Edit",
        "schemes" => "Schemes / offers",
        "schemes_help" => "Buy-one-get-one, percent off, and fixed bundles. Example: Buy 2 paracetamol get 1 vitamin.",
        "scheme_bogo_ph" => "Buy 2 paracetamol get 1 vitamin",
        "add_scheme" => "Add BOGO",
        "schedule_ph" => "Hours (e.g. Mon-Fri 07:00-11:00)",
        "upi_vpa_ph" => "UPI ID (VPA)",
        "upi_payee_ph" => "UPI payee name (optional)",
        "show_upi_qr" => "Show UPI QR",
        "close_upi_qr" => "Close",
        "upi_qr_help" => "Customer scans and pays. Tap Take payment after they pay. Second screen: open Server URL /display on LAN.",
        "role_help_customer" => "Role: Customer — khata (they owe us). Same party can also supply stock.",
        "role_help_both" => "Roles: Customer + Supplier — one party, khata and payable ledgers, net in Reports.",
        "role_help_supplier" => "Role: Supplier — we owe them for purchases.",
        "price_ph" => "Price",
        "price_ph_gst_inside" => "Price ({tax} inclusive)",
        "taxable_value" => "Taxable value",
        "gst_inside_price_note" => "({tax} inclusive)",
        "template_heading" => "Starter items",
        "template_info" => "{c} categories and {d} items with photos, ready to add. Prices start at ₹0 — set yours after.",
        "template_import" => "Import complete template",
        "template_confirm" => "Add {d} items with their categories? Items you already have stay as they are.",
        "template_yes" => "Yes, import",
        "template_importing" => "Importing medicines…",
        "template_import_progress" => "Importing… {d}/{t}",
        "template_done" => "Every item from our template is on your items.",
        "template_imported" => "Added {d} items and {c} categories — set their prices on this screen",
        "client_template_heading" => "Import catalogue",
        "client_template_info" => "{title}: {c} categories, {d} items with prices, photos, and aliases. Missing items only — names you already have stay.",
        "client_template_import" => "Import these medicines",
        "client_template_confirm" => "Add {d} items from {title}? Items you already have stay as they are.",
        "client_template_importing" => "Importing {title}…",
        "client_template_done" => "Every item from {title} is on your items.",
        "client_template_imported" => "Added {d} items and {c} categories from {title}",
        "app_template_heading" => "Shop templates",
        "app_template_blurb" => "Pick a starter catalogue and shop settings. Skip leaves the shelf empty.",
        "app_template_skip" => "Skip for now",
        "app_template_status" => "Server ready — import a template, or skip",
        "app_template_importing" => "Applying {title}…",
        "app_template_import_selected" => "Import selected",
        "app_template_wipe_warn" => "This clears books trading data (sales, ledgers) and applies the template’s shop settings. Continue?",
        "app_template_wipe_continue" => "Continue",
        "app_template_wipe_cancel" => "Cancel",
        "app_template_from_device" => "Import from this device",
        "app_template_from_device_help" => "Pick a folder that contains template.json (and optional shop_defaults.json).",
        "settings_app_tmpl_note" => "Full shop packs: catalogue and shop settings. Importing one again clears sales and ledgers, then applies the pack’s shop settings.",
        "app_tmpl_named" => "{name} shop template",
        "cancel" => "Cancel",
        "removing" => "Removing…",
        "removed" => "Removed",
        "updating_order" => "Updating…",
        "order_updated" => "Order updated",
        "opening_client" => "Opening client…",
        "preparing_desk" => "Preparing desk…",
        "opening_server" => "Opening server…",
        "creating_server" => "Creating server…",
        "setup_restoring" => "Restoring backup…",
        "setup_restored" => "Restored — unlock with the Owner PIN from that backup.",
        "add_dishes" => "Add medicines",
        "order_so_far" => "On this order: {n} · {total}",
        "no_dish_match" => "No item matches “{q}”",
        "pick_done" => "Done",
        "dishes_n" => "{n} items",
        "reorder_ph" => "Buy more at",
        "set_reorder" => "Set reorder level",
        "low_stock_alert" => "Running low — buy soon: {items}",
        "unpriced_note" => "{n} items on your items have no price yet — they bill at 0 until you set one.",
        "show_unpriced" => "Show only items without a price",
        "show_all_dishes" => "Show all items",
        "role_title_rest_ph" => "Role title (e.g. Captain)",
        "preset_help_rest" => "Cashier: sell. Manager: sell + items + void/amend.",
        "kind_resale" => "Bought medicine",
        "kind_dish" => "Don't count stock",
        "buy_unit_ph" => "Unit (kg, litre, pcs)",
        "add_another_way" => "+ Add another way",
        "parts_status" => "Entered {a} of {b} · {c} left",
        "save_expense" => "Save expense",
        "rest_ph" => "Rest",
        "low_badge" => "Low",
        "stock_empty" => "Nothing in stock yet — what you record on Buy shows up here.",
        "recent_changes" => "Recent changes",
        // Money-lane chips on the order desk / Settings (template words).
        "lane_declared_label" => "Tax invoice",
        "lane_owner_label" => "Cash memo",
        "money_lane_bill" => "Bill: {lane}",
        // Copy / Select all menu (selection_menu.rs).
        "sel_copy" => "Copy",
        "sel_select_all" => "Select all",
        "sel_copied" => "Copied",
        // Loading screen before a screen switch that was slow last time.
        "nav_loading" => "Loading…",
        _ => key,
    }
    .into()
}

/// Locale string with optional template overlays (concrete feel without forks).
pub fn t_overlay(lang: &str, key: &str, overlays: &[(&str, &str)]) -> String {
    if let Some((_, value)) = overlays.iter().find(|(k, _)| *k == key) {
        return rtl_locale_text(lang, (*value).into());
    }
    t(lang, key)
}

/// Catalogue languages that read another language's table: regional
/// variants share their parent's words, Cantonese reads Traditional
/// Chinese and Goan Konkani reads Konkani (both Devanagari).
pub fn table_language(lang: &str) -> &str {
    match lang {
        "pt-BR" => "pt",
        "es-MX" => "es",
        "yue" => "zh-Hant",
        "gom" => "kok",
        other => other,
    }
}

/// UI string for `key` in `lang`. English (`en` above) is the source; every
/// other catalogue language has its own table, `translations/<code>.tsv`
/// in this crate — one `key<TAB>text` line per `en` key, `{placeholders}`
/// kept exactly. `every_catalogue_language_translates_every_key` fails on
/// any gap, so a new `en` key lands with all of its translations.
pub fn t(lang: &str, key: &str) -> String {
    let text = if let Some(hit) = translated(lang, key) {
        hit.to_string()
    } else {
        en(key)
    };
    rtl_locale_text(lang, text)
}

fn translated(lang: &str, key: &str) -> Option<&'static str> {
    if lang == "en" {
        return None;
    }
    loaded_table(table_language(lang))?.1.get(key).copied()
}

// build.rs (`bake_translations`) deflates each translations/<code>.tsv into
// OUT_DIR and lists them here as `PACKS`; a table is inflated the first
// time its language is shown, then kept for the life of the process.
mod packs {
    include!(concat!(env!("OUT_DIR"), "/translations.rs"));
}

type Table = std::collections::HashMap<&'static str, &'static str>;

static TABLES: [std::sync::OnceLock<(&'static str, Table)>; packs::PACKS.len()] =
    [const { std::sync::OnceLock::new() }; packs::PACKS.len()];

fn loaded_table(code: &str) -> Option<&'static (&'static str, Table)> {
    let i = packs::PACKS.iter().position(|(c, _)| *c == code)?;
    Some(TABLES[i].get_or_init(|| {
        let text = inflate(packs::PACKS[i].1);
        let table = text
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .filter_map(|line| line.split_once('\t'))
            .collect();
        (text, table)
    }))
}

fn inflate(bytes: &[u8]) -> &'static str {
    use std::io::Read;
    let mut text = String::new();
    // build.rs wrote these bytes; a failure would only mean a corrupt
    // build, and English is a safe answer then (never panic in t()).
    if flate2::read::DeflateDecoder::new(bytes)
        .read_to_string(&mut text)
        .is_err()
    {
        text.clear();
    }
    Box::leak(text.into_boxed_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_language_tag_maps_common_os_locales() {
        assert_eq!(match_language_tag("hi_IN.UTF-8"), "hi");
        assert_eq!(match_language_tag("en-US"), "en");
        assert_eq!(match_language_tag("ta_IN"), "ta");
        assert_eq!(match_language_tag("zh-TW"), "zh-Hant");
        assert_eq!(match_language_tag("zh_CN.UTF-8"), "zh");
        assert_eq!(match_language_tag("pt_BR"), "pt-BR");
        assert_eq!(match_language_tag("pt-PT"), "pt");
        assert_eq!(match_language_tag("tl-PH"), "fil");
        assert_eq!(match_language_tag("nb_NO.UTF-8"), "no");
        assert_eq!(match_language_tag("nn-NO"), "no");
        assert_eq!(match_language_tag("iw_IL"), "he");
        assert_eq!(match_language_tag("in-ID"), "id");
        assert_eq!(match_language_tag("mni-Mtei-IN"), "mni");
        assert_eq!(match_language_tag("sat_IN"), "sat");
        assert_eq!(match_language_tag("yue-HK"), "yue");
        assert_eq!(match_language_tag("C"), "en");
        assert_eq!(match_language_tag(""), "en");
        assert_eq!(match_language_tag("xx-YY"), "en");
    }

    #[test]
    fn rtl_languages_detected() {
        for code in ["ar", "ur", "fa", "he", "dv", "ps", "sd", "ks", "ar-EG", "ur_PK"] {
            assert!(is_rtl(code), "{code} should be RTL");
        }
        for code in ["en", "hi", "ta", "zh", "zh-Hant", "pt-BR", "es-MX", "sw", ""] {
            assert!(!is_rtl(code), "{code} should be LTR");
        }
    }

    #[test]
    fn rtl_marks_prefixes_paragraphs_idempotently() {
        const R: char = RLM;
        for s in [
            "Kumkaj OS ایک",
            "انٹرنیٹ بند ہو گیا۔\nکاؤنٹر نہیں رکا۔",
            "+ نقد فروخت",
        ] {
            let marked = rtl_marks(s);
            assert_eq!(marked.replace(R, ""), s);
            assert_eq!(rtl_marks(&marked), marked);
        }
        assert_eq!(rtl_marks("שלום עולם."), format!("{R}שלום עולם."));
        assert_eq!(rtl_marks("1. پہلا"), format!("1. {R}پہلا"));
        assert!(t("ur", "locked_word").starts_with(RLM));
        assert!(!t("en", "locked_word").contains(RLM));
    }

    /// `en`'s keys, read from this file: the list every table must match.
    fn english_keys() -> Vec<&'static str> {
        let src = include_str!("locale.rs");
        let start = src.find("fn en(key: &str) -> String {").expect("en() in locale.rs");
        let end = start + src[start..].find("        _ => key,").expect("en() fallback arm");
        src[start..end]
            .lines()
            .filter_map(|line| {
                let rest = line.trim_start().strip_prefix('"')?;
                let (key, after) = rest.split_once('"')?;
                after.trim_start().starts_with("=>").then_some(key)
            })
            .collect()
    }

    /// `{n}`, `{name}`, `{}` … in `text`, sorted (order may change in a
    /// translation, the set may not).
    fn placeholders(text: &str) -> Vec<&str> {
        let mut out = Vec::new();
        let mut rest = text;
        while let Some(open) = rest.find('{') {
            let Some(len) = rest[open..].find('}') else { break };
            let inner = &rest[open + 1..open + len];
            if inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                out.push(&rest[open..=open + len]);
            }
            rest = &rest[open + len + 1..];
        }
        out.sort_unstable();
        out
    }

    /// Distinct table codes the catalogue needs (aliases folded).
    fn needed_tables() -> std::collections::BTreeSet<&'static str> {
        LANGUAGES
            .iter()
            .filter(|l| l.code != "en")
            .map(|l| table_language(l.code))
            .collect()
    }

    /// A key added with its English text in every pack (a "stand-in") passes
    /// the test below — the key is there — and ships as English in 110
    /// languages: the whole WhatsApp settings panel did (found 2026-11-17).
    /// A text with real words that more than three quarters of the packs
    /// hold as the very same string is not translated: 110 languages do not
    /// agree on a sentence. That string need not be today's English — when
    /// the English is rewritten the packs keep the old one, and a compare
    /// against `en()` alone let those through ("Park" under "Park draft",
    /// and "Cancellingâ¦", a mis-encoded "Cancelling…", in every pack;
    /// found 2026-11-21). Names are the exception.
    #[test]
    fn no_text_is_left_in_english_in_most_packs() {
        const NAMES: &[&str] = &["Khaynjo", "Kirano", "Tabiyat", "Moklanjo", "WhatsApp"];
        let tables: Vec<_> = needed_tables().into_iter().filter_map(loaded_table).collect();
        assert!(tables.len() > 100, "only {} packs loaded", tables.len());
        let mut left = Vec::new();
        for key in english_keys() {
            // The string most packs hold for this key.
            let mut counts: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
            for (_, table) in &tables {
                if let Some(value) = table.get(key).copied() {
                    *counts.entry(value).or_default() += 1;
                }
            }
            let Some((value, same)) = counts.into_iter().max_by_key(|(_, n)| *n) else {
                continue;
            };
            if NAMES.contains(&value) {
                continue;
            }
            // Real words: three lower-case letters in a row, outside {placeholders}.
            let mut bare = value.to_string();
            for p in placeholders(value) {
                bare = bare.replace(p, " ");
            }
            let has_words = bare
                .as_bytes()
                .windows(3)
                .any(|w| w.iter().all(u8::is_ascii_lowercase));
            if !has_words {
                continue;
            }
            if same * 4 > tables.len() * 3 {
                let what = if value == en(key) { "the English" } else { "an older or broken text" };
                left.push(format!("{key}: “{value}” ({what}) in {same} of {} packs", tables.len()));
            }
        }
        assert!(left.is_empty(), "translate these in every pack: {left:#?}");
    }

    #[test]
    fn every_catalogue_language_translates_every_key() {
        let keys = english_keys();
        assert!(keys.len() > 500, "en() scan found only {} keys", keys.len());
        let key_set: std::collections::HashSet<&str> = keys.iter().copied().collect();
        // Every gap at once, so one run says everything still to translate.
        let mut gaps = Vec::new();
        for (code, _) in packs::PACKS {
            if !needed_tables().contains(code) {
                gaps.push(format!("translations/{code}.tsv is not a catalogue language"));
            }
        }
        for code in needed_tables() {
            let Some((text, table)) = loaded_table(code) else {
                gaps.push(format!("{code}: no translations/{code}.tsv"));
                continue;
            };
            let mut seen = std::collections::HashSet::new();
            for line in text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
                match line.split_once('\t') {
                    None => gaps.push(format!("{code}: line without a tab: {line}")),
                    Some((key, _)) if !seen.insert(key) => gaps.push(format!("{code}: {key} twice")),
                    Some((key, _)) if !key_set.contains(key) => {
                        gaps.push(format!("{code}: {key} is not an en() key (stale)"))
                    }
                    _ => {}
                }
            }
            for key in &keys {
                let english = en(key);
                match table.get(key) {
                    None => gaps.push(format!("{code} left {key} untranslated")),
                    Some(value) if value.trim().is_empty() && !english.trim().is_empty() => {
                        gaps.push(format!("{code} {key} is empty"))
                    }
                    Some(value) if value == key => gaps.push(format!("{code} {key} shows the raw key")),
                    Some(value) if placeholders(value) != placeholders(&english) => gaps.push(format!(
                        "{code} {key} placeholders {:?} ≠ English {:?}",
                        placeholders(value),
                        placeholders(&english)
                    )),
                    _ => {}
                }
            }
        }
        assert!(gaps.is_empty(), "{} gaps:\n{}", gaps.len(), gaps.join("\n"));
        // Aliases read their parent's table.
        assert_eq!(t("pt-BR", "cash"), t("pt", "cash"));
        assert_eq!(t("yue", "cash"), t("zh-Hant", "cash"));
        assert_eq!(t("gom", "cash"), t("kok", "cash"));
        assert_ne!(t("hi", "cash"), t("en", "cash"));
    }

    /// Every character of every translation has a glyph in the WorldFonts
    /// chain (ui_script.rs) — a missing script would draw as empty boxes.
    #[test]
    fn every_translation_draws_with_the_shipped_fonts() {
        let script = include_str!("ui_script.rs");
        let start = script.find("let WorldFonts = FontFamily{").expect("WorldFonts in ui_script.rs");
        let end = start + script[start..].find("\n    }").expect("end of WorldFonts");
        let files: Vec<&str> = script[start..end]
            .lines()
            .filter_map(|line| line.split_once("crate_resource(\"self:")?.1.split_once('"').map(|(f, _)| f))
            .collect();
        assert!(files.len() > 20, "WorldFonts scan found only {files:?}");
        let data: Vec<Vec<u8>> = files
            .iter()
            .map(|f| std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(f)).unwrap())
            .collect();
        let faces: Vec<_> = data
            .iter()
            .map(|d| rustybuzz::ttf_parser::Face::parse(d, 0).unwrap())
            .collect();
        let mut missing = std::collections::BTreeMap::<&str, std::collections::BTreeSet<char>>::new();
        for code in needed_tables() {
            let Some((_, table)) = loaded_table(code) else { continue };
            for value in table.values() {
                for c in value.chars() {
                    // Joiners / variation selectors steer shaping; they need no glyph.
                    if c.is_whitespace()
                        || c.is_control()
                        || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{fe00}'..='\u{fe0f}')
                    {
                        continue;
                    }
                    if !faces.iter().any(|f| f.glyph_index(c).is_some()) {
                        missing.entry(code).or_default().insert(c);
                    }
                }
            }
        }
        assert!(missing.is_empty(), "characters no shipped font draws: {missing:?}");
    }

    /// The picker draws every language by its own name, and money draws its
    /// symbol, in whatever language the app is set to — so those strings need
    /// a glyph in the WorldFonts chain too, not only the packs' words (a
    /// language whose own name is boxes cannot be chosen by the person who
    /// speaks it).
    #[test]
    fn every_language_name_and_currency_symbol_draws_with_the_shipped_fonts() {
        let script = include_str!("ui_script.rs");
        let start = script.find("let WorldFonts = FontFamily{").expect("WorldFonts in ui_script.rs");
        let end = start + script[start..].find("\n    }").expect("end of WorldFonts");
        let data: Vec<Vec<u8>> = script[start..end]
            .lines()
            .filter_map(|line| line.split_once("crate_resource(\"self:")?.1.split_once('"').map(|(f, _)| f))
            .map(|f| std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(f)).unwrap())
            .collect();
        let faces: Vec<_> = data
            .iter()
            .map(|d| rustybuzz::ttf_parser::Face::parse(d, 0).unwrap())
            .collect();
        let mut missing = Vec::new();
        let mut check = |what: String, text: &str| {
            for c in text.chars() {
                if c.is_whitespace()
                    || c.is_control()
                    || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{fe00}'..='\u{fe0f}')
                {
                    continue;
                }
                if !faces.iter().any(|f| f.glyph_index(c).is_some()) {
                    missing.push(format!("{what}: {c:?} U+{:04X}", c as u32));
                }
            }
        };
        for l in LANGUAGES {
            check(format!("language {} native name", l.code), l.native_name);
            check(format!("language {} English name", l.code), l.name_en);
            check(format!("language {} region", l.code), l.region);
        }
        for c in CURRENCIES {
            check(format!("currency {} symbol", c.code), c.symbol);
            check(format!("currency {} name", c.code), c.name_en);
        }
        assert!(missing.is_empty(), "{} glyphs no shipped font draws:\n{}", missing.len(), missing.join("\n"));
    }

    /// A bill or KOT prints in the language the app is set to, so every
    /// letter of every pack — and every language's own name and money symbol
    /// on a slip — must have a glyph in the receipt raster's font chain
    /// (`receipt_raster::FONTS`), or it prints as an empty box. Only the
    /// screen's icon characters are exempt: a slip never carries those.
    #[test]
    fn every_language_prints_with_the_receipt_fonts() {
        let faces = crate::receipt_raster::faces();
        assert!(faces.len() > 20, "the receipt chain has only {} faces", faces.len());
        let mut missing = std::collections::BTreeMap::<String, std::collections::BTreeSet<char>>::new();
        let mut check = |who: String, text: &str| {
            for c in text.chars() {
                if c.is_whitespace()
                    || c.is_control()
                    || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{fe00}'..='\u{fe0f}')
                {
                    continue;
                }
                if !faces.iter().any(|f| f.glyph_index(c).is_some()) {
                    missing.entry(who.clone()).or_default().insert(c);
                }
            }
        };
        for code in needed_tables() {
            let Some((_, table)) = loaded_table(code) else { continue };
            for value in table.values() {
                check(code.to_string(), value);
            }
        }
        for l in LANGUAGES {
            check(format!("{} name", l.code), l.native_name);
        }
        for c in CURRENCIES {
            check(format!("currency {}", c.code), c.symbol);
        }
        assert!(missing.is_empty(), "characters the receipt fonts cannot print: {missing:?}");
    }

    /// An entity-template overlay would show its English in every language;
    /// an app's vertical words belong in its own `en` (translated above).
    #[test]
    fn template_overrides_stay_empty() {
        for tmpl in crate::entity_template::TEMPLATES {
            assert!(
                tmpl.label_overrides.is_empty(),
                "{}: move label_overrides into locale::en so every language translates them",
                tmpl.id
            );
        }
    }

    /// Buttons must never show snake_case keys to end users.
    #[test]
    fn english_chrome_never_returns_raw_keys() {
        const KEYS: &[&str] = &[
            // Nav labels — a missing English entry shows the raw key ("sell").
            "record_purchase",
            "add_expense",
            "undo",
            "stock_minus",
            "stock_plus",
            "settle_cash",
            "settle_card",
            "buy_money_out",
            "sell_money_in",
            "language_currency",
            "nav_reports",
            "nav_settings",
            "nav_lock",
            "credit",
            "sales",
        ];
        for key in KEYS {
            let value = t("en", key);
            assert_ne!(value, *key, "English left {key} untranslated (button would show the key)");
            assert!(!value.contains('_'), "English {key} still looks like a code id: {value}");
        }
    }

    #[test]
    fn format_money_ex_european_comma() {
        // Germany writes the same euro as 1.234,50.
        assert_eq!(format_money_ex(123_450, "EUR", ",", "."), "€1.234,50");
        // Switzerland groups with an apostrophe and keeps the dot decimal.
        assert_eq!(format_money_ex(123_450, "CHF", ".", "'"), "CHF1'234.50");
        // France groups with a space; India keeps the plain default.
        assert_eq!(format_money_ex(123_450, "EUR", ",", " "), "€1 234,50");
        assert_eq!(format_money(123_450, "INR"), "₹1,234.50");
        // Zero-decimal and three-decimal currencies group the same way.
        assert_eq!(format_money_ex(1_234_567, "JPY", ".", ","), "¥1,234,567");
        assert_eq!(format_money_ex(1_234_567, "KWD", ",", "."), "د.ك1.234,567");
        // No grouping mark leaves the digits alone; negatives keep the sign.
        assert_eq!(format_money_ex(123_450, "USD", ".", ""), "$1234.50");
        assert_eq!(format_money_ex(-123_450, "USD", ".", ","), "-$1,234.50");
    }

    #[test]
    fn parse_major_accepts_comma_decimal() {
        // Both habits reach the same paise.
        assert_eq!(parse_major_input("13,5", "EUR").unwrap(), 1_350);
        assert_eq!(parse_major_input("13.5", "EUR").unwrap(), 1_350);
        assert_eq!(parse_major_input("1.234,50", "EUR").unwrap(), 123_450);
        assert_eq!(parse_major_input("1,234.50", "USD").unwrap(), 123_450);
        assert_eq!(parse_major_input("1 234,50", "EUR").unwrap(), 123_450);
        assert_eq!(parse_major_input("1'234.50", "CHF").unwrap(), 123_450);
        // A lone mark three digits from the end is grouping, not a decimal.
        assert_eq!(parse_major_input("1.234", "EUR").unwrap(), 123_400);
        assert_eq!(parse_major_input("1,234", "USD").unwrap(), 123_400);
        // …except where the currency really carries three decimals.
        assert_eq!(parse_major_input("1,234", "KWD").unwrap(), 1_234);
        // Plain input and errors are untouched.
        assert_eq!(parse_major_input("50", "INR").unwrap(), 5_000);
        assert_eq!(parse_major_input("-13,5", "EUR").unwrap(), -1_350);
        assert!(parse_major_input("  ", "INR").is_err());
        assert!(parse_major_input("12.3456", "INR").is_err());
        assert!(parse_major_input("abc", "INR").is_err());
    }

    #[test]
    fn percent_parses_and_prints_as_basis_points() {
        assert_eq!(parse_percent_bps("10").unwrap(), 1_000);
        assert_eq!(parse_percent_bps("12.5").unwrap(), 1_250);
        assert_eq!(parse_percent_bps("12,5 %").unwrap(), 1_250);
        assert_eq!(parse_percent_bps("   ").unwrap(), 0);
        assert!(parse_percent_bps("120").is_err());
        assert!(parse_percent_bps("-5").is_err());
        assert!(parse_percent_bps("ten").is_err());
        assert_eq!(format_percent_bps(1_250, "."), "12.5");
        assert_eq!(format_percent_bps(1_250, ","), "12,5");
        assert_eq!(format_percent_bps(0, "."), "");
    }

    #[test]
    fn major_input_round_trips_through_the_local_decimal_mark() {
        let text = format_major_input_ex(1_350, "EUR", ",");
        assert_eq!(text, "13,5");
        assert_eq!(parse_major_input(&text, "EUR").unwrap(), 1_350);
        assert_eq!(format_major_input(1_350, "EUR"), "13.5");
        assert_eq!(format_major_input_ex(5_000, "EUR", ","), "50");
    }
}
