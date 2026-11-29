use super::*;

/// Old receipt files go; recent ones and files that are not receipts stay.
#[test]
fn old_receipt_files_are_removed_and_others_kept() {
    let dir = std::env::temp_dir().join(format!("kumkaj-receipts-test-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let old_txt = dir.join("receipt-20200101-000000-aaaaaaaa.txt");
    let old_pdf = dir.join("receipt-20200101-000000-aaaaaaaa.pdf");
    let fresh = dir.join("receipt-fresh.txt");
    let other = dir.join("notes.txt");
    for p in [&old_txt, &old_pdf, &fresh, &other] {
        fs::write(p, b"x").unwrap();
    }
    let long_ago = std::time::SystemTime::now() - Duration::from_secs(30 * 24 * 60 * 60);
    for p in [&old_txt, &old_pdf, &other] {
        fs::File::options().write(true).open(p).unwrap().set_modified(long_ago).unwrap();
    }
    remove_old_receipts(&dir, RECEIPT_KEEP);
    assert!(!old_txt.exists() && !old_pdf.exists(), "old receipts removed");
    assert!(fresh.exists(), "a recent receipt stays");
    assert!(other.exists(), "a file that is not a receipt is never touched");
    let _ = fs::remove_dir_all(dir);
}
