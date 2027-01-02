//! What:
//!     Declares the UTM helper files and re-exports the names the UTM commands use.
//! Why:
//!     Listing,
//!     exec and destroy name one set of Mac helpers,
//!     while the helpers use each other without passing through this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/index.ts: one export per helper.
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
/// Declare one bounded `utmctl` call.
#[path = "utmctl.rs"]
mod utmctl;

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
pub(crate) use super::utm_settings::UtmSettings;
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
