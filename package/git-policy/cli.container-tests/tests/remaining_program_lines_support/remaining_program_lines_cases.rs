//! What:
//!  Named tests for the TypeScript cases that assert round eleven beside
//!  round thirteen.
//! Why:
//!  Each listed case replays its committed fixture through both rounds,
//!  including every loop iteration of the dependency shapes and unreadable
//!  lifted-library lists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts
//! ```

/// Import the runner that compares both captured readings.
use super::remaining_program_lines_runner::run_both_lines;

/// TypeScript test:
/// round 13 reads done when a program file names a lifted library's crate and
/// the manifest holds its line.
/// It also asserts round 11 reads done and names every library a file of the
/// program names.
#[test]
fn kept_line_when_program_names_library_both_rounds() {
    // What: One case name matching its folder in the captured corpus.
    // Why: The runner resolves the folder from this name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runCase('kept-line-when-program-names-library');
    // ```
    run_both_lines("kept-line-when-program-names-library");
}

/// TypeScript test:
/// round 13 does not read done when a program file names a lifted library's
/// crate and the manifest holds no line for it,
/// and the line names the library.
/// It also asserts round 11 does not read done and names the missing line.
#[test]
fn owed_line_when_program_names_library_both_rounds() {
    // What: The case whose program file names one library and whose manifest
    // omits its line.
    // Why: Both rounds must report the missing line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runCase('owed-line-when-program-names-library');
    // ```
    run_both_lines("owed-line-when-program-names-library");
}

/// TypeScript test:
/// round 13 does not read done when a lifted library's file names sysinfo,
/// no program file names it,
/// and the manifest holds sysinfo,
/// and the line names the crate the library took.
/// It also asserts round 11 reads done and every lifted library reads lifted.
#[test]
fn library_names_sysinfo_taken_line_both_rounds() {
    // What: The case where one library's file writes sysinfo while the
    // program's manifest still holds a sysinfo line.
    // Why: Round thirteen loses the line and round eleven reads the libraries
    // lifted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runCase('library-names-sysinfo-taken-line');
    // ```
    run_both_lines("library-names-sysinfo-taken-line");
}

/// TypeScript test:
/// round 13 reads done when a program file names serde_json and the manifest
/// holds it.
/// It also asserts round 11 reads done.
#[test]
fn program_names_serde_json_both_rounds() {
    // What: The case where a program file writes a crate on neither side of
    // the split.
    // Why: Neither round names that crate as a finding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runCase('program-names-serde-json');
    // ```
    run_both_lines("program-names-serde-json");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a
/// dependency line in any of the thirteen captured shapes,
/// and the line names the crate.
/// It also asserts round 11 reads done for each shape.
#[test]
fn taken_shapes_both_rounds() {
    // What: The case folders for every manifest shape that writes the taken
    // crate,
    // in the TypeScript `TAKEN_SHAPES` order.
    // Why: Each shape must reach both rounds and fail round thirteen while
    // round eleven reads done.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const shape of TAKEN_SHAPES) await runCase(shape.caseName);
    // ```
    let case_names: [&str; 13] = [
        "taken-table-of-its-own",
        "taken-dev-dependencies-table",
        "taken-build-dependencies-table",
        "taken-target-dependencies-table",
        "taken-dotted-workspace",
        "taken-dotted-version",
        "taken-quoted-key",
        "taken-target-dev-dependencies-bare",
        "taken-target-build-dependencies-bare",
        "taken-target-dev-dependencies-table",
        "taken-target-build-dependencies-table",
        "taken-target-dev-dependencies-dotted",
        "taken-target-build-dependencies-quoted",
    ];
    for case_name in case_names {
        run_both_lines(case_name);
    }
}

/// TypeScript test:
/// round 13 reads done when a program file names a lifted library's crate and
/// the manifest holds its line as a table of its own,
/// a dotted key or a quoted key.
/// It also asserts round 11 reads done for each shape.
#[test]
fn library_shapes_both_rounds() {
    // What: The three case folders for each manifest shape that writes the
    // lifted library's own line.
    // Why: Each shape must reach both rounds and both must read done.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const shape of libraryShapesOf({ library: NAMED_LIBRARY })) await runCase(shape.caseName);
    // ```
    let case_names: [&str; 3] = [
        "library-shape-table",
        "library-shape-dotted",
        "library-shape-quoted",
    ];
    for case_name in case_names {
        run_both_lines(case_name);
    }
}

/// TypeScript test:
/// round 13 reads done when a commented-out table header and a header after a
/// `#` are the only places the crate stands.
/// It also asserts round 11 reads done.
#[test]
fn commented_shape_both_rounds() {
    // What: The case where sysinfo appears only in manifest comments.
    // Why: Neither round may report the commented crate as a dependency.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runCase('commented-shape');
    // ```
    run_both_lines("commented-shape");
}

/// TypeScript test:
/// round 13 reads not done once when the crate stands in a deeper table,
/// `[dependencies.sysinfo.features]`.
/// It also asserts round 11 reads done.
#[test]
fn deeper_shape_both_rounds() {
    // What: The case where sysinfo appears as a table and as a table below it.
    // Why: Round thirteen must name it once while round eleven reads done.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runCase('deeper-shape');
    // ```
    run_both_lines("deeper-shape");
}

/// TypeScript test:
/// round 13 reads done when the crate stands only in a `[workspace.dependencies]`
/// table and in a `[package.metadata]` table.
/// It also asserts round 11 reads done.
#[test]
fn workspace_and_metadata_shape_both_rounds() {
    // What: The case where sysinfo stands only in tables that are not the
    // program's dependency tables.
    // Why: Neither round treats those tables as program dependency lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runCase('workspace-and-metadata-shape');
    // ```
    run_both_lines("workspace-and-metadata-shape");
}

/// TypeScript test:
/// round 13 does not read done when the list of lifted libraries is missing or
/// is not JSON,
/// and prints its refusal.
/// It also asserts round 11 does not read done with its own refusal.
#[test]
fn unreadable_lifted_lists_both_rounds() {
    // What: The two case folders where the list of lifted libraries cannot be
    // read.
    // Why: Both rounds must report the no-lift refusal from the same tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const broken of UNREADABLE_LISTS) await runCase(broken.caseName);
    // ```
    let case_names: [&str; 2] = ["list-missing", "list-not-json"];
    for case_name in case_names {
        run_both_lines(case_name);
    }
}

/// TypeScript test:
/// round 13 does not read done when the list of lifted libraries names no
/// library,
/// because an empty list proves nothing.
/// It also asserts round 11 does not read done naming the empty list.
#[test]
fn empty_lifted_list_both_rounds() {
    // What: The case whose lifted-library list is an empty array.
    // Why: Both rounds must refuse the empty list rather than read done.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runCase('list-empty');
    // ```
    run_both_lines("list-empty");
}
