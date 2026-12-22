//! What:
//!  The Rust controls for each listed TypeScript library placement claim.
//! Why:
//!  Each test names the TypeScript case it replaces,
//!  runs the real round functions over that case's exact fixture tree and
//!  compares the whole reading with the committed TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! it({ name: '...', fn: async () => { const rounds = await readRounds(root); expect(...); } });
//! ```

use super::round_readings::check_round_case;

/// TypeScript case:
/// round 13 reads done beside round 11 when every library has left the program
/// crate
/// (`bin/the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`,
/// line 676).
#[test]
fn remaining_library_claims_round_thirteen_reads_done_beside_round_eleven() {
    check_round_case("readings-all-lifted");
}

/// TypeScript case:
/// a file at its right path and a copy still in the crate are counted apart
/// (`bin/the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`,
/// line 1035).
#[test]
fn remaining_library_claims_right_path_and_copy_are_counted_apart() {
    check_round_case("readings-path-apart");
}

/// TypeScript case:
/// a library the placing gives no row reads as it reads today
/// (`bin/the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`,
/// line 1107).
#[test]
fn remaining_library_claims_no_row_library_reads_as_today() {
    check_round_case("readings-path-no-row");
}

/// TypeScript case:
/// a row that names no file keeps the name its key's last segment carries
/// (`bin/the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`,
/// line 1145).
#[test]
fn remaining_library_claims_row_naming_no_file_keeps_key_name() {
    check_round_case("readings-path-key-named");
}

/// TypeScript case:
/// a sidecar test file the lift lost keeps both lines not done and names the
/// path beside its subject
/// (`bin/the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`,
/// line 1208).
#[test]
fn remaining_library_claims_sidecar_lost_names_path_beside_subject() {
    check_round_case("readings-path-sidecar-lost");
}

/// TypeScript case:
/// a sidecar test file the lift wrote into another folder of the package keeps
/// both lines not done
/// (`bin/the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`,
/// line 1259).
#[test]
fn remaining_library_claims_sidecar_elsewhere_stays_not_done() {
    check_round_case("readings-path-sidecar-elsewhere");
}

/// TypeScript case:
/// a file the split rule gives the library keeps the line not done when its
/// package lost it
/// (`bin/the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`,
/// line 1314).
#[test]
fn remaining_library_claims_split_rule_file_lost_stays_not_done() {
    check_round_case("readings-path-split-lost");
}
