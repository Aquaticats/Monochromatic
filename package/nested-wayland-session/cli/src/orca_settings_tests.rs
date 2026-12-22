//! Unit tests for the Orca GSettings keyfile writer.

/// Imports the owned path type used for temporary test directories.
use std::path::PathBuf;

/// Imports the keyfile writer and its default text.
use super::{
    DEFAULT_ORCA_SETTINGS,
    settings_path,
    write_session_settings,
};

/// Creates a fresh directory under the build scratch root for one test.
fn scratch(name: &str) -> PathBuf {
    let root = crate::test_scratch::scratch_root().join(format!(
        "orca-settings-{}-{name}",
        std::process::id(),
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("make the settings test directory");
    return root;
}

/// The defaults keep sound and braille off in their relocatable Orca paths.
#[test]
fn defaults_disable_sound_and_braille() {
    assert!(DEFAULT_ORCA_SETTINGS.contains("[org/gnome/orca/default/sound]"));
    assert!(DEFAULT_ORCA_SETTINGS.contains("[org/gnome/orca/default/braille]"));
    assert_eq!(DEFAULT_ORCA_SETTINGS.matches("enabled=false").count(), 2);
}

/// The defaults turn off automatic language switching so speech never asks for voices mid-hold.
#[test]
fn defaults_disable_automatic_language_switching() {
    assert!(DEFAULT_ORCA_SETTINGS.contains("[org/gnome/orca/default/speech]"));
    assert!(DEFAULT_ORCA_SETTINGS.contains("auto-language-switching=false"));
}

/// A user keyfile is appended after the defaults so its keys override them.
#[test]
fn a_user_settings_file_overrides_the_defaults() {
    let directory = scratch("override");
    let user_file = directory.join("user.keyfile");
    std::fs::write(
        &user_file,
        "# test override\n[org/gnome/orca/default/speech]\nverbosity-level=0\n\n[org/gnome/orca/default/sound]\nenabled=true\n",
    )
    .expect("write the user keyfile");
    let config_home = directory.join("config");
    let path = write_session_settings(&config_home, Some(&user_file)).expect("write settings");
    assert_eq!(path, settings_path(&config_home));
    let text = std::fs::read_to_string(&path).expect("read the session keyfile");
    let defaults_at = text.find("[org/gnome/orca/default/sound]").expect("default sound group");
    let override_at = text.rfind("[org/gnome/orca/default/sound]").expect("override sound group");
    assert!(override_at > defaults_at, "{text}");
    assert!(text.contains("verbosity-level=0"), "{text}");
    assert!(text.trim_end().ends_with("enabled=true"), "{text}");
    let _ = std::fs::remove_dir_all(&directory);
}

/// A malformed settings file fails with its path and line in the error.
#[test]
fn a_malformed_settings_file_names_path_and_line() {
    let directory = scratch("malformed");
    let user_file = directory.join("bad.keyfile");
    std::fs::write(&user_file, "[group]\nthis is not a keyfile line\n").expect("write bad file");
    let error = write_session_settings(&directory.join("config"), Some(&user_file))
        .expect_err("malformed settings must fail");
    let message = format!("{error:#}");
    assert!(message.contains(&user_file.display().to_string()), "{message}");
    assert!(message.contains("line 2"), "{message}");
    let _ = std::fs::remove_dir_all(&directory);
}

/// A missing settings file fails with the option's path named.
#[test]
fn a_missing_settings_file_is_reported() {
    let directory = scratch("missing");
    let missing = directory.join("does-not-exist.keyfile");
    let error = write_session_settings(&directory.join("config"), Some(&missing))
        .expect_err("missing settings must fail");
    let message = format!("{error:#}");
    assert!(message.contains("reading Orca settings file"), "{message}");
    assert!(message.contains(&missing.display().to_string()), "{message}");
    let _ = std::fs::remove_dir_all(&directory);
}
