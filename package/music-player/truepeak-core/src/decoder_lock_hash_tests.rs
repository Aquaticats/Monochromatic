//! Unit tests for decoder package extraction and hashing from Cargo.lock text.

use super::*;
use std::fs;
use std::path::PathBuf;

fn sample_lock() -> String {
    return [
        "version = 4",
        "",
        "[[package]]",
        "name = \"anyhow\"",
        "version = \"1.0.105\"",
        "source = \"registry+https://github.com/rust-lang/crates.io-index\"",
        "checksum = \"aaaa\"",
        "",
        "[[package]]",
        "name = \"opus\"",
        "version = \"0.4.0\"",
        "source = \"registry+https://github.com/rust-lang/crates.io-index\"",
        "checksum = \"bbbb\"",
        "",
        "[[package]]",
        "name = \"symphonia-core\"",
        "version = \"0.6.1\"",
        "source = \"git+https://github.com/Aquaticat/Symphonia?rev=1111111111111111111111111111111111111111#1111111111111111111111111111111111111111\"",
        "",
    ]
    .join("\n");
}

#[test]
fn changed_decoder_version_changes_id_and_unrelated_crate_does_not() {
    let base_lock = sample_lock();
    let packages = decoder_packages(&base_lock);
    assert_eq!(packages.len(), 2, "relevant packages: {packages:?}");
    let base = decoder_stack_id_from_lock(&base_lock);

    let changed_version = base_lock.replacen("version = \"0.6.1\"", "version = \"0.6.2\"", 1);
    assert_ne!(decoder_stack_id_from_lock(&changed_version), base);

    let changed_revision = base_lock.replacen(
        "source = \"registry+https://github.com/rust-lang/crates.io-index\"",
        "source = \"git+https://example.invalid/opus?rev=deadbeef#deadbeef\"",
        1,
    );
    // The first replacement hits anyhow, not opus; a changed unrelated source must not matter.
    assert_eq!(decoder_stack_id_from_lock(&changed_revision), base);

    let changed_opus_revision = base_lock.replace(
        "name = \"opus\"\nversion = \"0.4.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"",
        "name = \"opus\"\nversion = \"0.4.0\"\nsource = \"git+https://example.invalid/opus?rev=deadbeef#deadbeef\"",
    );
    assert_ne!(decoder_stack_id_from_lock(&changed_opus_revision), base);

    let changed_symphonia_revision = base_lock.replacen(
        "1111111111111111111111111111111111111111",
        "2222222222222222222222222222222222222222",
        2,
    );
    assert_ne!(
        decoder_stack_id_from_lock(&changed_symphonia_revision),
        base
    );

    let changed_unrelated = base_lock.replacen("version = \"1.0.105\"", "version = \"9.9.9\"", 1);
    assert_eq!(decoder_stack_id_from_lock(&changed_unrelated), base);

    let added_unrelated = format!(
        "{base_lock}\n[[package]]\nname = \"serde\"\nversion = \"1.0.230\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"dddd\"\n"
    );
    assert_eq!(decoder_stack_id_from_lock(&added_unrelated), base);

    let added_decoder = format!(
        "{base_lock}\n[[package]]\nname = \"symphonia-codec-aac\"\nversion = \"0.6.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"eeee\"\n"
    );
    assert_ne!(decoder_stack_id_from_lock(&added_decoder), base);
}

#[test]
fn both_apps_real_lock_files_give_same_decoder_part_or_name_the_difference() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let desktop_text =
        fs::read_to_string(root.join("../desktop-app/Cargo.lock")).expect("read desktop lock");
    let android_text =
        fs::read_to_string(root.join("../android-app/rust/Cargo.lock")).expect("read android lock");
    let desktop = decoder_stack_id_from_lock(&desktop_text);
    let android = decoder_stack_id_from_lock(&android_text);
    if desktop != android {
        let desktop_packages = decoder_packages(&desktop_text);
        let android_packages = decoder_packages(&android_text);
        let mut differences: Vec<String> = Vec::new();
        for package in &desktop_packages {
            if !android_packages.contains(package) {
                differences.push(format!("desktop only: {package:?}"));
            }
        }
        for package in &android_packages {
            if !desktop_packages.contains(package) {
                differences.push(format!("android only: {package:?}"));
            }
        }
        panic!(
            "desktop and android decoder packages differ: {}",
            differences.join("; ")
        );
    }
    assert_eq!(desktop, android);
}
