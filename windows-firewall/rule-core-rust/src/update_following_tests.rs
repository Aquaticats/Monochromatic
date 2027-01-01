//! Controls for following a signed program to a new version folder.

/// What:
///     `super::*` is the `update_following` module under test:
///     `follows_update` and its private path-comparison helpers.
/// Why:
///     The controls call the update question and its version-path comparison directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as updateFollowing from './update_following.ts';
/// ```
use super::*;
/// What:
///     `crate::WindowsPath` is the crate root's re-export of `windows_path::WindowsPath`,
///     one Windows path stored as text whose equality ignores letter case.
/// Why:
///     The tests build old and new program paths as Windows text
///     and compare them without regard to letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../index.ts';
/// ```
use crate::WindowsPath;

/// The Junie path measured on the owner's PC keeps its rule when the version folder changes
/// and JetBrains still signs it.
#[test]
fn junie_update_is_followed() {
    let old_path: WindowsPath = WindowsPath::new(
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4231.2\junie\junie.exe",
    );
    let new_path: WindowsPath = WindowsPath::new(
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4327.10\junie\junie.exe",
    );
    // `Some(...)` is the present variant of `Option`; its sibling `None` says there is no signature.
    // Here both sides have the company name, so the update follows.
    let old_signer: Option<&str> = Some("JetBrains s.r.o.");
    let new_signer: Option<&str> = Some("JetBrains s.r.o.");
    assert!(follows_update(&old_path, old_signer, &new_path, new_signer));
}

/// The Lenovo path under `Program Files (x86)` keeps its rule across its version folder.
#[test]
fn lenovo_update_with_x86_program_files_is_followed() {
    let old_path: WindowsPath = WindowsPath::new(
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe",
    );
    let new_path: WindowsPath = WindowsPath::new(
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.79\LenovoVantageService.exe",
    );
    assert!(follows_update(
        &old_path,
        Some("Lenovo"),
        &new_path,
        Some("Lenovo"),
    ));
}

/// All three version folder forms match when their other parts stay equal,
/// and a folder that is not a version does not.
#[test]
fn version_folder_forms() {
    assert!(paths_match_across_update(
        &WindowsPath::new(r"C:\Apps\1.2.3\app.exe"),
        &WindowsPath::new(r"C:\Apps\2.0\app.exe"),
    ));
    assert!(paths_match_across_update(
        &WindowsPath::new(r"C:\Apps\app-1.2.3\app.exe"),
        &WindowsPath::new(r"C:\Apps\app-9.9\app.exe"),
    ));
    assert!(paths_match_across_update(
        &WindowsPath::new(
            r"C:\Program Files\WindowsApps\Microsoft.Calculator_11.2210.29011.0_x64__8wekyb3d8bbwe\Calculator.exe",
        ),
        &WindowsPath::new(
            r"C:\Program Files\WindowsApps\Microsoft.Calculator_11.2301.1.0_x64__8wekyb3d8bbwe\Calculator.exe",
        ),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\Apps\123\app.exe"),
        &WindowsPath::new(r"C:\Apps\456\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\Apps\app-123\app.exe"),
        &WindowsPath::new(r"C:\Apps\app-456\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\Apps\1.2\app.exe"),
        &WindowsPath::new(r"C:\Apps\app-2.0\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\Apps\1.2\app.exe"),
        &WindowsPath::new(r"C:\Apps\release\app.exe"),
    ));
}

/// A version name needs digits in every dot-separated group,
/// so `..`,
/// `.` and `1.` are not version folders.
#[test]
fn plain_version_rejects_empty_groups() {
    // `is_plain_version` is the private check every version form uses.
    assert!(is_plain_version("1.2"));
    assert!(is_plain_version("4231.2"));
    assert!(!is_plain_version("1"));
    assert!(!is_plain_version("123"));
    assert!(!is_plain_version("."));
    assert!(!is_plain_version(".."));
    assert!(!is_plain_version("1."));
    assert!(!is_plain_version(".1"));
    assert!(!is_plain_version("1..2"));
    assert!(!is_plain_version("1.a"));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\Apps\..\app.exe"),
        &WindowsPath::new(r"C:\Apps\1.2\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\Apps\1.\app.exe"),
        &WindowsPath::new(r"C:\Apps\2.\app.exe"),
    ));
}

/// A Store package folder is recognised only when it sits directly under `WindowsApps`.
#[test]
fn package_folder_only_counts_directly_under_windows_apps() {
    assert!(paths_match_across_update(
        &WindowsPath::new(r"C:\Program Files\WindowsApps\Contoso.App_1.0.0.0_x64__abc\app.exe"),
        &WindowsPath::new(r"C:\Program Files\WindowsApps\Contoso.App_2.0.0.0_x64__abc\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\Games\Contoso.App_1.0.0.0_x64__abc\app.exe"),
        &WindowsPath::new(r"C:\Games\Contoso.App_2.0.0.0_x64__abc\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\WindowsApps\Sub\Contoso.App_1.0.0.0_x64__abc\app.exe"),
        &WindowsPath::new(r"C:\WindowsApps\Sub\Contoso.App_2.0.0.0_x64__abc\app.exe"),
    ));
}

/// A Store package folder matches only when its name,
/// architecture,
/// resource id and publisher id stay equal,
/// and its version field is a version.
#[test]
fn package_folder_keeps_every_field_but_its_version() {
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\WindowsApps\Contoso.App_1.0.0.0_x64__abc\app.exe"),
        &WindowsPath::new(r"C:\WindowsApps\Contoso.App_2.0.0.0_x86__abc\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\WindowsApps\Contoso.App_1.0.0.0_x64__abc\app.exe"),
        &WindowsPath::new(r"C:\WindowsApps\Other.App_2.0.0.0_x64__abc\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\WindowsApps\Contoso.App_1.0.0.0_x64__abc\app.exe"),
        &WindowsPath::new(r"C:\WindowsApps\Contoso.App_2.0.0.0_x64__xyz\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\WindowsApps\Contoso.App_1.0.0.0_x64__\app.exe"),
        &WindowsPath::new(r"C:\WindowsApps\Contoso.App_2.0.0.0_x64__\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\WindowsApps\Contoso.App_1.0_x64\app.exe"),
        &WindowsPath::new(r"C:\WindowsApps\Contoso.App_2.0_x64\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\WindowsApps\_1.0.0.0_x64__abc\app.exe"),
        &WindowsPath::new(r"C:\WindowsApps\_2.0.0.0_x64__abc\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\WindowsApps\Contoso.App_version_x64__abc\app.exe"),
        &WindowsPath::new(r"C:\WindowsApps\Contoso.App_other_x64__abc\app.exe"),
    ));
}

/// The file name must stay equal,
/// and moving to another folder depth is not the same path.
#[test]
fn file_name_and_folder_count_must_match() {
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\Apps\1.2\app.exe"),
        &WindowsPath::new(r"C:\Apps\2.0\other.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\Apps\1.2\app.exe"),
        &WindowsPath::new(r"C:\Apps\2.0\bin\app.exe"),
    ));
    assert!(!paths_match_across_update(
        &WindowsPath::new(""),
        &WindowsPath::new(""),
    ));
}

/// A different spelling of case,
/// spaces or non-ASCII letters does not stop the match.
#[test]
fn spaces_and_non_ascii_compare_without_case() {
    assert!(paths_match_across_update(
        &WindowsPath::new(r"C:\Program Files (x86)\Café\1.2\app.exe"),
        &WindowsPath::new(r"c:\program files (x86)\café\2.0\APP.EXE"),
    ));
}

/// Similar folder names are compared whole,
/// so a version folder named like another does not bridge them.
#[test]
fn similar_folder_names_do_not_match() {
    assert!(!paths_match_across_update(
        &WindowsPath::new(r"C:\Games\app.exe"),
        &WindowsPath::new(r"C:\Games2\app.exe"),
    ));
}

/// An update is followed only when both sides have a non-empty signer naming the same company.
#[test]
fn no_signature_or_different_company_means_no_following() {
    let old_path: WindowsPath = WindowsPath::new(r"C:\Apps\1.2\app.exe");
    let new_path: WindowsPath = WindowsPath::new(r"C:\Apps\2.0\app.exe");
    assert!(!follows_update(&old_path, None, &new_path, Some("Contoso")));
    assert!(!follows_update(&old_path, Some("Contoso"), &new_path, None));
    assert!(!follows_update(&old_path, None, &new_path, None));
    assert!(!follows_update(
        &old_path,
        Some("   "),
        &new_path,
        Some("Contoso")
    ));
    assert!(!follows_update(
        &old_path,
        Some("Contoso"),
        &new_path,
        Some("Fabrikam")
    ));
    assert!(follows_update(
        &old_path,
        Some("  Contoso  "),
        &new_path,
        Some("contoso"),
    ));
}

/// An exact path without a signature still does not count as update following,
/// and the same signer does not follow a path that is not an update of the stored one.
#[test]
fn exact_path_without_signature_and_different_path_do_not_follow() {
    let path: WindowsPath = WindowsPath::new(r"C:\Apps\app.exe");
    assert!(!follows_update(&path, None, &path, None));
    let other: WindowsPath = WindowsPath::new(r"C:\Other\app.exe");
    assert!(!follows_update(
        &path,
        Some("Contoso"),
        &other,
        Some("Contoso")
    ));
}

/// Version paths compare their dot groups as numbers.
#[test]
fn version_paths_compare_dot_groups_as_numbers() {
    let old_junie: WindowsPath =
        WindowsPath::new(r"C:\Programs\Junie\versions\4231.2\junie\junie.exe");
    let new_junie: WindowsPath =
        WindowsPath::new(r"C:\Programs\Junie\versions\4327.10\junie\junie.exe");
    assert_eq!(
        compare_version_paths(&old_junie, &new_junie),
        std::cmp::Ordering::Less
    );
    let old_minor: WindowsPath = WindowsPath::new(r"C:\Programs\App\5.9\app.exe");
    let new_minor: WindowsPath = WindowsPath::new(r"C:\Programs\App\5.10\app.exe");
    assert_eq!(
        compare_version_paths(&old_minor, &new_minor),
        std::cmp::Ordering::Less
    );
    let later: WindowsPath = WindowsPath::new(r"C:\Programs\App\5.10\app.exe");
    let earlier: WindowsPath = WindowsPath::new(r"C:\Programs\App\5.9\app.exe");
    assert_eq!(
        compare_version_paths(&later, &earlier),
        std::cmp::Ordering::Greater
    );
}

/// `app-` versions and WindowsApps package folders compare their version fields as numbers too.
#[test]
fn version_paths_compare_app_prefix_and_package_folders() {
    let old_app: WindowsPath = WindowsPath::new(r"C:\Apps\app-5.9\app.exe");
    let new_app: WindowsPath = WindowsPath::new(r"C:\Apps\app-5.10\app.exe");
    assert_eq!(
        compare_version_paths(&old_app, &new_app),
        std::cmp::Ordering::Less
    );
    let old_package: WindowsPath =
        WindowsPath::new(r"C:\Program Files\WindowsApps\Contoso.App_1.9.0.0_x64__abc\app.exe");
    let new_package: WindowsPath =
        WindowsPath::new(r"C:\Program Files\WindowsApps\Contoso.App_1.10.0.0_x64__abc\app.exe");
    assert_eq!(
        compare_version_paths(&old_package, &new_package),
        std::cmp::Ordering::Less
    );
}

/// Missing trailing version groups count as zero,
/// and paths that differ outside version folders fall back to path text.
#[test]
fn version_paths_handle_missing_groups_and_fall_back_outside_versions() {
    let shorter: WindowsPath = WindowsPath::new(r"C:\Apps\1.2\app.exe");
    let longer: WindowsPath = WindowsPath::new(r"C:\Apps\1.2.0\app.exe");
    assert_eq!(
        compare_version_paths(&shorter, &longer),
        shorter.cmp(&longer)
    );
    assert_eq!(
        compare_version_paths(&longer, &shorter),
        longer.cmp(&shorter)
    );
    let release: WindowsPath = WindowsPath::new(r"C:\Apps\release\app.exe");
    let beta: WindowsPath = WindowsPath::new(r"C:\Apps\beta\app.exe");
    assert_eq!(compare_version_paths(&release, &beta), release.cmp(&beta));
    let app_release: WindowsPath = WindowsPath::new(r"C:\Apps\app-release\app.exe");
    let app_version: WindowsPath = WindowsPath::new(r"C:\Apps\app-2.0\app.exe");
    assert_eq!(
        compare_version_paths(&app_release, &app_version),
        app_release.cmp(&app_version)
    );
    let bad_package: WindowsPath =
        WindowsPath::new(r"C:\Program Files\WindowsApps\Bad_x64\app.exe");
    let other_package: WindowsPath =
        WindowsPath::new(r"C:\Program Files\WindowsApps\Other_x64\app.exe");
    assert_eq!(
        compare_version_paths(&bad_package, &other_package),
        bad_package.cmp(&other_package)
    );
    let bad_version_package: WindowsPath =
        WindowsPath::new(r"C:\Program Files\WindowsApps\Contoso.App_release_x64__abc\app.exe");
    let good_version_package: WindowsPath =
        WindowsPath::new(r"C:\Program Files\WindowsApps\Contoso.App_2.0.0.0_x64__abc\app.exe");
    assert_eq!(
        compare_version_paths(&bad_version_package, &good_version_package),
        bad_version_package.cmp(&good_version_package)
    );
    let different_length: WindowsPath = WindowsPath::new(r"C:\Apps\1.2\app.exe");
    let fewer_parts: WindowsPath = WindowsPath::new(r"C:\Apps\app.exe");
    assert_eq!(
        compare_version_paths(&different_length, &fewer_parts),
        different_length.cmp(&fewer_parts)
    );
    let empty: WindowsPath = WindowsPath::new("");
    assert_eq!(compare_version_paths(&empty, &empty), empty.cmp(&empty));
}
