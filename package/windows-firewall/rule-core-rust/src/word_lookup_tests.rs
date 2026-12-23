//! Controls for finding which program file or folder one typed word means,
//! using the owner's names measured on 2026-12-22.

/// What:
///     `super::*` is the `word_lookup` module under test:
///     `resolve_word` and its private candidate-ordering helpers.
/// Why:
///     The controls call the resolver directly with measured program names and paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as wordLookup from './word_lookup.ts';
/// ```
use super::*;
/// What:
///     `crate::WindowsPath` is the crate root's re-export of `windows_path::WindowsPath`,
///     one Windows path stored as text whose equality ignores letter case.
/// Why:
///     The tests build source paths,
///     existing paths and expected results with Windows paths
///     that the resolver compares without regard to letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../index.ts';
/// ```
use crate::WindowsPath;

/// Builds one expected program match without a signer for result comparisons.
fn matched(
    path: &str,
    product_name: Option<&str>,
    source: ProgramSource,
    refused_count: u32,
    runs_many_services: bool,
) -> ProgramMatch {
    return signed_matched(
        path,
        product_name,
        None,
        source,
        refused_count,
        runs_many_services,
    );
}

/// Builds one expected program match with its signer for result comparisons.
fn signed_matched(
    path: &str,
    product_name: Option<&str>,
    signer: Option<&str>,
    source: ProgramSource,
    refused_count: u32,
    runs_many_services: bool,
) -> ProgramMatch {
    return ProgramMatch {
        path: WindowsPath::new(path),
        // `.map(|name: &str| return name.to_string())` copies each present product name into owned text.
        product_name: product_name.map(|name: &str| return name.to_string()),
        signer: signer.map(|company: &str| return company.to_string()),
        source,
        refused_count,
        runs_many_services,
    };
}

/// Builds one refused program entry without a signer.
fn refused(
    path: &str,
    product_name: Option<&str>,
    refused_count: u32,
) -> RefusedProgram {
    return signed_refused(path, product_name, refused_count, None);
}

/// Builds one refused program entry with its signer.
fn signed_refused(
    path: &str,
    product_name: Option<&str>,
    refused_count: u32,
    signer: Option<&str>,
) -> RefusedProgram {
    return RefusedProgram {
        path: WindowsPath::new(path),
        product_name: product_name.map(|name: &str| return name.to_string()),
        signer: signer.map(|company: &str| return company.to_string()),
        refused_count,
    };
}

/// Builds one plain program entry without a signer for a non-refused source.
fn program(
    path: &str,
    product_name: Option<&str>,
) -> ProgramFile {
    return signed_program(path, product_name, None);
}

/// Builds one plain program entry with its signer for a non-refused source.
fn signed_program(
    path: &str,
    product_name: Option<&str>,
    signer: Option<&str>,
) -> ProgramFile {
    return ProgramFile {
        path: WindowsPath::new(path),
        product_name: product_name.map(|name: &str| return name.to_string()),
        signer: signer.map(|company: &str| return company.to_string()),
    };
}

/// Builds one existing path entry without a signer.
fn existing(
    path: &str,
    kind: ExistingKind,
) -> ExistingPath {
    return signed_existing(path, kind, None);
}

/// Builds one existing path entry with its signer.
fn signed_existing(
    path: &str,
    kind: ExistingKind,
    signer: Option<&str>,
) -> ExistingPath {
    return ExistingPath {
        path: WindowsPath::new(path),
        kind,
        signer: signer.map(|company: &str| return company.to_string()),
    };
}

/// Builds the one-program result.
fn program_answer(program: ProgramMatch) -> ResolvedWord {
    return ResolvedWord::Program {
        program,
    };
}

/// Builds the folder result.
fn folder_answer(path: WindowsPath) -> ResolvedWord {
    return ResolvedWord::Folder {
        path,
    };
}

/// Builds the several-choices result.
fn choices(choices: Vec<ProgramMatch>) -> ResolvedWord {
    return ResolvedWord::Choices {
        choices,
    };
}

/// Builds the suggestions result.
fn suggestions(suggestions: Vec<ProgramMatch>) -> ResolvedWord {
    return ResolvedWord::Suggestions {
        suggestions,
    };
}

/// Builds the not-a-program result.
fn not_program(path: WindowsPath) -> ResolvedWord {
    return ResolvedWord::NotProgram {
        path,
    };
}

/// Builds the missing-path result.
fn missing_path(path: WindowsPath) -> ResolvedWord {
    return ResolvedWord::MissingPath {
        path,
    };
}

/// Cargo exists under nightly and stable:
/// the refused nightly file comes first with its 655 refusals,
/// and the stable file found running comes second with none.
#[test]
fn cargo_offers_nightly_refused_and_stable_running_best_first() {
    let nightly: &str =
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let stable: &str =
        r"C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe";
    let input: LookupInput = LookupInput {
        refused: vec![refused(nightly, None, 655)],
        running: vec![program(stable, None)],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = choices(vec![
        matched(nightly, None, ProgramSource::Refused, 655, false),
        matched(stable, None, ProgramSource::Running, 0, false),
    ]);
    assert_eq!(resolve_word(&input, "cargo"), expected);
    assert_eq!(resolve_word(&input, "CARGO.EXE"), expected);
}

/// Acrobat is found in App Paths alone,
/// so its one match is the answer.
#[test]
fn acrobat_from_app_paths_is_one_answer() {
    let acrobat: &str = r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe";
    let input: LookupInput = LookupInput {
        app_paths: vec![program(acrobat, Some("Adobe Acrobat DC"))],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = program_answer(matched(
        acrobat,
        Some("Adobe Acrobat DC"),
        ProgramSource::AppPath,
        0,
        false,
    ));
    assert_eq!(resolve_word(&input, "ACROBAT"), expected);
}

/// ShareX matches by product name when the file name is something else.
#[test]
fn sharex_matches_product_name_where_file_name_differs() {
    let input: LookupInput = LookupInput {
        running: vec![program(r"C:\Apps\sx.exe", Some("ShareX"))],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = program_answer(matched(
        r"C:\Apps\sx.exe",
        Some("ShareX"),
        ProgramSource::Running,
        0,
        false,
    ));
    assert_eq!(resolve_word(&input, "sharex"), expected);
}

/// The owner's refused ShareX file matches by its file name and product name.
#[test]
fn sharex_real_refused_entry_matches_by_name_and_product() {
    let sharex: &str = r"C:\Program Files\ShareX\ShareX.exe";
    let input: LookupInput = LookupInput {
        refused: vec![refused(sharex, Some("ShareX"), 12)],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = program_answer(matched(
        sharex,
        Some("ShareX"),
        ProgramSource::Refused,
        12,
        false,
    ));
    assert_eq!(resolve_word(&input, "ShareX"), expected);
}

/// Three Junie versions by the same company become one match with the newest path,
/// keeping the best source and adding up refusals.
#[test]
fn three_junie_versions_by_same_company_are_one_match_with_newest_path() {
    let old_version: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4231.2\junie\junie.exe";
    let middle_version: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4327.10\junie\junie.exe";
    let new_version: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\5001.1\junie\junie.exe";
    let input: LookupInput = LookupInput {
        refused: vec![
            signed_refused(old_version, Some("Junie"), 7, Some("JetBrains")),
            signed_refused(new_version, None, 3, Some("JetBrains")),
        ],
        running: vec![signed_program(middle_version, None, Some("JetBrains"))],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = program_answer(signed_matched(
        new_version,
        Some("Junie"),
        Some("JetBrains"),
        ProgramSource::Refused,
        10,
        false,
    ));
    assert_eq!(resolve_word(&input, "junie"), expected);
}

/// Versions joined into one match compare dot groups as numbers,
/// so 5.10 is newer than 5.9.
#[test]
fn version_5_10_is_newer_than_5_9_in_lookup() {
    let older: &str = r"C:\Users\user\AppData\Local\Programs\Junie\versions\5.9\junie\junie.exe";
    let newer: &str = r"C:\Users\user\AppData\Local\Programs\Junie\versions\5.10\junie\junie.exe";
    let input: LookupInput = LookupInput {
        refused: vec![
            signed_refused(older, None, 1, Some("JetBrains")),
            signed_refused(newer, None, 1, Some("JetBrains")),
        ],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = program_answer(signed_matched(
        newer,
        None,
        Some("JetBrains"),
        ProgramSource::Refused,
        2,
        false,
    ));
    assert_eq!(resolve_word(&input, "junie"), expected);
}

/// Versions 4327.10 and 4231.2 are one match whose path is 4327.10.
#[test]
fn version_4327_10_is_newer_than_4231_2_in_lookup() {
    let older: &str = r"C:\Users\user\AppData\Local\Programs\Junie\versions\4231.2\junie\junie.exe";
    let newer: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4327.10\junie\junie.exe";
    let input: LookupInput = LookupInput {
        refused: vec![signed_refused(older, None, 2, Some("JetBrains"))],
        running: vec![signed_program(newer, None, Some("JetBrains"))],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = program_answer(signed_matched(
        newer,
        None,
        Some("JetBrains"),
        ProgramSource::Refused,
        2,
        false,
    ));
    assert_eq!(resolve_word(&input, "junie"), expected);
}

/// Unsigned versions of one program stay separate choices.
#[test]
fn unsigned_versions_stay_separate_choices() {
    let old_version: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4231.2\junie\junie.exe";
    let new_version: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4327.10\junie\junie.exe";
    let input: LookupInput = LookupInput {
        refused: vec![refused(old_version, None, 1), refused(new_version, None, 2)],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = choices(vec![
        matched(new_version, None, ProgramSource::Refused, 2, false),
        matched(old_version, None, ProgramSource::Refused, 1, false),
    ]);
    assert_eq!(resolve_word(&input, "junie"), expected);
}

/// Versions signed by different companies stay separate choices.
#[test]
fn different_company_versions_stay_separate_choices() {
    let old_version: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4231.2\junie\junie.exe";
    let new_version: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4327.10\junie\junie.exe";
    let input: LookupInput = LookupInput {
        refused: vec![
            signed_refused(old_version, None, 4, Some("Contoso")),
            signed_refused(new_version, None, 1, Some("JetBrains")),
        ],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = choices(vec![
        signed_matched(
            old_version,
            None,
            Some("Contoso"),
            ProgramSource::Refused,
            4,
            false,
        ),
        signed_matched(
            new_version,
            None,
            Some("JetBrains"),
            ProgramSource::Refused,
            1,
            false,
        ),
    ]);
    assert_eq!(resolve_word(&input, "junie"), expected);
}

/// Cargo under nightly and stable stays two choices even with the same signer,
/// because neither folder name is a version folder.
#[test]
fn same_signer_cargo_under_nightly_and_stable_stays_two_choices() {
    let nightly: &str =
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let stable: &str =
        r"C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe";
    let input: LookupInput = LookupInput {
        refused: vec![signed_refused(nightly, None, 655, Some("Rust Foundation"))],
        running: vec![signed_program(stable, None, Some("Rust Foundation"))],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = choices(vec![
        signed_matched(
            nightly,
            None,
            Some("Rust Foundation"),
            ProgramSource::Refused,
            655,
            false,
        ),
        signed_matched(
            stable,
            None,
            Some("Rust Foundation"),
            ProgramSource::Running,
            0,
            false,
        ),
    ]);
    assert_eq!(resolve_word(&input, "cargo"), expected);
}

/// A typed path keeps the signer the caller gave for its existing file.
#[test]
fn typed_path_result_carries_signer_from_existing_path() {
    let signed: &str = r"C:\Apps\signed.exe";
    let input: LookupInput = LookupInput {
        existing_paths: vec![signed_existing(signed, ExistingKind::File, Some("Contoso"))],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = program_answer(signed_matched(
        signed,
        None,
        Some("Contoso"),
        ProgramSource::GivenPath,
        0,
        false,
    ));
    assert_eq!(resolve_word(&input, signed), expected);
}

/// A file in several sources fills a missing signer from a later source.
#[test]
fn same_file_from_several_sources_fills_signer() {
    let sharex: &str = r"C:\Program Files\ShareX\ShareX.exe";
    let input: LookupInput = LookupInput {
        refused: vec![refused(sharex, None, 12)],
        running: vec![signed_program(sharex, Some("ShareX"), Some("Contoso"))],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = program_answer(signed_matched(
        sharex,
        Some("ShareX"),
        Some("Contoso"),
        ProgramSource::Refused,
        12,
        false,
    ));
    assert_eq!(resolve_word(&input, "sharex"), expected);
}

/// Vantage is only part of a name,
/// so the matches are offered as suggestions,
/// most refused first and then by source and path.
#[test]
fn vantage_word_offers_matches_that_contain_it_as_choices() {
    let lenovo: &str =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe";
    let old_vantage: &str = r"C:\Apps\OldVantage.exe";
    let input: LookupInput = LookupInput {
        refused: vec![refused(lenovo, None, 48), refused(old_vantage, None, 3)],
        running: vec![
            program(r"C:\Apps\z.exe", Some("Lenovo Vantage")),
            program(r"C:\Apps\a.exe", Some("Vantage Viewer")),
        ],
        ..LookupInput::default()
    };
    let expected: ResolvedWord = suggestions(vec![
        matched(lenovo, None, ProgramSource::Refused, 48, false),
        matched(old_vantage, None, ProgramSource::Refused, 3, false),
        matched(
            r"C:\Apps\a.exe",
            Some("Vantage Viewer"),
            ProgramSource::Running,
            0,
            false,
        ),
        matched(
            r"C:\Apps\z.exe",
            Some("Lenovo Vantage"),
            ProgramSource::Running,
            0,
            false,
        ),
    ]);
    assert_eq!(resolve_word(&input, "VANTAGE"), expected);
}

/// Blender matches no program,
/// even with a source entry that has no file name.
#[test]
fn blender_nowhere_gives_no_match() {
    let input: LookupInput = LookupInput {
        refused: vec![refused(r"C:\Windows\System32\svchost.exe", None, 91)],
        running: vec![program(r"C:\", None)],
        app_paths: vec![program(
            r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe",
            Some("Adobe Acrobat DC"),
        )],
        ..LookupInput::default()
    };
    assert_eq!(resolve_word(&input, "blender"), ResolvedWord::NoMatch);
    assert_eq!(resolve_word(&input, "q"), ResolvedWord::NoMatch);
}

/// Finding svchost by name or by path says it runs many Windows services.
#[test]
fn svchost_reports_many_services_by_name_and_by_path() {
    let svchost: &str = r"C:\Windows\System32\svchost.exe";
    let input: LookupInput = LookupInput {
        refused: vec![refused(svchost, None, 91)],
        ..LookupInput::default()
    };
    assert_eq!(
        resolve_word(&input, "SVCHOST"),
        program_answer(matched(svchost, None, ProgramSource::Refused, 91, true))
    );
    let path_input: LookupInput = LookupInput {
        existing_paths: vec![existing(svchost, ExistingKind::File)],
        ..LookupInput::default()
    };
    assert_eq!(
        resolve_word(&path_input, svchost),
        program_answer(matched(svchost, None, ProgramSource::GivenPath, 0, true))
    );
}

/// A number means the line last shown to the person,
/// even when the refusal list has changed since.
#[test]
fn number_picks_last_shown_line_even_after_sources_changed() {
    let cargo: &str =
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let svchost: &str = r"C:\Windows\System32\svchost.exe";
    let input: LookupInput = LookupInput {
        last_shown: vec![refused(cargo, None, 655), refused(svchost, None, 91)],
        refused: vec![refused(r"C:\Apps\new.exe", None, 1)],
        ..LookupInput::default()
    };
    assert_eq!(
        resolve_word(&input, "2"),
        program_answer(matched(svchost, None, ProgramSource::Refused, 91, true))
    );
    assert_eq!(
        resolve_word(&input, "1"),
        program_answer(matched(cargo, None, ProgramSource::Refused, 655, false))
    );
}

/// A number outside the list,
/// an overflowing number and an empty word each get their own result.
#[test]
fn number_not_in_list_and_empty_word_are_their_own_results() {
    let input: LookupInput = LookupInput {
        last_shown: vec![
            refused(r"C:\Apps\a.exe", None, 1),
            refused(r"C:\Apps\b.exe", None, 2),
        ],
        ..LookupInput::default()
    };
    let not_in_list: ResolvedWord = ResolvedWord::NumberNotInList {
        list_length: 2,
    };
    assert_eq!(resolve_word(&input, "0"), not_in_list);
    assert_eq!(resolve_word(&input, "3"), not_in_list);
    assert_eq!(
        resolve_word(&input, "99999999999999999999999999999999"),
        not_in_list
    );
    assert_eq!(resolve_word(&input, ""), ResolvedWord::EmptyWord);
    assert_eq!(resolve_word(&input, "   "), ResolvedWord::EmptyWord);
    assert_eq!(resolve_word(&input, "\"\""), ResolvedWord::EmptyWord);
}

/// A quoted path with spaces means exactly its file or folder.
#[test]
fn quoted_and_unquoted_paths_mean_exactly_that_file_or_folder() {
    let sharex: &str = r"C:\Program Files\ShareX\ShareX.exe";
    let adobe_folder: &str = r"C:\Program Files\Adobe";
    let input: LookupInput = LookupInput {
        existing_paths: vec![
            existing(sharex, ExistingKind::File),
            existing(adobe_folder, ExistingKind::Folder),
        ],
        ..LookupInput::default()
    };
    let quoted_sharex: ResolvedWord =
        program_answer(matched(sharex, None, ProgramSource::GivenPath, 0, false));
    assert_eq!(
        resolve_word(&input, r#""C:\Program Files\ShareX\ShareX.exe""#),
        quoted_sharex
    );
    assert_eq!(
        resolve_word(&input, r"C:/Program Files/ShareX/ShareX.exe"),
        quoted_sharex
    );
    assert_eq!(
        resolve_word(&input, r#""C:\Program Files\Adobe""#),
        folder_answer(WindowsPath::new(adobe_folder))
    );
}

/// A typed path says whether it is missing or a file that is not a program.
#[test]
fn typed_path_reports_missing_and_non_program_files() {
    let notes: &str = r"C:\Games\notes.txt";
    let root: &str = r"C:\";
    let missing: &str = r"C:\Missing\app.exe";
    let input: LookupInput = LookupInput {
        existing_paths: vec![
            existing(notes, ExistingKind::File),
            existing(root, ExistingKind::File),
        ],
        ..LookupInput::default()
    };
    assert_eq!(
        resolve_word(&input, notes),
        not_program(WindowsPath::new(notes))
    );
    assert_eq!(
        resolve_word(&input, root),
        not_program(WindowsPath::new(root))
    );
    assert_eq!(
        resolve_word(&input, missing),
        missing_path(WindowsPath::new(missing))
    );
    assert_eq!(
        resolve_word(&input, "D:app.exe"),
        missing_path(WindowsPath::new("D:app.exe"))
    );
    assert_eq!(resolve_word(&input, "1:"), ResolvedWord::NoMatch);
    assert_eq!(resolve_word(&input, "ab"), ResolvedWord::NoMatch);
}

/// A typed program path keeps the product name and refusal count a source knows for it.
#[test]
fn typed_program_path_uses_known_source_details_when_present() {
    let sharex: &str = r"C:\Program Files\ShareX\ShareX.exe";
    let input: LookupInput = LookupInput {
        refused: vec![refused(sharex, Some("ShareX"), 12)],
        existing_paths: vec![existing(sharex, ExistingKind::File)],
        ..LookupInput::default()
    };
    assert_eq!(
        resolve_word(&input, sharex),
        program_answer(matched(
            sharex,
            Some("ShareX"),
            ProgramSource::Refused,
            12,
            false
        ))
    );
}

/// The same file in several sources is one match that keeps the best source,
/// adds up refusals and fills a missing product name.
#[test]
fn same_file_from_several_sources_is_one_match_with_best_source() {
    let sharex: &str = r"C:\Program Files\ShareX\ShareX.exe";
    let input: LookupInput = LookupInput {
        refused: vec![refused(sharex, None, 10), refused(sharex, None, 3)],
        running: vec![program(sharex, Some("ShareX"))],
        app_paths: vec![program(sharex, Some("ShareX"))],
        start_menu: vec![program(sharex, None)],
        ..LookupInput::default()
    };
    assert_eq!(
        resolve_word(&input, "sharex"),
        program_answer(matched(
            sharex,
            Some("ShareX"),
            ProgramSource::Refused,
            13,
            false
        ))
    );
}

/// A quote with no closing partner stays part of the word.
#[test]
fn unmatched_quote_is_kept_in_the_word() {
    let input: LookupInput = LookupInput {
        running: vec![program(
            r"C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe",
            None,
        )],
        ..LookupInput::default()
    };
    assert_eq!(resolve_word(&input, "\"cargo"), ResolvedWord::NoMatch);
}

/// Empty text and a path with no file name cover the helper's edge branches.
#[test]
fn private_helper_edges_cover_empty_text_and_shared_host_path() {
    assert!(!is_all_ascii_digits(""));
    assert!(!looks_like_windows_path(""));
    assert!(!is_shared_service_host(&WindowsPath::new(r"C:\")));
    assert!(!has_exe_extension(&WindowsPath::new(r"C:\")));
}

/// Candidate ordering breaks equal source,
/// count and path ties by product name.
#[test]
fn candidate_order_breaks_equal_ties_by_product_name() {
    let first: Candidate = Candidate {
        path: WindowsPath::new(r"C:\Apps\a.exe"),
        product_name: Some("Alpha".to_string()),
        signer: None,
        source: ProgramSource::Running,
        refused_count: 0,
    };
    let second: Candidate = Candidate {
        path: WindowsPath::new(r"C:\Apps\a.exe"),
        product_name: Some("Beta".to_string()),
        signer: None,
        source: ProgramSource::Running,
        refused_count: 0,
    };
    assert_eq!(first.cmp(&second), std::cmp::Ordering::Less);
    assert_eq!(first.partial_cmp(&second), Some(std::cmp::Ordering::Less));
    assert_eq!(first.cmp(&first), std::cmp::Ordering::Equal);
    let unsigned_same_name: Candidate = Candidate {
        path: WindowsPath::new(r"C:\Apps\a.exe"),
        product_name: Some("Alpha".to_string()),
        signer: None,
        source: ProgramSource::Running,
        refused_count: 0,
    };
    let signed_same_name: Candidate = Candidate {
        path: WindowsPath::new(r"C:\Apps\a.exe"),
        product_name: Some("Alpha".to_string()),
        signer: Some("Contoso".to_string()),
        source: ProgramSource::Running,
        refused_count: 0,
    };
    assert_eq!(
        unsigned_same_name.cmp(&signed_same_name),
        std::cmp::Ordering::Less
    );
}

/// System,
/// Windows itself reported without a path,
/// is found by its name and by its number.
#[test]
fn system_is_found_by_name_and_by_number_and_never_as_ordinary_role() {
    let input: LookupInput = LookupInput {
        refused: vec![refused("System", None, 17)],
        last_shown: vec![refused("System", None, 17)],
        ..LookupInput::default()
    };
    let expected: ResolvedWord =
        program_answer(matched("System", None, ProgramSource::Refused, 17, false));
    assert_eq!(resolve_word(&input, "System"), expected);
    assert_eq!(resolve_word(&input, "system"), expected);
    assert_eq!(resolve_word(&input, "1"), expected);
    assert_eq!(resolve_word(&input, "system.exe"), ResolvedWord::NoMatch);
}

/// System runs all the time,
/// so it is found before anything of it was stopped,
/// and no list of programs with "system" in their name is shown instead.
#[test]
fn system_is_found_before_anything_of_it_was_stopped() {
    let input: LookupInput = LookupInput {
        refused: vec![refused(
            r"C:\Windows\System32\cmd.exe",
            Some("Microsoft Windows Operating System"),
            0,
        )],
        ..LookupInput::default()
    };
    let expected: ResolvedWord =
        program_answer(matched("System", None, ProgramSource::Running, 0, false));
    assert_eq!(resolve_word(&input, "System"), expected);
    assert_eq!(resolve_word(&input, "SYSTEM"), expected);
}

/// A real file called System in a folder is an ordinary program and not Windows itself.
#[test]
fn real_file_named_system_is_not_taken_for_windows_itself() {
    let input: LookupInput = LookupInput {
        refused: vec![refused(r"C:\Tools\System", Some("My System Tool"), 3)],
        ..LookupInput::default()
    };
    // The word alone means Windows itself, and never this file.
    assert_eq!(
        resolve_word(&input, "System"),
        program_answer(matched("System", None, ProgramSource::Running, 0, false))
    );
    let exe_input: LookupInput = LookupInput {
        refused: vec![refused(r"C:\Tools\system.exe", None, 4)],
        ..LookupInput::default()
    };
    assert_eq!(
        resolve_word(&exe_input, "system"),
        program_answer(matched(
            r"C:\Tools\system.exe",
            None,
            ProgramSource::Refused,
            4,
            false
        ))
    );
}
