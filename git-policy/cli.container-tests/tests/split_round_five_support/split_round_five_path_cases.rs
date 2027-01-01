//! What:
//!  Round five path beginning captured cases.
//! Why:
//!  Every captured case keeps a Rust test of its own over the durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run_case(caseName);
//! ```

/// Import the reference case runner.
use super::split_round_five_runner::run_case;

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 reads a fixture done when a library file reaches a library the order puts above its own`.
#[test]
fn round_five_paths_above() {
    run_case("round-five-paths-above");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 does not read done when a library file reaches a library the order puts below its own`.
#[test]
fn round_five_paths_below() {
    run_case("round-five-paths-below");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 reads a list written in two comment lines as that list, and the code after as its own`.
#[test]
fn round_five_paths_comment_list() {
    run_case("round-five-paths-comment-list");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 reads a list a comment never closes as no list, and the code after as its own`.
#[test]
fn round_five_paths_comment_unclosed() {
    run_case("round-five-paths-comment-unclosed");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts each entry of a crate:: brace list as a path of its own`.
#[test]
fn round_five_paths_crate_brace() {
    run_case("round-five-paths-crate-brace");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts an entry written self inside a list as the module the list names`.
#[test]
fn round_five_paths_entry_self() {
    run_case("round-five-paths-entry-self");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts a glob entry of a brace list as the module it names`.
#[test]
fn round_five_paths_glob_entry() {
    run_case("round-five-paths-glob-entry");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts a glob entry of a list as the module the entry names`.
#[test]
fn round_five_paths_glob_in_list() {
    run_case("round-five-paths-glob-in-list");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts three entries where the inner list ends in a trailing comma and the head is no path`.
#[test]
fn round_five_paths_inner_trailing() {
    run_case("round-five-paths-inner-trailing");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts a path written inside a macro call`.
#[test]
fn round_five_paths_macro() {
    run_case("round-five-paths-macro");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts the entries a nested brace list writes, and no path of its heads`.
#[test]
fn round_five_paths_nested_list() {
    run_case("round-five-paths-nested-list");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 reads a brace that follows a name and no separator as no list of a use`.
#[test]
fn round_five_paths_no_list() {
    run_case("round-five-paths-no-list");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 reads a fixture done when the only path a library file writes is a super:: path of its own crate`.
#[test]
fn round_five_paths_own_crate() {
    run_case("round-five-paths-own-crate");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts two entries of a self:: list inside a list laid out over lines, with no path of its head`.
#[test]
fn round_five_paths_self_lines() {
    run_case("round-five-paths-self-lines");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 does not read done when a library file reaches the program through a self:: path`.
#[test]
fn round_five_paths_self_program() {
    run_case("round-five-paths-self-program");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 reads from a sidecar the module of the subject the file above it declares`.
#[test]
fn round_five_paths_sidecar() {
    run_case("round-five-paths-sidecar");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts each entry of a super:: brace list as a path of its own`.
#[test]
fn round_five_paths_super_brace() {
    run_case("round-five-paths-super-brace");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 does not read done when a library file reaches the program through a super:: path`.
#[test]
fn round_five_paths_super_program() {
    run_case("round-five-paths-super-program");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts the five entries of a super:: list two deep, and no path of its heads`.
#[test]
fn round_five_paths_super_two_deep() {
    run_case("round-five-paths-super-two-deep");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts the three paths of a list inside a list inside a list, and no path of its heads`.
#[test]
fn round_five_paths_three_deep() {
    run_case("round-five-paths-three-deep");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts the one path of an inner list that ends in a trailing comma before the outer close`.
#[test]
fn round_five_paths_trailing_commas() {
    run_case("round-five-paths-trailing-commas");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 counts the five entries of two lists inside a list, and no path of its heads`.
#[test]
fn round_five_paths_two_nests() {
    run_case("round-five-paths-two-nests");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 does not read done when a super:: path names a module the plan places nowhere`.
#[test]
fn round_five_paths_unplaced() {
    run_case("round-five-paths-unplaced");
}

/// TypeScript case from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
/// `round 5 cannot place a super:: path whose first name is a module the plan places nowhere`.
#[test]
fn round_five_paths_unplaced_module() {
    run_case("round-five-paths-unplaced-module");
}
