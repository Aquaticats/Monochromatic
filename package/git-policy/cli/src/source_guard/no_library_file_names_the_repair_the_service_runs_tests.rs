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
//!  A finding is a code line that writes a module path reaching such a file:
//!  `crate::a::b`,
//!  the program crate's own name,
//!  or `super::b` and `self::b` read from the writing file's own place,
//!  each resolved through the `mod` declarations the compiler follows,
//!  so a file declared under another name is reached by the name it is declared with and a bare name is no path at all.
//!  A `#[path = "..."]` declaration is a module declaration and not a use,
//!  so it is not read here.
//!  Missed,
//!  and named here so a reader knows what a green line covers:
//!  a path through a re-export or a `use ... as` rename,
//!  which is why these files name no such alias,
//!  a name a glob import brings into scope,
//!  and a use a macro expands to.
//! Excuses:
//!  one line,
//!  the `use self::hand_over::hand_the_filling_over;` of `repair/package_repair_cargo.rs`.
//!  The crate declares `package_repair_cargo_hand_over.rs` a `#[path]` submodule of that library file,
//!  and the placement data places it in the program:
//!  the row and the crate disagree,
//!  the decision of 2026-12-07 does not mend the row,
//!  and a plan that mended it would move one file the crate compiles inside this library.
//!  `the_excused_line_is_still_the_one_the_crate_declares` fails when the excuse matches no finding,
//!  so the list can only shrink.
//!  Every other use of the program by a file of this library is a finding.
//! Anchor:
//!  `the_files_this_round_moved_are_still_placed_in_the_library` fails when the reading stops placing those files
//!  in the library,
//!  `the_module_tree_reads_the_program_files_this_round_kept` fails when the tree reaches no program file,
//!  and the check itself fails when its reading placed no release file in the library,
//!  so a reading that reached nothing cannot pass for a tree with no use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tree = moduleTree(crateRoots());
//! const found = releaseFiles().filter((f) => libraryOf(f) === THE_LIBRARY)
//!   .flatMap((f) => codeLines(f).flatMap((line) => pathsOf(line))
//!     .filter((chain) => isAProgramFile(libraryOf(tree.fileOf(chain)))));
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
///  `Option<&str>` is the placement,
///  and its sibling is the empty answer a file the data places nowhere has.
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
///  `TheTree` is the crate's module tree as this guard reads it:
///  each file the `mod` declarations reach,
///  with the module names that reach it from the crate root.
///  The siblings a reader might expect are the file paths alone;
///  a chain is what a `crate::` path names,
///  and a file declared through a `#[path]` attribute is reached by the name it is
///  declared with rather than by its own file name.
/// Why:
///  `package_repair_prewarm_job_staged_state.rs` was declared as `mod staged_state`,
///  so only the declarations name the spelling a file of the library wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheTree = { chainOf: Map<string, string> }; // 'repair::package_repair_prewarm_job::staged_state' -> its file
/// ```
pub(crate) struct TheTree {
    /// Each module chain,
    /// joined by `::`,
    /// mapped to the file it reaches.
    chain_of: std::collections::BTreeMap<String, String>,
    /// Each file's own module chain,
    /// which a `super::` or `self::` path is read from.
    chain_at: std::collections::BTreeMap<String, Vec<String>>,
}

impl TheTree {
    /// What:
    ///  `read` follows every `mod` declaration from the crate's roots and keeps the chain of each file it reaches.
    /// Why:
    ///  The compiler's own lookup rule is what says which file a declared name reaches,
    ///  and the shared scan already answers it (`tree::locate`),
    ///  so the two readings of the tree cannot disagree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// TheTree.read('/crate/src')
    /// ```
    pub(crate) fn read(root: &std::path::Path) -> Result<TheTree, String> {
        let roots: Vec<super::source_scan_tests::tree::CrateRoot> =
            super::source_scan_tests::real_roots();
        let mut tree: TheTree = TheTree {
            chain_of: std::collections::BTreeMap::new(),
            chain_at: std::collections::BTreeMap::new(),
        };
        for crate_root in &roots {
            tree.follow(root, crate_root.path.as_str(), true, &mut Vec::new())?;
        }
        return Ok(tree);
    }

    /// What:
    ///  `follow` records one file's chain and follows each `mod` declaration it holds.
    /// Why:
    ///  A file is reached by the names that declare it,
    ///  and a chain read from the tree is what a path in a file of the crate means.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// follow(root, file, ownsDirectory, chain)
    /// ```
    fn follow(
        &mut self,
        root: &std::path::Path,
        file: &str,
        owns_directory: bool,
        chain: &mut Vec<String>,
    ) -> Result<(), String> {
        if !self.chain_at.contains_key(file) {
            self.chain_at.insert(String::from(file), chain.clone());
            self.chain_of.insert(chain.join("::"), String::from(file));
        }
        let text: String = std::fs::read_to_string(root.join(file))
            .map_err(|error| return format!("{file} cannot be read: {error}"))?;
        let found: Vec<crate::source_guard::source_scan_tests::declaration::Declaration> =
            crate::source_guard::source_scan_tests::declaration::declarations(text.as_str())
                .map_err(|error| return format!("{file}: {error}"))?;
        for declaration in found {
            let (child, child_owns): (String, bool) =
                crate::source_guard::source_scan_tests::tree::locate(
                    root,
                    file,
                    owns_directory,
                    &declaration,
                )?;
            chain.push(declaration.name);
            let followed: Result<(), String> = self.follow(root, child.as_str(), child_owns, chain);
            chain.pop();
            followed?;
        }
        return Ok(());
    }

    /// What:
    ///  `file_of` answers which file a chain reaches,
    ///  or nothing when the crate declares none of that name.
    /// Why:
    ///  A path that names a module the tree does not reach is no module of this crate,
    ///  and this guard reads only what the tree holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tree.fileOf('repair::package_repair'.split('::')) // 'repair/package_repair.rs'
    /// ```
    pub(crate) fn file_of(
        &self,
        chain: &[String],
    ) -> Option<&String> {
        return self.chain_of.get(chain.join("::").as_str());
    }

    /// What:
    ///  `chain_of_a_file` answers the module names that reach one file,
    ///  which a `super::` or `self::` path in that file is read from.
    /// Why:
    ///  `super::x` names a module of the declaring file's parent,
    ///  and the chain is the only place that parent is known.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tree.chainOfAFile('repair/package_repair.rs')
    /// ```
    pub(crate) fn chain_of_a_file(
        &self,
        file: &str,
    ) -> Option<&Vec<String>> {
        return self.chain_at.get(file);
    }
}

/// The three beginnings a module path in a library file may carry:
/// the crate root,
/// the parent of the file that writes it,
/// and the file's own module.
enum Beginning {
    /// `crate::`,
    /// or the program crate's own name.
    Root,
    /// `super::`.
    Super,
    /// `self::`.
    Self_,
}

/// What:
///  `EXCUSED` is the one line this guard does not count:
///  the file that writes it,
///  and the chain its finding names.
/// Why:
///  The plan places `package_repair_cargo_hand_over.rs` in the program while the crate declares it a `#[path]`
///  submodule of the library file `package_repair_cargo.rs`,
///  so the line that uses it is a use of a program file the crate itself puts in the library.
///  The row is not this round's to mend,
///  and the excuse is one line so a second cannot hide behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXCUSED = [{ file: 'repair/package_repair_cargo.rs', chain: 'repair::package_repair_cargo::hand_over' }];
/// ```
pub(crate) const EXCUSED: &[(&str, &str)] = &[(
    "repair/package_repair_cargo.rs",
    "repair::package_repair_cargo::hand_over",
)];

/// What:
///  `findings_in` is each code line of one file that writes a path reaching a file the plan places in the program,
///  as `<file>:<line> names `<chain>``.
/// Why:
///  A path is what a use is:
///  the beginning says where it is read from and the segments name a module the crate declares,
///  so a chain that reaches a program file is a use the lift cannot carry,
///  and a bare name (`entry` as a variable,
///  `start_directory` as a field) is no module of the crate at all.
///  A comment line is the file's own words about a module and never a use,
///  so it is cut here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const findingsIn = (file, text, tree, plan) => codeLines(text).flatMap(([i, line]) => pathsOf(line).filter((chain) => isProgram(plan.place(tree.fileOf(chain)))).map((chain) => `${file}:${i} names \`${chain.join('::')}\``));
/// ```
pub(crate) fn findings_in(
    relative: &str,
    text: &str,
    tree: &TheTree,
    plan: &super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan,
) -> Vec<String> {
    let Some(own_chain) = tree.chain_of_a_file(relative) else {
        return Vec::new();
    };
    let mut found: Vec<String> = Vec::<String>::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        for (beginning, segments) in beginnings_of_paths(line) {
            let mut base: Vec<String> = match beginning {
                Beginning::Root => Vec::new(),
                Beginning::Super => {
                    let mut parent: Vec<String> = own_chain.clone();
                    let _popped = parent.pop();
                    parent
                }
                Beginning::Self_ => own_chain.clone(),
            };
            for segment in segments {
                base.push(segment);
                let Some(file) = tree.file_of(base.as_slice()) else {
                    continue;
                };
                if !is_a_program_file(plan.place(file.as_str()).as_deref()) {
                    continue;
                }
                let chain: String = base.join("::");
                if EXCUSED.iter().any(|(excused_file, excused)| {
                    return *excused_file == relative && *excused == chain;
                }) {
                    continue;
                }
                found.push(format!("{relative}:{} names `{chain}`", index + 1));
            }
        }
    }
    return found;
}

/// What:
///  `beginnings_of_paths` is each module path one code line writes,
///  as the beginning it carries and the segments after it.
/// Why:
///  The beginning decides where a path is read from,
///  so one reading of the segments answers every spelling of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const beginnings = (line) => [...line.matchAll(/(?:^|[^A-Za-z0-9_])(crate|git_policy_cli|super|self)::([A-Za-z0-9_]+(?:::[A-Za-z0-9_]+)*)/g)].map((m) => [m[1], m[2]]);
/// ```
fn beginnings_of_paths(line: &str) -> Vec<(Beginning, Vec<String>)> {
    let mut found: Vec<(Beginning, Vec<String>)> = Vec::new();
    for word in ["crate::", "git_policy_cli::", "super::", "self::"] {
        let mut from: usize = 0;
        while let Some(at) = line[from..].find(word) {
            let began: usize = from + at;
            from = began + word.len();
            // Only a path that begins where no name of its own touches the word, so `xsuper::y` is not one.
            let touching: bool = line[..began]
                .chars()
                .next_back()
                .is_some_and(|previous| return previous.is_alphanumeric() || previous == '_');
            if touching {
                continue;
            }
            let (segments, consumed): (Vec<String>, usize) =
                leading_segments(&line[began + word.len()..]);
            from = began + word.len() + consumed;
            if segments.is_empty() {
                continue;
            }
            found.push((
                match word {
                    "super::" => Beginning::Super,
                    "self::" => Beginning::Self_,
                    _ => Beginning::Root,
                },
                segments,
            ));
        }
    }
    return found;
}

/// What:
///  `leading_segments` is the run of `name` and `name::name` segments that follows a path's beginning,
///  and how many bytes of the text it took.
/// Why:
///  The chain is what resolves to a file,
///  and where its last segment ends is where the next word of the line begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leading = (rest) => { const m = /^([A-Za-z0-9_]+(?:::[A-Za-z0-9_]+)*)/.exec(rest); return [[...(m?.[1] ?? '').split('::')].filter(Boolean), m?.[1].length ?? 0]; };
/// ```
fn leading_segments(rest: &str) -> (Vec<String>, usize) {
    let mut segments: Vec<String> = Vec::new();
    let mut at: usize = 0;
    while at < rest.len() {
        let from: &str = &rest[at..];
        let end: usize = from
            .find(|character: char| return !(character.is_alphanumeric() || character == '_'))
            .unwrap_or(from.len());
        if end == 0 {
            break;
        }
        segments.push(String::from(&from[..end]));
        at += end;
        if !rest[at..].starts_with("::") {
            break;
        }
        at += 2;
    }
    // A path that ends on its own `::` names its last segment, so the two separators after it are no part of it.
    let taken: usize = rest[..at].trim_end_matches(':').len();
    return (segments, taken);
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
    "repair/package_repair_prewarm_entry.rs",
    "repair/package_repair_relink_here.rs",
    "repair/package_repair_relink_words.rs",
    "repair/package_repair_the_programs_own_part.rs",
    "repair/package_repair.rs",
    "repair/package_repair_cargo.rs",
    "repair/package_repair_cargo_one_workspace.rs",
    "repair/package_repair_command_words.rs",
    "repair/package_repair_toolchain_copy_removal.rs",
];

/// No code line of a release file the plan places in the library names a file the plan places in the program.
#[test]
fn no_release_file_the_library_is_placed_in_names_a_file_of_the_program() {
    let root: std::path::PathBuf = super::source_scan_tests::source_root();
    let (sources, plan): (
        Vec<(String, String)>,
        super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan,
    ) = the_placed_release_sources();
    let tree: TheTree = TheTree::read(root.as_path()).expect("the module tree of this crate");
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
        lines.extend(findings_in(relative.as_str(), text.as_str(), &tree, &plan));
    }
    // The one line this check prints, so a passing run says what it read and not only that it passed.
    println!(
        "the repair's library: {placed} release files placed, {unplaced} placed nowhere, {} code lines naming a file \
         of the program, of {} module chains read",
        lines.len(),
        tree.chain_of.len()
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

/// The module tree the reading builds names the program files this round leaves in place,
/// so a tree that reached nothing cannot pass for a tree with no use.
#[test]
fn the_module_tree_reads_the_program_files_this_round_kept() {
    let root: std::path::PathBuf = super::source_scan_tests::source_root();
    let (_sources, plan): (
        Vec<(String, String)>,
        super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan,
    ) = the_placed_release_sources();
    let tree: TheTree = TheTree::read(root.as_path()).expect("the module tree of this crate");
    assert!(
        tree.chain_of.len() > 1000,
        "the tree read {} module chains, so a path a file of the library writes would reach no file",
        tree.chain_of.len()
    );
    for kept in [
        "repair::package_repair_prewarm",
        "repair::package_repair_prewarm_job",
        "repair::package_repair_relink_notice",
        "landing::work_item_names_a_writer_writes",
    ] {
        let chain: Vec<String> = kept
            .split("::")
            .map(|segment| return segment.to_owned())
            .collect();
        let file: Option<&String> = tree.file_of(chain.as_slice());
        assert!(
            file.is_some(),
            "the tree reaches no file for {kept}, which this round leaves in the program"
        );
        assert!(
            is_a_program_file(
                plan.place(file.map_or("", |path| return path.as_str()))
                    .as_deref()
            ),
            "{kept} reaches {:?}, which the placement data does not put in the program",
            file
        );
    }
}

/// The one excused line still names the file the crate declares it to be,
///  so an excuse that outlived its row fails here instead of hiding a use.
#[test]
fn the_excused_line_is_still_the_one_the_crate_declares() {
    let root: std::path::PathBuf = super::source_scan_tests::source_root();
    let (_sources, plan): (
        Vec<(String, String)>,
        super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan,
    ) = the_placed_release_sources();
    let tree: TheTree = TheTree::read(root.as_path()).expect("the module tree of this crate");
    for (file, chain) in EXCUSED {
        let segments: Vec<String> = chain
            .split("::")
            .map(|segment| return segment.to_owned())
            .collect();
        let reached: Option<&String> = tree.file_of(segments.as_slice());
        assert!(
            reached
                .is_some_and(|path| return is_a_program_file(plan.place(path.as_str()).as_deref())),
            "{chain} in {file} no longer reaches a file the plan places in the program, so the excuse hides nothing \
             and goes"
        );
    }
}

/// A planted use is a finding only where the path reaches a file the plan places in the program,
/// and a comment line,
/// a bare name and a path to the library are none.
#[test]
fn a_planted_use_is_a_finding_only_where_its_path_reaches_the_program() {
    let root: std::path::PathBuf = super::source_scan_tests::source_root();
    let (_sources, plan): (
        Vec<(String, String)>,
        super::no_lifted_library_file_names_a_program_text_helper_tests::ThePlan,
    ) = the_placed_release_sources();
    let tree: TheTree = TheTree::read(root.as_path()).expect("the module tree of this crate");
    // One use of the program, and the three lines that only look like one.
    let planted: &str = "use crate::repair::package_repair_prewarm_job::prewarm_awaiting_with;\n\
                         // a comment naming `crate::repair::package_repair_prewarm_job` is no use\n\
                         let entry = 1;\n\
                         let start_directory = 2;\n\
                         use crate::repair::package_repair_prewarm_entry::encode;\n";
    let found: Vec<String> = findings_in("repair/package_repair.rs", planted, &tree, &plan);
    assert_eq!(
        found,
        vec![String::from(
            "repair/package_repair.rs:1 names `repair::package_repair_prewarm_job`"
        )],
        "the planted lines were read as {found:?}, and neither a comment, a bare name nor a path to the library is a use"
    );
}
