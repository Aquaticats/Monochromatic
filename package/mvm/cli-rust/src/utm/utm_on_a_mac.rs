//! What:
//!     Reads UTM's settings and machine list on one Mac,
//!     runs bounded `utmctl` calls and the address question,
//!     ends machines by the identity their note carries,
//!     and reads Mac process records and attempt folders.
//! Why:
//!     Listing,
//!     exec and destroy need the same Mac calls,
//!     failure words and clean-up steps in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/{config,utmctl,utm-list,utm-end,mac-recorded-process,mac-guest-note-kind}.ts
//! ```

/// Declare Mac process records,
/// folder checks and recorded process ending.
#[path = "mac_process.rs"]
mod mac_process;
/// Declare the starter-note kind check.
#[path = "starter_note.rs"]
mod starter_note;
/// Declare ending a machine a note names and removing its folder and note.
#[path = "utm_end.rs"]
mod utm_end;
/// Declare the UTM list call and its row parser.
#[path = "utm_list.rs"]
mod utm_list;
/// Declare the UTM settings reader.
#[path = "utm_settings.rs"]
mod utm_settings;
/// Declare one bounded `utmctl` call.
#[path = "utmctl.rs"]
mod utmctl;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's failure sentences quote a command's streams with JavaScript's trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = answer.stderr.trim() || answer.stdout.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the host call answer whose streams a failure sentence quotes.
/// What:
///     `HostCommandAnswer` holds a remote call's exit status and both streams.
///     Its sibling is today's `HostCommandAnswer`.
/// Why:
///     Every failed Mac call names its own words from these streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostCommandAnswer = { status: number; stdout: string; stderr: string };
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::HostCommandAnswer;

/// Answer the text a failed command said,
/// JavaScript-trimmed,
/// or `no output` when both streams are blank.
/// What:
///     `pub(crate) fn failure_detail(answer: &HostCommandAnswer) -> String` prefers trimmed standard error and then trimmed standard output.
///     Its sibling is today's inline `(answer.stderr.trim() || answer.stdout.trim() || 'no output')` template.
/// Why:
///     Every failed `utmctl` call and Mac script quotes the host's words this same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failureDetail = (answer) => answer.stderr.trim() || answer.stdout.trim() || 'no output';
/// ```
pub(crate) fn failure_detail(answer: &HostCommandAnswer) -> String {
    let stderr_trimmed: String = trim_javascript(answer.stderr.as_str()).to_owned();
    if !stderr_trimmed.is_empty() {
        return stderr_trimmed;
    }
    let stdout_trimmed: String = trim_javascript(answer.stdout.as_str()).to_owned();
    if !stdout_trimmed.is_empty() {
        return stdout_trimmed;
    }
    return String::from("no output");
}

/// Export the Mac process record and folder helpers.
/// What:
///     `MakerProcess`,
/// `read_maker_process`,
///     `read_mac_starter_process`,
/// `folder_stands`,
/// `recorded_process_alive`
///     and `end_recorded_process` read and change Mac processes and folders.
///     Their sibling is today's process-record module.
/// Why:
///     Listing and destroy read the same records and the same folder question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './backend/utm/mac-recorded-process.ts';
/// ```
pub(crate) use mac_process::{
    MakerProcess,
    end_recorded_process,
    folder_stands,
    read_mac_starter_process,
    read_maker_process,
    recorded_process_alive,
};
/// Export the starter-note kind check.
/// What:
///     `is_mac_starter_note` answers whether a note's attempt folder names a macOS or Windows starter machine.
///     Its sibling is today's `isMacStarterNote`.
/// Why:
///     Listing,
/// exec and destroy treat starter notes differently from Linux notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMacStarterNote } from './backend/utm/mac-guest-note-kind.ts';
/// ```
pub(crate) use starter_note::is_mac_starter_note;
/// Export the machine-ending helpers shared by the listing clean-up and the destroy.
/// What:
///     `assert_attempt_folder`,
/// `remove_machine_key_folder`,
/// `end_maker_process`,
///     `remove_attempt_folder`,
/// `remove_machine_launch_agents`,
/// `remove_note_file`,
///     `clear_orphan_machine_key_folders` and `end_utm_machine` end or clear what a note names.
///     Their sibling is today's `utm-end.ts` and `utm-ssh-keys.ts`.
/// Why:
///     The commands refuse folders outside mvm's root and remove what only a proven-gone machine leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertAttemptFolder, endUtmMachine } from './backend/utm/utm-end.ts';
/// ```
pub(crate) use utm_end::{
    assert_attempt_folder,
    clear_orphan_machine_key_folders,
    end_maker_process,
    end_utm_machine,
    remove_attempt_folder,
    remove_machine_key_folder,
    remove_machine_launch_agents,
    remove_note_file,
};
/// Export the UTM list call and its row type.
/// What:
///     `UtmListRow` holds one printed row and `utm_list` asks UTM for its list.
///     Their sibling is today's `UtmListRow` and `utmList`.
/// Why:
///     Listing,
/// exec and destroy match a note to UTM's rows by its identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utmList, type UtmListRow } from './backend/utm/utm-list.ts';
/// ```
pub(crate) use utm_list::{
    UtmListRow,
    utm_list,
};
/// Export the UTM settings reader and its type.
/// What:
///     `UtmSettings` and its `load` method read the `utmctl` command,
///     timeout and this computer's data folder.
///     Their sibling is today's `utmctlCommand`,
/// `utmctlTimeoutMs` and `utmDataDir`.
/// Why:
///     Every UTM answer reads the same environment variables and hands over when one is malformed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utmctlCommand, utmctlTimeoutMs, utmDataDir } from './backend/utm/config.ts';
/// ```
pub(crate) use utm_settings::UtmSettings;
/// Export the bounded `utmctl` calls.
/// What:
///     `run_utmctl` answers one bounded call,
/// `utmctl_or_throw` refuses a failed answer in today's words,
/// and `utm_ip_address` asks UTM for one machine's address.
///     Their sibling is today's `runUtmctl`,
/// `utmctlOrThrow` and `utmIpAddress`.
/// Why:
///     Listing,
/// destroy and exec ask UTM through the kept SSH connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runUtmctl, utmctlOrThrow } from './backend/utm/utmctl.ts';
/// import { utmIpAddress } from './backend/utm/utm-list.ts';
/// ```
pub(crate) use utmctl::{
    run_utmctl,
    utm_ip_address,
    utmctl_or_throw,
};
