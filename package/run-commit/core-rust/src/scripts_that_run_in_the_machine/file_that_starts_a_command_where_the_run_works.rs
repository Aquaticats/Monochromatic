//! What:
//!     The shell lines that write the one executable file a typed `mvm exec` starts through.
//! Why:
//!     A command typed beside a running one starts as the run's account and in the run's checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // start-file.ts
//! ```

/// What:
///     Import the POSIX quoting rule.
/// Why:
///     The account,
/// the folder and the file are read back by the guest's shell as one word each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posixQuotedWord } from './posix_quoted_word.ts';
/// ```
use crate::one_word_quoted_for_a_posix_shell::posix_quoted_word;

/// What:
///     Import the ordinary account's name.
/// Why:
///     The file names this account when the run's command runs as it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_COMMIT_NORMAL_ACCOUNT } from './normal-user.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::RUN_COMMIT_NORMAL_ACCOUNT;

/// What:
///     Path of the file in the guest.
/// Why:
///     `mvm exec` looks for this very path and runs the line as typed when it is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const START_WHERE_THE_RUN_WORKED_PATH = '/usr/local/lib/mvm-start-where-the-run-works';
/// ```
const START_WHERE_THE_RUN_WORKED_PATH: &str = "/usr/local/lib/mvm-start-where-the-run-works";

/// What:
///     Account of a command that runs as the machine's administrator.
/// Why:
///     A run without `--as-normal-user` starts its command as this account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROOT_ACCOUNT = 'root';
/// ```
const ROOT_ACCOUNT: &str = "root";

/// What:
///     The lines of the file itself:
/// the account switch,
/// the folder,
/// and the person's line.
/// Why:
///     The line arrives as the first argument and runs unchanged,
/// so its words,
/// streams and exit status are as typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startFileScriptOf({ account, directory }: { account: string; directory: string }): string[] { ... }
/// ```
fn start_file_script_of(
    account: &str,
    directory: &str,
) -> Vec<String> {
    let mut lines: Vec<String> = vec![String::from("#!/bin/sh")];
    if account == ROOT_ACCOUNT {
        lines.push(String::from(
            "[ \"$(id -u)\" = 0 ] || exec sudo --non-interactive -- \"$0\" \"$1\"",
        ));
    } else {
        let quoted_account: String = posix_quoted_word(account);
        lines.push(format!(
            "[ \"$(id -u)\" = 0 ] && exec runuser --user {quoted_account} -- \"$0\" \"$1\""
        ));
        lines.push(format!(
            "[ \"$(id -un)\" = {quoted_account} ] || exec sudo --non-interactive --user {quoted_account} -- \"$0\" \"$1\""
        ));
    }
    lines.push(format!("cd -- {} || exit 1", posix_quoted_word(directory)));
    lines.push(String::from("exec sh -c \"$1\""));
    return lines;
}

/// What:
///     The setup's lines that write the file beside its path and rename it over an older one.
/// Why:
///     A typed `exec` never reads half a file,
/// and a later run with another account wins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startFileLinesOf({ account, directory }: { account: string; directory: string }): readonly string[] { ... }
/// ```
pub(crate) fn start_file_lines_of(
    as_normal_user: bool,
    directory: &str,
) -> Vec<String> {
    let account: &str = if as_normal_user {
        RUN_COMMIT_NORMAL_ACCOUNT
    } else {
        ROOT_ACCOUNT
    };
    let beside: String =
        posix_quoted_word(format!("{START_WHERE_THE_RUN_WORKED_PATH}.new").as_str());
    let mut lines: Vec<String> = vec![
        String::from("if [ \"$(id -u)\" = 0 ]; then"),
        format!("cat > {beside} <<'MVM_START_FILE_EOF'"),
    ];
    lines.extend(start_file_script_of(account, directory));
    lines.push(String::from("MVM_START_FILE_EOF"));
    lines.push(format!("chmod 0755 {beside}"));
    lines.push(format!(
        "mv -- {beside} {}",
        posix_quoted_word(START_WHERE_THE_RUN_WORKED_PATH)
    ));
    lines.push(String::from("fi"));
    return lines;
}
