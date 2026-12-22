//! What:
//!  Round five library standing captured cases.
//! Why:
//!  Every captured case keeps a Rust test of its own over the durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run_case(caseName);
//! ```

/// Import the reference case runner.
use super::split_round_five_runner::run_case;

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-where-a-library-stands.unit.test.ts`:
/// `round 5 does not read done when a lifted library's file names a library the order puts below its own`.
#[test]
fn round_five_standing_below() {
    run_case("round-five-standing-below");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-where-a-library-stands.unit.test.ts`:
/// `round 5 reads done when every library the plan lifts stands as a package, and counts every file of theirs`.
#[test]
fn round_five_standing_every_library() {
    run_case("round-five-standing-every-library");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-where-a-library-stands.unit.test.ts`:
/// `round 5 reads a crate name the plan folds into the program as the program, never as a library`.
#[test]
fn round_five_standing_folded() {
    run_case("round-five-standing-folded");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-where-a-library-stands.unit.test.ts`:
/// `round 5 does not read done when a library file still stands under the crate's src and names the program`.
#[test]
fn round_five_standing_in_the_crate() {
    run_case("round-five-standing-in-the-crate");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-where-a-library-stands.unit.test.ts`:
/// `round 5 reads a folder whose manifest does not stand as no package, and counts no file of it`.
#[test]
fn round_five_standing_no_manifest() {
    run_case("round-five-standing-no-manifest");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-where-a-library-stands.unit.test.ts`:
/// `round 5 does not read done when no library file stands in either place`.
#[test]
fn round_five_standing_none() {
    run_case("round-five-standing-none");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-where-a-library-stands.unit.test.ts`:
/// `round 5 reads done when a lifted library's file names its own crate and a library the order puts above its own`.
#[test]
fn round_five_standing_own_and_above() {
    run_case("round-five-standing-own-and-above");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-where-a-library-stands.unit.test.ts`:
/// `round 5 does not read done when a lifted library's file names the program crate`.
#[test]
fn round_five_standing_program() {
    run_case("round-five-standing-program");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-where-a-library-stands.unit.test.ts`:
/// `round 5 reads no file of a lifted package's uses folder, and follows no link in it`.
#[test]
fn round_five_standing_uses() {
    run_case("round-five-standing-uses");
}
