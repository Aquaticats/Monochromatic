//! What:
//!  Round thirteen's line behavior cases from the TypeScript unit test and
//!  the branch cases beside them.
//! Why:
//!  Each named TypeScript test and each extra branch keeps a named Rust test
//!  over its committed fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts
//! ```

/// Import the captured case runner.
use super::split_program_dependencies_runner::run_case;

/// TypeScript test:
/// round 13 reads done when a program file names a lifted library's crate and the manifest holds its line.
#[test]
fn kept_line_when_program_names_library() {
    run_case("kept-line-when-program-names-library");
}

/// TypeScript test:
/// round 13 does not read done when a program file names a lifted library's crate and the manifest holds no line for it,
/// and the line names the library.
#[test]
fn owed_line_when_program_names_library() {
    run_case("owed-line-when-program-names-library");
}

/// TypeScript test:
/// round 13 does not read done when a program file names the crate a lifted library took only in a comment,
/// and the line names the crate the library took.
#[test]
fn program_comment_names_taken_crate() {
    run_case("program-comment-names-taken-crate");
}

/// TypeScript test:
/// round 13 reads done when a program file's comment alone names a lifted library's crate and the manifest holds no line
/// for it.
#[test]
fn program_comment_names_library_owed() {
    run_case("program-comment-names-library-owed");
}

/// TypeScript test:
/// round 13 reads done when a lifted library's file names a crate only in a comment,
/// and no line is named as one the library took.
#[test]
fn library_comment_names_taken_crate() {
    run_case("library-comment-names-taken-crate");
}

/// TypeScript test:
/// round 13 does not read done when a program file names a lifted library's crate only in a comment,
/// and the line names the library as one no file of the program names.
#[test]
fn program_comment_names_library_line_unused() {
    run_case("program-comment-names-library-line-unused");
}

/// TypeScript test:
/// round 13 does not read done when a program file's code names path_bytes only and the manifest holds the bytes line a
/// lifted library took,
/// and the line names the crate the library took.
#[test]
fn program_path_bytes_only_taken_line() {
    run_case("program-path-bytes-only-taken-line");
}

/// TypeScript test:
/// round 13 reads done when a lifted library's file's code names path_bytes only and the manifest holds the bytes line,
/// and no line is named as one the library took.
#[test]
fn library_path_bytes_only_bytes_line() {
    run_case("library-path-bytes-only-bytes-line");
}

/// TypeScript test:
/// round 13 reads done when a program file's code names a module called path_monochromatic_<job> and nothing else of the
/// library's crate,
/// and the manifest holds no line for it.
#[test]
fn program_path_library_module_only_no_line() {
    run_case("program-path-library-module-only-no-line");
}

/// TypeScript test:
/// round 13 does not read done when a program file's code names a module called path_monochromatic_<job> and nothing else
/// of the library's crate,
/// and the line names the library as one no file of the program names.
#[test]
fn program_path_library_module_only_line_unused() {
    run_case("program-path-library-module-only-line-unused");
}

/// TypeScript test:
/// round 13 does not read done when a lifted library's file names sysinfo,
/// no program file names it,
/// and the manifest holds sysinfo,
/// and the line names the crate the library took.
#[test]
fn library_names_sysinfo_taken_line() {
    run_case("library-names-sysinfo-taken-line");
}

/// TypeScript test:
/// round 13 reads done when a program file names serde_json and the manifest holds it.
#[test]
fn program_names_serde_json() {
    run_case("program-names-serde-json");
}

/// TypeScript test:
/// round 13 does not read done when a line names a lifted library no file of the program names.
#[test]
fn unused_library_line() {
    run_case("unused-library-line");
}

/// TypeScript test:
/// round 13 does not read done when the program's manifest lost the binstall metadata step 11 keeps.
#[test]
fn binstall_gone() {
    run_case("binstall-gone");
}

/// TypeScript test:
/// round 13 reads done when the manifest names every section step 11 keeps,
/// and says what it did not read.
#[test]
fn binstall_stands() {
    run_case("binstall-stands");
}

/// Extra branch:
/// round 13 names two files of the program that name one library.
#[test]
fn two_program_files_name_library() {
    run_case("two-program-files-name-library");
}

/// Extra branch:
/// round 13 names both libraries that took sysinfo in line order.
#[test]
fn both_libraries_name_sysinfo() {
    run_case("both-libraries-name-sysinfo");
}

/// Extra branch:
/// round 13 joins two lost dependency lines with semicolons.
#[test]
fn two_lines_to_lose() {
    run_case("two-lines-to-lose");
}
