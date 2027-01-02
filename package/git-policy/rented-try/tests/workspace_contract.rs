//! Verify the test harness can never be selected for publication as a second Git executable.
//! The Cargo workspace must stay independent of every ancestor manifest.

use monochromatic_empty_home as _;

#[test]
fn the_verification_workspace_is_private_and_independent() {
    let package: toml::Value =
        toml::from_str(include_str!("../Cargo.toml")).expect("the sidecar manifest is TOML");
    assert_eq!(package["package"]["publish"].as_bool(), Some(false));
    assert!(package["workspace"].is_table());
}
