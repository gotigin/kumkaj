//! Locale: languages, currencies and number styles for the whole world.
//!
//! Every catalogue language ships the whole static UI translated: English
//! is `en` below, every other language is `translations/<code>.tsv` in this
//! crate (see `t`). Tests fail on any untranslated key, broken placeholder
//! or character the shipped fonts cannot draw.
//!
//! **New UI string:** add it to `en()`, then
//! `./scripts/scaffold-ui-translations.sh --app moklanjo --standin-english`
//! then write the real translations into the new rows and run `./scripts/check-ui-translations.sh --app moklanjo`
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
        "app_tagline" => "Courier-agency books + booking desk. Free offline.",
        "unlock" => "Unlock",
        "pin_hint" => "Owner PIN starts as 0000",
        "sell" => "Booking",
        "nav_board" => "Board",
        "board" => "Board",
        "park_draft" => "Park draft",
        "board_help" => "Open drafts (kept until you Discard or Take payment) and today's booked sales. On Booking, tap Park draft mid-work (saved here, not books); tap a draft to resume.",
        "board_empty" => "No cards yet.",
        "board_park_nothing" => "Nothing to park — add charges or booking details",
        "board_parked" => "Parked on Board — desk is clear",
        "board_draft" => "Draft",
        "board_booked" => "Booked",
        "board_filter_all" => "All",
        "board_filter_draft" => "Draft",
        "board_filter_booked" => "Booked",
        "board_cols_fmt" => "{n} col",
        "board_summary_fmt" => "{total} cards · {drafts} draft · {booked} booked",
        "board_card_no_charges" => "No charges yet",
        "board_card_charges" => "charges",
        "board_card_booked" => "Booking",
        "board_draft_gone" => "That draft is no longer on the Board",
        "board_draft_closed" => "That draft was already finished or discarded",
        "board_discard" => "Discard",
        "board_discarded" => "Draft discarded",
        "buy" => "Pay out",
        "books" => "Day book",
        "books_help" => "Today’s position. Booking = parcels in. Pay out = carrier bills & expenses. Parties = consignors & carriers.",
        "buy_help" => "Expense vouchers and carrier bills (money out). On-account stays on the party ledger.",
        "sell_money_in" => "Book a parcel",
        "buy_money_out" => "Expense / carrier bill",
        "record_purchase" => "Record purchase",
        "add_expense" => "Expense voucher",
        "bank_book" => "Bank book",
        "credit_help" => "Party id is unique (names may repeat). Roles: Consignor (AR), Carrier (AP), or both on that id. Ledgers stay separate; reports show net.",
        "party_kind_ph" => "Roles (Customer, Supplier…)",
        "parties_list_heading" => "Saved parties",
        "reports_help" => "Day book, debtors & creditors, bank book, expense vouchers, profit & loss.",
        "reports_today" => "Day book (today)",
        "reports_month" => "Profit & loss (month)",
        "reports_aging" => "Outstanding / Dr-Cr",
        "reports_balance_sheet" => "Balance sheet",
        "reports" => "Bank book & P&L",
        "refresh" => "Refresh",
        "undo" => "Undo",
        "start_tracking" => "Start tracking",
        "stock_minus" => "− Stock",
        "stock_plus" => "+ Stock",
        "settle_cash" => "Settle cash",
        "settle_card" => "Settle card",
        "items" => "Rates & services",
        // Short bottom-nav / rail chrome — never the long page title.
        "nav_items" => "Rates",
        "more" => "More",
        "your_items" => "Your rates",
        "items_help" => "Each row is a rate (e.g. Surface Zone A). Unit is usually kg. Tap to edit.",
        "add_item" => "Add rate",
        "new_item" => "New rate",
        "adding_item" => "Adding a new rate",
        "editing_item" => "Editing",
        "save" => "Save",
        "remove" => "Remove",
        "empty_catalog" => "No rates yet.",
        "counter_sale" => "Counter booking",
        "total" => "Total",
        "cash" => "Cash",
        "upi" => "UPI",
        "card" => "Card",
        "credit" => "Parties",
        "clear" => "Clear",
        "ready_to_sell" => "Ready to book",
        "today_prefix" => "Today",
        "today_mid" => "today",
        "owed" => "outstanding",
        "round_word" => "round",
        "back" => "Back",
        "sold_out" => "Unavailable",
        "restock" => "Mark available",
        "not_tracked" => "Not tracked",
        "in_stock" => "in stock",
        "marked_sold_out" => "Marked unavailable",
        "add_upper" => "ADD",
        "na" => "N/A",
        "qty" => "Wt/Qty",
        "unit_at" => "Rate @",
        "actual" => "Actual",
        "applied" => "Applied",
        "note_ph" => "Note (optional)",
        "rounded" => "ROUNDED",
        "split" => "Split",
        "counter" => "Counter",
        "parcel" => "Parcel",
        "order" => "Order",
        "sales" => "Bookings",
        "sales_refunds" => "Bookings & refunds",
        "day_close" => "Day close",
        "reports_expenses" => "Bank book & P&L",
        "nav_reports" => "Reports",
        "nav_settings" => "Settings",
        "nav_lock" => "Lock",
        "sidebar_settings" => "Sidebar settings",
        "sidebar_settings_help" => "Same icons as the side rail. Use ↑ ↓ to reorder. Flip the switch to show or hide. Settings and Lock always stay on the bar.",
        "sidebar_always_on_short" => "Always on",
        "sidebar_back_settings" => "Back",
        "sidebar_shown" => "Shown",
        "sidebar_hidden" => "Hidden",
        "sidebar_always_on" => "Always on the bar",
        "sidebar_shown_hint" => "Shown on the side rail / bottom tabs",
        "sidebar_hidden_hint" => "Hidden from the bar",
        "sidebar_menu_items" => "Rates",
        "sidebar_enable_all" => "Enable All",
        "sidebar_disable_all" => "Disable All",
        "sidebar_order_saved" => "Sidebar order saved",
        "sidebar_visibility_saved" => "Sidebar visibility saved",
        "amounts_hide" => "Hide",
        "amounts_show" => "Show",
        "no_sale_yet" => "No sale yet",
        "favorites" => "Favorites",
        "favorites_help" => "Items you sell often, saved for your login. Add one to the bill, or build your list from all items below.",
        "your_favorites" => "Your favorites",
        "all_items" => "All items",
        "no_favorites" => "No favorites yet — add items from the list below.",
        "add_to_bill" => "Add to bill",
        "added" => "Added",
        "owes_word" => "owes",
        "selected_word" => "Selected",
        "chip_clear_credit" => "clear — Credit or take advance",
        "chip_missing_customer" => "Selected customer missing — pick again",
        "chip_no_customer" => "No customer yet — type a name, then tap Credit",
        "credit_summary_fmt" => "{} customers · open credit {} · advances held {}",
        "recent_label" => "Recent:",
        "inventory" => "Inventory",
        "inventory_stock" => "Inventory & stock",
        "branches" => "Branches",
        "branches_org" => "Branches & org",
        "credit_customers" => "Parties (debtors & creditors)",
        "customer_name_ph" => "Party name",
        "new_customer_ph" => "New party name",
        "item_name_ph" => "Rate name (e.g. Surface Zone A)",
        "item_price_ph" => "Per kg / first slab",
        "start_template" => "Product",
        "next_booking" => "Next booking",
        "destination_ph" => "Destination city / zone",
        "consignee_ph" => "Receiver name",
        "consignee_phone_ph" => "Receiver phone",
        "consignee_address_ph" => "Delivery address",
        "origin_name_ph" => "Sender name",
        "origin_phone_ph" => "Sender phone",
        "origin_address_ph" => "Pickup / origin address",
        "booking_consignor_heading" => "Consignor (customer / sender)",
        "booking_consignee_heading" => "Consignee (receiver)",
        "booking_consignor_hint" => "Pick a party to fill, or leave blank for walk-in. Needed for home pickup and RTO.",
        "booking_consignee_hint" => "Receiver of the parcel. Leave blank for walk-in counter drop-offs.",
        "weight_kg_ph" => "Actual kg",
        "length_cm_ph" => "L cm",
        "breadth_cm_ph" => "B cm",
        "height_cm_ph" => "H cm",
        "chargeable_kg" => "Chargeable kg",
        "awb_label" => "AWB",
        "booking_help" => "Consignor + consignee (blank OK) → destination → weigh → pick rate → Account/Cash → pay. Mid-work: Park draft (saves to Board, not books) then serve the next customer; tap the draft on Board to resume. AWB prints on the receipt. Next booking clears the desk.",
        "cart_empty_hint" => "Desk empty — consignor/consignee optional, set destination & weight, tap ADD on a rate, then pay.",

        "team" => "Team",
        "team_pins" => "Team & PINs",
        "my_pin_settings" => "My PIN",
        "settings_hub_help_my_pin" => "Change the unlock PIN for the person signed in on this device.",
        "team_self_help" => "Only you can change your unlock PIN (and optional login password). Ask the Owner if you need different screens or rights.",
        "backup_settings" => "Backup & settings",
        "lock_app" => "Lock app",
        "pick" => "Pick",
        "select" => "Select",
        "advance" => "Advance",
        "owner" => "Owner",
        "staff" => "Staff",
        "photo" => "Photo",
        "auto" => "Auto",
        "prev" => "Prev",
        "next" => "Next",
        "ok" => "OK",
        "this_shop" => "Server",
        "extra_till" => "Client",
        "off" => "Off",
        "server" => "Server",
        "client" => "Client",
        "language_currency" => "Language & currency",
        "language" => "Language",
        "choose_language" => "Choose your language",
        "language_setup_hint" => "Follow this device’s language, or pick one yourself.",
        "lang_follow_platform" => "Device language",
        "lang_pick_user" => "Choose language",
        "lang_platform_now" => "Device language now",
        "selected_language" => "Selected",
        "continue" => "Continue",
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
        "device_setup_help" => "Server keeps the books here. Client pairs to a Server. With no Server yet, Restore backup opens books from a file you pick (same checks as Settings restore).",
        "currency" => "Currency",
        "backup" => "Backup",
        "settings_sec_diag" => "Diagnostics",
        "settings_sec_privacy" => "Privacy",
        "privacy_policy_help" => "Formatted from the same PRIVACY.md as https://moklanjo.com/privacy — not a separate copy.",
        "dont_use" => "Don't use",
        "receipt_printers_dd" => "Printers for receipt",
        "receipt_printers_dd_n" => "{n} printer(s) for receipt · tap to change",
        "label_printers_dd" => "Printers for AWB label",
        "label_printers_dd_n" => "{n} printer(s) for AWB label · tap to change",
        "settings_hub_help" => "Open one area at a time — less scrolling, clearer choices.",
        // Owner language (not "LAN" jargon). Branches stay in the body help.
        "settings_sec_devices" => "Other devices",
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
        "snack_secs_bad" => "Enter seconds as a number (3–60)",
        "cancelled" => "Cancelled",
        "cancelling" => "Cancelling…",
        "cancel" => "Cancel",
        "press_back_again_exit" => "Press back again to exit",
        "opening_client" => "Opening client…",
        "preparing_desk" => "Preparing desk…",
        "opening_server" => "Opening server…",
        "creating_server" => "Creating server…",
        "setup_restoring" => "Restoring backup…",
        "setup_restored" => "Restored — unlock with the Owner PIN from that backup.",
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
        "diag_send_heading" => "Share off this device",
        "diag_send_help" => "Approval is one package, then expires. Temporary — used only to fix or improve the product. Not shared with third parties. Works on Linux, Windows, macOS, and Android.",
        "optional_login_heading" => "Optional login",
        "rights_heading" => "Rights",
        "booking_scope_heading" => "Domestic / International",
        "diag_send_approved" => "Share approved for one package (expires soon)",
        "diag_export_send" => "Create share package (needs approval)",
        "diag_export_send_done" => "Share package ready at {path} — pick where to save, then send only to Kumkaj support",
        "diag_save_bundle" => "Save diagnostics copy",
        "diag_bundle_saved" => "Diagnostics copy saved to {path}",
        "diag_bundle_failed" => "Could not save the diagnostics copy — try again",
        "diag_clear" => "Clear diagnostic logs",
        "diag_cleared" => "Diagnostic logs cleared",
        "use" => "Use",
        "add_branch" => "Add branch",
        "add_conversion" => "Add conversion",
        "add_item_plain" => "Add item",
        "add_note" => "Add note",
        "add_opening_balance" => "Add opening balance",
        "add_rider" => "Add rider",
        "add_staff" => "Add staff",
        "add_unit" => "Add unit",
        "add_use_name" => "Add / use this name",
        "allow_extra_tills" => "Allow extra tills",
        "amend" => "Amend",
        "apply_country_pack" => "Apply country pack",
        "datetime_appearance" => "Date & time appearance",
        "datetime_appearance_help" => "Books keep year-first RFC3339 inside. These only change how dates and clocks look on receipts, labels, reports, and the screen.",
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
        "bank" => "Bank",
        "bank_in" => "Bank in",
        "bank_out" => "Bank out",
        "bank_to_till" => "Bank → till",
        "till_to_bank" => "Till → bank",
        "mark_cleared" => "Mark cleared",
        "unmark" => "Unmark",
        "role_both" => "Both",
        "role_carrier" => "Carrier",
        "role_cashier" => "Cashier",
        "role_consignor" => "Consignor",
        "role_manager" => "Manager",
        "role_supplier" => "Supplier",
        "branch_name_sell_ph" => "Branch name to sell from",
        "bring_my_book" => "Bring my book",
        "business_tax_id_ph" => "Business tax id",
        "card_amount_ph" => "Card amount",
        "cash_amount_ph" => "Cash amount",
        "upi_amount_ph" => "UPI amount",
        "carrier_cost_ph" => "Carrier cost",
        "carrier_party_ph" => "Carrier party",
        "choose_icon" => "Choose icon",
        "choose_logo" => "Choose logo",
        "choose_receipt_stamp" => "Choose receipt stamp",
        "choose_payment_qr" => "Choose payment QR",
        "clear_icon" => "Clear icon",
        "clear_logo" => "Clear logo",
        "clear_photo" => "Clear photo",
        "clear_stamp" => "Clear stamp",
        "clear_payment_qr" => "Clear payment QR",
        "print_faces" => "Print faces (receipt / period bill)",
        "print_faces_help" => "Optional stamp and payment QR next to your logo on booking receipts and period bills.",
        "awb_pools_heading" => "AWB pools",
        "add_awb_pool" => "Add AWB pool",
        "awb_pool_carrier_ph" => "Carrier party name",
        "awb_pool_start_ph" => "Start no.",
        "awb_pool_end_ph" => "End no.",
        "awb_pool_prefix_ph" => "Prefix (optional)",
        "awb_pool_label_ph" => "Label (optional)",
        "pieces_ph" => "Pieces (blank = 1) — expand for cargo / multi-piece",
        "bulk_awbs_ph" => "Bulk AWBs — paste many (newline or comma) for one status advance",
        "tds_cut_ph" => "TDS cut (optional)",
        "discount_ph" => "Discount (optional)",
        "cheque_no_ph" => "Cheque number (optional)",
        "bill_reminder_chase" => "Bill reminder chase list",
        "month_mix_report" => "Month mix report",
        "copy_month_gst_csv" => "Copy month GST CSV",
        "domestic" => "Domestic",
        "international" => "International",
        "pick_logo" => "Pick logo",
        "booking_scope_hint_domestic" => "Volumetric ÷5000 (domestic) — tap International for ÷6000 air",
        "booking_scope_hint_intl" => "Volumetric ÷6000 (international air) — tap Domestic for shop ÷5000",
        "cod_register" => "COD register",
        "collect_cod" => "Collect COD (AWB)",
        "consignments_dispatch" => "Consignments & dispatch",
        "consignor_party_ph" => "Consignor / party name",
        "copy_day_book_csv" => "Copy day book CSV",
        "copy_day_close" => "Copy day close",
        "copy_items_csv" => "Copy items CSV",
        "copy_outstanding_csv" => "Copy outstanding CSV",
        "copy_parties_csv" => "Copy parties CSV",
        "copy_party_ledger_csv" => "Copy party ledger CSV",
        "copy_receipt" => "Copy receipt",
        "copy_report" => "Copy report",
        "counted_cash_ph" => "Counted cash in drawer",
        "close_shift_print" => "Close shift and print slip",
        "shift_handover" => "Shift handover",
        "shift_counted_ph" => "Cash counted at handover",
        "shift_since" => "This shift since",
        "expected_in_drawer" => "Expected in drawer",
        "lock_books_through_month" => "Lock books through month",
        "books_lock_month_ph" => "YYYY-MM",
        "lock_books_month_btn" => "Lock through this month",
        "books_locked_none" => "No month lock yet",
        "books_locked_through" => "Locked through",
        "counter_agency_ph" => "Counter / agency name (optional)",
        "create_backup" => "Create backup",
        "day_close_summary" => "Day close summary",
        "delete_party" => "Delete selected party",
        "dispatch_to_rider" => "Dispatch booked → rider",
        "docket_charge_ph" => "Docket charge",
        "declared_value_ph" => "Declared value",
        "contents_ph" => "Contents",
        "eway_ph" => "E-way bill no.",
        "insurance_label" => "Insurance",
        "yes_label" => "Yes",
        "no_label" => "No",
        "print_route_label" => "Print route",
        "new_party_kind_label" => "New party kind",
        "done_open_books" => "Done — open books",
        "export_day" => "Export day",
        "extra_note_expense_ph" => "Extra note on last expense",
        "extra_note_awb_ph" => "Extra note on this AWB / sale",
        "failed_delivery" => "Failed delivery",
        "find_scan_awb" => "Find / Scan AWB",
        "forget_shop" => "Forget this shop",
        "fuel_ph" => "Fuel",
        "handover_carrier" => "Hand booked → carrier",
        "import_day" => "Import day",
        "import_items_csv" => "Import items / rates CSV…",
        "import_parties_csv" => "Import parties CSV…",
        "import_pincodes_csv" => "Import pincodes CSV…",
        "import_carrier_bill_csv" => "Import carrier bill CSV…",
        "copy_carrier_bill_report" => "Copy last carrier bill report",
        "use_carrier_cost" => "Use carrier cost",
        "rate_carrier_ph" => "Carrier (blank = our sell rate)",
        "rate_party_ph" => "Party (blank = all customers)",
        "carrier_pick_ph" => "Carrier for cost (from compare)",
        "item_name" => "Item name",
        "load_bulk_row" => "Load bulk row → desk",
        "login_id_ph" => "Username",
        "mark_delivered" => "Mark delivered",
        "manifest_cod_total" => "COD total",
        "manifest_received_by" => "Received by",
        "manifest_sign" => "Sign",
        "ndr_address_wrong" => "Address wrong",
        "ndr_customer_unavailable" => "Unavailable",
        "ndr_door_locked" => "Door locked",
        "ndr_other" => "Other",
        "ndr_refused" => "Refused",
        "out_for_delivery" => "Out for delivery",
        "print_drs" => "Print DRS",
        "print_run_sheet" => "Print run sheet",
        "reattempt" => "Reattempt",
        "rider_cod_handed_ph" => "COD handed in",
        "settle_rider_cod" => "Settle rider COD",
        "mode_desk" => "Desk",
        "mode_rider" => "Rider",
        "waiting_office" => "waiting to reach office",
        "capture_signature" => "Capture signature",
        "incoming_manifest" => "Incoming manifest",
        "pickup_request" => "Pickup request",
        "pickup_run" => "Pickup run",
        "auto_assign_area" => "Auto-assign area",
        "reorder_stops" => "Reorder stops",
        "settle_rider_pay" => "Settle rider pay",
        "vehicle_inspect" => "Vehicle inspection",
        "print_docket" => "Print docket",
        "franchise_statement" => "Franchise statement",
        "tally_export" => "Tally voucher export",
        "open_whatsapp" => "Open WhatsApp",
        "copy_sms" => "Copy SMS text",
        "pick_barcode_image" => "Pick image to scan",
        "share_receipt_whatsapp" => "Share receipt on WhatsApp",
        "delivery_feedback" => "Delivery feedback",
        "lan_self_book" => "LAN self-booking",
        "new_party_clear" => "New party (clear form)",
        "new_party_kind_ph" => "New party kind (Supplier / Carrier)",
        "next_country" => "Next country",
        "prev_country" => "Previous country",
        "note_gstin_ph" => "Note / GSTIN / reminder",
        "note_pod_ph" => "Note / POD (optional)",
        "on_account_ap" => "On account (AP)",
        "org_optional_ph" => "Organization (optional)",
        "paid_now" => "Paid now",
        "pairing_code_ph" => "Pairing code",
        "pair_now" => "Pair now",
        "party_name_selected_ph" => "Party name (or use selected)",
        "password_ph" => "Password",
        "pay_ap_card" => "Pay AP card",
        "pay_ap_cash" => "Pay AP cash",
        "pay_ap_upi" => "Pay AP UPI",
        "period_bill" => "Period bill",
        "period_bill_party" => "Period bill (party)",
        "period_bill_generate" => "Generate bill",
        "period_bill_generate_print" => "Generate & print",
        "booking_bulk_preview" => "{ok} ready · {bad} bad",
        "pick_pod_photo" => "Pick POD photo",
        "print_awb_label" => "Print AWB label",
        "print_open" => "Print / open",
        "reason_amend_ph" => "Reason (amend / void / refund)",
        "reason_note_ph" => "Reason / note (wastage…)",
        "record_day_close" => "Record day close",
        "refresh_from_shop" => "Refresh from shop",
        "refund" => "Refund",
        "remit_cod" => "Remit COD (party)",
        "remove_selected" => "Remove selected",
        "restore_backup" => "Restore backup",
        "rider_name_ph" => "Rider name",
        "rider_phone_ph" => "Rider phone",
        "riders" => "Riders",
        "riders_own_fleet" => "Riders (own fleet)",
        "rollup" => "Roll-up",
        "save_booking_measures" => "Save booking measures",
        "save_brand" => "Save brand",
        "save_business_id" => "Save business id",
        "save_business_name" => "Save business name",
        "save_features" => "Save job setup",
        "save_names" => "Save names",
        "server_ip_ph" => "Server IP (e.g. 192.168.1.10)",
        "set_credit_limit" => "Apply limit to party",
        "set_login_selected" => "Apply login to selected",
        "set_login_named" => "Apply login to {name}",
        "shop" => "Shop",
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
        "right_allowed" => "Allowed",
        "right_with_approval" => "With approval",
        "right_denied" => "Not allowed",
        "editing_staff" => "Rights for",
        "team_pick_ph" => "Staff to edit (name or username)",
        "select_staff" => "Select this staff",
        "rights_help" => "Rights — tap to change: Allowed → With approval (a manager's PIN at that moment) → Not allowed.",
        "right_void_refund" => "Void or refund a booking",
        "right_amend_sale" => "Amend a recorded booking",
        "find_server" => "Find the shop's server",
        "finding_server" => "Looking for the shop's server on this Wi‑Fi…",
        "no_server_found" => "None found. On the Server: Settings → Other devices → Allow extra tills (same Wi‑Fi). Or type the IP shown there.",
        "servers_found_pick" => "Tap the shop you want to connect to.",
        "server_host_selected" => "Using {host} — enter the pairing code, then Pair now.",
        "device_forgotten" => "The shop forgot this device — pair it again with the shop's current code. Orders waiting on it are kept.",
        "forget_device" => "Forget",
        "last_seen" => "seen",
        "new_pair_code" => "New pairing code",
        "lan_offline" => "Shop server unreachable",
        "lan_offline_waiting" => "Shop server unreachable · {n} waiting",
        "lan_connecting" => "Connecting to shop…",
        "pair_finishing" => "Finishing pair… applying the office books",
        "pair_opening" => "Opening the office…",
        "lan_live" => "Live",
        "lan_sending" => "{n} sending",
        "lan_sign_in_to_send" => "Sign in again to send {n}",
        "lan_pair_again" => "Pair this device again",
        "lan_update_app" => "Update the app — this device and the office server have different versions",
        "allow_firewall" => "Allow other devices to connect",
        "firewall_blocked" => "This computer's firewall is blocking other devices — tap Allow other devices to connect.",
        "firewall_waiting" => "Waiting for the admin prompt…",
        "lan_join_help" => "On the other device: Client Mode → Find the shop's server (or type {addr}) → pairing code {code}.",
        "lan_pair_status" => "Wi‑Fi {addr}",
        "lan_join_help_no_addr" => "Connect this device to Wi‑Fi for an address.",
        "lan_no_address" => "No Wi‑Fi address yet — connect to the shop Wi‑Fi.",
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
        "printers_help" => "Find real printers, then choose Receipt or AWB label. Each job has its own width, portrait or landscape, and how the bytes are sent. A label prints the barcode. Empty place = don't print.",
        "job_width" => "Content width (mm)",
        "job_width_ph" => "Or type a width, 40–210 mm",
        "job_layout" => "Layout",
        "job_delivery" => "How the job is sent",
        "job_size" => "Font size",
        "job_size_ph" => "e.g. 18, 20, 26…",
        "test_receipt_format" => "Test receipt",
        "test_label_format" => "Test label",
        "paper_heading" => "Virtual paper",
        "paper_size" => "{w} × {h} mm",
        "paper_roll" => "{w} mm roll",
        "paper_not_set" => "paper not known yet",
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
        "slip_col_width" => "Width (mm)",
        "no_printer_assigned" => "No printer",
        "printer_target_default" => "this computer's usual printer (blank address)",
        "job_preview" => "Preview",
        "test_receipt_sent" => "Sample receipt sent",
        "test_label_sent" => "Sample label sent",
        "test_print_no_printer" => "No printer for that job — add one under this place",
        "printers_host_only" => "Printers are set on the shop device (Server). This till sends jobs there — Find / add / assign stay on the Server. Test page goes to the Server.",
        "printers_pool_heading" => "Printers",
        "printers_routes_heading" => "Where things print",
        "printer_label_ph" => "Name (e.g. Desk)",
        "printer_target_ph" => "Printer name or host:9100",
        "printer_mode_heading" => "Profile for new outputs",
        "printer_mode_standard" => "Standard Portrait",
        "printer_mode_landscape" => "Standard Landscape",
        "printer_mode_thermal" => "Thermal",
        "printer_mode_standard_short" => "Portrait",
        "printer_mode_landscape_short" => "Landscape",
        "printer_mode_thermal_short" => "Thermal",
        "printer_format_custom" => "New custom profile",
        "printer_format_custom_label" => "Custom",
        "printer_format_custom_added" => "Custom profile added for this place",
        "add_printer" => "Add printer",
        "remove_printer" => "Remove last",
        "route_pick_ph" => "receipt or label",
        "route_add_printer_ph" => "Add printer to this place",
        "route_receipt" => "Receipt",
        "route_label" => "AWB label",
        "route_dont_print" => "No printer assigned",
        "route_add" => "Add to place",
        "route_up" => "Up",
        "route_down" => "Down",
        "route_remove" => "Remove last",
        "route_clear" => "Clear printers for this place",
        "save_printers" => "Save printers",
        "print_test_page" => "Print a test page",
        "printers_saved" => "Printers saved for this device",
        "test_page_sent" => "Test page sent — check the printer",
        "printers_found" => "Found on this device: {list}",
        "find_printers" => "Find printers",
        "printers_looking" => "Looking for printers on this device and Wi‑Fi…",
        "printers_tap_find" => "Tap Find printers for queues that accept jobs and network receipt printers on this Wi‑Fi (not removed or offline ones).",
        "printers_none_found" => "No printers found — type a system printer name, or a network address (e.g. 192.168.1.50).",
        "receipt_printer_ph" => "Printer for receipts",
        "queue_refused" => "Not accepted by the shop ({n}) — check each one at the counter:",
        "clear_not_accepted" => "Checked — clear this list",
        "device_name_ph" => "This device's name",
        "lan_last_update" => "last update {time}",
        "lan_not_accepted" => "{n} not accepted",
        "connected_now" => "connected now",
        "backup_failed" => "The last automatic backup failed: {e}",
        "backup_overdue" => "No backup for {n} days — keep the app open on this device so it can back up.",
        "disk_low" => "Only {mb} MB free on this device — backups will soon fail. Free up some space.",
        "last_seen_devices" => "Last seen: {time}",
        "sync_interval" => "Sync every {secs}s",
        "connection_to_shop" => "Connection to the shop",
        "supplier_name_ph" => "Supplier name (or party)",
        "supplier_ph" => "Supplier",
        "switch_device" => "Switch this device",
        "take_payment" => "Take payment",
        "tax_added_till" => "{tax} exclusive",
        "tax_inside_price" => "{tax} inclusive",
        "today_books" => "Today books",
        "unlock_after_pairing" => "Enter PIN",
        "unlock_with_login" => "Unlock with login",
        "update_my_password" => "Update my password",
        "update_my_pin" => "Update my PIN",
        "duress_heading" => "Emergency unlock PIN (Owner only)",
        "duress_help" => "Offline Server/Client LAN only — not a cloud feature. Off by default: Owner turns it on once by saving this PIN (Team, including on a Client till). If this PIN is typed at unlock instead of a real staff PIN, books entries are wiped on the Server and the desk opens as Owner looking normal — rates, parties, zones, staff and settings stay. Schema and config are not deleted. Never the same as anyone's PIN. Turn off with the clear button.",
        "duress_pin_ph" => "Emergency PIN (4–12 digits)",
        "duress_confirm_ph" => "Type again to confirm",
        "save_duress_pin" => "Save emergency PIN",
        "clear_duress_pin" => "Turn off emergency PIN",
        "duress_on" => "Emergency unlock PIN is on",
        "duress_off" => "Emergency unlock PIN is off",
        "duress_saved" => "Emergency unlock PIN saved",
        "duress_cleared" => "Emergency unlock PIN turned off",
        "vehicle_ph" => "Vehicle",
        "void" => "Void",
        "write_off_ap" => "Write off AP",
        "write_off_nil" => "Write off / nil balance",
        "zone_ph" => "Zone (name from Rates)",
        "caption_today" => "TODAY",
        "caption_bookings" => "BOOKINGS",
        "caption_payments_today" => "PAYMENTS TODAY",
        "caption_outstanding" => "OUTSTANDING",
        "caption_bank" => "BANK",
        "paid_by" => "Paid by",
        "second_way" => "Second way",
        "weight_in" => "Weight in",
        "size_in" => "Size in",
        "goods_received" => "Goods received",
        "expense_heading" => "Expense",
        "notes_attach_sale" => "Notes & attachments (selected sale)",
        "notes_attach_party" => "Notes & attachments (selected party)",
        "attachments_last_expense" => "Attachments (last expense)",
        "credit_limit_heading" => "Credit limit (selected / named party)",
        "pay_selected_heading" => "Pay selected (settle debt / take advance)",
        "write_off_heading" => "Write off (clear without payment)",
        "adjustment_notes_heading" => "Adjustment notes",
        "adj_note_amount_ph" => "Amount",
        "adj_note_reason_ph" => "Reason (required)",
        "adj_note_awb_ph" => "Related AWB (optional)",
        "credit_note_btn" => "Credit note",
        "debit_note_btn" => "Debit note",
        "bill_later_heading" => "Bill later (post-booking extra)",
        "bill_later_amount_ph" => "Extra amount",
        "bill_later_party_ph" => "Party (only if booking has none)",
        "bill_later_btn" => "Bill later",
        "bill_later_extra_oda" => "ODA",
        "bill_later_extra_packing" => "Packing",
        "bill_later_extra_other" => "Other",
        "pay_ap_heading" => "Pay what we owe them (AP)",
        "country_tax" => "Country & tax",
        "extra_tills_heading" => "Extra tills",
        "other_devices_help_heading" => "Set up other devices",
        "other_devices_help" => "On this device (Server): Other devices → Allow extra tills. Note the pairing code and Wi‑Fi address. Tap Allow other devices to connect if it appears. On a computer, tap Start with this computer. On each other device: install the app, choose Client Mode, Find the shop's server (or type the address), enter the pairing code, Pair now. Orders wait on the device if Wi‑Fi drops and go when the Server answers again.",
        "your_brand" => "Your brand (in-app)",
        "units_heading" => "Units",
        "booking_measures" => "Booking measures",
        "drawer_count" => "Drawer count (optional)",
        "spreadsheet_csv" => "Spreadsheet (CSV)",
        "bank_reconciliation" => "Bank reconciliation",
        "book_add_product" => "Book — add product / rate",
        "book_opening_credit" => "Book — opening credit",
        "account_kind" => "Account kind (tap one)",
        "active_ledger" => "Active ledger",
        "actual_total_cap" => "ACTUAL TOTAL",
        "amend_help" => "Select a sale to amend, void, or refund. Amendments keep full history. Rounded Total starts equal to Applied — edit only to round. Void and refund may need an Owner or Manager PIN (typed above; recorded with your name).",
        "applied_total_cap" => "APPLIED TOTAL",
        "bank_balance" => "Bank balance",
        "bank_net_today" => "Bank net today",
        "branch_export_help" => "Export writes a day snapshot into the backups folder and copies it to the clipboard. To import another outlet’s day, save its file as import_branch_snapshot.json in that folder, then tap Import.",
        "brand_shown_help" => "Shown on screens inside the app. The installed app name and icon on this device stay as the platform listing.",
        "app_icon" => "App icon",
        "logo_help" => "Optional shop mark on screens in the app.",
        "onboard_layout" => "What you get",
        "item_photo_help" => "Optional. Without a photo we show initials from the item name.",
        "cash_in_hand" => "Cash in hand (till)",
        "change_my_pin_heading" => "Change my PIN (only yours)",
        "connect_to_server" => "Connect to the Server",
        "counter_locked" => "Counter 01 · Locked",
        "country_pack_help" => "A country pack sets the tax name and maths, the instant-pay rail, and the business id printed on bills. Kumkaj does not file taxes or issue government e-invoices anywhere.",
        "currency_use_help" => "Scroll and tap Use for any supported currency.",
        "day_close_help" => "Recording a day close saves this summary (and drawer variance if counted) to the audit log. It does not stop selling.",
        "expenses_word" => "Expenses",
        "feature_access_help" => "Feature access for selected staff (tap after adding)",
        "footer_local" => "Local SQLite · Free Forever · Zero Cloud",
        "fresh_book_moklanjo" => "Fresh = empty catalogue (add items later). Book = type opening stock and who owes you below.",
        "fresh_selected" => "Fresh selected — catalogue stays empty. Tap Done when ready.",
        "gross_word" => "Gross",
        "how_start" => "How do you want to start?",
        "later_country_pack" => "Later: Settings → apply your country pack for tax and pay labels.",
        "local_badge" => "LOCAL",
        "measures_help_moklanjo" => "How parcels are measured at the booking desk. Type dimensions and weight in the units you use — standard (cm, m, in, ft · kg, g, lb, oz) or your own unit linked to cm / kg above (directly or through other units). Books always record kg. Leave a field empty to keep it.",
        "mix_type_hint_moklanjo" => "Type how much in each (cash / UPI / card / credit). Must add up to the bill. Credit needs a customer above.",
        "money_in_sales" => "Money in (sales)",
        "more_help_moklanjo" => "Catalogue, sales, credit, team, backup — plus stock and extra tills when needed.",
        "net_word" => "Net",
        "offline_badge" => "OFFLINE",
        "optional_login_help" => "Optional login (id + password). Owner sets once; only the user can change password later.",
        "or_unlock_login" => "Or unlock with login",
        "or_unlock_shop_login" => "Or unlock with shop login",
        "shop_login_help" => "Optional: unlock with this shop's staff username and password instead of PIN (works offline).",
        "cloud_account_title" => "Moklanjo account",
        "cloud_account_help" => "Register or sign in with the same account as moklanjo.com/account. Creates your cloud id and free plan.",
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
        "preset_help_moklanjo" => "Cashier: sell. Manager: sell + items + void/amend.",
        "product_locked_moklanjo" => "Moklanjo",
        "product_only_moklanjo" => "This app is Moklanjo only — books + booking desk. Other trade faces ship as separate products later.",
        "purchases_cogs" => "Purchases (COGS)",
        "qty_cap" => "QTY",
        "restore_help" => "Restore: pick a backup. The books open as they were then; the books as they are now are saved first, so this can be undone.",
        "wipe_data_heading" => "Delete local data",
        "wipe_data_help" => "Owner only — same choices as Windows uninstall. Business records clears trading history but keeps rates and setup (like the emergency unlock PIN). Shop setup removes the books database. Screen preferences clears window/language. Confirm with the Owner PIN. The emergency unlock PIN on Team is separate (covert wipe at unlock).",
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
        "setup_app_moklanjo" => "Set up Moklanjo",
        "shop_logo_optional" => "Shop logo (optional)",
        "stock_type_help" => "Type the item name (part of it is enough), a quantity, then adjust. Items that are not counted yet need Start tracking once.",
        "team_owner_help" => "Hire: pick a job (Cashier / Manager), name + starting PIN, then Add. Only if this person differs: open screens and rights below, then Save job setup. Everyone changes their own PIN at the bottom — Owner cannot change anyone else's.",
        "they_owe_us" => "They owe us",
        "unit_at_cap" => "Unit @",
        "units_help" => "Codes for item labels (kg, piece, bag). Every unit must link — directly or through other units — to a standard (kg · cm · ml · pc), e.g. 1 crate = 2 box and 1 box = 20 cm. Conversions: 1 from = factor to. Currencies are never units.",
        "we_owe_them" => "We owe them",
        "who_unlocking" => "Who is unlocking?",
        "locked_word" => "Locked",
        "show_pin" => "Show PIN",
        "hide_pin" => "Hide PIN",
        "set_owner_pin" => "SET OWNER PIN",
        "enter_owner_passcode" => "ENTER OWNER PIN",
        "enter_staff_passcode" => "ENTER STAFF PIN",
        "pin_count_zero" => "0 / 12 digits · at least 4, then OK",
        "pin_count_need" => "{} / 12 digits · need {} more",
        "pin_count_full" => "12 / 12 digits · press OK",
        "pin_count_ready" => "{} / 12 digits · press OK when ready",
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
        "tmpl_current" => "Current: {} — {}",
        "tmpl_selected" => "Selected: {} — {}",
        "setup_complete" => "Setup complete",
        "onboard_fresh_tmpl" => "Fresh · {} — catalogue starts empty; add items in Items, then Done.",
        "onboard_book_tmpl" => "Book · {} — add items and opening credit, then Done.",
        "onboard_template_tmpl" => "Name the place if you want, then pick how to start.",
        "tmpl_blurb" => "Courier books and booking desk: consignors, carriers, day book, AWB.",
        "tmpl_how" => "Book parcels at the desk; Day book for today; tabs for rates, parties, reports.",
        "app_template_heading" => "Shop templates",
        "app_template_blurb" => "Pick a starter desk. Skip leaves parties empty.",
        "app_template_skip" => "Skip for now",
        "app_template_status" => "Server ready — import a template, or skip",
        "app_template_importing" => "Applying {title}…",
        "app_template_public_hdr" => "Templates",
        "app_template_import_selected" => "Import selected",
        "app_template_wipe_warn" => "This clears books trading data (bookings, ledgers) and applies the template’s shop settings. Continue?",
        "app_template_wipe_continue" => "Continue",
        "app_template_wipe_cancel" => "Cancel",
        "public_tmpl_help" => "Bundled agency packs for this shop. No download needed.",
        "business_day" => "When does Today reset?",
        "business_day_help" => "Until Day close keeps Day book going past midnight until you record day close. Calendar midnight cuts at 12:00 am local.",
        "biz_day_until_close" => "Until Day close",
        "biz_day_midnight" => "Calendar midnight",
        "business_day_saved" => "Business day saved",
        "report_day_lens" => "View Today as",
        "report_day_lens_help" => "View only — does not change when Day close resets Today. By Day close follows the last day close; By midnight cuts at local 12:00 am.",
        "report_lens_day_close" => "By Day close",
        "report_lens_midnight" => "By midnight",
        "trk_booked" => "Booked",
        "trk_picked_up" => "Picked up",
        "trk_in_transit" => "In transit",
        "trk_delivered" => "Delivered",
        "trk_rto" => "Returning to sender",
        "lane_to_dispatch" => "To dispatch",
        "lane_with_carrier" => "With carrier",
        "lane_failed" => "Failed",
        "lane_done_today" => "Done today",
        "ops_board_help" => "Parcels by where they are in today's work. Tap parcels (or scan them) to pick them, then act on all picked at once — each lane offers only the moves that fit it.",
        "lane_empty" => "Nothing here right now.",
        "picked_fmt" => "{n} picked",
        "pick_all" => "Pick all",
        "bag_for_carrier" => "Hand to carrier",
        "send_with_rider" => "Send with rider",
        "out_again" => "Out again",
        "return_to_sender" => "Return to sender",
        "runs_bags_heading" => "Recent runs & bags",
        "print_word" => "Print",
        "bag_word" => "Carrier bag",
        "run_word" => "Rider run",
        "parcels_fmt" => "{n} parcels",
        "parcel_history" => "History",
        "attempt_fmt" => "Attempt {n}",
        "pieces_short_fmt" => "{n} pcs",
        "note_reason_ph" => "Note or reason",
        "ops_pick_first" => "Pick parcels first — tap them or scan them",
        "cod_to_collect" => "Delivered — COD to collect",
        "cod_on_road" => "COD still on the road",
        "cod_owed_consignors" => "Collected — to pay consignors",
        "cod_rto_fees" => "RTO fees to collect",
        "cod_to_hand_in" => "COD to hand in",
        "parcel_one_fmt" => "{n} parcel",
        "facet_bank_title" => "Reports",
        "facet_bank_help" => "Day books, party aging, bank posts, and period P&L.",
        "facet_ops_title" => "Consignments & dispatch",
        "facet_ops_help" => "Scan or type AWB → Find, then advance / print label / COD. Dispatch to rider or carrier.",
        "facet_cod_title" => "COD register",
        "facet_cod_help" => "Collect on delivery, then remit to the consignor.",
        "facet_riders_title" => "Riders (own fleet)",
        "facet_riders_help" => "Add riders, then dispatch booked AWBs from Ops.",
        "against_bill_ph" => "Against bill # (optional)",
        "aliases_ph" => "Aliases (other names)",
        "amount_blank_full_ph" => "Amount (blank = full balance)",
        "amount_owed_ph" => "Amount owed",
        "amount_ph" => "Amount",
        "amount_received_ph" => "Amount received",
        "amount_we_pay_ph" => "Amount we pay",
        "awb_scan_ph" => "AWB / scan barcode",
        "bulk_csv_ph" => "Bulk CSV — destination,consignee,kg,cod_paise,note",
        "business_name_ph" => "Business name",
        "category_new_ph" => "Category (created if new)",
        "cod_amount_ph" => "COD amount",
        "code_bag_ph" => "Code (bag)",
        "conv_factor_ph" => "Factor (25 = 1 bag → 25 kg)",
        "country_code_ph" => "Country code (IN, GB…)",
        "credit_khata_amount_ph" => "Credit / khata amount",
        "credit_limit_ph" => "Credit limit (0 = none)",
        "dim_unit_code_ph" => "Dimension unit code (cm)",
        "divisor_ph" => "Volumetric divisor (5000)",
        "extra_per_kg_ph" => "Extra / kg",
        "first_amount_ph" => "First amount",
        "first_kg_ph" => "First kg (slab)",
        "from_code_ph" => "From code (bag)",
        "item_name_lang_ph" => "Item name (your language)",
        "login_id_opt_ph" => "Username (required, unique)",
        "manager_pin_ph" => "Manager PIN (if required)",
        "new_branch_name_ph" => "New branch name",
        "new_password_ph" => "New password (optional)",
        "new_pin_ph" => "New PIN (4–12 digits)",
        "note_bank_ph" => "Note (deposit, withdrawal, …)",
        "note_buy_expense_ph" => "Note (fuel, rent, …)",
        "note_expense_ph" => "Note (fuel, office, …)",
        "notify_phone_ph" => "Notify phone (WhatsApp/SMS hook)",
        "options_moklanjo_ph" => "Options (Large=20, Gift wrap=10…)",
        "part_second_way_ph" => "Second pay way (optional)",
        "phone_ph" => "Phone",
        "address_ph" => "Address",
        "party_custom_fields_heading" => "Custom fields (selected party)",
        "party_custom_help" => "Add any label and value on this party — WhatsApp, GSTIN, route code, …",
        "party_custom_key_ph" => "Field name (e.g. WhatsApp)",
        "party_custom_value_ph" => "Value",
        "party_custom_add" => "Add field",
        "party_custom_remove" => "Remove field",
        "party_custom_empty" => "No custom fields yet",
        "party_custom_pick_first" => "Pick a party to add custom fields",
        "place_name_ph" => "Name of this place",
        "price_ph" => "Price",
        "qty_example_ph" => "Qty (e.g. 1.5 for kg)",
        "quantity_ph" => "Quantity",
        "reason_required_ph" => "Reason (required)",
        "role_title_ph" => "Role title (e.g. Barista)",
        "service_pct_ph" => "Service % (0 / 10 / 12)",
        "short_code_ph" => "Short code (MG02)",
        "slab_kg_ph" => "Chargeable slab in kg (0.5)",
        "staff_name_ph" => "Staff name / id",
        "starting_password_ph" => "Starting password (optional)",
        "starting_pin_ph" => "Starting PIN (4–12 digits)",
        "tax_rate_ph" => "Tax rate or % (e.g. 5, 18)",
        "to_code_ph" => "To code (kg)",
        "uncleared_no_ph" => "Uncleared # above",
        "unit_cost_ph" => "Unit cost",
        "unit_kg_blank_ph" => "Unit (kg or blank)",
        "unit_name_bag_ph" => "Name (Bag)",
        "weight_unit_code_ph" => "Weight unit code (kg)",
        "zone_name_ph" => "Zone name",
        "pay_credit" => "Credit",
        "book_kind_today" => "Today books",
        "book_kind_month" => "This month books",
        "book_kind_aging" => "Outstanding / debit-credit",
        "book_kind_balance" => "Balance sheet",
        "ops_desk_help" => "Scan AWB with a USB barcode scanner (or type it) → Find. Then advance, print label, or collect COD. Labels print Code 128.",
        "role_help_consignor" => "Role: Consignor — AR (they owe us). Same firm can also be Carrier.",
        "role_help_carrier" => "Role: Carrier — AP (we owe them). Same firm can also be Consignor.",
        "role_help_both" => "Roles: Consignor + Carrier — one party, AR and AP ledgers, net in Reports.",
        "role_help_supplier" => "Role: Supplier — AP for purchases.",
        // Money-lane chips on the order desk / Settings (template words).
        "lane_declared_label" => "Account booking",
        "lane_owner_label" => "Cash booking",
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

/// "1 parcel" / "3 parcels" in `lang`.
pub fn parcels(lang: &str, n: i64) -> String {
    let key = if n == 1 { "parcel_one_fmt" } else { "parcels_fmt" };
    t(lang, key).replace("{n}", &n.to_string())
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
            "record_purchase",
            "add_expense",
            "refresh",
            "undo",
            "start_tracking",
            "stock_minus",
            "stock_plus",
            "settle_cash",
            "settle_card",
            "buy_money_out",
            "sell_money_in",
            "inventory_stock",
            "backup_settings",
            "lock_app",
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
