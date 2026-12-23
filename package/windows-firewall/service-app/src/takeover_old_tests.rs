//! Tests for reading the older watch list and rule description formats.

/// What:
///     `OLD_DEFAULT_EXTENSION` is the default `exe` extension,
///     `OldAction` and `OldDirection` are
///     the older action and direction values,
///     and `parse_old_watches`,
///     `parse_old_meta` and `parse_old_rule_id` read the older watch list and rule description formats.
/// Why:
///     The controls parse version 1 watch,
///     meta and rule-id text into these values
///     and check the defaults and masks they give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OLD_DEFAULT_EXTENSION, OldAction, OldDirection, parseOldMeta, parseOldRuleId,
///   parseOldWatches } from './takeover_old.ts';
/// ```
use crate::takeover_old::{
    OLD_DEFAULT_EXTENSION,
    OldAction,
    OldDirection,
    parse_old_meta,
    parse_old_rule_id,
    parse_old_watches,
};

#[test]
fn parses_version_one_with_defaults() {
    let text = r#"{"version":1,"watches":[{"id":"0123456789ab","root":"C:\\Apps","action":"block","directions":["out"]}]}"#;
    let config = parse_old_watches(text).expect("valid older watch list");
    assert_eq!(config.version, 1);
    assert_eq!(config.watches.len(), 1);
    let watch = &config.watches[0];
    assert_eq!(watch.id, "0123456789ab");
    assert_eq!(watch.root, r"C:\Apps");
    assert_eq!(watch.action, OldAction::Block);
    assert_eq!(watch.directions, vec![OldDirection::Out]);
    assert!(watch.enabled);
    assert!(watch.recursive);
    assert_eq!(watch.profiles, 0x7FFF_FFFF);
    assert_eq!(watch.ext, vec![OLD_DEFAULT_EXTENSION]);
    assert!(watch.max_depth.is_none());
    assert!(watch.exclude.is_empty());
}

#[test]
fn refuses_unknown_watch_version() {
    let error = parse_old_watches(r#"{"version":2,"watches":[]}"#).unwrap_err();
    assert!(error.contains("version 2"), "{error}");
}

#[test]
fn refuses_broken_watch_json() {
    let error = parse_old_watches("not json").unwrap_err();
    assert!(error.contains("not valid JSON"), "{error}");
}

#[test]
fn parses_watch_metadata() {
    let meta =
        parse_old_meta(r#"{"v":1,"k":"watch","w":"0123456789ab","t":7}"#).expect("watch metadata");
    assert_eq!(meta.w.as_deref(), Some("0123456789ab"));
    assert_eq!(meta.t, 7);
}

#[test]
fn parses_manual_metadata() {
    let meta = parse_old_meta(r#"{"v":1,"k":"manual","t":9}"#).expect("manual metadata");
    assert_eq!(meta.k, "manual");
}

#[test]
fn rejects_foreign_metadata() {
    assert!(parse_old_meta("prose").is_none());
    assert!(parse_old_meta(r#"{"v":2,"k":"manual"}"#).is_none());
    assert!(parse_old_meta(r#"{"v":1,"k":"watch"}"#).is_none());
    assert!(parse_old_meta(r#"{"v":1,"k":"other"}"#).is_none());
}

#[test]
fn reads_rule_ids_from_older_names() {
    assert_eq!(
        parse_old_rule_id("wfwc 0123456789ab app.exe").as_deref(),
        Some("0123456789ab")
    );
    assert!(parse_old_rule_id("wfwc 0123456789AB app.exe").is_none());
    assert!(parse_old_rule_id("wfwc short app.exe").is_none());
    assert!(parse_old_rule_id("other 0123456789ab app.exe").is_none());
    assert!(parse_old_rule_id("wfwc").is_none());
}
