//! Unit tests for desktop entry parsing and the private profile.

/// Brings the parsers into scope.
use super::*;

/// A quoted desktop Exec line splits into its words.
#[test]
fn desktop_exec_splits_words_and_quotes() {
    assert_eq!(
        split_desktop_argv("/usr/lib/fcitx5-wayland-launcher --reopen"),
        vec![
            "/usr/lib/fcitx5-wayland-launcher".to_string(),
            "--reopen".to_string(),
        ]
    );
    assert_eq!(
        split_desktop_argv("/usr/bin/env -u A \"two words\" x\\ y"),
        vec![
            "/usr/bin/env".to_string(),
            "-u".to_string(),
            "A".to_string(),
            "two words".to_string(),
            "x y".to_string(),
        ]
    );
}

/// A desktop file's Exec line is read with the launcher's `--reopen` argument kept.
#[test]
fn desktop_file_exec_line_is_read() {
    let root = crate::test_scratch::scratch_root()
        .join(format!("input-method-desktop-{}", std::process::id()));
    std::fs::create_dir_all(&root).expect("make scratch directory");
    let path = root.join("launcher.desktop");
    std::fs::write(
        &path,
        "[Desktop Entry]\nName=Fixture\nExec=/usr/lib/fcitx5-wayland-launcher --reopen\n",
    )
    .expect("write fixture desktop file");
    let argv = read_desktop_exec(&path).expect("read fixture desktop file");
    assert_eq!(
        argv,
        vec![
            "/usr/lib/fcitx5-wayland-launcher".to_string(),
            "--reopen".to_string(),
        ]
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// A Pinyin profile names keyboard-us and pinyin,
/// and a bare choice writes no file.
#[test]
fn profile_names_the_requested_chinese_method() {
    let runtime = crate::test_scratch::scratch_root()
        .join(format!("input-method-profile-{}", std::process::id()));
    std::fs::create_dir_all(&runtime).expect("make scratch runtime");
    let pinyin = create_environment(
        &runtime,
        InputMethodChoice {
            launch: InputMethodLaunch::Fcitx5,
            profile: InputMethodProfile::Pinyin,
        },
    )
    .expect("create Pinyin environment");
    let global = std::fs::read_to_string(pinyin.config.join("fcitx5/config"))
        .expect("read private global config");
    assert!(global.contains("ActiveByDefault=True"), "{global}");
    let text = std::fs::read_to_string(pinyin.config.join("fcitx5/profile"))
        .expect("read private profile");
    assert!(text.contains("DefaultIM=pinyin"), "{text}");
    assert!(text.contains("Name=keyboard-us"), "{text}");
    assert!(text.contains("Name=pinyin"), "{text}");
    let shuangpin = create_environment(
        &runtime,
        InputMethodChoice {
            launch: InputMethodLaunch::Launcher,
            profile: InputMethodProfile::Shuangpin,
        },
    )
    .expect("create Shuangpin environment");
    let shuangpin_text = std::fs::read_to_string(shuangpin.config.join("fcitx5/profile"))
        .expect("read Shuangpin profile");
    assert!(
        shuangpin_text.contains("DefaultIM=shuangpin"),
        "{shuangpin_text}"
    );
    let plain = create_environment(
        &runtime,
        InputMethodChoice {
            launch: InputMethodLaunch::Fcitx5,
            profile: InputMethodProfile::None,
        },
    )
    .expect("create plain environment");
    assert!(!plain.config.join("fcitx5/profile").exists());
    drop(pinyin);
    drop(shuangpin);
    drop(plain);
    let _ = std::fs::remove_dir_all(&runtime);
}
