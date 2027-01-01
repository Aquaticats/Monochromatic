//! What:
//! The owner's rule about a KWin that is started for a test,
//! with the two commands that changed the scale of the owner's desktop on 2026-12-31.
//! Why:
//! Both came wrapped in other programs,
//! which is where a rule is easily too narrow.

use monochromatic_empty_home as _;

mod common;

/// What:
/// The shells.
/// Why:
/// A line is always read as one of them.
use before_enter::reading_shell_text::shell_names::Shell;

/// The rule as it stands in the owner's folder.
const RULE: &str = include_str!("fixtures/owner-rules/kwin.jsonc");

fn is_held(line: &str) -> bool {
    return common::evaluate_inline(&[("kwin.jsonc", RULE)], line, Shell::Bash, None).hold;
}

/// The first two are the commands themselves,
/// without the folders in them.
#[test]
fn a_test_kwin_with_the_desktops_settings_is_held() {
    for line in [
        "systemd-run --user --scope -- /bin/bash -c \"cd -- /tmp && ls -ld target/tmp; XDG_RUNTIME_DIR=/run/user/1000 \
         kwin_wayland --virtual --no-lockscreen --no-global-shortcuts --socket probe-kw --width 1280 --height 800 & \
         sleep 2; kill %1 2>/dev/null; wait %1 2>/dev/null; true\"",
        "systemd-run --user --scope -- /usr/bin/bash -c \"grep -E NoNewPrivs /proc/self/status; timeout 3 kwin_wayland \
         --virtual --no-lockscreen --socket kwin-check-local --width 640 --height 480 --scale 1 > kwin.log 2>&1; \
         echo KWIN_EXIT=\\$?\"",
        "systemd-run --user --scope -- /usr/bin/env -i PATH=/usr/bin:/bin HOME=/home/me kwin_wayland --virtual",
        "kwin_wayland --virtual",
        "/usr/bin/kwin_wayland --socket=x",
        "eval 'kwin_wayland --virtual --socket x' < /dev/null",
    ] {
        assert!(is_held(line), "{line}");
    }
}

/// A test KWin with its own folder is how it should be,
/// and the others start none.
#[test]
fn other_lines_about_kwin_run() {
    for line in [
        "XDG_CONFIG_HOME=/tmp/a HOME=/tmp/b kwin_wayland --virtual --socket x",
        "env -i HOME=/tmp/b XDG_CONFIG_HOME=/tmp/a kwin_wayland --virtual --socket x",
        "bash -c 'XDG_CONFIG_HOME=/tmp/a timeout 3 kwin_wayland --virtual'",
        "kwin_wayland --version",
        "command -v kwin_wayland",
        "rg 'kwin_wayland --virtual' doc",
        "git commit --message 'never run kwin_wayland --virtual by hand'",
    ] {
        assert!(!is_held(line), "{line}");
    }
}
