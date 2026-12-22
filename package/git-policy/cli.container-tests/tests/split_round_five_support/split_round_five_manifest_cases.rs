//! What:
//!  Round five manifest captured cases.
//! Why:
//!  Every captured case keeps a Rust test of its own over the durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run_case(caseName);
//! ```

/// Import the reference case runner.
use super::split_round_five_runner::run_case;

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 reads done when a lifted library's manifest lists a library the order puts above its own`.
#[test]
fn round_five_manifest_above() {
    run_case("round-five-manifest-above");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 reads a package folder with sources and no manifest as not there, as it did before`.
#[test]
fn round_five_manifest_absent() {
    run_case("round-five-manifest-absent");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 does not read done when a lifted library's file writes `use monochromatic_git_policy_cli as program;` and reaches `program::a::B``.
#[test]
fn round_five_manifest_alias() {
    run_case("round-five-manifest-alias");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 does not read done when a lifted library's file names the program only by a bare `use monochromatic_git_policy_cli;``.
#[test]
fn round_five_manifest_bare_use() {
    run_case("round-five-manifest-bare-use");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 does not read done when a lifted library's manifest lists a library the order puts below its own`.
#[test]
fn round_five_manifest_below() {
    run_case("round-five-manifest-below");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 reads done when an entry of another crate closes its inline table on its line or lists its features over several lines in a table of its own`.
#[test]
fn round_five_manifest_closes_on_its_line() {
    run_case("round-five-manifest-closes-on-its-line");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 does not read done when a lifted library's manifest lists the program in `[dev-dependencies]` only`.
#[test]
fn round_five_manifest_dev() {
    run_case("round-five-manifest-dev");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 does not read done when a lifted library's file writes `extern crate monochromatic_git_policy_cli as program;` and the manifest lists the program`.
#[test]
fn round_five_manifest_extern() {
    run_case("round-five-manifest-extern");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 reads done when a lifted library's manifest lists a crate whose name only begins with the program's`.
#[test]
fn round_five_manifest_fuzz() {
    run_case("round-five-manifest-fuzz");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 does not read done when a lifted library's manifest lists the program under its own name in `[dependencies]``.
#[test]
fn round_five_manifest_own_name() {
    run_case("round-five-manifest-own-name");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 does not read done when a lifted library's manifest lists the program under another key with its `package``.
#[test]
fn round_five_manifest_renamed() {
    run_case("round-five-manifest-renamed");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 does not read done when a lifted library's manifest renames the program as `program` and the file writes `program::a::B``.
#[test]
fn round_five_manifest_renamed_file() {
    run_case("round-five-manifest-renamed-file");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 does not read done when the shared entry a `workspace = true` key points at is spread over several lines`.
#[test]
fn round_five_manifest_shared_spans_lines() {
    run_case("round-five-manifest-shared-spans-lines");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 does not read done when a lifted library's manifest spreads the entry that renames the program over several lines`.
#[test]
fn round_five_manifest_spans_lines() {
    run_case("round-five-manifest-spans-lines");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
/// `round 5 does not read done when a lifted library's manifest lists the program under a key written `workspace = true`, whose shared entry holds its `package``.
#[test]
fn round_five_manifest_workspace() {
    run_case("round-five-manifest-workspace");
}
