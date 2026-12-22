//! Tests for `config.rs`.

use super::*;

fn sample() -> Watch {
    return Watch {
        id: "w1".into(),
        root: r"C:\Games".into(),
        label: Some("games".into()),
        directions: vec![Direction::Out],
        action: Action::Block,
        profiles: Profiles::ALL,
        enabled: true,
        recursive: true,
        max_depth: None,
        exclude: vec!["Trusted/**".into()],
        ext: vec![".exe".into()],
    };
}

#[test]
fn a_config_round_trips_through_json() {
    let cfg = WatchConfig {
        version: CONFIG_VERSION,
        watches: vec![sample()],
    };
    assert_eq!(
        WatchConfig::parse(&cfg.serialise().expect("test step succeeds"))
            .expect("test step succeeds"),
        cfg
    );
}

#[test]
fn the_default_config_is_empty_at_the_current_version() {
    let cfg = WatchConfig::default();
    assert_eq!(cfg.version, CONFIG_VERSION);
    assert!(cfg.watches.is_empty());
}

#[test]
fn a_future_schema_version_is_refused_rather_than_guessed_at() {
    // An older wfwc must not reinterpret — and then rewrite — a newer one's file.
    let err = WatchConfig::parse(r#"{"version":99,"watches":[]}"#).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("99"), "{msg}");
    assert!(msg.contains("hint"), "should suggest upgrading: {msg}");
}

#[test]
fn omitted_optional_fields_take_sane_defaults() {
    // Hand-editing this file is expected, so the minimal spelling must work.
    let json = r#"{
      "version": 1,
      "watches": [{
        "id": "w1",
        "root": "C:\\Games",
        "directions": ["out"],
        "action": "block",
        "profiles": 2147483647
      }]
    }"#;
    let cfg = WatchConfig::parse(json).expect("test step succeeds");
    let w = &cfg.watches[0];
    assert!(w.recursive, "recursion should default ON");
    assert_eq!(w.ext, vec![".exe".to_string()]);
    assert!(w.exclude.is_empty());
    assert_eq!(w.max_depth, None);
}

#[test]
fn the_serialised_form_is_pretty_printed() {
    // Unlike the rule description blob, this file is meant to be read.
    let cfg = WatchConfig {
        version: CONFIG_VERSION,
        watches: vec![sample()],
    };
    assert!(cfg.serialise().expect("test step succeeds").contains('\n'));
}

#[test]
fn a_watch_can_be_found_by_id_label_or_root() {
    let cfg = WatchConfig {
        version: CONFIG_VERSION,
        watches: vec![sample()],
    };
    for needle in ["w1", "games", r"C:\Games", r"c:\games", r"C:\Games\"] {
        assert!(cfg.find(needle).is_some(), "should have found {needle}");
    }
    assert!(cfg.find("nope").is_none());
}

#[test]
fn removing_a_watch_returns_it_and_shrinks_the_list() {
    let mut cfg = WatchConfig {
        version: CONFIG_VERSION,
        watches: vec![sample()],
    };
    assert_eq!(cfg.remove("games").expect("test step succeeds").id, "w1");
    assert!(cfg.watches.is_empty());
    assert!(cfg.remove("games").is_none());
}

#[test]
fn display_prefers_the_label_and_falls_back_to_the_root() {
    let mut w = sample();
    assert_eq!(w.display(), "games");
    w.label = None;
    assert_eq!(w.display(), r"C:\Games");
}

#[test]
fn dll_is_not_an_executable_extension_by_default() {
    // A DLL does not open sockets on its own behalf, so a rule naming one matches
    // nothing. Including it by default would add noise and nothing else.
    let w = sample();
    assert!(w.wants_ext(".exe"));
    assert!(!w.wants_ext(".dll"));
}
