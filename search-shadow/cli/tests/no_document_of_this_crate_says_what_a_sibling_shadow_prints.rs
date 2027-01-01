//! What:
//! The ban on a document a reader of this crate meets as current saying what another shadow crate prints,
//! beside the reading that holds the files it covers to the files the crate has:
//! the README,
//! the sources,
//! the tests and the pages.
//! Why:
//! This crate's README is copied into the release archive beside the binary
//! (`.github/workflows/cargo-publish.yml`),
//! so a sentence in it about a sibling's output is handed to a person with the binary,
//! and the sibling it describes changes on its own round's schedule:
//! the second-pass read of `0.2.3-alpha.8` found two of those sentences wrong within hours,
//! and its M-1 and M-2 record them
//! (`doc/second-pass-read-of-0.2.3-alpha.8-of-2026-12-07.md`).
//! No check of this crate reads a sibling's source,
//! so the only sentence about a refused start this crate can keep true is the one about its own.
//! Each of the other two shadows says what its own refused start prints in its own README:
//! `package/pnpm-shadow/cli/README.md`,
//! `package/cargo-shadow/cli/README.md`.
//! What this reading covers,
//! and what it does not:
//! `README.md`,
//! which the archive ships;
//! every file below `src/` and below `tests/`,
//! whose docs a maintainer meets as current,
//! this control's own file excepted because it writes the words it bans as the needle it searches for;
//! and every page below `doc/` that `THE_PAGES` names,
//! which is every Markdown page there but the dated second-pass reads.
//! The dated reads are left out:
//! a read quotes the sentences it found wrong,
//! so its quote carries the very shape this ban searches for
//! (the read of `0.2.3-alpha.9` quotes the bounds page's old clause at its M-1),
//! and a dated record keeps its quotes rather than being rewritten when the page it quotes is mended.
//! The transcripts,
//! probe sources and readings beside those pages are left out too:
//! they record a run and do not state what this crate prints.
//! The reading is a sibling crate named as the one that prints something,
//! which is the shape every wrong sentence of this class took:
//! a name followed by a printing word.
//! A claim in another shape is not caught here,
//! and the README names each sibling's README so a reader has where to check one.
//! `cargo-shadow` removed the same class of sentence on the same day
//! (`package/cargo-shadow/cli/README.md`,
//! section "A start that did not happen").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const [name, text] of documents()) {
//!   for (const finding of sentencesNamingASiblingThatPrints(text)) fail(`${name}:${finding}`)
//! }
//! expect(rustFilesBelow('src')).toEqual(THE_SOURCES.map(([one]) => one))
//! expect(rustFilesBelow('tests').filter((one) => one !== THIS_CONTROLS_OWN_FILE)).toEqual(THE_TESTS.map(([one]) => one))
//! expect(pagesBelow('doc')).toEqual([...THE_PAGES.map(([one]) => one), ...THE_DATED_READS].sort())
//! ```

use monochromatic_empty_home as _;

/// Imports the borrowed path type,
/// whose owning sibling is `PathBuf`.
/// The folder the walk starts from is lent to it and not owned.
use std::path::Path;
/// Imports the owning path type.
/// The walk builds each folder's path as it goes.
use std::path::PathBuf;

/// What:
/// `const OTHER_SHADOWS: &[&str] = &[...]` names the three shadow crates of this repository that are not this one.
/// Why:
/// Each of them is a program whose output this crate's documents may not state,
/// and a sentence naming one of them as the program that prints something is what the ban reads.
/// This crate is not on the list:
/// what its own refused start prints is what its documents are for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OTHER_SHADOWS = ['cargo-shadow', 'pnpm-shadow']
/// ```
const OTHER_SHADOWS: &[&str] = &["cargo-shadow", "pnpm-shadow"];

/// What:
/// `const THE_WORDS_THAT_SAY_WHAT_A_PROGRAM_PRINTS: &[&str]` holds the words that,
/// right after a sibling crate's name,
/// make the sentence a statement about that crate's output.
/// Why:
/// The crate that prints is the sentence's subject in English,
/// so its name comes first and the printing word follows it,
/// which is how every wrong sentence of this class was written;
/// a name after "by",
/// "of" or in a path is a sentence about where a file lives or who wrote it,
/// and those mentions are not this round's.
/// `write` and `name` are not on the list:
/// the identity copies say "the shape `chromapm` writes" and "`pnpm-shadow` names nothing",
/// which are about a record and a path,
/// not about what a shadow prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WORDS_THAT_SAY_WHAT_A_PROGRAM_PRINTS = ['print', 'prints', 'printed', 'printing', 'say', 'says', 'said', 'word', 'words', 'spell', 'spells', 'describe', 'describes']
/// ```
const THE_WORDS_THAT_SAY_WHAT_A_PROGRAM_PRINTS: &[&str] = &[
    "describe",
    "describes",
    "print",
    "printed",
    "printing",
    "prints",
    "said",
    "say",
    "says",
    "spell",
    "spells",
    "word",
    "words",
];

/// What:
/// `const THE_README: (&str, &str)` is this crate's README as the compiler reads it,
/// under the name a person opens it by.
/// Why:
/// The README is the document the release archive carries beside the binary,
/// so it is the page a person meets as current whose sentences about a sibling reach them;
/// `include_str!` reads the text that ships rather than a file a run could have changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_README = ['README.md', readFileSync('README.md', 'utf8')]
/// ```
const THE_README: (&str, &str) = ("README.md", include_str!("../README.md"));

/// The folder the crate's sources sit in,
/// as a person names it from the crate's folder.
const THE_SOURCES_FOLDER: &str = "src";

/// The suffix every Rust file of this crate carries:
/// the sources below `src/` and the tests below `tests/`.
/// The walk below reads the files that end with it,
/// so a folder of another kind beside them is not taken for a Rust file.
const A_RUST_SUFFIX: &str = ".rs";

/// What:
/// `const THE_SOURCES: &[(&str, &str)]` is every source file of this crate,
/// each under the path a person opens it by,
/// read as the compiler includes it.
/// Why:
/// A module doc,
/// a comment and a test's own words are docs a maintainer meets as current,
/// and the sentence this ban is about can stand in any of them:
/// the comment at `src/refused_start.rs` line 282 was one,
/// and the doc of `exit_status_part` another.
/// The list is written out because `include_str!` takes a literal path;
/// `every_source_file_of_this_crate_is_one_the_ban_reads` holds it equal to the folder's own list,
/// so a source added to the crate fails there until it is named here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SOURCES = sourceFilesOfTheCrate().map((one) => [one, readFileSync(one, 'utf8')])
/// ```
const THE_SOURCES: &[(&str, &str)] = &[
    ("src/announce.rs", include_str!("../src/announce.rs")),
    (
        "src/announce_tests.rs",
        include_str!("../src/announce_tests.rs"),
    ),
    ("src/child_exit.rs", include_str!("../src/child_exit.rs")),
    (
        "src/child_exit_tests.rs",
        include_str!("../src/child_exit_tests.rs"),
    ),
    ("src/cli.rs", include_str!("../src/cli.rs")),
    ("src/constants.rs", include_str!("../src/constants.rs")),
    ("src/du_total.rs", include_str!("../src/du_total.rs")),
    (
        "src/du_total/answer_output.rs",
        include_str!("../src/du_total/answer_output.rs"),
    ),
    (
        "src/du_total/block_size.rs",
        include_str!("../src/du_total/block_size.rs"),
    ),
    (
        "src/du_total/du_arguments.rs",
        include_str!("../src/du_total/du_arguments.rs"),
    ),
    (
        "src/du_total/du_arguments_tests.rs",
        include_str!("../src/du_total/du_arguments_tests.rs"),
    ),
    (
        "src/du_total/filesystem_usage.rs",
        include_str!("../src/du_total/filesystem_usage.rs"),
    ),
    (
        "src/du_total/filesystem_walk.rs",
        include_str!("../src/du_total/filesystem_walk.rs"),
    ),
    (
        "src/du_total/filesystem_walk/directory_walk.rs",
        include_str!("../src/du_total/filesystem_walk/directory_walk.rs"),
    ),
    (
        "src/du_total/filesystem_walk_tests.rs",
        include_str!("../src/du_total/filesystem_walk_tests.rs"),
    ),
    (
        "src/du_total/mount_list.rs",
        include_str!("../src/du_total/mount_list.rs"),
    ),
    (
        "src/du_total/mount_points.rs",
        include_str!("../src/du_total/mount_points.rs"),
    ),
    (
        "src/du_total/mount_points_tests.rs",
        include_str!("../src/du_total/mount_points_tests.rs"),
    ),
    (
        "src/du_total/size_text.rs",
        include_str!("../src/du_total/size_text.rs"),
    ),
    (
        "src/du_total/size_text_tests.rs",
        include_str!("../src/du_total/size_text_tests.rs"),
    ),
    (
        "src/exec_directly.rs",
        include_str!("../src/exec_directly.rs"),
    ),
    (
        "src/follow_links.rs",
        include_str!("../src/follow_links.rs"),
    ),
    (
        "src/follow_links/du_writer.rs",
        include_str!("../src/follow_links/du_writer.rs"),
    ),
    (
        "src/follow_links/fd_writer.rs",
        include_str!("../src/follow_links/fd_writer.rs"),
    ),
    (
        "src/follow_links/find_writer.rs",
        include_str!("../src/follow_links/find_writer.rs"),
    ),
    (
        "src/follow_links/grep_like_writer.rs",
        include_str!("../src/follow_links/grep_like_writer.rs"),
    ),
    (
        "src/follow_links/link_walk.rs",
        include_str!("../src/follow_links/link_walk.rs"),
    ),
    (
        "src/follow_links/rg_writer.rs",
        include_str!("../src/follow_links/rg_writer.rs"),
    ),
    (
        "src/follow_links/tree_writer.rs",
        include_str!("../src/follow_links/tree_writer.rs"),
    ),
    (
        "src/follow_links_tests.rs",
        include_str!("../src/follow_links_tests.rs"),
    ),
    (
        "src/invoked_name.rs",
        include_str!("../src/invoked_name.rs"),
    ),
    (
        "src/invoked_name_tests.rs",
        include_str!("../src/invoked_name_tests.rs"),
    ),
    ("src/launch.rs", include_str!("../src/launch.rs")),
    ("src/lib.rs", include_str!("../src/lib.rs")),
    ("src/link.rs", include_str!("../src/link.rs")),
    ("src/link_tests.rs", include_str!("../src/link_tests.rs")),
    ("src/main.rs", include_str!("../src/main.rs")),
    (
        "src/named_interpreter.rs",
        include_str!("../src/named_interpreter.rs"),
    ),
    ("src/output_cap.rs", include_str!("../src/output_cap.rs")),
    (
        "src/output_cap/carrying_a_stop_signal.rs",
        include_str!("../src/output_cap/carrying_a_stop_signal.rs"),
    ),
    (
        "src/output_cap/carrying_a_stop_signal_tests.rs",
        include_str!("../src/output_cap/carrying_a_stop_signal_tests.rs"),
    ),
    (
        "src/output_cap/ending_by_the_callers_signal.rs",
        include_str!("../src/output_cap/ending_by_the_callers_signal.rs"),
    ),
    (
        "src/output_cap/passing_the_output_on.rs",
        include_str!("../src/output_cap/passing_the_output_on.rs"),
    ),
    (
        "src/output_cap/passing_the_output_on_tests.rs",
        include_str!("../src/output_cap/passing_the_output_on_tests.rs"),
    ),
    (
        "src/output_cap/stopping_the_tool.rs",
        include_str!("../src/output_cap/stopping_the_tool.rs"),
    ),
    (
        "src/output_cap/stopping_the_tool_tests.rs",
        include_str!("../src/output_cap/stopping_the_tool_tests.rs"),
    ),
    (
        "src/output_cap/the_loop_that_waits_on_both_pipes.rs",
        include_str!("../src/output_cap/the_loop_that_waits_on_both_pipes.rs"),
    ),
    (
        "src/output_cap/the_loop_that_waits_on_both_pipes_tests.rs",
        include_str!("../src/output_cap/the_loop_that_waits_on_both_pipes_tests.rs"),
    ),
    (
        "src/output_cap/the_two_streams_of_a_tool.rs",
        include_str!("../src/output_cap/the_two_streams_of_a_tool.rs"),
    ),
    (
        "src/output_cap/the_two_streams_of_a_tool_tests.rs",
        include_str!("../src/output_cap/the_two_streams_of_a_tool_tests.rs"),
    ),
    (
        "src/output_cap/ways_to_read_less.rs",
        include_str!("../src/output_cap/ways_to_read_less.rs"),
    ),
    (
        "src/output_cap/ways_to_read_less_measured_tests.rs",
        include_str!("../src/output_cap/ways_to_read_less_measured_tests.rs"),
    ),
    (
        "src/output_cap/ways_to_read_less_tests.rs",
        include_str!("../src/output_cap/ways_to_read_less_tests.rs"),
    ),
    (
        "src/output_cap/what_a_stopped_or_failed_run_prints.rs",
        include_str!("../src/output_cap/what_a_stopped_or_failed_run_prints.rs"),
    ),
    (
        "src/output_cap/what_a_stopped_or_failed_run_prints_tests.rs",
        include_str!("../src/output_cap/what_a_stopped_or_failed_run_prints_tests.rs"),
    ),
    (
        "src/output_cap/what_the_cap_applies_to.rs",
        include_str!("../src/output_cap/what_the_cap_applies_to.rs"),
    ),
    (
        "src/output_cap/what_the_cap_applies_to_tests.rs",
        include_str!("../src/output_cap/what_the_cap_applies_to_tests.rs"),
    ),
    ("src/policy.rs", include_str!("../src/policy.rs")),
    ("src/policy_find.rs", include_str!("../src/policy_find.rs")),
    (
        "src/policy_find_tests.rs",
        include_str!("../src/policy_find_tests.rs"),
    ),
    ("src/policy_grep.rs", include_str!("../src/policy_grep.rs")),
    (
        "src/policy_tests.rs",
        include_str!("../src/policy_tests.rs"),
    ),
    (
        "src/policy_walk_tests.rs",
        include_str!("../src/policy_walk_tests.rs"),
    ),
    ("src/priority.rs", include_str!("../src/priority.rs")),
    (
        "src/readable_path.rs",
        include_str!("../src/readable_path.rs"),
    ),
    (
        "src/readable_path_tests.rs",
        include_str!("../src/readable_path_tests.rs"),
    ),
    ("src/real_binary.rs", include_str!("../src/real_binary.rs")),
    (
        "src/real_binary_tests.rs",
        include_str!("../src/real_binary_tests.rs"),
    ),
    (
        "src/refused_start.rs",
        include_str!("../src/refused_start.rs"),
    ),
    (
        "src/refused_start_tests.rs",
        include_str!("../src/refused_start_tests.rs"),
    ),
    ("src/rg_config.rs", include_str!("../src/rg_config.rs")),
    (
        "src/rg_config_tests.rs",
        include_str!("../src/rg_config_tests.rs"),
    ),
    ("src/rg_flags.rs", include_str!("../src/rg_flags.rs")),
    (
        "src/rg_flags_tests.rs",
        include_str!("../src/rg_flags_tests.rs"),
    ),
    (
        "src/rg_flags_the_long_flags.rs",
        include_str!("../src/rg_flags_the_long_flags.rs"),
    ),
    ("src/rg_refusal.rs", include_str!("../src/rg_refusal.rs")),
    (
        "src/shadow_identity.rs",
        include_str!("../src/shadow_identity.rs"),
    ),
    (
        "src/shadow_identity/arrival_marker.rs",
        include_str!("../src/shadow_identity/arrival_marker.rs"),
    ),
    (
        "src/shadow_identity/arrival_stops.rs",
        include_str!("../src/shadow_identity/arrival_stops.rs"),
    ),
    (
        "src/shadow_identity/elf_section.rs",
        include_str!("../src/shadow_identity/elf_section.rs"),
    ),
    (
        "src/shadow_identity/identity_text.rs",
        include_str!("../src/shadow_identity/identity_text.rs"),
    ),
    (
        "src/shadow_identity/launcher_chain.rs",
        include_str!("../src/shadow_identity/launcher_chain.rs"),
    ),
    (
        "src/shadow_identity/start_name_directory.rs",
        include_str!("../src/shadow_identity/start_name_directory.rs"),
    ),
    (
        "src/shadow_identity/start_name_root_folder.rs",
        include_str!("../src/shadow_identity/start_name_root_folder.rs"),
    ),
    (
        "src/shadow_identity/vetted_program.rs",
        include_str!("../src/shadow_identity/vetted_program.rs"),
    ),
    (
        "src/shadow_identity_tests.rs",
        include_str!("../src/shadow_identity_tests.rs"),
    ),
    ("src/shim.rs", include_str!("../src/shim.rs")),
    ("src/stdin_kind.rs", include_str!("../src/stdin_kind.rs")),
    (
        "src/stdin_kind_tests.rs",
        include_str!("../src/stdin_kind_tests.rs"),
    ),
    (
        "src/test_scratch.rs",
        include_str!("../src/test_scratch.rs"),
    ),
    (
        "src/test_scratch_tests.rs",
        include_str!("../src/test_scratch_tests.rs"),
    ),
    ("src/walk_part.rs", include_str!("../src/walk_part.rs")),
    ("src/walk_reader.rs", include_str!("../src/walk_reader.rs")),
    ("src/walk_target.rs", include_str!("../src/walk_target.rs")),
    (
        "src/walk_target_tests.rs",
        include_str!("../src/walk_target_tests.rs"),
    ),
    (
        "src/widening_flag_pair_tests.rs",
        include_str!("../src/widening_flag_pair_tests.rs"),
    ),
];

/// The folder the crate's own tests sit in,
/// as a person names it from the crate's folder.
const THE_TESTS_FOLDER: &str = "tests";

/// The path this control's own file has,
/// as the guard below names it.
/// Why:
/// This file writes the words it bans as the needles it searches for,
/// so it is the one test file the ban does not read,
/// and the guard below takes it out of the folder's list rather than reading it.
const THIS_CONTROLS_OWN_FILE: &str =
    "tests/no_document_of_this_crate_says_what_a_sibling_shadow_prints.rs";

/// What:
/// `const THE_TESTS: &[(&str, &str)]` is every test file of this crate but this control's own,
/// each under the path a person opens it by,
/// read as the compiler includes it.
/// Why:
/// A test's module doc and comments are docs a maintainer meets as current,
/// and a sentence about a sibling's output is as wrong there as in a source's.
/// The control read `README.md` and `src/` only when the read of `0.2.3-alpha.9` was taken,
/// and its L-1 found that a writer taking that round's sentence "every source file of the crate"
/// for the whole crate would expect a test's doc comment to be caught,
/// where nothing read it.
/// The list is written out because `include_str!` takes a literal path;
/// `every_test_file_of_this_crate_is_one_the_ban_reads` holds it equal to the folder's own list,
/// so a test file added to the crate fails there until it is named here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TESTS = testFilesOfTheCrate().filter((one) => one !== THIS_CONTROLS_OWN_FILE).map((one) => [one, readFileSync(one, 'utf8')])
/// ```
const THE_TESTS: &[(&str, &str)] = &[
    (
        "tests/a_candidate_the_caller_may_not_execute.rs",
        include_str!("../tests/a_candidate_the_caller_may_not_execute.rs"),
    ),
    (
        "tests/a_search_that_follows_links_ends.rs",
        include_str!("../tests/a_search_that_follows_links_ends.rs"),
    ),
    (
        "tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs",
        include_str!("../tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs"),
    ),
    ("tests/announce.rs", include_str!("../tests/announce.rs")),
    (
        "tests/containerfile_tooling.rs",
        include_str!("containerfile_tooling.rs"),
    ),
    ("tests/du_total.rs", include_str!("../tests/du_total.rs")),
    (
        "tests/how_much_disk_a_search_takes.rs",
        include_str!("../tests/how_much_disk_a_search_takes.rs"),
    ),
    (
        "tests/never_start_another_shadow.rs",
        include_str!("../tests/never_start_another_shadow.rs"),
    ),
    (
        "tests/never_start_another_shadow/a_copy_that_cannot_read_its_own_file.rs",
        include_str!("../tests/never_start_another_shadow/a_copy_that_cannot_read_its_own_file.rs"),
    ),
    (
        "tests/never_start_another_shadow/a_genuine_program_behind_the_shadow.rs",
        include_str!("../tests/never_start_another_shadow/a_genuine_program_behind_the_shadow.rs"),
    ),
    (
        "tests/never_start_another_shadow/launcher_records.rs",
        include_str!("../tests/never_start_another_shadow/launcher_records.rs"),
    ),
    (
        "tests/never_start_another_shadow/link_takes_over_a_shadow_link.rs",
        include_str!("../tests/never_start_another_shadow/link_takes_over_a_shadow_link.rs"),
    ),
    (
        "tests/never_start_another_shadow/the_arrival_marker.rs",
        include_str!("../tests/never_start_another_shadow/the_arrival_marker.rs"),
    ),
    (
        "tests/never_start_another_shadow/two_copies_at_one_name.rs",
        include_str!("../tests/never_start_another_shadow/two_copies_at_one_name.rs"),
    ),
    (
        "tests/shadow_identity_copies.rs",
        include_str!("../tests/shadow_identity_copies.rs"),
    ),
    ("tests/shim.rs", include_str!("../tests/shim.rs")),
    (
        "tests/the_output_cap.rs",
        include_str!("../tests/the_output_cap.rs"),
    ),
    (
        "tests/the_signals_a_shadowed_run_keeps.rs",
        include_str!("../tests/the_signals_a_shadowed_run_keeps.rs"),
    ),
    (
        "tests/written_programs/through_a_child_process.rs",
        include_str!("../tests/written_programs/through_a_child_process.rs"),
    ),
];

/// The folder the crate's pages sit in,
/// as a person names it from the crate's folder.
const THE_PAGES_FOLDER: &str = "doc";

/// The suffix every page of this crate carries.
/// The walk below reads the files that end with it,
/// so the transcripts,
/// probe sources and readings beside the pages are not taken for pages.
const A_PAGE_SUFFIX: &str = ".md";

/// What:
/// `const THE_PAGES: &[(&str, &str)]` is every page below `doc/` a reader meets as current,
/// each under the path a person opens it by,
/// read as the compiler includes it.
/// Why:
/// A design page,
/// a bounds page and a folder's `README.md` are current statements of what this crate does,
/// and shipped source cites them as the evidence for what it ships:
/// `src/output_cap/stopping_the_tool.rs` cites the bounds page beside its `STOP_KILL_BOUND`.
/// A sentence of one about a sibling's output goes stale the same way a README's does,
/// and the read of `0.2.3-alpha.9` found one there (its M-1):
/// the bounds page's old clause named the sibling crate as one that prints a line this crate prints none of,
/// and no control read it because no control read `doc/`.
/// The list is written out because `include_str!` takes a literal path;
/// `every_page_under_doc_is_one_the_ban_reads_or_a_dated_read_it_names` holds the list and the dated reads
/// below equal to the folder's own list of pages,
/// so a page added to `doc/` fails there until it is named in one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PAGES = pagesBelowDoc().filter((one) => !THE_DATED_READS.includes(one)).map((one) => [one, readFileSync(one, 'utf8')])
/// ```
const THE_PAGES: &[(&str, &str)] = &[
    (
        "doc/a-configuration-file-the-shadow-cannot-read-stops-no-refusal.md",
        include_str!("../doc/a-configuration-file-the-shadow-cannot-read-stops-no-refusal.md"),
    ),
    (
        "doc/a-no-config-that-is-a-pattern-leaves-the-configuration-read-standing.md",
        include_str!(
            "../doc/a-no-config-that-is-a-pattern-leaves-the-configuration-read-standing.md"
        ),
    ),
    (
        "doc/both-streams-forwarded-what-a-merged-file-orders-and-what-it-costs/README.md",
        include_str!(
            "../doc/both-streams-forwarded-what-a-merged-file-orders-and-what-it-costs/README.md"
        ),
    ),
    (
        "doc/du-total-from-the-filesystem.md",
        include_str!("../doc/du-total-from-the-filesystem.md"),
    ),
    (
        "doc/du-tree-tokei-and-cloc-remedies-run-under-the-cap-of-2026-12-01.md",
        include_str!("../doc/du-tree-tokei-and-cloc-remedies-run-under-the-cap-of-2026-12-01.md"),
    ),
    (
        "doc/signal-behaviour-of-a-shadowed-run-against-a-direct-run.md",
        include_str!("../doc/signal-behaviour-of-a-shadowed-run-against-a-direct-run.md"),
    ),
    (
        "doc/start-names/README.md",
        include_str!("../doc/start-names/README.md"),
    ),
    (
        "doc/the-bounds-on-the-stop-of-a-tool-the-cap-caught.md",
        include_str!("../doc/the-bounds-on-the-stop-of-a-tool-the-cap-caught.md"),
    ),
    (
        "doc/the-parts-of-a-refused-start-of-2026-12-07/README.md",
        include_str!("../doc/the-parts-of-a-refused-start-of-2026-12-07/README.md"),
    ),
    (
        "doc/the-parts-of-a-refused-start-pinned-on-every-start-path-of-2026-12-07.md",
        include_str!(
            "../doc/the-parts-of-a-refused-start-pinned-on-every-start-path-of-2026-12-07.md"
        ),
    ),
    (
        "doc/the-policy-file-split-by-what-its-parts-decide.md",
        include_str!("../doc/the-policy-file-split-by-what-its-parts-decide.md"),
    ),
    (
        "doc/the-six-issues-of-0.2.3-alpha.3-run-against-the-built-tool.md",
        include_str!("../doc/the-six-issues-of-0.2.3-alpha.3-run-against-the-built-tool.md"),
    ),
    (
        "doc/what-a-capped-run-changes-for-a-merged-capture-and-for-greps-own-guards.md",
        include_str!(
            "../doc/what-a-capped-run-changes-for-a-merged-capture-and-for-greps-own-guards.md"
        ),
    ),
    (
        "doc/what-a-search-through-the-shadow-changes-on-real-commands.md",
        include_str!("../doc/what-a-search-through-the-shadow-changes-on-real-commands.md"),
    ),
    (
        "doc/what-each-shadowed-tool-offers-to-print-less-and-what-a-capped-run-showed.md",
        include_str!(
            "../doc/what-each-shadowed-tool-offers-to-print-less-and-what-a-capped-run-showed.md"
        ),
    ),
];

/// What:
/// `const THE_DATED_READS: &[&str]` names the dated second-pass reads below `doc/`,
/// which are the pages the ban leaves out.
/// Why:
/// A second-pass read quotes the sentence it found wrong,
/// word for word,
/// so its quote carries the very shape this ban searches for:
/// the read of `0.2.3-alpha.9` quotes the bounds page's old clause at its M-1,
/// and the read of `0.2.3-alpha.8` quotes two of this crate's README clauses at its M-1 and M-2.
/// A read is the record of one moment and not a page a reader meets as current,
/// and a dated record keeps its quotes,
/// so it is not rewritten when the page it quotes is mended.
/// The names are listed rather than matched by a prefix,
/// because an exception a pattern grants is one a writer adds a page to without saying why;
/// `every_page_under_doc_is_one_the_ban_reads_or_a_dated_read_it_names` holds this list to the files that are there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_DATED_READS = ['doc/second-pass-read-of-0.2.3-alpha.3-of-2026-11-30.md', 'doc/second-pass-read-of-0.2.3-alpha.4-of-2026-12-01.md', 'doc/second-pass-read-of-0.2.3-alpha.5-of-2026-12-06.md', 'doc/second-pass-read-of-0.2.3-alpha.6-of-2026-12-06.md', 'doc/second-pass-read-of-0.2.3-alpha.7-of-2026-12-07.md', 'doc/second-pass-read-of-0.2.3-alpha.8-of-2026-12-07.md', 'doc/second-pass-read-of-0.2.3-alpha.9-of-2026-12-08.md']
/// ```
const THE_DATED_READS: &[&str] = &[
    "doc/second-pass-read-of-0.2.3-alpha.3-of-2026-11-30.md",
    "doc/second-pass-read-of-0.2.3-alpha.4-of-2026-12-01.md",
    "doc/second-pass-read-of-0.2.3-alpha.5-of-2026-12-06.md",
    "doc/second-pass-read-of-0.2.3-alpha.6-of-2026-12-06.md",
    "doc/second-pass-read-of-0.2.3-alpha.7-of-2026-12-07.md",
    "doc/second-pass-read-of-0.2.3-alpha.8-of-2026-12-07.md",
    "doc/second-pass-read-of-0.2.3-alpha.9-of-2026-12-08.md",
];

/// What:
/// `fn the_first_word(text: &str) -> &str` is the first run of letters and digits in `text`,
/// or the empty text when it holds none.
/// Why:
/// A finding is asked about the word right after a sibling's name,
/// and punctuation,
/// a closing backtick and line breaks stand between the two:
/// "`` `cargo-shadow` print ``" and "`` `cargo-shadow`'s ``" both have to be read by what follows the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theFirstWord = (text: string): string => /[A-Za-z0-9]+/.exec(text)?.[0] ?? ''
/// ```
fn the_first_word(text: &str) -> &str {
    // What: `start` is where the first letter or digit begins, or the text's length when it holds none.
    // Why: the empty answer has to be told apart from a word at the very start.
    let start: usize = match text.find(|character: char| return character.is_ascii_alphanumeric()) {
        // What: `at` is the byte position the first letter or digit was found at.
        // Why: `find` counts bytes, and the text is cut at byte positions throughout.
        Some(at) => at,
        // What: no letter and no digit is here, so the text answers the empty word.
        // Why: a name followed by nothing but a backtick and a line end has its verb on the next line.
        None => return "",
    };
    // What: `end` is where that word ends, which is the first character that is neither a letter nor a digit.
    // Why: `print` is asked about as a whole word, so `prints` and `printing` are its own entries in the list.
    let end: usize =
        match text[start..].find(|character: char| return !character.is_ascii_alphanumeric()) {
            Some(offset) => start + offset,
            // What: the word runs to the end of the text.
            // Why: the last word of a line is a word like any other.
            None => text.len(),
        };
    return &text[start..end];
}

/// What:
/// `fn the_word_that_follows(lines: &[&str], index: usize, after_the_name: usize) -> &str`
/// is the word a reader meets right after a sibling's name,
/// on that name's own line or,
/// when the name ends its line,
/// on the next line that holds one,
/// and `<'lines>` is how long the answer lives:
/// the word is a slice of one of those lines,
/// so it is readable exactly as long as they are.
/// Why:
/// The README and the doc comments break their lines at word boundaries,
/// so a name and the printing word after it can stand on two lines:
/// reading only the name's own line would miss the sentence a wrap split.
/// A source line begins with `///` or `//`,
/// which is stripped before the next line's first word is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWordThatFollows = (lines: string[], index: number, afterTheName: number): string => theFirstWord(lines[index].slice(afterTheName)) || lines.slice(index + 1).map((one) => one.replace(/^[\s/]+/, '')).map(theFirstWord).find((one) => one !== '')
/// ```
fn the_word_that_follows<'lines>(
    lines: &'lines [&'lines str],
    index: usize,
    after_the_name: usize,
) -> &'lines str {
    // What: `on_that_line` is the rest of the line the name stands on, from the name's end.
    // Why: the usual sentence has its printing word right there.
    let on_that_line: &str = &lines[index][after_the_name..];
    // What: `word` is the first word of that rest, or the empty text when the name ends the line.
    // Why: the empty answer is what sends the reading to the next line.
    let word: &str = the_first_word(on_that_line);
    if !word.is_empty() {
        return word;
    }
    // What: `next` is the number of the line after the name's own, which is raised one line at a time.
    // Why: a blank line and a line of punctuation hold no word, so the first line that does is the one asked about.
    let mut next: usize = index + 1;
    while next < lines.len() {
        // What: `without_markers` is that line with its comment markers and indentation taken off.
        // Why: a source line's first characters are `///`, `//!` or `//`, which are not the word a person reads first.
        let without_markers: &str = lines[next].trim_start_matches(|character: char| {
            return character == '/' || character.is_whitespace();
        });
        // What: `next_word` is that line's first word, or the empty text when it holds none.
        // Why: a line of a fenced code block holds punctuation and no word.
        let next_word: &str = the_first_word(without_markers);
        if !next_word.is_empty() {
            return next_word;
        }
        next += 1;
    }
    return "";
}

/// What:
/// `fn findings_in(name: &str, text: &str) -> Vec<String>` is the `path:line` of every sentence of one document
/// that names a sibling shadow crate and then says what that crate prints,
/// each with what the line says and where the sibling's own answer is.
/// Why:
/// A message that names the line is what a person mends,
/// and a bare "found" would make them search the file for the sentence the message already holds;
/// the sibling's README path is what the sentence becomes,
/// because what a sibling prints is that sibling's page to say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const findingsIn = (name: string, text: string): string[] => text.split('\n').flatMap((line, index) => OTHER_SHADOWS.flatMap((other) => placesOf(line, other).filter((at) => THE_WORDS_THAT_SAY_WHAT_A_PROGRAM_PRINTS.includes(theWordThatFollows(lines, index, at).toLowerCase())).map((at) => `${name}:${index + 1} names ${other} and says what it prints`)))
/// ```
fn findings_in(
    name: &str,
    text: &str,
) -> Vec<String> {
    // What: `lines` is the document split at its line ends, one entry per line, which the line numbers count.
    // Why: a finding names the line a person opens, so the reading counts lines rather than characters.
    let lines: Vec<&str> = text.lines().collect();
    // What: `found` is the list of findings this document gives, one entry per sentence that says what a sibling prints.
    // Why: the control fails with every one of them, so a mended line is not hidden behind an unmended one.
    let mut found: Vec<String> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        // What: `other` is one of the three sibling crates, asked about in every line of the document.
        // Why: a document may mention more than one of them.
        for other in OTHER_SHADOWS {
            // What: `searched` is the byte position the search for that name goes on from.
            // Why: a line may name the same crate twice.
            let mut searched: usize = 0;
            while let Some(at) = line[searched..].find(other) {
                // What: `after_the_name` is the byte position the name ends at, which is where the next word begins.
                // Why: the printing word that follows the name is what makes the sentence a statement about that crate.
                let after_the_name: usize = searched + at + other.len();
                // What: `word` is the word a reader meets right after the name.
                // Why: the list above holds the words that say the sentence is about what that crate prints.
                let word: &str = the_word_that_follows(&lines, index, after_the_name);
                if THE_WORDS_THAT_SAY_WHAT_A_PROGRAM_PRINTS
                    .iter()
                    .any(|one| return one.eq_ignore_ascii_case(word))
                {
                    // What: `found.push(...)` appends one finding, naming the line and the sibling's own README.
                    // Why: a person mending it needs the path the sentence becomes, not only the path it sits in.
                    found.push(format!(
                        "{name}:{number} names `{other}` and says what it prints (`{word}`), which is that shadow's README to say: `package/{other}/cli/README.md`",
                        number = index + 1,
                    ));
                }
                searched = after_the_name;
            }
        }
    }
    return found;
}

/// What:
/// `fn files_below_that_end_in(folder: &Path, shown_as: &str, suffix: &str) -> Vec<String>` is every file below
/// `folder` whose name ends in `suffix`,
/// each named as `shown_as` and the path below it,
/// sorted.
/// Why:
/// The ban reads a written-out list of files because `include_str!` takes a literal path,
/// and this walk is the folder's own answer,
/// so a file added or removed without the list being changed fails a test rather than being read by nothing.
/// The suffix is the caller's because three folders are read and they do not hold one kind of file:
/// `src/` and `tests/` hold Rust,
/// and `doc/` holds pages beside the transcripts and probe sources it keeps as evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesBelowThatEndIn(folder: string, shownAs: string, suffix: string): string[] {
///   const found: string[] = []; const pending: [string, string][] = [[folder, shownAs]]
///   while (pending.length > 0) { const [path, shown] = pending.pop()!; for (const entry of readdirSync(path, { withFileTypes: true })) { const one = `${shown}/${entry.name}`; if (entry.isDirectory()) pending.push([join(path, entry.name), one]); else if (entry.name.endsWith(suffix)) found.push(one) } }
///   return found.sort()
/// }
/// ```
fn files_below_that_end_in(
    folder: &Path,
    shown_as: &str,
    suffix: &str,
) -> Vec<String> {
    // What: `found` is the list of files this walk answers, one entry per file of the kind asked for.
    // Why: it is compared whole with the list the ban was written with.
    let mut found: Vec<String> = Vec::new();
    // What: `pending` is the stack of folders still to read, each with the name a person gives it.
    // Why: a loop over a stack reads a deep tree without one call per folder waiting on another.
    let mut pending: Vec<(PathBuf, String)> = vec![(folder.to_path_buf(), shown_as.to_string())];
    while let Some((path, shown)) = pending.pop() {
        // What: `entries` is the folder's own list of what stands in it.
        // Why: the folder is read once here, so nothing in it is skipped or read twice.
        let entries: std::fs::ReadDir = std::fs::read_dir(&path)
            .expect("the folder a file of this crate sits in is one this control reads");
        for next in entries {
            // What: `entry` is one thing standing in that folder, which is a file or a folder.
            // Why: a file ending in the suffix asked for is one of the kind, and a folder is read in turn.
            let entry: std::fs::DirEntry = next.expect("an entry of the folder is read");
            // What: `file_name` is that entry's own name, with nothing before it.
            // Why: the folder's path is already held beside it, so only the name is added to it.
            let file_name: String = entry.file_name().to_string_lossy().into_owned();
            // What: `child` is the entry's path, which the next read of a folder is given.
            // Why: reading a folder needs the whole path, not its name.
            let child: PathBuf = entry.path();
            // What: `child_name` is how a person opens that entry, which is the folder's name and the entry's.
            // Why: a finding names the path a person types, so the name the walk started with is kept.
            let child_name: String = format!("{shown}/{file_name}");
            if child.is_dir() {
                pending.push((child, child_name));
                continue;
            }
            if file_name.ends_with(suffix) {
                found.push(child_name);
            }
        }
    }
    found.sort();
    return found;
}

/// What:
/// `fn no_document_of_this_crate_says_what_a_sibling_shadow_prints()` is the ban itself over the README,
/// every source file,
/// every test file and every page of this crate.
/// Why:
/// A sentence about a sibling's output is true only until that sibling changes,
/// and no check of this crate reads a sibling's source,
/// so the sentence belongs in the sibling's own README,
/// which this crate names by path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no document of this crate says what a sibling shadow prints', () => {
///   const found = [THE_README, ...THE_SOURCES, ...THE_TESTS, ...THE_PAGES].flatMap(([name, text]) => findingsIn(name, text))
///   assert(found.length === 0, found.join('\n'))
/// })
/// ```
#[test]
fn no_document_of_this_crate_says_what_a_sibling_shadow_prints() {
    // What: `documents` is the README, every source file, every test file and every page, each with the path a
    // person opens it by.
    // Why: they are one reading, so the failure count is the whole crate's and not one folder's.
    let documents: Vec<(&str, &str)> = [THE_README]
        .into_iter()
        .chain(THE_SOURCES.iter().copied())
        .chain(THE_TESTS.iter().copied())
        .chain(THE_PAGES.iter().copied())
        .collect();
    // What: `found` is every sentence of them that says what a sibling shadow crate prints.
    // Why: the assertion below answers all of them at once, each with its own line.
    let mut found: Vec<String> = Vec::new();
    for (name, text) in &documents {
        found.extend(findings_in(name, text));
    }
    assert!(
        found.is_empty(),
        "{} sentence(s) of this crate's documents say what another shadow crate prints.\n\
         What another shadow prints is that shadow's own README to say, named by its path.\n\
         This crate's documents say what its own refused start prints, and no more:\n{}",
        found.len(),
        found.join("\n"),
    );
}

/// What:
/// `fn every_source_file_of_this_crate_is_one_the_ban_reads()` holds the list the ban was written with to the files
/// the crate's `src` folder holds.
/// Why:
/// `include_str!` takes a literal path,
/// so a source file added to the crate is read by nothing until it is named;
/// this test is what makes forgetting a red on the day it is forgotten,
/// and it takes a removed file out of the list the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every source file of this crate is one the ban reads', () => {
///   assert.deepEqual(filesBelowThatEndIn('src', 'src', '.rs'), THE_SOURCES.map(([one]) => one))
/// })
/// ```
#[test]
fn every_source_file_of_this_crate_is_one_the_ban_reads() {
    // What: `folder` is the crate's `src` folder, which the build's own manifest folder is asked for.
    // Why: a test runs from a build folder, so the crate's folder is read from what the compiler was given.
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(THE_SOURCES_FOLDER);
    // What: `found` is the folder's own list of source files, sorted, each with the path a person opens it by.
    // Why: it is the answer the written-out list has to equal.
    let found: Vec<String> = files_below_that_end_in(&folder, THE_SOURCES_FOLDER, A_RUST_SUFFIX);
    // What: `listed` is the ban's list of sources, in the same shape and order.
    // Why: the two are compared whole, so both an extra file and a missing one are told apart.
    let listed: Vec<String> = THE_SOURCES
        .iter()
        .map(|pair| return pair.0.to_string())
        .collect();
    assert_eq!(
        found, listed,
        "the ban reads the source files it names, so a source file added to the crate is named there too, and one removed is taken out",
    );
}

/// What:
/// `fn every_test_file_of_this_crate_is_one_the_ban_reads()` holds the list of test files the ban reads
/// to the files the crate's `tests` folder holds,
/// this control's own file taken out of both.
/// Why:
/// `include_str!` takes a literal path,
/// so a test file added to the crate is read by nothing until it is named;
/// this test is what makes forgetting a red on the day it is forgotten,
/// and it takes a removed file out of the list the same way.
/// This control's own file is the one file the two are not asked about,
/// because it spells the words the ban searches for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every test file of this crate is one the ban reads', () => {
///   const onDisk = filesBelowThatEndIn('tests', 'tests', '.rs').filter((one) => one !== THIS_CONTROLS_OWN_FILE)
///   assert.deepEqual(onDisk, THE_TESTS.map(([one]) => one))
/// })
/// ```
#[test]
fn every_test_file_of_this_crate_is_one_the_ban_reads() {
    // What: `folder` is the crate's `tests` folder, read from the manifest folder the build gave this run.
    // Why: a test runs from a build folder, so the crate's own folder is the only place the files are.
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(THE_TESTS_FOLDER);
    // What: `found` is the folder's own list of test files, sorted, with this control's own file taken out.
    // Why: it is the answer the written-out list has to equal.
    let found: Vec<String> = files_below_that_end_in(&folder, THE_TESTS_FOLDER, A_RUST_SUFFIX)
        .into_iter()
        .filter(|one| return one != THIS_CONTROLS_OWN_FILE)
        .collect();
    // What: `listed` is the ban's list of test files, in the same shape and order.
    // Why: the two are compared whole, so both an extra file and a missing one are told apart.
    let listed: Vec<String> = THE_TESTS
        .iter()
        .map(|pair| return pair.0.to_string())
        .collect();
    assert_eq!(
        found, listed,
        "the ban reads the test files it names, so a test file added to the crate is named there too, and one removed is taken out; this control's own file is excepted on both sides because it spells the words the ban searches for",
    );
}

/// What:
/// `fn every_page_under_doc_is_one_the_ban_reads_or_a_dated_read_it_names()` holds the pages the ban reads and the
/// dated reads it leaves out,
/// together,
/// to the pages the crate's `doc` folder holds.
/// Why:
/// `include_str!` takes a literal path,
/// so a page added to `doc/` is read by nothing until it is named in one of the two lists;
/// this test is what makes forgetting a red on the day it is forgotten,
/// and it takes a removed page out of the lists the same way.
/// The two lists are compared together because a page is either read or named as a record,
/// and a page in neither is the gap the read of `0.2.3-alpha.9` found at its L-1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every page under doc is one the ban reads or a dated read it names', () => {
///   assert.deepEqual(filesBelowThatEndIn('doc', 'doc', '.md'), [...THE_PAGES.map(([one]) => one), ...THE_DATED_READS].sort())
/// })
/// ```
#[test]
fn every_page_under_doc_is_one_the_ban_reads_or_a_dated_read_it_names() {
    // What: `folder` is the crate's `doc` folder, read from the manifest folder the build gave this run.
    // Why: a test runs from a build folder, so the crate's own folder is the only place the pages are.
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(THE_PAGES_FOLDER);
    // What: `found` is the folder's own list of pages, sorted.
    // Why: it is the answer the two written lists together have to equal.
    let found: Vec<String> = files_below_that_end_in(&folder, THE_PAGES_FOLDER, A_PAGE_SUFFIX);
    // What: `listed` is the pages the ban reads and the dated reads it leaves out, in one sorted list.
    // Why: the two are compared whole, so a page in neither list, and a name of a page that is gone, are told apart.
    let mut listed: Vec<String> = THE_PAGES
        .iter()
        .map(|pair| return pair.0.to_string())
        .chain(THE_DATED_READS.iter().map(|one| return one.to_string()))
        .collect();
    listed.sort();
    assert_eq!(
        found, listed,
        "every page under doc is either one the ban reads or a dated read it names, so a page added there is named in one of the two lists, and one removed is taken out",
    );
}
