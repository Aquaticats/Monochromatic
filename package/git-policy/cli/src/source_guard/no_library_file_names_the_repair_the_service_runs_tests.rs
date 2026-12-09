//! What:
//!  The guard on the uses a release file the plan places in `fix-packages-after-copying-a-folder` makes
//!  of a file the plan places in the program.
//! Why:
//!  The repair of a copied worktree is partly the add's own work and partly the commit service's,
//!  and the decision of 2026-12-07 splits the two:
//!  the parts that do the repair's own work stand in the library,
//!  and the parts that speak to the service stand in the program
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Round 5's rest:
//!  five questions of the round that wrote its briefs,
//!  decided,
//!  and the rows measured").
//!  A file of the library that names a file of the program cannot go:
//!  the program is not a crate the library may depend on.
//!  The split's method counts exactly this
//!  (the same page,
//!  section "The crate split":
//!  "for every file of a surviving library,
//!  every use of a file that goes into the program is printed with the item names,
//!  and the run reports how many there are.
//!  A surviving library must show none").
//! Scope:
//!  every release source of this crate,
//!  placed by the one order `layout-placement/README.md` writes:
//!  a row of the planning data,
//!  then the split rule,
//!  then the one target of its source folder,
//!  then a row of `layout-placement/decided/`.
//!  The placement reading is the one `source_guard::no_lifted_library_file_names_a_program_text_helper_tests` holds,
//!  so the guards cannot disagree about where a file goes,
//!  and a release file none of those places is outside this guard,
//!  which the check counts and prints.
//!  A program file is a file the reading places in `cli` or under a crate name the plan folds into the program.
//!  A finding is a code line that writes a program file's module name as one identifier of its own:
//!  the name after `crate::`, `super::` or `self::`,
//!  the name an import renames,
//!  and the name a line hands to a call are one identifier each,
//!  so one reading covers every spelling of a path and the name taken as a value.
//!  Missed, and named here so a reader knows what a green line covers:
//!  a program file reached through a re-export of an item whose own name is no file name,
//!  a name a glob import brings into scope,
//!  and a use a macro expands to.
//! Excuses:
//!  none.
//!  A file of the library that names the program is a use the lift cannot carry,
//!  so the guard has no list to grow and none to shrink.
//! Anchor:
//!  `the_files_this_round_moved_are_still_placed_in_the_library` fails when the reading stops placing those files
//!  in the library,
//!  `the_placements_read_the_program_files_this_round_kept` fails when the reading keeps no program file this round
//!  leaves there,
//!  and the check itself fails when its reading placed no release file in the library,
//!  so a reading that reached nothing cannot pass for a tree with no use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const program = new Set(releaseFiles().filter(isAProgramFile).map((f) => stemOf(f)));
//! const found = releaseFiles().filter((f) => libraryOf(f) === THE_LIBRARY)
//!   .flatMap((f) => codeLines(f).filter((line) => identifiersOf(line).some((name) => program.has(name))));
//! assert(found.length === 0, found.join('\n'));
//! ```

/// What:
///  `THE_LIBRARY` is the crate name the decision of 2026-12-07 gives the repair's own work.
/// Why:
///  The ban is about one library's files,
///  and the plan's own name for it is the only spelling this guard may read it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LIBRARY = 'fix-packages-after-copying-a-folder';
/// ```
pub(crate) const THE_LIBRARY: &str = "fix-packages-after-copying-a-folder";

/// What:
///  `THE_FOLDED_CRATE_NAMES` are the crate names the plan folds into the program.
///  A file the reading places under one of them is a program file,
///  because the plan gives it a folder of the program and no package of its own.
///  The siblings a reader might expect are the lifted names;
///  those are read from the plan's own list by the shared placement reading,
///  so a library the plan lifts tomorrow is lifted here with no edit.
/// Why:
///  `standard_error_descriptor` took the row `text-time-and-log-line-formats` on 2026-12-08,
///  and a file of this library that named it was the one use that merge added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FOLDED_CRATE_NAMES = ['safe-file-saving', 'linux-file-and-disk-calls', 'text-time-and-log-line-formats', 'talking-to-the-systemd-user-manager'];
/// ```
pub(crate) const THE_FOLDED_CRATE_NAMES: &[&str] = &[
    "safe-file-saving",
    "linux-file-and-disk-calls",
    "text-time-and-log-line-formats",
    "talking-to-the-systemd-user-manager",
];

/// What:
///  `THE_PROGRAM` is the crate name the plan gives the program itself.
///  Its sibling names are the folded ones above;
///  a lifted library's name is neither.
/// Why:
///  A file placed in the program's own folder may name every program file,
///  and a file placed in the library may name none of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAM = 'cli';
/// ```
pub(crate) const THE_PROGRAM: &str = "cli";

/// What:
///  `is_a_program_file` answers whether the reading placed one file in the program,
///  by the program's own crate name or by a folded one.
///  `Option<&str>` is the placement, and its sibling is the empty answer a file the data places nowhere has.
/// Why:
///  The two spellings of "the program" are one question,
///  and a guard that asked only about `cli` would read the four folded crates as somebody else's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAProgramFile = (placed) => placed === 'cli' || THE_FOLDED_CRATE_NAMES.includes(placed);
/// ```
pub(crate) fn is_a_program_file(placed: Option<&str>) -> bool {
    let Some(crate_name) = placed else {
        return false;
    };
    if crate_name == THE_PROGRAM {
        return true;
    }
    return THE_FOLDED_CRATE_NAMES
        .iter()
        .any(|folded| return *folded == crate_name);
}

/// What:
///  `the_stems_of_the_program_files` is the module name of every release file the reading places in the program,
///  which is a file's own name without `.rs`.
///  A `mod.rs` is left out:
///  its stem is a folder's name, which a library file writes for its own reasons.
///  The siblings a reader might expect are the files' whole paths;
///  a path is no identifier,
///  and every spelling of a path writes its last segment as one.
/// Why:
///  One set of names covers every spelling of a path at once,
///  and a lookup costs one compare per identifier of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stems = new Set(releaseFiles().filter((f) => isAProgramFile(place(f)) && !f.endsWith('/mod.rs')).map(stemOf));
/// ```
pub(crate) fn the_stems_of_the_program_files(
    sources: &[(String, String)],
    plan: &super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan,
) -> std::collections::BTreeSet<String> {
    let mut stems: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for (relative, _text) in sources {
        if !is_a_program_file(plan.place(relative.as_str()).as_deref()) {
            continue;
        }
        if relative.ends_with("/mod.rs") || relative == "mod.rs" {
            continue;
        }
        let Some(stem) = relative_stem(relative.as_str()) else {
            continue;
        };
        stems.insert(stem);
    }
    return stems;
}

/// What:
///  `relative_stem` is one source file's own module name:
///  its last path segment without `.rs`.
///  `Option<String>` says a name that ends in no `.rs` has none.
/// Why:
///  The stem is the name a `crate::` path, a `super::` path and a `use ... as` line each write,
///  so one reading of it covers the three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const relativeStem = (file) => file.endsWith('.rs') ? file.split('/').at(-1).slice(0, -3) : undefined;
/// ```
pub(crate) fn relative_stem(relative: &str) -> Option<String> {
    let name: &str = relative.rsplit_once('/').map_or(relative, |(_at, name)| name);
    let stem: &str = name.strip_suffix(".rs")?;
    return Some(stem.to_owned());
}

/// What:
///  `identifiers_of` is every run of letters, digits and underscores in one line of source,
///  which is what a module name is written as.
/// Why:
///  A finding is a name and not a substring:
///  `package_repair_prewarm_job_names` is one identifier and `package_repair_prewarm_job` is a prefix of it,
///  so the two files are told apart by where the run ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identifiersOf = (line) => line.match(/[A-Za-z0-9_]+/g) ?? [];
/// ```
pub(crate) fn identifiers_of(line: &str) -> Vec<&str> {
    let mut names: Vec<&str> = Vec::new();
    let mut start: Option<usize> = None;
    for (at, character) in line.char_indices() {
        let word: bool = character.is_alphanumeric() || character == '_';
        match (word, start) {
            (true, None) => start = Some(at),
            (false, Some(began)) => {
                names.push(&line[began..at]);
                start = None;
            }
            _ => {}
        }
    }
    if let Some(began) = start {
        names.push(&line[began..]);
    }
    return names;
}

/// What:
///  `findings_in` is each code line of one file that writes one of `program_stems` as an identifier of its own,
///  as `<file>:<line> names `<stem>``.
/// Why:
///  The line number a reader can open is the finding,
///  and a comment line that names a program file is a file's own words about it and never a use,
///  so comment lines are cut here as `source_scan_tests::code_lines` cuts them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const findingsIn = (file, text, stems) => codeLines(text).flatMap(([i, line]) => identifiersOf(line).filter((n) => stems.has(n)).map((n) => `${file}:${i + 1} names \`${n}\``));
/// ```
pub(crate) fn findings_in(
    relative: &str,
    text: &str,
    program_stems: &std::collections::BTreeSet<String>,
) -> Vec<String> {
    let mut found: Vec<String> = Vec::<String>::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        for name in identifiers_of(line) {
            if !program_stems.contains(name) {
                continue;
            }
            found.push(format!("{relative}:{} names `{name}`", index + 1));
        }
    }
    return found;
}

/// What:
///  `the_placed_release_sources` is this crate's release files with their text,
///  the placement of each,
///  and the placement reading itself.
/// Why:
///  The three checks below and the planted control read one tree,
///  and a reading that failed is reported by its own name rather than as a panic of the reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = () => { const sources = sourcesWithText(sourceRoot()); return { sources, plan: ThePlan.read(sources.map(([f]) => f)) }; };
/// ```
fn the_placed_release_sources() -> (
    Vec<(String, String)>,
    super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan,
) {
    let root: std::path::PathBuf = super::source_scan_tests::source_root();
    let sources: Vec<(String, String)> =
        super::no_lifted_library_file_names_a_program_text_helper_tests::sources_with_text(
            root.as_path(),
        )
        .expect("this crate's release sources");
    let files: Vec<String> = sources
        .iter()
        .map(|(relative, _text)| return relative.clone())
        .collect();
    let plan: super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan =
        super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan::read(
            files.as_slice(),
        )
        .expect("the placement data and the lifted list");
    return (sources, plan);
}

/// The files this round moves into the library or adds there,
/// which a green ban over a reading that places them elsewhere would not cover.
const MOVED_INTO_THE_LIBRARY: &[&str] = &[
    "repair/package_repair.rs",
    "repair/package_repair_cargo.rs",
    "repair/package_repair_cargo_one_workspace.rs",
    "repair/package_repair_command_words.rs",
    "repair/package_repair_toolchain_copy_removal.rs",
];

/// No code line of a release file the plan places in the library names a file the plan places in the program.
#[test]
fn no_release_file_the_library_is_placed_in_names_a_file_of_the_program() {
    let (sources, plan): (
        Vec<(String, String)>,
        super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan,
    ) = the_placed_release_sources();
    let program_stems: std::collections::BTreeSet<String> =
        the_stems_of_the_program_files(sources.as_slice(), &plan);
    let mut lines: Vec<String> = Vec::<String>::new();
    let mut placed: usize = 0;
    let mut unplaced: usize = 0;
    for (relative, text) in &sources {
        match plan.place(relative.as_str()).as_deref() {
            Some(THE_LIBRARY) => placed += 1,
            Some(_other) => continue,
            None => {
                unplaced += 1;
                continue;
            }
        }
        lines.extend(findings_in(relative.as_str(), text.as_str(), &program_stems));
    }
    // The one line this check prints, so a passing run says what it read and not only that it passed.
    println!(
        "the repair's library: {placed} release files placed, {unplaced} placed nowhere, {} code lines naming one of \
         the program's {} files",
        lines.len(),
        program_stems.len()
    );
    assert!(
        placed > 0,
        "the placement data placed no release file in {THE_LIBRARY}, so a reading of {} files says nothing about the \
         uses that keep it from standing alone",
        sources.len()
    );
    assert!(
        lines.is_empty(),
        "{} code line(s) of release files the plan places in {THE_LIBRARY} name a file the plan places in the program, \
         and the library takes what it needs from its caller as a value instead: {}",
        lines.len(),
        lines.join("; ")
    );
}

/// The files this round moves into the library are placed there by the reading,
/// so a row a later round rewrites fails here instead of passing the ban silently.
#[test]
fn the_files_this_round_moved_are_still_placed_in_the_library() {
    let (_sources, plan): (
        Vec<(String, String)>,
        super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan,
    ) = the_placed_release_sources();
    for relative in MOVED_INTO_THE_LIBRARY {
        let placed: Option<String> = plan.place(relative);
        assert_eq!(
            placed.as_deref(),
            Some(THE_LIBRARY),
            "the placement data puts {relative} in {placed:?}, so this guard no longer reads the files it was written \
             for"
        );
    }
}

/// The reading keeps the program files this round leaves in place,
/// so a reading that placed every file in the library cannot pass for a tree with no use.
#[test]
fn the_placements_read_the_program_files_this_round_kept() {
    let (sources, plan): (
        Vec<(String, String)>,
        super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan,
    ) = the_placed_release_sources();
    let program_stems: std::collections::BTreeSet<String> =
        the_stems_of_the_program_files(sources.as_slice(), &plan);
    assert!(
        program_stems.len() > 1000,
        "the reading kept {} program file names, so a file of the library that named one would pass",
        program_stems.len()
    );
    for kept in ["package_repair_prewarm_job", "work_item_names_a_writer_writes"] {
        assert!(
            program_stems.contains(kept),
            "the reading kept no name for {kept}, which this round leaves in the program"
        );
    }
}

/// A planted use is a finding only where the plan places the file in the library,
/// and a name that only begins with a program file's name is none.
#[test]
fn a_planted_use_is_a_finding_only_where_the_plan_places_the_file_in_the_library() {
    let planning: &str = r#"{"after_the_reformat":{"placements":{"a_placed_module":["fix-packages-after-copying-a-folder","repairing_installed_packages","a_placed_module"],"a_program_module":["cli","the_lock","a_program_module"],"a_folded_module":["text-time-and-log-line-formats","lines_printed_for_the_person","a_folded_module"]},"folder_placement":{}}}"#;
    let lifted: &str =
        r#"{"lifted, in the order of the lifts":["fix-packages-after-copying-a-folder"]}"#;
    let crate_folder: std::path::PathBuf = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let files: Vec<String> = vec![
        String::from("lock/a_placed_module.rs"),
        String::from("lock/a_program_module.rs"),
        String::from("lock/a_folded_module.rs"),
    ];
    let plan: super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan =
        super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan::of(
            planning,
            lifted,
            crate_folder.as_path(),
            files.as_slice(),
        )
        .expect("the planted documents");
    assert!(
        is_a_program_file(plan.place("lock/a_program_module.rs").as_deref()),
        "a file the plan places in `cli` is a file of the program"
    );
    assert!(
        is_a_program_file(plan.place("lock/a_folded_module.rs").as_deref()),
        "a file the plan places under a folded crate name is a file of the program"
    );
    assert!(
        !is_a_program_file(plan.place("lock/a_placed_module.rs").as_deref()),
        "a file the plan places in the library is no file of the program"
    );
    // One name of each kind the guard reads, and the two lines that only look like one.
    let planted: &str = "use crate::the_lock::a_program_module::Locked;\n\
                         use super::a_program_module as beside;\n\
                         // a comment naming `crate::the_lock::a_program_module` is no use\n\
                         let a_program_module_names = 1;\n";
    let mut program_stems: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    program_stems.insert(String::from("a_program_module"));
    let found: Vec<String> = findings_in("lock/a_placed_module.rs", planted, &program_stems);
    assert_eq!(
        found,
        vec![
            String::from("lock/a_placed_module.rs:1 names `a_program_module`"),
            String::from("lock/a_placed_module.rs:2 names `a_program_module`"),
        ],
        "the planted uses were read as {found:?}, and neither the comment line nor the longer name stands for one"
    );
}
