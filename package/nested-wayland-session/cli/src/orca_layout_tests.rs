//! Unit tests for the temporary Orca home layout.

/// Imports the owned path type used for the short runtime directory.
use std::path::PathBuf;

/// Imports the layout under test and its settings path helper.
use super::OrcaLayout;
use crate::orca_settings::settings_path;

/// Creates a short runtime directory under `XDG_RUNTIME_DIR` for one test.
fn runtime(name: &str) -> PathBuf {
    let root = std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set");
    let directory =
        PathBuf::from(root).join(format!("nws-orca-layout-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("make the test runtime directory");
    return directory;
}

/// The layout writes the defaults and creates only under its own runtime directory.
#[test]
fn the_layout_creates_a_private_home_and_keyfile() {
    let directory = runtime("create");
    let layout = OrcaLayout::create(&directory, None).expect("create layout");
    assert!(layout.home_dir().starts_with(&directory));
    assert!(layout.log_dir().starts_with(&directory));
    assert!(layout.home_dir().is_dir());
    assert!(layout.log_dir().is_dir());
    let keyfile = settings_path(layout.config_home());
    assert!(keyfile.is_file());
    let text = std::fs::read_to_string(&keyfile).expect("read keyfile");
    assert!(text.contains("enabled=false"), "{text}");
    let home = layout.home_dir().to_path_buf();
    let log_dir = layout.log_dir().to_path_buf();
    drop(layout);
    assert!(!home.exists(), "the temporary home must be removed");
    assert!(log_dir.exists(), "the log directory must be kept");
    let _ = std::fs::remove_dir_all(&directory);
}
