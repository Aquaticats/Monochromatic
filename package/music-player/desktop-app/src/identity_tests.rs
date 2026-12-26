//! Tests that the identity constants stay in sync with the non-Rust files that must carry the same strings:
//!  the macOS `Info.plist` (the bundle id) and the Linux `.desktop` file (the WM class).
//!  Those files cannot share a Rust constant,
//!  so these compile-time checks are the only guard against drift.

// What:     `use super::*;`. Glob-import the parent `identity` module's items
//           (its constants) into this test module. `super` names the parent.
// Why:      The tests reference `MACOS_BUNDLE_IDENTIFIER` and `APP_ID`.
use super::*;
// What:     `use monochromatic_opened_files::DROP_TARGET_CLASS_ID;` brings the class id the Windows setup registers.
// Why:      The setup script and the COM drop target server must name one class.
use monochromatic_opened_files::DROP_TARGET_CLASS_ID;
use monochromatic_desktop_notification::WINDOWS_TOAST_ACTIVATOR_CLASS_ID;

// What:     `#[test] fn info_plist_carries_the_bundle_identifier()`. A unit test;
//           `#[test]` marks a zero-argument function the test runner executes.
// Why:      The macOS `CFBundleIdentifier` is authored in `macos/Info.plist`
//           (XML), so assert that file still contains the value identity.rs holds.
#[test]
fn info_plist_carries_the_bundle_identifier() {
    // What:     `let plist = include_str!("../macos/Info.plist");`. `include_str!`
    //           is a macro that reads the file AT COMPILE TIME and inlines its
    //           contents as a `&'static str` baked into the test binary. The path
    //           is relative to THIS source file (`src/identity_tests.rs`), so
    //           `../macos/...` reaches the package's `macos` directory.
    // Why:      Compare the committed plist text against the constant.
    let plist = include_str!("../macos/Info.plist");
    // What:     `assert!(plist.contains(MACOS_BUNDLE_IDENTIFIER), "...")`. Fail the
    //           test (printing the message) unless the plist contains the bundle
    //           id. `.contains` does a substring search.
    // Why:      Catch a plist/constant drift the moment it happens.
    assert!(
        plist.contains(MACOS_BUNDLE_IDENTIFIER),
        "macos/Info.plist must contain the bundle id {MACOS_BUNDLE_IDENTIFIER}"
    );
}

// What:     `#[test] fn desktop_file_wm_class_matches_app_id()`. A second unit test.
// Why:      KDE matches the window to the launcher entry by `StartupWMClass`, which
//           must equal `APP_ID`; the `.desktop` file is not Rust, so assert it here.
#[test]
fn desktop_file_wm_class_matches_app_id() {
    // What:     `let desktop = include_str!("../share/applications/monochromatic.music-player.desktop");`.
    //           Inline the `.desktop` file at compile time (path relative to this
    //           file). Its basename is `APP_ID` plus `.desktop`, but `include_str!`
    //           needs a string LITERAL, so the path is spelled out.
    // Why:      Read the file to check its `StartupWMClass` line.
    let desktop = include_str!("../share/applications/monochromatic.music-player.desktop");
    // What:     `let expected = format!("StartupWMClass={APP_ID}");`. Build the exact
    //           line the file must contain. `format!` allocates an owned `String`.
    // Why:      Assert the WM class EQUALS the app id, not merely that the id appears
    //           somewhere.
    let expected = format!("StartupWMClass={APP_ID}");
    // What:     `assert!(desktop.contains(&expected), "...")`. Fail unless the line
    //           is present. `&expected` lends the `String` as a `&str` to `.contains`.
    // Why:      Catch a `.desktop`/`APP_ID` drift.
    assert!(
        desktop.contains(&expected),
        "desktop file must contain {expected}"
    );
}

// What:     `#[test]` marks a function the test runner calls.
// Why:      Inside a Flatpak the desktop knows the player by the Flatpak's ID, elsewhere by `APP_ID`.
// In TS you'd write (pseudocode): test('the name follows FLATPAK_ID', () => { ... });
#[test]
fn the_name_given_to_the_desktop_follows_the_flatpak_id_where_there_is_one() {
    // What:     `assert_eq!` fails the test unless both sides are equal. `Some(...)` is a present value, `None` an absent one.
    // Why:      A set ID is used; a missing or empty one leaves the usual name.
    assert_eq!(app_id_given(Some("dev.monochromatic.musicplayer")), "dev.monochromatic.musicplayer");
    assert_eq!(app_id_given(None), APP_ID);
    assert_eq!(app_id_given(Some("")), APP_ID);
}

// What:     `fn windows_setup_define(script: &str, name: &str) -> Option<String>` reads a
//           `#define NAME "value"` line from a setup script.
//           `Option<String>` is an owned text or nothing, the sibling of a `Result` with an error.
// Why:      The Inno Setup script cannot import Rust constants, so this test compares its defines
//           with the values the program and installer share.
//
// In TS you'd write (pseudocode):
// ```ts
// function windowsSetupDefine(script: string, name: string): string | undefined {
//   const prefix = `#define ${name} "`;
//   const line = script.split("\n").find((candidate) => candidate.startsWith(prefix));
//   return line?.slice(prefix.length, line.indexOf('"', prefix.length));
// }
// ```
fn windows_setup_define(script: &str, name: &str) -> Option<String> {
    // What:     `format!("#define {name} \"")` builds the line prefix with an opening quote.
    // Why:      Only a define line with a quoted value carries the text the installer reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `#define ${name} "`;
    // ```
    let prefix = format!("#define {name} \"");
    // What:     `script.lines().find(|line| line.starts_with(&prefix))` finds the first matching
    //           line; `&prefix` borrows the owned text for the comparison.
    // Why:      The script gives each define once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = script.split("\n").find((candidate) => candidate.startsWith(prefix));
    // ```
    // What:     The trailing `?` leans on `Option`'s early return: when the find answered `None`,
    //           the function returns `None` at once; when it answered `Some(line)`, `line` is bound.
    // Why:      A script without that define must make the test see `None`, not panic.
    // Gotcha:   `?` here is on `Option`, not `Result`, and only works because the function returns
    //           `Option<String>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = script.split("\n").find((candidate) => candidate.startsWith(prefix));
    // if (found === undefined) return undefined;
    // const line = found;
    // ```
    let line = script
        .lines()
        .find(|line| return line.starts_with(&prefix))?;
    // What:     `line.strip_prefix(&prefix)` removes the prefix, then `.find('"')` finds the closing
    //           quote; both `?` return `None` if absent.
    // Why:      What lies between the quotes is the value the compiler sees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = line.slice(prefix.length);
    // const end = rest.indexOf('"');
    // return end === -1 ? undefined : rest.slice(0, end);
    // ```
    let rest = line.strip_prefix(&prefix)?;
    let end = rest.find('"')?;
    // What:     `return Some(rest[..end].to_owned())` wraps the value as a present `Option`;
    //           `rest[..end]` is a string slice by byte range, and `.to_owned()` copies that borrowed
    //           slice into an owned `String` that outlives `script`.
    // Why:      The caller compares the text, and an owned `String` is easy to compare with `as_deref`.
    // Gotcha:   `.to_owned()` on `&str` allocates; the sibling `.clone()` would copy a `&str` too, but
    //           `to_owned()` states the type change to owned text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rest.slice(0, end);
    // ```
    return Some(rest[..end].to_owned());
}

// What:     `#[test]` marks a function the test runner calls.
// Why:      The Windows setup script cannot import Rust constants, so this guard fails when the
//           name or mutex name in the script differs from the program's own values.
// In TS you'd write (pseudocode): test('the Windows setup script matches the player', () => { ... });
#[test]
fn windows_setup_script_matches_the_players_name_and_mutex() {
    // What:     `include_str!("../windows/music-player.iss")` inlines the setup script at compile time.
    // Why:      The test reads the committed script beside the player.
    let script = include_str!("../windows/music-player.iss");
    // What:     `assert_eq!(...)` compares the script's AppName define with `APP_NAME`.
    // Why:      A rename of the name in one place must make the test fail.
    assert_eq!(
        windows_setup_define(script, "AppName").as_deref(),
        Some(APP_NAME),
        "windows/music-player.iss AppName must equal APP_NAME"
    );
    // What:     `assert_eq!` compares the script's AppMutexName with `WINDOWS_SETUP_MUTEX`.
    // Why:      Setup and removal look for the exact name the running player holds.
    assert_eq!(
        windows_setup_define(script, "AppMutexName").as_deref(),
        Some(WINDOWS_SETUP_MUTEX),
        "windows/music-player.iss AppMutexName must equal WINDOWS_SETUP_MUTEX"
    );
    // What:     `script.contains(...)` checks that AppMutex uses the define and the open command is plain.
    // Why:      The setup must check the player's mutex, and opening a song must carry no extra flag.
    assert!(
        script.contains("AppMutex={#AppMutexName}"),
        "windows/music-player.iss must set AppMutex to the player's mutex name"
    );
    assert!(
        script.contains("\"\"{app}\\{#AppExeName}\"\" \"\"%1\"\"\""),
        "windows/music-player.iss must use the plain open command with \"%1\""
    );
    assert!(
        !script.contains("--start-playing"),
        "windows/music-player.iss must not pass --start-playing in the open command"
    );
}

// What:     `windows_setup_script_registers_the_drop_target_class` checks that the setup script's
//           three drop-target registry lines carry `DROP_TARGET_CLASS_ID` in Inno's escaped form.
// Why:      Inno Setup turns `{{` into `{`; a doubled closing bracket would put two `}` into the class id.
// In TS you'd write (pseudocode): test('the setup script registers the drop target class', () => { ... });
#[test]
fn windows_setup_script_registers_the_drop_target_class() {
    // What:     `script` is the committed setup script, inlined at compile time.
    // Why:      The script cannot import the Rust constant.
    let script = include_str!("../windows/music-player.iss");
    // What:     `escaped` is the class id with only its opening brace doubled.
    // Why:      Inno Setup reads `{{` as one literal `{` and leaves `}` alone.
    let escaped = format!("{{{DROP_TARGET_CLASS_ID}");
    // What:     The three lines name the class under CLSID and under the verb's DropTarget key.
    // Why:      Explorer looks up the verb's CLSID and COM starts the server from LocalServer32.
    assert!(
        script.contains(&format!("Subkey: \"Software\\Classes\\CLSID\\{escaped}\"; ValueType: string; ValueData: \"Music Player Drop Target\"")),
        "windows/music-player.iss must register the drop target CLSID key"
    );
    assert!(
        script.contains(&format!("Subkey: \"Software\\Classes\\CLSID\\{escaped}\\LocalServer32\"; ValueType: string; ValueData: \"\"\"{{app}}\\{{#AppExeName}}\"\" -Embedding\"")),
        "windows/music-player.iss must register LocalServer32 with -Embedding for the drop target"
    );
    assert!(
        script.contains(&format!("Subkey: \"Software\\Classes\\Monochromatic.MusicPlayer.Song\\shell\\open\\DropTarget\"; ValueType: string; ValueName: \"CLSID\"; ValueData: \"{escaped}\"")),
        "windows/music-player.iss must register the open verb's DropTarget CLSID"
    );
    assert!(
        script.contains("ValueName: \"MultiSelectModel\"; ValueData: \"Player\""),
        "windows/music-player.iss must set MultiSelectModel=Player on the open verb"
    );
    let toast = format!("{{{WINDOWS_TOAST_ACTIVATOR_CLASS_ID}");
    assert!(
        script.contains(&format!("Subkey: \"Software\\Classes\\CLSID\\{toast}\"; ValueType: string; ValueData: \"Music Player Toast Activator\"")),
        "windows/music-player.iss must register the toast activator CLSID key"
    );
    assert!(
        script.contains(&format!("Subkey: \"Software\\Classes\\CLSID\\{toast}\\LocalServer32\"; ValueType: string; ValueData: \"\"\"{{app}}\\{{#AppExeName}}\"\" -Embedding\"")),
        "windows/music-player.iss must register LocalServer32 with -Embedding for the toast activator"
    );
}
