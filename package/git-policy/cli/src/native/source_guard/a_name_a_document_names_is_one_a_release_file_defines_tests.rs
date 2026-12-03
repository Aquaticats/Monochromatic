//! What:
//!  The names a list the two release documents point a reader at holds,
//!  each held to the release file that defines it,
//!  and the names the two documents no longer say,
//!  which no release file defines.
//! Why:
//!  Both documents name the function behind a sentence so a reader can open it,
//!  and a split that moves a function leaves the sentence naming one nothing holds:
//!  `SPEC.md` named `weigh_the_holders`,
//!  which `420f1a8050` moved out of `the_acts_shapes_and_endings.rs`,
//!  and both documents named `the_failed_acts_line_of_the_live_slot`,
//!  which `039e1da3ad` added and `0b1f8f0121` dissolved back into `the_failed_acts_line_of_a_slot`
//!  (issue 6822,
//!  finding L7 of the second-pass read of `0.6.1-alpha.59`).
//!  A name a document gives is a promise that the file it names beside the name answers it,
//!  and no scan of the sources reads a promise the sources broke.
//!  The first list is a list and not every name the two documents write:
//!  the documents name some 380 names of three or more words,
//!  28 of which a search of 2026-12-02 found in no release file,
//!  so the control is named for the list it holds,
//!  and the names it must answer are the ones a round read.
//!  What a file would have to look like to be missed:
//!  this control reads the two release documents and this crate's release sources,
//!  so a name a module's own doc gives is no finding here,
//!  and neither is a name in a record under `doc/`,
//!  whose own rule (`AGENTS.md` rule `WR6`) keeps a moved identifier with a note beside it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const entry of THE_WORDS_THE_DOCUMENTS_POINT_AT) {
//!   expect(theDocument(entry.document)).toContain(`\`${entry.word}\``);
//!   expect(sourceText(entry.defined_in)).toContain(`fn ${entry.word}(`);
//! }
//! for (const entry of THE_NAMES_NO_RELEASE_FILE_DEFINES) {
//!   expect(DOCUMENTS.some((text) => text.includes(entry.retired))).toBe(false);
//!   expect(codeLinesNaming([entry.retired])).toEqual([]);
//! }
//! ```

use super::release_sources_in;
use super::source_scan_tests;

/// The two documents that carry what a person reads before they run a removal,
/// each as the path from this crate's own folder.
const THE_RELEASE_DOCUMENTS: &[&str] = &["README.md", "SPEC.md"];

/// What:
///  `AWordADocumentPointsAt` is one name a list of names the release documents write holds,
///  with the document that writes it
///  and the release file whose `fn` line defines it.
/// Why:
///  The three are what the promise is:
///  a reader who opens the document,
///  searches the sources for the name,
///  and finds it in the file the sentence names beside it.
struct AWordADocumentPointsAt {
    /// The document,
    /// as the path from this crate's folder.
    document: &'static str,
    /// The name,
    /// as the document writes it inside backticks.
    word: &'static str,
    /// The release file under `src/native` that must define it.
    defined_in: &'static str,
}

/// What:
///  `ANameNoReleaseFileDefines` is one name a release document once sent a reader to,
///  which no release file defines any more,
///  with the name that stands where it did
///  and what would put the retired one back.
/// Why:
///  A name that a document stops saying is the mend of this finding,
///  and a name that comes back into the source is a new promise that needs its own reading;
///  an entry that names both ends fails whichever half changes.
struct ANameNoReleaseFileDefines {
    /// The name the document wrote until the mend the entry records.
    retired: &'static str,
    /// The name that stands where it did.
    stands_instead: &'static str,
    /// Why it is retired,
    /// and what removes the entry.
    why: &'static str,
}

/// What:
///  The names the two documents point a reader at,
///  each with the file that must answer it.
/// Why:
///  The three entries are the finding's own claims:
///  the weighing's first half reads the pair the request names a holder by,
///  the weighing adds the never-end set's half to it,
///  and the two words' read names the whole question a word asks rather than the live receipts folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WORDS_THE_DOCUMENTS_POINT_AT: Array<AWordADocumentPointsAt> = [
///   { document: 'SPEC.md', word: 'the_tasks_the_act_weighs', definedIn: 'worktree_clone_forced_removal/the_tasks_the_act_weighs.rs' },
/// ];
/// ```
const THE_WORDS_THE_DOCUMENTS_POINT_AT: &[AWordADocumentPointsAt] = &[
    AWordADocumentPointsAt {
        document: "SPEC.md",
        word: "the_tasks_the_act_weighs",
        defined_in: "worktree_clone_forced_removal/the_tasks_the_act_weighs.rs",
    },
    AWordADocumentPointsAt {
        document: "SPEC.md",
        word: "the_weighing_the_act_makes",
        defined_in: "worktree_clone_forced_removal/the_weighing_the_act_makes.rs",
    },
    AWordADocumentPointsAt {
        document: "SPEC.md",
        word: "the_failed_acts_line_of_a_slot",
        defined_in: "worktree_clone_removal_proof_and_plan/the_failed_acts_receipt_line.rs",
    },
    AWordADocumentPointsAt {
        document: "README.md",
        word: "the_failed_acts_line_of_a_slot",
        defined_in: "worktree_clone_removal_proof_and_plan/the_failed_acts_receipt_line.rs",
    },
];

/// What:
///  The names the two documents no longer say,
///  the name or the control that stands where each did,
///  and what would put the retired one back.
/// Why:
///  This is the ban the mend put in place,
///  and a name that comes back into a document or into the sources is the finding again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NAMES_NO_RELEASE_FILE_DEFINES: Array<ANameNoReleaseFileDefines> = [
///   { retired: 'weigh_the_holders', standsInstead: 'the_tasks_the_act_weighs', why: '420f1a8050 moved it' },
/// ];
/// ```
const THE_NAMES_NO_RELEASE_FILE_DEFINES: &[ANameNoReleaseFileDefines] = &[
    ANameNoReleaseFileDefines {
        retired: "weigh_the_holders",
        stands_instead: "the_tasks_the_act_weighs",
        why: "the function was `the_acts_shapes_and_endings.rs`'s until 420f1a8050 moved the weighing into its own file, so a name put back into the sources or into either document sends a reader to a function nothing defines",
    },
    ANameNoReleaseFileDefines {
        retired: "the_failed_acts_line_of_the_live_slot",
        stands_instead: "the_failed_acts_line_of_a_slot",
        why: "039e1da3ad added this wrapper for the two words' read and 0b1f8f0121 dissolved it back into the function it called, so a name put back sends a reader to a function nothing defines",
    },
    ANameNoReleaseFileDefines {
        retired: "integrate_and_push_awaiting",
        stands_instead: "reconcile_divergent_push_awaiting",
        why: "the awaited reconcile is `reconcile_divergent_push_awaiting` in `push/auto_push_reconcile_awaiting.rs`, and `integrate_and_push` in `push/auto_push_reconcile.rs` is the route a command takes onto the runtime, so a name put back sends a reader to a function nothing defines",
    },
    ANameNoReleaseFileDefines {
        retired: "run_coordinated_action",
        stands_instead: "the_end_of_the_run",
        why: "the status of a coordinated run is answered by `the_end_of_the_run` in `lock/index_writer_forward_after_the_run.rs`, which raises Git's own signal through `end_as_git_ended`, so a name put back sends a reader to a function nothing defines",
    },
    ANameNoReleaseFileDefines {
        retired: "two_releases_write_one_unit_text_naming_the_link",
        stands_instead: "a_release_change_of_every_kind_changes_no_unit_text",
        why: "the control of the four ways a release changes is `a_release_change_of_every_kind_changes_no_unit_text` in `service/service_provision_tests.rs`, so a name put back sends a reader to a control no file bears",
    },
    ANameNoReleaseFileDefines {
        retired: "a_release_change_moves_the_link_and_asks_the_manager_nothing",
        stands_instead: "a_moved_program_moves_only_the_link",
        why: "the control that moves the link of an upgrade and leaves the installation one the manager read is `a_moved_program_moves_only_the_link` in `service/service_provision_tests.rs`, so a name put back sends a reader to a control no file bears",
    },
    ANameNoReleaseFileDefines {
        retired: "an_installation_whose_link_names_another_program_is_not_in_place",
        stands_instead: "units_are_in_place_only_when_they_match_and_the_socket_exists",
        why: "`in_place` reads no link, so no control could bear that name: it answers about the unit texts, the record of what the manager was told, the earlier releases' units and the socket, and `units_are_in_place_only_when_they_match_and_the_socket_exists` pins those",
    },
    ANameNoReleaseFileDefines {
        retired: "a_link_naming_a_removed_program_is_pointed_at_this_program",
        stands_instead: "a_machine_carrying_either_earlier_releases_template_is_brought_over_without_a_reload",
        why: "the pointer the earlier releases named is written by `point_earlier_releases_pointer` and read back by `a_machine_carrying_either_earlier_releases_template_is_brought_over_without_a_reload` in `service/service_provision_tests.rs`, so a name put back sends a reader to a control no file bears",
    },
];

/// What:
///  `a_name_a_release_file_defines(word, defined_in)` answers whether the file
///  `defined_in` names has a line that defines `word`.
///  `bool` is the yes or no this answer is
///  (the siblings a reader might expect are `Option<String>`,
///  which would carry the line,
///  and `usize`,
///  which would count them).
/// Why:
///  The line is what a reader searches for,
///  and a name that is only mentioned in a `use` list or a comment is no definition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aNameAReleaseFileDefines(word: string, definedIn: string): boolean {
///   const text = sourceText(definedIn);
///   return text.includes(`fn ${word}(`) || text.includes(`fn ${word}<`);
/// }
/// ```
fn a_name_a_release_file_defines(
    word: &str,
    defined_in: &str,
) -> bool {
    // What: the one file's text, read on its own so this check holds one file at a time.
    // Why:  the tree's 46 MB of sources is never held together (issue 6598).
    let text: String = source_scan_tests::source_text(defined_in);
    // What: the two shapes a definition takes here: the parenthesis straight after the name, or a generic list's
    //       `<` where the parenthesis would be.
    // Why:  a definition written `fn the_weighing_the_act_makes<Read>(` is still the definition a reader searches
    //       for, and a check that demanded `(` passed over two of the three words when this control first ran red on
    //       the rented machine.
    return text.contains(format!("fn {word}(").as_str())
        || text.contains(format!("fn {word}<").as_str());
}

/// What:
///  `the_document(path)` is the text of one of this crate's two release documents.
///  `String` is a growable owned text
///  (its siblings are `&str`,
///  a borrowed view of text someone else holds,
///  and `Vec<u8>`,
///  the same bytes with no promise that they are UTF-8).
/// Why:
///  Both checks read the same two files,
///  and a document that cannot be read must fail the check by name rather than pass as one with no findings.
///  `String` and not `&str` because the text is read here and nothing else owns it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDocument(path: string): string {
///   return readFileSync(join(manifestDir(), path), 'utf8');   // throws with the path
/// }
/// ```
fn the_document(path: &str) -> String {
    // What: the file's whole path, which is this crate's own folder with the name the caller gave below it.
    // Why:  a document is named from that folder, so no caller spells an absolute path and the two checks read the
    //       same file the crate ships.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = join(manifestDir(), path);
    // ```
    let file: std::path::PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    // What: the text, or a panic that names the file and the operating system's own answer.
    // Why:  a document this check cannot read must fail the check rather than pass as one with no findings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(file, 'utf8');   // throws, naming the path
    // ```
    return match std::fs::read_to_string(file.as_path()) {
        Ok(text) => text,
        Err(error) => panic!("{path} could not be read: {error}"),
    };
}

/// What:
///  `the_release_code_lines_naming(names)` is every code line of a release source
///  that writes one of `names`,
///  as `(file, line)`.
///  `Vec<(String, String)>` is a growable list of pairs,
///  in the order the walk met them
///  (its siblings are `Vec<String>`,
///  which would lose the line,
///  and `BTreeMap`,
///  which would keep one line per name).
/// Why:
///  A retired name is a name no other use shares,
///  so the line that writes it is a finding wherever it stands,
///  and each file is read on its own so the walk holds one file at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReleaseCodeLinesNaming(names: string[]): Array<[string, string]> {
///   const found: Array<[string, string]> = [];
///   for (const path of releaseSourcesIn(sourceRoot(), realRoots())) {
///     for (const line of codeLines(sourceText(path)).split('\n')) {
///       if (names.some((name) => line.includes(name))) found.push([path, line.trim()]);
///     }
///   }
///   return found;
/// }
/// ```
fn the_release_code_lines_naming(names: &[&str]) -> Vec<(String, String)> {
    // What: every release source's `/`-separated identity, through the one walk of the folder.
    // Why:  a module under `#[cfg(test)]` is no release code, and the walk tells them apart by declaration.
    let paths: Vec<String> = release_sources_in(
        source_scan_tests::source_root().as_path(),
        source_scan_tests::real_roots().as_slice(),
    )
    .expect("this crate's release sources");
    let mut found: Vec<(String, String)> = Vec::new();
    for path in paths {
        // What: this one file's text, read on its own and dropped before the next file.
        // Why:  a control that looks for a needle holds one file's text alone (issue 6598).
        let text: String = source_scan_tests::source_text(path.as_str());
        // What: the same file's code, which is its text without its comment lines.
        // Why:  no comment defines a function, and a doc that names one the file no longer holds is no definition.
        let code: String = source_scan_tests::code_lines(text.as_str());
        for line in code.lines() {
            if !names.iter().any(|name| return line.contains(*name)) {
                continue;
            }
            found.push((path.clone(), String::from(line.trim())));
        }
    }
    return found;
}

/// Every word of the list the documents point a reader at is written by the document and defined by the file beside it.
#[test]
fn every_word_of_the_list_the_documents_point_a_reader_at_is_one_a_release_file_defines() {
    let mut findings: Vec<String> = Vec::new();
    for entry in THE_WORDS_THE_DOCUMENTS_POINT_AT {
        // What: the name as the document writes it, which is the word between backticks.
        // Why:  the path spelling `the_tasks_the_act_weighs.rs` is no name a reader can search the sources for, and
        //  a check that accepted it would pass on a document that never writes the name.
        let written: String = format!("`{}`", entry.word);
        if !the_document(entry.document).contains(written.as_str()) {
            findings.push(format!(
                "{} writes no {}: a reader following this sentence finds no name to look up",
                entry.document, written
            ));
        }
        if a_name_a_release_file_defines(entry.word, entry.defined_in) {
            continue;
        }
        findings.push(format!(
            "{} names {}, and src/native/{} defines no fn {}: a reader opens the file the sentence names and finds nothing there",
            entry.document, written, entry.defined_in, entry.word
        ));
    }
    assert_eq!(
        findings,
        Vec::<String>::new(),
        "a release document names a function that stands, in the file that stands"
    );
}

/// No release document and no release source names a name that is gone.
#[test]
fn no_release_document_and_no_release_source_names_a_name_that_is_gone() {
    let mut findings: Vec<String> = Vec::new();
    for entry in THE_NAMES_NO_RELEASE_FILE_DEFINES {
        for document in THE_RELEASE_DOCUMENTS {
            if !the_document(document).contains(entry.retired) {
                continue;
            }
            findings.push(format!(
                "{document} still says {}, and {} stands instead: {}",
                entry.retired, entry.stands_instead, entry.why
            ));
        }
    }
    // What: the anchor's line, which proves the walk reached the tree the retired names are gone from.
    // Why:  a walk that listed no file would find no retired name and pass, and the anchor is one the tree must hold.
    let anchor: &str = "the_weighing_the_act_makes";
    let renamed: Vec<(String, String)> = {
        // What: a list with the retired names and the anchor, so one walk answers both questions.
        // Why:  the walk reads every release source once, and two walks would read the tree twice.
        let mut names: Vec<&str> = THE_NAMES_NO_RELEASE_FILE_DEFINES
            .iter()
            .map(|entry| return entry.retired)
            .collect();
        names.push(anchor);
        the_release_code_lines_naming(names.as_slice())
    };
    if !renamed
        .iter()
        .any(|(_file, line)| return line.contains(anchor))
    {
        findings.push(format!(
            "the walk found no release line naming {anchor}, so it read nothing of this crate's sources and its other answers mean nothing"
        ));
    }
    for (file, line) in renamed {
        if line.contains(anchor) {
            continue;
        }
        findings.push(format!(
            "src/native/{file} still writes `{line}`, a name no release file defines: a reader who looks it up finds nothing"
        ));
    }
    assert_eq!(
        findings,
        Vec::<String>::new(),
        "a name a document stops saying is one no release file defines"
    );
}
