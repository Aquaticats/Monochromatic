//! What:
//!  The controls that the relay still answers from its own file:
//!  a command that is not one of the six network commands starts no child,
//!  a code passes through the ending's own exit,
//!  and the folder's index holds neither the relay's line nor the ending's.
//! Why:
//!  The relay's code left the index for a file of its own beside it,
//!  so a name that moved without its users would be red here at the call,
//!  and the index's own text is what says the code left.
//! Gotcha:
//!  The call names the command `status`,
//!  which is none of the six,
//!  so the relay answers before it reads a remote or starts Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(relayWhenSshCarries(git, ['status'], [], 'person')).toBeUndefined()
//! ```

use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::GitRunFailure;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner;
use crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::{
    TypedNetworkCommandEnding,
    relay_when_a_transport_carries,
};
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::source_text;
use std::ffi::OsString;
use std::path::Path;

/// What:
/// The command word no typed network command covers.
/// Why:
///  a command the wrapper forwards unchanged asks for no relay,
/// which is the arm this control reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_COMMAND_THAT_IS_NOT_A_NETWORK_ONE = 'status';
/// ```
const A_COMMAND_THAT_IS_NOT_A_NETWORK_ONE: &str = "status";

/// What:
/// The code this control hands the ending,
/// standing for a code Git exited with.
/// Why:
///  a code passes through unchanged,
/// and any code says that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CODE_GIT_EXITED_WITH = 3;
/// ```
const THE_CODE_GIT_EXITED_WITH: i32 = 3;

/// The declaration of the relay,
/// which the index may hold only if the code never left it.
const THE_RELAY_S_DECLARATION: &str = "pub fn relay_when_a_transport_carries(";

/// The declaration of the ending,
/// which the index may hold only if the code never left it.
const THE_ENDING_S_DECLARATION: &str = "pub enum TypedNetworkCommandEnding {";

/// A command that is not one of the six typed network commands starts no relay.
#[test]
fn a_command_that_is_not_a_network_one_asks_for_no_relay() {
    // What: `arguments` is the person's one command word, as the wrapper receives it.
    let arguments: [OsString; 1] = [OsString::from(A_COMMAND_THAT_IS_NOT_A_NETWORK_ONE)];
    // What: `answered` is the relay's answer, or nothing when the process replacement stays.
    let answered: Option<Result<TypedNetworkCommandEnding, GitRunFailure>> =
        relay_when_a_transport_carries(
            Path::new("/usr/bin/git"),
            &arguments,
            &[],
            StartOwner::Person,
        );
    assert!(
        answered.is_none(),
        "a command the six do not cover keeps the process replacement"
    );
}

/// A code passes through the ending's own exit unchanged.
#[test]
fn a_code_passes_through_the_endings_exit() {
    // What: `ending` is the ending a code gives.
    let ending: TypedNetworkCommandEnding =
        TypedNetworkCommandEnding::Ran(THE_CODE_GIT_EXITED_WITH);
    assert_eq!(ending.exit_code(), THE_CODE_GIT_EXITED_WITH);
}

/// The folder's index holds neither the relay's declaration nor the ending's,
/// and the relay's own file holds both.
#[test]
fn the_index_holds_no_declaration_of_the_relay_and_the_relay_s_file_does() {
    // What: `index` is the folder's door, which may hold only its top doc, `mod` lines and public re-exports.
    let index: String = source_text(
        "relaying_what_git_writes_while_a_typed_command_runs/relaying_gits_error_stream_while_a_typed_network_command_runs/mod.rs",
    );
    for declaration in [THE_RELAY_S_DECLARATION, THE_ENDING_S_DECLARATION] {
        assert!(
            !index.contains(declaration),
            "the index still holds `{declaration}`, which belongs in a file of its own"
        );
    }
    // What: `relay_file` is the file the relay's lines live in.
    let relay_file: String = source_text(
        "relaying_what_git_writes_while_a_typed_command_runs/relaying_gits_error_stream_while_a_typed_network_command_runs/the_relay_for_a_typed_network_command.rs",
    );
    assert!(
        relay_file.contains(THE_RELAY_S_DECLARATION),
        "the relay's own file holds no `{THE_RELAY_S_DECLARATION}`"
    );
}
