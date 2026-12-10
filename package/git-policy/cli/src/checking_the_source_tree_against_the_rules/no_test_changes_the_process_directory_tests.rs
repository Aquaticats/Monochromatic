//! The ban on changing the directory of the process:
//! no source of this crate moves it,
//! so a control that needs the code under test to start somewhere passes that
//! directory as an input instead.
//! The current directory belongs to the whole process,
//! and `cargo test` runs a crate's tests as threads of one process,
//! so a control that moved it made every other control read its fixture,
//! or a fixture it had already deleted
//! (issue 6454).
//!
//! The same fact decides the second ban this file carries:
//! a release file the split places in a lifted library neither reads the process's directory
//! nor names a ceiling the program owns,
//! so both arrive on the repair's request as values its caller read.
//! The ban that begins after the controls of the first one says what it reads,
//! which files it covers,
//! and what keeps it from passing every tree.

use std::path::{
    Path,
    PathBuf,
};

use crate::checking_the_source_tree_against_the_rules::source_scan_banned_lines_tests::{
    HoldingLine,
    lines_holding_one_of,
};
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::{
    CrateRoot,
    SourceFile,
    classified_sources,
};
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    real_roots,
    source_root,
    write_tree,
};
use crate::checking_the_source_tree_against_the_rules::the_plan_the_placement_data_gives_each_file_tests::{
    ThePlan,
    sources_with_text,
};

/// The call whose presence is a finding.
/// A control that wants the code under test to start in a fixture passes the fixture's path
/// (`crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at`),
/// which changes nobody's directory.
const CHANGING_THE_PROCESS_DIRECTORY: &str = "set_current_dir(";

/// The files that name the call without making it,
/// with why.
/// This check's own text holds the call twice:
/// the text it searches for and the one its control plants in a fixture.
/// An entry here that matches nothing is reported,
/// so a file that moves or stops naming the call shrinks this list.
const NAMES_THE_CALL_WITHOUT_MAKING_IT: &[(&str, &str)] = &[(
    "checking_the_source_tree_against_the_rules/no_test_changes_the_process_directory_tests.rs",
    "this check names the call and plants it in a fixture, and never makes it",
)];

/// The lines of one file that make the call,
/// as line numbers.
/// A call split over two lines is found where it starts,
/// and a comment that names it is not a call.
fn lines_making_the_call(text: &str) -> Vec<usize> {
    let mut found: Vec<usize> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let mut searched: usize = 0;
        while let Some(place) = line[searched..].find(CHANGING_THE_PROCESS_DIRECTORY) {
            let column: usize = searched + place;
            let before: &str = &line[..column];
            let commented: bool = before.trim_start().starts_with("//");
            if !commented {
                found.push(index + 1);
            }
            searched = column + CHANGING_THE_PROCESS_DIRECTORY.len();
        }
    }
    return found;
}

/// The sources the scan reads:
/// every file the module tree reaches,
/// release files and test sidecars alike.
fn sources_in(
    root: &Path,
    roots: &[CrateRoot],
) -> Result<Vec<SourceFile>, String> {
    return classified_sources(root, roots);
}

/// Every `file:line` of the crate's sources that changes the directory of the process.
fn findings_in(
    root: &Path,
    roots: &[CrateRoot],
) -> Result<Vec<String>, String> {
    let mut found: Vec<String> = Vec::new();
    for file in sources_in(root, roots)? {
        if NAMES_THE_CALL_WITHOUT_MAKING_IT
            .iter()
            .any(|(named, _)| return *named == file.path)
        {
            continue;
        }
        let text: String = std::fs::read_to_string(root.join(file.path.as_str()))
            .map_err(|error| return format!("cannot read {}: {error}", file.path))?;
        for number in lines_making_the_call(text.as_str()) {
            found.push(format!("{}:{number}", file.path));
        }
    }
    return Ok(found);
}

/// The findings in this crate's own sources.
fn findings() -> Vec<String> {
    return findings_in(&source_root(), &real_roots()).expect("the crate's sources");
}

/// No source of this crate changes the directory of the process.
/// A control that wants the code under test to start in a fixture passes the fixture's path as an input.
#[test]
fn no_source_changes_the_process_directory() {
    let found: Vec<String> = findings();
    assert!(
        found.is_empty(),
        "the directory belongs to the whole process, and a crate's tests run as threads of it, so a control passes its \
         fixture as an input (`crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at`) and never moves the process:\n{}",
        found.join("\n")
    );
}

/// Every file the scan exempts is still a source of this crate,
/// so the list shrinks when a file moves rather than excusing nothing.
#[test]
fn every_exempt_file_is_a_source_of_this_crate() {
    let sources: Vec<SourceFile> =
        sources_in(&source_root(), &real_roots()).expect("the crate's sources");
    let stale: Vec<String> = NAMES_THE_CALL_WITHOUT_MAKING_IT
        .iter()
        .filter(|(named, _)| {
            return !sources.iter().any(|file| return file.path == *named);
        })
        .map(|(named, why)| return format!("{named}: {why}"))
        .collect();
    assert!(
        stale.is_empty(),
        "these entries name no source of this crate, so remove them:\n{}",
        stale.join("\n")
    );
}

/// The scan fires on the call it exists for,
/// so a check that stopped reading would fail here rather than passing every tree.
#[test]
fn the_scan_finds_a_planted_call() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-process-directory");
    write_tree(
        root.as_path(),
        &[
            ("lib.rs", "mod helper_tests;\n"),
            (
                "helper_tests.rs",
                "fn a_control() {\n    std::env::set_current_dir(root.as_path()).expect(\"the fixture\");\n}\n\
                 fn a_split_call() {\n    std::env\n        .set_current_dir(root.as_path())\n        .expect(\"the fixture\");\n}\n\
                 // A comment that names std::env::set_current_dir is not a call.\n",
            ),
        ],
    );
    let found: Vec<String> = findings_in(
        root.as_path(),
        &[
            crate::checking_the_source_tree_against_the_rules::source_scan_tests::release_root(
                "lib.rs",
            ),
        ],
    )
    .expect("the fixture sources");
    assert_eq!(
        found,
        vec![
            String::from("helper_tests.rs:2"),
            String::from("helper_tests.rs:6")
        ],
        "the planted calls were not found"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  The scheme the split lifts to repair the installed packages of a copied folder,
///  which is the one library this round hands the directory and the ceilings to as values.
/// Why:
///   The plan's stand-alone check refuses a library file that uses a program file,
///  so a release file of this library that names one is a state its lift meets,
///  and this round is where those two needs stop being read inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LIBRARY_THIS_ROUND_LIFTS = 'fix-packages-after-copying-a-folder';
/// ```
const THE_LIBRARY_THIS_ROUND_LIFTS: &str = "fix-packages-after-copying-a-folder";

/// What:
///  The two paths of the program a release file of that library may not name on a code line,
///  each written as a source line spells it.
/// Why:
///   The process's directory is read where the program builds a repair's request,
///  and each ceiling has one owner in the program,
///  so the library takes both as values its caller hands it and names neither path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAMS_OWN: readonly string[] = ['crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory', 'crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits'];
/// ```
const THE_PROGRAMS_OWN: &[&str] = &[
    "crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory",
    "crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits",
];

/// What:
///  `struct Findings` is what the ban found:
///  the code lines of the library's release files that name one of the program's paths,
///  and those of a release file the plan places in no crate at all.
/// Why:
///   A line in the library and a line in a file no row places are two different repairs,
///  so they are named apart and the ban fails on either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Findings = { inTheLibrary: string[]; placedNowhere: string[] };
/// ```
struct Findings {
    /// The code lines of the library's release files that name a path of the program.
    in_the_library: Vec<String>,
    /// The code lines of a release file the plan places in no crate,
    /// which says nothing of which crate may take it.
    placed_nowhere: Vec<String>,
}

impl Findings {
    /// What:
    ///  `fn count_lines(&self) -> usize` is how many code lines this ban names,
    ///  which is the number it prints and the number it refuses.
    /// Why:
    ///   One count is what a reader compares with zero,
    ///  and it is the same number the failure and the passing run print.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const countLines = (findings) => findings.inTheLibrary.length;
    /// ```
    fn count_lines(&self) -> usize {
        return self.in_the_library.len();
    }
}

/// What:
///  `fn findings_of(plan, sources) -> Findings` asks the plan which crate each release file goes to
///  and keeps the code lines that name one of the program's paths where they may not.
/// Why:
///   The whole ban is this one pass:
///  a file the plan places in the library may name neither path,
///  a file it places in the program may name both,
///  and a file it places nowhere is a finding of its own.
///  The placement is `ThePlan::place` of the guard that stands beside this one,
///  so both guards read one reader and one order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const findingsOf = (plan, sources) => {
///   const findings = { inTheLibrary: [], placedNowhere: [] };
///   for (const [relative, text] of sources) {
///     const lines = linesHoldingOneOf([[relative, text]], THE_PROGRAMS_OWN);
///     for (const line of lines) {
///       const finding = `${line.file}:${line.number} (${line.text}) ${line.line}`;
///       const library = plan.place(relative);
///       if (library === undefined) findings.placedNowhere.push(finding);
///       else if (library === THE_LIBRARY_THIS_ROUND_LIFTS) findings.inTheLibrary.push(finding);
///     }
///   }
///   return findings;
/// };
/// ```
fn findings_of(
    plan: &ThePlan,
    sources: &[(String, String)],
) -> Findings {
    let mut findings: Findings = Findings {
        in_the_library: Vec::new(),
        placed_nowhere: Vec::new(),
    };
    for (relative, text) in sources {
        // What: this one file's identity and text, which the shared scan reads as it reads a whole tree's.
        // Why:  the scan reports the line it found in the file it was given, so one file at a time keeps that line's
        //       owner.
        let one_file: Vec<(String, String)> = vec![(relative.clone(), text.clone())];
        let lines: Vec<HoldingLine> = lines_holding_one_of(one_file.as_slice(), THE_PROGRAMS_OWN);
        if lines.is_empty() {
            continue;
        }
        // What: the crate the plan places this file in, or nothing when no row and no rule places it.
        // Why:  a file placed nowhere is a finding of its own, and one placed in the program may name both paths.
        let placed: Option<String> = plan.place(relative.as_str());
        for line in &lines {
            // What: the `file:line (banned text) the line` sentence a reader opens the place from.
            // Why:  one finding is one place to read, and this is the form every ban of this module reports.
            let finding: String = format!(
                "{}:{} ({}) {}",
                line.file, line.number, line.text, line.line
            );
            match placed.as_deref() {
                Some(THE_LIBRARY_THIS_ROUND_LIFTS) => findings.in_the_library.push(finding),
                Some(_placed_in_the_program_or_another_library) => {}
                None => findings.placed_nowhere.push(finding),
            }
        }
    }
    return findings;
}

/// No release file the plan places in the library names the process's directory reader or the program's ceilings,
/// and no release file that names one of them is placed in no crate at all.
/// The count it reads is printed,
/// so a run says what it found and not only that it passed.
#[test]
fn no_repair_library_file_names_the_program_directory_reader_or_its_ceilings() {
    // The crate's own source root, which every release file is read below.
    let root: PathBuf = source_root();
    let sources: Vec<(String, String)> =
        sources_with_text(root.as_path()).expect("this crate's release sources");
    // The release files' paths alone, which the split rule needs to find a folder's modules.
    let files: Vec<String> = sources
        .iter()
        .map(|(relative, _text)| return relative.clone())
        .collect();
    let plan: ThePlan =
        ThePlan::read(files.as_slice()).expect("the placement data and the lifted list");
    assert!(
        plan.is_lifted(THE_LIBRARY_THIS_ROUND_LIFTS),
        "{THE_LIBRARY_THIS_ROUND_LIFTS} is no crate the lifted list names, so this ban judges no library's files and \
         proves nothing"
    );
    let findings: Findings = findings_of(&plan, sources.as_slice());
    println!(
        "the ban read {} code lines of the release files the plan places in {THE_LIBRARY_THIS_ROUND_LIFTS} that name one \
         of {:?}",
        findings.count_lines(),
        THE_PROGRAMS_OWN
    );
    assert!(
        findings.placed_nowhere.is_empty(),
        "these release files name a path of the program and no row of the plan places them, so nothing says which crate \
         may name it:\n{}",
        findings.placed_nowhere.join("\n")
    );
    assert_eq!(
        findings.count_lines(),
        0,
        "the plan places these files in {THE_LIBRARY_THIS_ROUND_LIFTS}, and a library file may name neither {:?}: the \
         process's directory is read where the program builds a repair's request, and each ceiling has one owner in the \
         program, so both arrive as values a caller hands the repair:\n{}",
        THE_PROGRAMS_OWN,
        findings.in_the_library.join("\n")
    );
}

/// The reading finds a planted use in a file the plan places in the library,
/// names a file the plan places nowhere,
/// and leaves a file the plan places in the program alone,
/// so a ban that stopped reading would fail here rather than passing every tree.
#[test]
fn the_reading_finds_a_planted_use_in_a_library_file() {
    let planning: &str = r#"{"after_the_reformat":{"placements":{"a_module_the_library_holds":["fix-packages-after-copying-a-folder","repairing_installed_packages","a_module_the_library_holds"],"a_module_the_program_holds":["cli","the_lock","a_module_the_program_holds"]},"folder_placement":{}}}"#;
    let lifted: &str =
        r#"{"lifted, in the order of the lifts":["fix-packages-after-copying-a-folder"]}"#;
    // The crate's own folder, which holds the decided rows this reading opens; the planted modules have no row there.
    let crate_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let files: Vec<String> = vec![
        String::from("somewhere/a_module_the_library_holds.rs"),
        String::from("somewhere/a_module_the_program_holds.rs"),
        String::from("somewhere/no_row_places_this_module.rs"),
        String::from("somewhere/a_comment_is_no_use.rs"),
    ];
    let plan: ThePlan = ThePlan::of(planning, lifted, crate_folder.as_path(), files.as_slice())
        .expect("the planted documents");
    let planted: &str = "use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REPAIR_TOOL_CEILING;\n";
    // What: the fourth file's own text, which is one comment line naming a path and no code at all.
    // Why:  the scan skips a line that starts with `//`, so a file of comments alone is a file of no finding.
    let a_comment_only: &str = "// a comment naming crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory is no use of it\n";
    let sources: Vec<(String, String)> = files
        .iter()
        .map(|relative| {
            // What: the planted text this file holds, which is the comment for the file the fixture names so.
            // Why:  one file per branch the reading has, so a finding's owner is only ever one of them.
            let text: &str = match relative.as_str() {
                "somewhere/a_comment_is_no_use.rs" => a_comment_only,
                _other_file => planted,
            };
            return (relative.clone(), String::from(text));
        })
        .collect();
    let findings: Findings = findings_of(&plan, sources.as_slice());
    assert_eq!(
        findings.count_lines(),
        1,
        "the planted use in a file the library holds was not found: {:?}",
        findings.in_the_library
    );
    assert!(
        findings.in_the_library[0].contains("a_module_the_library_holds.rs:1"),
        "the finding names another place than the planted use: {}",
        findings.in_the_library[0]
    );
    assert_eq!(
        findings.placed_nowhere.len(),
        1,
        "the planted use in a file no row places was not named apart: {:?}",
        findings.placed_nowhere
    );
    assert!(
        findings.placed_nowhere[0].contains("no_row_places_this_module.rs:1"),
        "the finding names another place than the planted use: {}",
        findings.placed_nowhere[0]
    );
}
