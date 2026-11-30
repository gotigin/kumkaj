//! moklanjo.com words. English is the source (`EN`, keyed by a stable id);
//! every other catalogue language is `translations/<code>.tsv` in this crate
//! — one `key<TAB>text` line per `EN` key, in this order, `{placeholders}`
//! kept. The runtime (catalogue, `#l=` bridge, packs, the widget walker) is
//! shared with the other Kumkaj sites: `sites/_shared/i18n/site_i18n.rs`.
//!
//! **Page copy** in `ui.rs` is matched by its English text: a Label /
//! Markdown / Button whose text is an `EN` value shows that key's
//! translation. Text the site sets from code goes through `App::tr` /
//! `App::tr_en`. `tests::every_ui_string_is_keyed_or_skipped` fails when
//! `ui.rs` gains copy that is neither here nor in `UI_SKIP`.
//!
//! **New or changed English:** edit `EN`, run
//! `./scripts/scaffold-site-translations.sh moklanjo` (adds the key to every
//! pack as a marked stand-in), then write the translations for real
//! (docs/DEV.md § Languages) — the tests fail while stand-ins remain.

use std::collections::HashMap;
use std::sync::OnceLock;

/// Every site key, in pack order.
pub const EN: &[(&str, &str)] = &[
    ("example", "Example"),
    ("length", "Length"),
    ("download_free", "Download free"),
    ("whatsapp_for_a_demo", "WhatsApp for a demo"),
    ("free_on_android_windows_and", "Free on Android, Windows and Linux."),
    ("courier_operating_system", "courier operating system"),
    ("parcel_journey", "PARCEL JOURNEY"),
    ("walk_in", "Walk-in"),
    ("weigh", "Weigh"),
    ("price", "Price"),
    ("label", "Label"),
    ("hand_over", "Hand over"),
    ("track", "Track"),
    ("offline", "Offline"),
    ("start", "Start"),
    ("moklanjo_courier_operating_system", "MOKLANJO · COURIER OPERATING SYSTEM"),
    ("book_move_and_settle_every", "Book, move and settle every parcel — one courier OS on your own devices."),
    ("parties_books_cod_labels_awb", "Parties, books, COD, labels, AWB pools, tracking, riders and billing — the full counter-to-settled loop, with or without the internet. Free on your devices."),
    ("the_walk_in_loop", "THE WALK-IN LOOP"),
    ("actual_and_volumetric_side_by", "Actual and volumetric, side by side."),
    ("charge", "Charge"),
    ("your_rate_card_cash_or", "Your rate card, cash or account."),
    ("next_booking", "Next booking"),
    ("one_tap_clears_the_counter", "One tap clears the counter for the next walk-in."),
    ("scroll_the_parcel_journey_rail", "Scroll — the parcel journey rail above tracks where you are in the story."),
    ("n_2_weigh_it_right", "2 · WEIGH IT RIGHT"),
    ("actual_or_volumetric_whichever_is", "Actual or volumetric — whichever is higher, rounded your way."),
    ("try_a_box", "Try a box"),
    ("domestic", "Domestic"),
    ("international", "International"),
    ("breadth", "Breadth"),
    ("height", "Height"),
    ("weight_on_the_scale", "Weight on the scale"),
    ("chargeable_weight", "CHARGEABLE WEIGHT"),
    ("the_box_s_size_sets", "The box's size sets the charge."),
    ("higher_of_the_two_rounded", "Higher of the two, rounded up to the next 0.5 kg."),
    ("in_the_app_the_divisor", "In the app the divisor, the rounding step and your units (cm or inches, kg or lb) are the shop's to set. The International chip switches ÷6000 for one booking without touching Settings."),
    ("n_3_price_it", "3 · PRICE IT"),
    ("your_rate_cards_your_party", "Your rate cards, your party rates — and your margin on every docket."),
    ("rate_card", "Rate card"),
    ("zone_service", "Zone · service"),
    ("first_0_5_kg", "First 0.5 kg"),
    ("each_0_5_kg", "Each 0.5 kg"),
    ("local_surface", "Local · Surface"),
    ("within_state_express", "Within state · Express"),
    ("metro_air", "Metro · Air"),
    ("zone_service_weight_slab", "Zone × service × weight slab"),
    ("first_slab_and_each_extra", "First slab and each extra slab, per zone and service."),
    ("a_consignor_s_own_card", "A consignor's own card"),
    ("regular_senders_get_their_rates", "Regular senders get their rates; the default card covers everyone else."),
    ("margin_at_the_desk", "Margin at the desk"),
    ("your_sell_price_against_the", "Your sell price against the carrier's price, on every docket."),
    ("n_4_label_it", "4 · LABEL IT"),
    ("awb_from_your_own_number", "AWB from your own number pools. Label, scan, find."),
    ("number_pools_per_carrier", "Number pools per carrier"),
    ("enter_each_carrier_s_start", "Enter each carrier's start–end series once; every booking takes the next number."),
    ("code_128_labels", "Code 128 labels"),
    ("the_awb_goes_on_the", "The AWB goes on the box as a barcode and in plain digits."),
    ("scan_to_find", "Scan to find"),
    ("scan_a_label_to_open", "Scan a label to open its docket and act on it."),
    ("n_5_hand_over", "5 · HAND OVER"),
    ("hand_it_to_a_carrier", "Hand it to a carrier, or send your own rider. Same system."),
    ("into_a_carrier_bag", "Into a carrier bag"),
    ("the_manifest_holds_exactly_the", "The manifest holds exactly the parcels you picked — all of them or none. A parcel booked with another carrier cannot slip into this bag."),
    ("onto_your_own_rider_s", "Onto your own rider's run"),
    ("pick_the_parcels_print_the", "Pick the parcels, print the run sheet, and the rider works from the same app in rider mode — proof of delivery included."),
    ("n_6_track_and_prove", "6 · TRACK AND PROVE"),
    ("every_move_recorded_and_only", "Every move recorded — and only moves that make sense."),
    ("booked", "Booked"),
    ("with_carrier", "With carrier"),
    ("out_for_delivery", "Out for delivery"),
    ("delivered", "Delivered"),
    ("booked_with_carrier_out_for", "Booked → With carrier → Out for delivery → Delivered"),
    ("failed", "Failed"),
    ("reason_out_again_or_return", "→ reason → out again, or return to sender."),
    ("impossible_moves_refused", "Impossible moves refused"),
    ("delivered_returned_and_cancelled", "Delivered, returned and cancelled are final."),
    ("proof_of_delivery", "Proof of delivery"),
    ("a_photo_and_the_receiver", "A photo and the receiver's signature on the docket."),
    ("failed_deliveries", "Failed deliveries"),
    ("reasons_attempts_out_again_or", "Reasons, attempts, out again, or back to the sender."),
    ("n_7_money_comes_home", "7 · MONEY COMES HOME"),
    ("cod_you_can_see_expected", "COD you can see: expected, handed in, owed to each consignor."),
    ("rider_cash_end_of_run", "Rider cash, end of run"),
    ("rider", "Rider"),
    ("expected", "Expected"),
    ("handed_in", "Handed in"),
    ("a_14_drops", "A · 14 drops"),
    ("b_9_drops", "B · 9 drops"),
    ("short_200_on_rider_b", "Short ₹ 200 on Rider B — named, not lost in a total."),
    ("cod_register", "COD register"),
    ("collected_against_paid_out_per", "Collected against paid out, per consignor, with remittance batches."),
    ("rider_settlement", "Rider settlement"),
    ("expected_against_handed_in_and", "Expected against handed in, and the commission slip."),
    ("books_that_close", "Books that close"),
    ("day_book_month_bill_per", "Day book, month bill per account, and a GST summary CSV for your accountant."),
    ("n_8_internet_down", "8 · INTERNET DOWN?"),
    ("keep_booking", "Keep booking."),
    ("booking_labels_scanning_cod_and", "Booking, labels, scanning, COD and the books all run on your devices. When the internet drops, nothing at the counter waits for it."),
    ("office_router_no_internet", "Office router: no internet"),
    ("desk_still_booking", "Desk: still booking"),
    ("second_counter_and_rider_phone", "Second counter and rider phone: joined over the office Wi-Fi"),
    ("free_forever_on_your_devices", "Free forever on your devices"),
    ("nothing_per_rider_user_or", "Nothing per rider, user or parcel. Optional Kumkaj Cloud: Steady ₹6k · Swift ₹14k · Priority ₹28k/yr ex-tax — /shop."),
    ("n_9_start", "9 · START"),
    ("one_courier_os_your_parcels", "One courier OS. Your parcels. Your books."),
    ("moklanjo_is_a_complete_courier", "Moklanjo is a complete courier operating system under Kumkaj — Android, Windows and Linux. Riders use the same app in rider mode."),
    ("trademark", "TRADEMARK"),
    ("memon_for_find_it_pronounced", "Memon for “find it” · pronounced go-tee-geen"),
    ("company", "COMPANY"),
    ("brand", "BRAND"),
    ("concrete_business_operating_system", "Concrete business operating system apps"),
    ("product", "PRODUCT"),
    ("courier_operating_system_under", "Courier operating system under Kumkaj"),
    ("privacy", "Privacy"),
    ("terms", "Terms"),
    ("cancellation", "Cancellation"),
    ("cloud_shop", "Cloud shop"),
    ("account", "Account"),
    ("weigh_it_right", "Weigh it right"),
    ("price_it", "Price it"),
    ("label_it", "Label it"),
    ("track_and_prove", "Track and prove"),
    ("money_comes_home", "Money comes home"),
    ("internet_down", "Internet down"),
    ("bead_hand", "Hand"),
    ("bead_offline_short", "Offln"),
    ("weight_cm", "{n} cm"),
    ("weight_kg", "{kg} kg"),
    ("weight_working", "{l} × {b} × {h} ÷ {d} = {kg} kg"),
    ("weight_on_scale", "On the scale: {kg} kg"),
    ("weight_scale_wins", "The weight on the scale sets the charge."),
    ("cta_installers_note", "Installers go up here once each one passes a clean-machine install. Until then, ask for a demo on WhatsApp."),
    ("cta_whatsapp_soon", "The WhatsApp demo line opens soon. Your message will read: “{message}”."),
    ("acct_page_title", "Account — Moklanjo"),
    ("acct_lede", "One account for the site and apps — same form whether you’re new or returning."),
    ("acct_email", "Email"),
    ("acct_name_optional", "Name (optional)"),
    ("acct_password", "Password"),
    ("acct_continue", "Continue"),
    ("acct_forgot", "Forgot password?"),
    ("acct_reset_hint", "We’ll email a reset link. Use the same address you signed up with."),
    ("acct_send_reset", "Send reset link"),
    ("acct_cancel", "Cancel"),
    ("acct_or_continue", "or continue with"),
    ("acct_phone", "Phone"),
    ("acct_mobile", "Mobile number"),
    ("acct_send_sms", "Send SMS code"),
    ("acct_sms_code", "SMS code"),
    ("acct_sms_expired", "SMS session expired — request a new code."),
    ("acct_auth_timeout", "Could not reach sign-in services. Check your connection and refresh."),
    ("acct_confirm_code", "Confirm code"),
    ("acct_signed_in", "Signed in"),
    ("acct_signed_in_as", "Signed in as"),
    ("acct_status", "Status"),
    ("acct_sign_in_methods", "Sign-in methods"),
    ("acct_cloud_username", "Cloud username"),
    ("acct_plan", "Plan"),
    ("acct_resend_verify", "Resend verification email"),
    ("acct_sign_out", "Sign out"),
    ("acct_kumkaj_cloud", "Kumkaj Cloud"),
    ("acct_current_password", "Current password"),
    ("acct_email_for_password", "Email for password sign-in"),
    ("acct_new_password", "New password"),
    ("acct_confirm_new_password", "Confirm new password"),
    ("acct_add_way", "Add another way to sign in"),
    ("acct_link_hint", "Link methods to the same account so you can recover access if one fails."),
    ("acct_link_google", "Link Google"),
    ("acct_link_microsoft", "Link Microsoft"),
    ("acct_link_github", "Link GitHub"),
    ("acct_link_phone", "Link phone"),
    ("acct_send_sms_link", "Send SMS to link"),
    ("acct_confirm_link_phone", "Confirm & link phone"),
    ("shop_page_title", "Shop — Moklanjo"),
    ("shop_lede", "Yearly cloud plans — tax added at checkout. The full Moklanjo app on your own devices stays free forever, with no ads."),
    ("shop_cart", "Cart"),
    ("shop_cart_empty_hint", "Your cart is empty. Add Steady, Swift, or Priority."),
    ("shop_checkout", "Checkout"),
    ("shop_clear", "Clear"),
    ("shop_checkout_hint", "Checkout signs you in on Account, then starts payment."),
    ("acct_billing_hint", "Yearly plans — tax added at checkout by the gateway. Local use stays free forever. Custom is a quote (may be below Steady or above Priority)."),
    ("shop_cloud_plans", "Cloud plans"),
    ("acct_federated", "Federated sign-in"),
    ("acct_err_invalid_email", "Enter a valid email address."),
    ("acct_err_weak_password", "Use a password with at least 6 characters."),
    ("acct_err_wrong_password", "Wrong password."),
    ("acct_err_invalid_credential", "Email or password is wrong."),
    ("acct_err_popup_closed", "Sign-in window was closed."),
    ("acct_err_popup_cancelled", "Sign-in was cancelled."),
    ("acct_err_unauthorized_domain", "This domain is not authorized for Firebase Auth."),
    ("acct_err_method_disabled", "That sign-in method is not enabled yet."),
    ("acct_err_too_many", "Too many attempts. Try again later."),
    ("acct_err_phone_format", "Use a full phone number with country code (e.g. +91…)."),
    ("acct_err_sms_code", "That SMS code is wrong or expired."),
    ("acct_err_no_account", "No account with that email. Continue to create one, or use another method."),
    ("acct_err_recent_login", "For security, sign in again, then retry this change."),
    ("acct_err_credential_in_use", "That sign-in method is already used by another account."),
    ("acct_err_email_in_use", "That email is already used by another account."),
    ("acct_err_already_linked", "That method is already linked to this account."),
    ("acct_err_exists_other_method", "An account already exists with this email using a different sign-in method. Sign in with that method first, then link this one from your account page."),
    ("acct_err_generic", "Something went wrong."),
    ("acct_method_password", "Email & password"),
    ("acct_pw_hint_change", "Change your password. You’ll confirm with the current one."),
    ("acct_pw_hint_add", "Add a password so you can also sign in with email (useful if a provider is unavailable)."),
    ("acct_pw_change", "Change password"),
    ("acct_pw_add", "Add password"),
    ("acct_billing_off", "Billing is not enabled on the cloud API yet."),
    ("price_quote", "Quote"),
    ("price_per_year", "₹{amount}/yr ex-tax"),
    ("acct_pay_received", "Payment received — refreshing your plan…"),
    ("acct_pay_declined", "Payment was declined or failed"),
    ("acct_pay_failed_detail", "{detail}. Your plan was not changed."),
    ("acct_checkout_closed", "Checkout closed — no payment completed. Your plan is unchanged."),
    ("acct_checkout_failed", "Checkout failed"),
    ("acct_pay_with", "Pay with {provider}"),
    ("acct_plan_until", "{plan} · until {date}"),
    ("acct_unavailable", "Unavailable"),
    ("acct_continue_hint", "Continue with email, a provider, or phone."),
    ("acct_signed_in_fallback", "(signed in)"),
    ("acct_email_verified", "Email verified"),
    ("acct_email_unverified", "Email not verified yet — check your inbox"),
    ("acct_signed_in_phone", "Signed in with phone"),
    ("acct_none_listed", "None listed yet"),
    ("acct_signed_in_status", "You’re signed in."),
    ("acct_created", "Account created. Check your email to verify when you can."),
    ("acct_reset_sent", "If an account exists for that email, a reset link is on its way. Check your inbox."),
    ("acct_another_method", "another method"),
    ("acct_exists_via", "An account for {email} already exists via {method}. Sign in that way first, then link this provider from your account page."),
    ("acct_enter_current_pw", "Enter your current password."),
    ("acct_relogin_retry", "Sign out and sign in again, then retry."),
    ("acct_pw_mismatch", "New password and confirmation do not match."),
    ("acct_pw_updated", "Password updated."),
    ("acct_enter_email_pw", "Enter an email to use with password sign-in."),
    ("acct_pw_added", "Password added. You can also sign in with email now."),
    ("acct_method_linked", "Sign-in method linked."),
    ("acct_phone_linked", "Phone linked to this account."),
    ("acct_verify_sent", "Verification email sent — check your inbox."),
    ("shop_pricing_soon", "Pricing coming soon"),
    ("shop_request_quote", "Request quote"),
    ("shop_add_to_cart", "Add to cart"),
    ("shop_notify_later", "Notify me later"),
    ("shop_included", "Included"),
    ("shop_in_cart", "{plan} is in your cart."),
    ("shop_remove", "Remove"),
    ("shop_cart_is_empty", "Cart is empty."),
    ("shop_prices_unpublished", "Self-serve prices are not published for this product yet. Request a Custom quote or check back later."),
    ("shop_cart_cleared", "Cart cleared."),
    ("plan_free_title", "Free forever"),
    ("plan_free_blurb", "Full local product on your devices. No cloud fee."),
    ("plan_steady_blurb", "Live cloud · 10 GB · lower bandwidth"),
    ("plan_swift_blurb", "Live cloud · 25 GB · mid bandwidth"),
    ("plan_priority_blurb", "Live cloud · 50 GB · highest standard bandwidth"),
    ("plan_custom_title", "Custom"),
    ("plan_custom_blurb", "Agreed quota & bandwidth. Quote may be below Steady or above Priority."),
    // Start-up screen (shell/boot.html, shell/boot.js through site-i18n.js).
    ("boot_aria", "Loading Moklanjo"),
    ("boot_line_desk", "Book. Label. Hand over. Track. Settle."),
    ("boot_line_offline", "One courier desk, internet or not"),
    ("boot_line_books", "Parties, books, COD, labels and tracking"),
    ("boot_loading", "Loading…"),
    ("boot_loading_percent", "Loading {percent}%"),
    ("boot_starting", "Starting…"),
    ("boot_slow", "A slow connection can take a little longer."),
    ("boot_failed_network", "This page could not be loaded. Check the connection."),
    ("boot_failed_status", "This page could not be loaded ({status})."),
    ("boot_failed_start", "This page could not start."),
    ("boot_no_webgl", "This page needs WebGL, which this browser has switched off."),
    ("boot_reload", "Reload"),
    ("lang_search_placeholder", "Search {n} languages…"),
    ("lang_search_label", "Search languages"),
    ("lang_no_match", "No match"),
];

/// `ui.rs` text that is not site copy: template defaults the page replaces,
/// names, numbers, mock-ups and text the code overwrites at run time.
#[cfg_attr(not(test), allow(dead_code))]
pub const UI_SKIP: &[&str] = &[
    "Fact",
    "Detail",
    "Choice",
    "Step",
    "Moklanjo",
    "1 / 9 · Walk-in",
    "30 cm",
    "2.0 kg",
    "30 × 20 × 15 ÷ 5000 = 1.8 kg",
    "On the scale: 1.2 kg",
    "7004 1182 35",
    "TO  Pune 411001  ·  1 piece  ·  2.0 kg chargeable",
    "Gotigin",
    "Where Technology Meets Discovery",
    "GOTIGIN SOFTWARE & HARDWARE PRIVATE LIMITED",
    "support@gotigin.com",
    "Director · mearaj@gmail.com",
    "Kumkaj",
    "© 2026 GOTIGIN SOFTWARE & HARDWARE PRIVATE LIMITED",
    "kumkaj.com",
    "AWB",
    "COD",
    "EN",
];

/// English for `key` ("" for an unknown key — tests forbid that in code).
pub fn en(key: &str) -> &'static str {
    EN.iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .unwrap_or("")
}

/// The key whose English is exactly `english` (page copy lookup).
pub fn key_for(english: &str) -> Option<&'static str> {
    static REVERSE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    REVERSE
        .get_or_init(|| EN.iter().map(|(k, v)| (*v, *k)).collect())
        .get(english)
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::site_i18n::checks;

    const DIR: &str = env!("CARGO_MANIFEST_DIR");

    fn keys() -> Vec<&'static str> {
        EN.iter().map(|(k, _)| *k).collect()
    }

    #[test]
    fn keys_are_unique_and_english_is_unique() {
        let mut seen_k = std::collections::HashSet::new();
        let mut seen_v = std::collections::HashSet::new();
        for (k, v) in EN {
            assert!(seen_k.insert(*k), "duplicate key {k}");
            assert!(seen_v.insert(*v), "duplicate English {v:?} (two keys would fight over one widget)");
            assert!(!v.trim().is_empty(), "{k}: empty English");
        }
    }

    #[test]
    fn every_catalogue_language_translates_every_key() {
        checks::every_language_translates_every_key(DIR, &keys(), &en);
    }

    #[test]
    fn no_text_is_left_in_english_in_most_packs() {
        // `acct_kumkaj_cloud` is the product name alone ("Kumkaj Cloud"),
        // written the same in every language.
        checks::no_text_is_left_in_english(DIR, &keys(), &en, &["acct_kumkaj_cloud"]);
    }

    #[test]
    fn every_translation_draws_with_the_site_fonts() {
        checks::every_pack_draws_with_its_fonts(DIR, &crate::script_font_files);
    }

    #[test]
    fn words_are_marked_where_the_script_has_no_spaces() {
        checks::words_are_marked_in_scripts_without_spaces(DIR);
    }

    /// Every quoted `body:` / `text:` / `empty_text:` string in `ui.rs` is an
    /// `EN` value or listed in `UI_SKIP` (or is blank / numbers / an icon).
    #[test]
    fn every_ui_string_is_keyed_or_skipped() {
        checks::every_ui_string_is_keyed_or_skipped(include_str!("ui.rs"), &key_for, UI_SKIP);
    }

    /// HTML pages (`data-i18n`) and scripts (`T("key", "English")`).
    #[test]
    fn html_and_script_copy_match_en() {
        // account/index.html is a script too: its inline checkout notice
        // writes `T("key", "English")`; so does the start-up screen.
        checks::html_and_script_copy_match_en(
            DIR,
            &["static/account/index.html", "static/shop/index.html", "shell/boot.html"],
            &[
                "client/shop-app.js",
                "client/account-app.js",
                "static/account/index.html",
                "shell/boot.js",
            ],
            &en,
        );
        // shop-app.js builds these keys from the catalogue ids.
        for id in ["free", "steady", "swift", "priority", "custom"] {
            assert!(!en(&format!("plan_{id}_blurb")).is_empty(), "plan_{id}_blurb missing");
        }
        assert!(!en("plan_free_title").is_empty() && !en("plan_custom_title").is_empty());
    }
}
