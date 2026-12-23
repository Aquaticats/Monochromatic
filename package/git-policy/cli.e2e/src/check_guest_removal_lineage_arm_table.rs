//! What:
//!  The seven removal-lineage guest arms,
//!  the nextest filters and command lines that run them,
//!  and the marker lines every arm prints.
//! Why:
//!  One typed table keeps the arms,
//!  their owning nextest binary and their printed claim lines together,
//!  so the guest script,
//!  the driver's log check and the CLI all read one source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const REMOVAL_LINEAGE_ARMS: readonly RemovalLineageArm[] = [ ... ];
//! ```

/// Import the shell word quoter.
/// What:
///     `shell_quote` wraps a text in single quotes and turns each inner single quote into `'\''`,
///     so a shell reads the text as one word.
/// Why:
///     `arm_command_line` quotes the package name and test filter it puts into each arm's nextest command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from '../bin/mvm-guest-command-line.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;

// What: `PACKAGE_NAME` is the Cargo package name nextest prints before the binary name.
// Why: The library suite has no binary suffix and the refusal suite has one.
//
// In TS you'd write (pseudocode):
// ```ts
// const PACKAGE = 'monochromatic-git-policy-cli';
// ```
/// What:
///     `const PACKAGE_NAME: &str` is `monochromatic-git-policy-cli`,
///     the Cargo package name nextest prints before the binary name on a status line.
/// Why:
///     `suite_of` and `arm_command_line` build the suite and filter names from it,
///     because the library suite has no binary suffix and the native binary suite carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACKAGE = 'monochromatic-git-policy-cli';
/// ```
pub const PACKAGE_NAME: &str = "monochromatic-git-policy-cli";

// What: `RemovalLineageBinary` names the two nextest targets the driver runs.
// Why: The library target holds six arms and the native binary target the refusal arm.
//
// In TS you'd write (pseudocode):
// ```ts
// type RemovalLineageBinary = 'lib' | 'native_binary';
// ```
/// What:
///     `enum RemovalLineageBinary` names the two nextest targets the driver runs:
///     the library suite `Lib` holding six arms,
///     and the `NativeBinary` integration target holding the refusal arm.
/// Why:
///     One typed pair keeps each arm's owning suite and the command line that runs it together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalLineageBinary = 'lib' | 'native_binary';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RemovalLineageBinary {
    /// The crate's own library tests.
    Lib,
    /// The `native_binary` integration test target.
    NativeBinary,
}

/// What:
///     `impl RemovalLineageBinary` gives the binary enum its `word` method,
///     which answers the nextest target spelling `lib` or `native_binary` used in status lines and command lines.
/// Why:
///     The suite naming,
///     the filtersets and the CLI words all compare against that one spelling,
///     where the native binary target appears as a suffix after `::`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// binary; // 'lib' or 'native_binary'
/// ```
impl RemovalLineageBinary {
    // What: `word` returns the nextest target spelling used in status lines.
    // Why: The native binary target appears as a suffix after `::`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // binary; // 'lib' or 'native_binary'
    // ```
/// What:
///     `fn word(self) -> &'static str` answers the nextest target spelling of this variant:
///     `lib` for `Lib` and `native_binary` for `NativeBinary`.
/// Why:
///     Those are the words nextest prints in a suite name and the driver passes on its command line,
///     so one match decides both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return this; // 'lib' | 'native_binary'
/// ```
    pub fn word(self) -> &'static str {
        // Match each target to the spelling nextest uses.
        // Why: Suite names and CLI words are compared from this one spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this;
        // ```
        return match self {
            RemovalLineageBinary::Lib => "lib",
            RemovalLineageBinary::NativeBinary => "native_binary",
        };
    }
}

// What: `RemovalLineageArm` describes one nextest test and the lines it prints.
// Why: A missing line or a failed status must name the arm in the table's order.
//
// In TS you'd write (pseudocode):
// ```ts
// type RemovalLineageArm = { binary: RemovalLineageBinary; test: string; lines: readonly string[] };
// ```
/// What:
///     `struct RemovalLineageArm` describes one nextest test and the lines it prints:
///     its owning binary,
///     its module path and function name,
///     and the claim lines it prints when it performs its work.
/// Why:
///     A missing line or a failed status must name the arm in the table's order,
///     so the driver's log check and the guest script read one record per arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalLineageArm = { binary: RemovalLineageBinary; test: string; lines: readonly string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemovalLineageArm {
    /// The nextest target holding this test.
    pub binary: RemovalLineageBinary,
    /// The module path and function name nextest prints.
    pub test: String,
    /// The claim lines this arm prints when it performs its work.
    pub lines: Vec<String>,
}

// What: `ARM_SOURCE` is one arm as borrowed static strings.
// Why: The table is a compile-time constant while callers need owned records.
//
// In TS you'd write (pseudocode):
// ```ts
// const ARM_SOURCE = [ ... ] as const;
// ```
/// What:
///     `type ArmSource` is one arm as borrowed compile-time parts:
///     a binary tag,
///     a test name text and a borrowed claim-line list.
/// Why:
///     The arm table is a compile-time constant while `removal_lineage_arms` hands callers owned records,
///     so the source form avoids allocating at start-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_SOURCE = [ ... ] as const;
/// ```
type ArmSource = (
    RemovalLineageBinary,
    &'static str,
    &'static [&'static str],
);

// What: `ARM_SOURCES` lists every arm in the order the driver runs them.
// Why: The table order decides filtersets, markers and multi-arm refusals.
//
// In TS you'd write (pseudocode):
// ```ts
// const REMOVAL_LINEAGE_ARMS = [ ... ];
// ```
/// What:
///     `const ARM_SOURCES: [ArmSource; 7]` lists the seven arms as borrowed parts in the order the driver runs them:
///     six library arms and the one native-binary refusal arm,
///     each with its test name and claim lines.
/// Why:
///     The table order decides the filtersets,
///     the markers and the order of a multi-arm refusal,
///     and the seven is the table's own entry count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REMOVAL_LINEAGE_ARMS = [ ... ];
/// ```
const ARM_SOURCES: [ArmSource; 7] = [
    (
        RemovalLineageBinary::Lib,
        "removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_guest_arm_tests::the_removal_lineage_guest_arms",
        &[
            "REMOVAL healthy=entered",
            "REMOVAL promoted=refused",
            "REMOVAL reverse-promotion=proved",
            "REMOVAL bookmark-live=passed",
            "REMOVAL bookmark-stale=refused",
            "REMOVAL bookmark-count=one-refused",
            "REMOVAL bookmark-count=two-passed",
            "REMOVAL grants=lineage-changing-absent",
            "REMOVAL replacement=refused",
            "REMOVAL done",
        ],
    ),
    (
        RemovalLineageBinary::Lib,
        "removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_resume_guest_arm_tests::the_removal_resume_guest_arms",
        &[
            "RESUME fresh=entered",
            "RESUME bookmark-nothing-explains=",
            "RESUME no-force=refused",
            "RESUME one-force=refused",
            "RESUME two-forces=adopted",
            "RESUME done",
        ],
    ),
    (
        RemovalLineageBinary::Lib,
        "removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_destruction_guest_arm_tests::the_removal_destruction_guest_arms",
        &[
            "DESTRUCTION healthy=destroyed",
            "DESTRUCTION look=refused",
            "DESTRUCTION first-check=refused",
            "DESTRUCTION head-check=refused",
            "DESTRUCTION replacement=refused",
            "DESTRUCTION done",
        ],
    ),
    (
        RemovalLineageBinary::Lib,
        "removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_guest_arm_tests::the_removal_completion_guest_arms",
        &[
            "COMPLETION mounted=refused",
            "COMPLETION healthy=destroyed",
            "COMPLETION blocked=origin",
            "COMPLETION resume=finished",
            "COMPLETION done",
        ],
    ),
    (
        RemovalLineageBinary::Lib,
        "removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_cancel_command_guest_arm_tests::the_cancel_command_guest_arms",
        &[
            "CANCEL destroyed=",
            "CANCEL already-cancelled=reported",
            "CANCEL done",
        ],
    ),
    (
        RemovalLineageBinary::Lib,
        "removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_guest_arm_tests::the_removal_finish_pass_guest_arms",
        &[
            "FINISH left=head-gone",
            "FINISH settled=registration",
            "FINISH done",
        ],
    ),
    (
        RemovalLineageBinary::NativeBinary,
        "zfs_removal_refusal_guest::zfs_removal_refusal_guest",
        &[
            "REMOVAL-ARMS unmounted-clone=refused force=none clone=stands plan=nothing",
            "REMOVAL-ARMS promoted=refused force=one refusal=the-clone-cannot-be-proved inherited-tuple=measured",
            "REMOVAL-ARMS reverse-promotion=restored-lineage",
            "REMOVAL-ARMS bookmark-stale=refused force=one refusal=bookmarks-refused",
            "REMOVAL-ARMS whole-removal=done clone=gone snapshots=gone records=gone unmount=the-handler",
            "REMOVAL-ARMS done",
        ],
    ),
];

/// Build the owned arm table in run order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return REMOVAL_LINEAGE_ARMS.map(arm => ({ ...arm }));
/// ```
pub fn removal_lineage_arms() -> Vec<RemovalLineageArm> {
    // Collect one owned record per static arm table entry.
    // Why: Callers keep arm names and lines without borrowing the static table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...REMOVAL_LINEAGE_ARMS];
    // ```
    let mut arms: Vec<RemovalLineageArm> = Vec::new();
    for (binary, test, lines) in ARM_SOURCES {
        // Copy each line into owned text for this arm.
        // Why: The record owns its lines and can outlive this call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines: [...lines];
        // ```
        let owned_lines: Vec<String> = lines
            .iter()
            .map(|line| return (*line).to_owned())
            .collect();
        arms.push(RemovalLineageArm {
            binary,
            test: test.to_owned(),
            lines: owned_lines,
        });
    }
    // Return the table in its captured order.
    // Why: Every consumer reads the same seven arms.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return arms;
    // ```
    return arms;
}

/// The nextest status suite name for one arm's binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// binary === 'lib' ? PACKAGE : `${PACKAGE}::${binary}`;
/// ```
pub fn suite_of(binary: RemovalLineageBinary) -> String {
    // The library suite is the bare package and the integration target has a suffix.
    // Why: nextest status lines must match the exact binary ID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return binary === 'lib' ? PACKAGE : `${PACKAGE}::${binary}`;
    // ```
    return match binary {
        RemovalLineageBinary::Lib => PACKAGE_NAME.to_owned(),
        RemovalLineageBinary::NativeBinary => {
            format!("{PACKAGE_NAME}::{}", binary.word())
        }
    };
}

/// The last word of an arm's printed test name,
/// which its filterset matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.slice(test.lastIndexOf('::') + 2);
/// ```
fn filterset_word_of(test: &str) -> String {
    // Split at the last module separator and take the function name.
    // Why: nextest's `test(<word>)` filter matches the final function segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return test.slice(test.lastIndexOf('::') + 2);
    // ```
    let start: usize = match test.rfind("::") {
        Some(at) => at.saturating_add(2),
        None => 1,
    };
    return test.get(start..).unwrap_or("").to_owned();
}

/// The filterset selecting every arm of one binary in table order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return words.join(' | ');
/// ```
pub fn filterset_of(binary: RemovalLineageBinary) -> String {
    // Collect one `test(<word>)` term per arm of this binary.
    // Why: One nextest run must perform every arm of the selected binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = [];
    // for (const arm of REMOVAL_LINEAGE_ARMS) if (arm.binary === binary) words.push(`test(${filtersetWordOf(arm.test)})`);
    // return words.join(' | ');
    // ```
    let mut terms: Vec<String> = Vec::new();
    for (arm_binary, test, _lines) in ARM_SOURCES {
        if arm_binary == binary {
            terms.push(format!("test({})", filterset_word_of(test)));
        }
    }
    return terms.join(" | ");
}

/// The nextest command line that runs one binary's arms.
///
/// The command keeps each arm's output,
/// runs every arm after a failure and prints one status line per arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return `cargo nextest run --release --locked --features test-only-switches ${target} --no-capture --no-fail-fast --status-level pass --filterset ${shellQuote(filtersetOf({ binary }))}`;
/// ```
pub fn arm_command_line(binary: RemovalLineageBinary) -> String {
    // Choose the target selection words for the library or the integration target.
    // Why: The two nextest invocations select different test binaries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = binary === 'lib' ? '--lib --run-ignored all' : '--test native_binary';
    // ```
    let target: &str = match binary {
        RemovalLineageBinary::Lib => "--lib --run-ignored all",
        RemovalLineageBinary::NativeBinary => "--test native_binary",
    };
    // Quote the filterset as one shell word and place every fixed option before it.
    // Why: The guest's shell must pass the whole filter as one argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cargo nextest run ... --filterset ${shellQuote(filterset)}`;
    // ```
    let filterset: String = shell_quote(filterset_of(binary).as_str());
    return format!(
        "cargo nextest run --release --locked --features test-only-switches {target} --no-capture --no-fail-fast --status-level pass --filterset {filterset}"
    );
}

/// Every claim line every arm prints,
/// in table order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = [];
/// for (const arm of REMOVAL_LINEAGE_ARMS) lines.push(...arm.lines);
/// return lines;
/// ```
pub fn expected_markers() -> Vec<String> {
    // Flatten every arm's lines in the order the arms print them.
    // Why: The guest script greps one fixed string per claim and the driver checks one log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return REMOVAL_LINEAGE_ARMS.flatMap(arm => arm.lines);
    // ```
    let mut markers: Vec<String> = Vec::new();
    for (_binary, _test, lines) in ARM_SOURCES {
        for line in lines {
            markers.push((*line).to_owned());
        }
    }
    return markers;
}
