//! Unit tests for the `--input-method` value grammar.

/// Brings the parser and choice types into scope.
use super::*;

/// Plain names choose the documented launch method and profile.
#[test]
fn plain_names_choose_both_parts() {
    assert_eq!(
        parse("fcitx").expect("fcitx parses"),
        InputMethodChoice {
            launch: InputMethodLaunch::Fcitx5,
            profile: InputMethodProfile::None,
        }
    );
    assert_eq!(
        parse("launcher").expect("launcher parses"),
        InputMethodChoice {
            launch: InputMethodLaunch::Launcher,
            profile: InputMethodProfile::None,
        }
    );
    assert_eq!(
        parse("pinyin").expect("pinyin parses"),
        InputMethodChoice {
            launch: InputMethodLaunch::Fcitx5,
            profile: InputMethodProfile::Pinyin,
        }
    );
    assert_eq!(
        parse("launcher-pinyin").expect("launcher-pinyin parses"),
        InputMethodChoice {
            launch: InputMethodLaunch::Launcher,
            profile: InputMethodProfile::Pinyin,
        }
    );
}

/// Desktop entry names and joined forms work.
#[test]
fn desktop_entry_names_work() {
    for value in ["org.fcitx.Fcitx5.desktop", "fcitx5", "fcitx"] {
        assert_eq!(
            parse(value).expect(value).launch,
            InputMethodLaunch::Fcitx5,
            "{value}"
        );
    }
    for value in [
        "fcitx5-wayland-launcher.desktop",
        "fcitx5-wayland-launcher --reopen",
    ] {
        assert_eq!(
            parse(value.split_whitespace().next().unwrap_or("launcher"))
                .expect(value)
                .launch,
            InputMethodLaunch::Launcher,
            "{value}"
        );
    }
    assert_eq!(
        parse("fcitx5:pinyin")
            .expect("fcitx5:pinyin parses")
            .profile,
        InputMethodProfile::Pinyin
    );
    assert_eq!(
        parse("fcitx-shuangpin")
            .expect("fcitx-shuangpin parses")
            .profile,
        InputMethodProfile::Shuangpin
    );
}

/// Unknown words fail with the ready answers named.
#[test]
fn unknown_words_name_the_choices() {
    for value in ["", "ibus", "fcitx-mumble"] {
        let message = parse(value).expect_err(value);
        assert!(message.contains("fcitx"), "{value}: {message}");
        assert!(message.contains("pinyin"), "{value}: {message}");
        assert!(message.contains("launcher"), "{value}: {message}");
    }
}
