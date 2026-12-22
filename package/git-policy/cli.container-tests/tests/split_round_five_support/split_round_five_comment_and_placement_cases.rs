//! What:
//!  Round five comment,
//!  placement and path-declared child captured cases.
//! Why:
//!  Every captured case keeps a Rust test of its own over the durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run_case(caseName);
//! ```

/// Import the reference case runner.
use super::split_round_five_runner::run_case;

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-lists-inside-block-comments.unit.test.ts`:
/// `round 5 reads a block comment inside a list as ending at its own close, so a comment that holds another writes no entry`.
#[test]
fn round_five_comment_block_holds_another() {
    run_case("round-five-comment-block-holds-another");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-lists-inside-block-comments.unit.test.ts`:
/// `round 5 reads a whole use list a block comment writes over several lines, with a `*` margin, as its entries`.
#[test]
fn round_five_comment_block_margin() {
    run_case("round-five-comment-block-margin");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-lists-inside-block-comments.unit.test.ts`:
/// `round 5 reads a list a block comment opens as that comment's own, and the real use after it as itself`.
#[test]
fn round_five_comment_block_unclosed() {
    run_case("round-five-comment-block-unclosed");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-lists-inside-block-comments.unit.test.ts`:
/// `guard: round 5 reads a glob entry in code as the module the entry names`.
#[test]
fn round_five_comment_guard_glob() {
    run_case("round-five-comment-guard-glob");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-lists-inside-block-comments.unit.test.ts`:
/// `guard: round 5 reads a list a line comment opens as that comment's own, and the real use after it as itself`.
#[test]
fn round_five_comment_guard_line() {
    run_case("round-five-comment-guard-line");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-a-path-declared-child-module.unit.test.ts`:
/// `a child's bare path names the module of the file that declares it`.
#[test]
fn round_five_path_declared_child_bare() {
    run_case("round-five-path-declared-child-bare");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-a-path-declared-child-module.unit.test.ts`:
/// `a child's path to a module a sibling line declares names that module's library, not the folder above`.
#[test]
fn round_five_path_declared_child_sibling() {
    run_case("round-five-path-declared-child-sibling");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-placements-of-a-moved-file-a-split-file-and-a-sidecar.unit.test.ts`:
/// `round 5 names the list of lifted libraries it could not read, and counts no library file`.
#[test]
fn round_five_placement_lifts_broken() {
    run_case("round-five-placement-lifts-broken");
}
