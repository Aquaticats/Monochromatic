//! What:
//!  The boots a person has said are over,
//!  read from one file of the common Git directory,
//!  and the judgement of a record's holder with that word added.
//! Why:
//!  A record of another machine is never proved gone from anything a program reads:
//!  a virtual machine saved across a restart of this computer,
//!  and a program of another computer that writes through a server here,
//!  both live on after this computer restarts,
//!  and a time on a file says nothing about them.
//!  So the records of a machine ID this computer no longer has stayed for ever
//!  (564,000 of them in one checkout,
//!  issue 7276).
//!  A boot ID is drawn at random once per boot and never used again,
//!  so a person who knows that one boot is over (their own computer's,
//!  before it was set up again) states a fact that stays true,
//!  also in a copy of the repository.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ended = endedBoots(commonDir); const state = ended.stateOf(pid, identity); // 'gone' | 'running' | 'unknown'
//! ```

/// Import the one link-refusing open of a folder.
/// What:
///  `open_folder` opens a directory and keeps it open,
///  refusing a symbolic link at its name.
///  `open_entry_for_reading` opens one name below it without following a link or waiting on a pipe,
///  and `read_entry_bytes` reads it up to a limit.
/// Why:
///  The file is read with the same care as the records it speaks about:
///  a link or a pipe at its name must neither redirect nor stall a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openFolder, openEntryForReading, readEntryBytes } from './entries-of-one-open-folder';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    open_entry_for_reading,
    open_folder,
    read_entry_bytes,
};
/// Import the byte limit of a small file.
/// What:
///  `SMALL_FILE_LIMIT` is the most bytes this program reads of a file that is expected to be tiny.
/// Why:
///  A boot ID is one short line,
///  and a damaged file must not be read without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SMALL_FILE_LIMIT } from './plain-file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT;
/// Import the commit service's judgement of a holder.
/// What:
///  `holder_state` answers gone,
///  running or unknown for a process number and an identity;
///  `HolderState` is that answer.
/// Why:
///  The person's word only replaces an unknown,
///  so everything the judgement can prove by itself is left to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holderState, type HolderState } from './service-index-identity';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::{
    HolderState,
    holder_state,
};
/// Import the boot of this computer and the parts of an identity.
/// What:
///  `current_boot_id` is the kernel's ID of the boot now running,
///  without dashes,
///  or the empty text when it cannot be read.
///  `split_identity` cuts an identity into its birth,
///  boot,
///  namespace and machine.
/// Why:
///  The running boot is never taken as over,
///  whatever the file says,
///  and the boot a record names is its second part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { currentBootId, splitIdentity } from 'starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::{
    current_boot_id,
    split_identity,
};
/// Import the borrowed filesystem path.
/// What:
///  `Path` is a path somebody else owns;
///  its sibling `PathBuf` is the owned one.
/// Why:
///  The reader only looks at the common directory it is lent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// The file below the common Git directory where a person writes the boots that are over,
/// one boot ID per line.
pub(crate) const ENDED_BOOTS_FILE: &str = "cli-git-lock-holder-boots-that-are-over";

/// How many hexadecimal digits a boot ID has once its dashes are gone:
/// the kernel prints 128 random bits.
const BOOT_ID_DIGITS: usize = 32;

/// Whether one byte is a hexadecimal digit,
/// `u8` being one byte.
fn is_hex_digit(byte: u8) -> bool {
    return byte.is_ascii_hexdigit();
}

/// What:
///  The boot ID one line of the file states,
///  spelled as records spell it,
///  or nothing.
///  `Option<String>` is `string | undefined`.
/// Why:
///  A person copies the ID from a record (no dashes) or from the kernel (dashes,
///  either case),
///  and any other line is a note that decides nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bootOfLine(line: string): string | undefined {
///   const id = (line.trim().split(/\s+/)[0] ?? '').replaceAll('-', '').toLowerCase();
///   return /^[0-9a-f]{32}$/.test(id) ? id : undefined;
/// }
/// ```
fn boot_of_line(line: &str) -> Option<String> {
    // What: `split_whitespace().next()` is the first word; `?` returns `None` (nothing) at once when there is none.
    // Why:  A person may write a note after the ID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const word = line.trim().split(/\s+/)[0]; if (!word) return undefined;
    // ```
    let word: &str = line.split_whitespace().next()?;
    // What: `.replace` and `.to_ascii_lowercase` each make a new owned `String`.
    // Why:  Records spell a boot without dashes, in lower case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = word.replaceAll('-', '').toLowerCase();
    // ```
    let id: String = word.replace('-', "").to_ascii_lowercase();
    // What: `.bytes().all(is_hex_digit)` asks the question of every byte, passing the named function itself.
    // Why:  A word that is not a boot ID must not stand for one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digits = [...id].every(isHexDigit);
    // ```
    let digits: bool = id.bytes().all(is_hex_digit);
    // What: `Some(id)` is "here is a value", `None` is "no value".
    // Why:  Only a whole boot ID counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return digits && id.length === 32 ? id : undefined;
    // ```
    return (digits && id.len() == BOOT_ID_DIGITS).then_some(id);
}

/// What:
///  The boots the file names.
///  `Vec<String>` is a growable list of owned texts;
///  its sibling `&[String]` is a borrowed view,
///  which could not outlive the reading.
/// Why:
///  One reading of the file serves every record of one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EndedBoots = { boots: string[] };
/// ```
pub(crate) struct EndedBoots {
    /// The stated boot IDs,
    /// spelled as records spell them.
    boots: Vec<String>,
}

impl EndedBoots {
    /// What:
    ///  Read the file of `common_dir`;
    ///  a missing or unreadable one states nothing.
    ///  `Self` is the type being implemented.
    /// Why:
    ///  Saying nothing keeps every record,
    ///  which is the safe side of every failure here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function read(commonDir: string): EndedBoots
    /// ```
    pub(crate) fn read(common_dir: &Path) -> Self {
        // What: `Vec::new()` is an empty list; `mut` lets it grow.
        // Why:  The answer when anything below fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const boots: string[] = [];
        // ```
        let mut boots: Vec<String> = Vec::new();
        // What: `if let Ok(folder) = ...` runs the block only when the call succeeded, naming its value;
        //       `&folder` lends it, `.as_ref()` views the name as the kind of text the call takes.
        // Why:  Each step needs the one before it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const bytes = readEntryBytes(openEntryForReading(openFolder(commonDir), ENDED_BOOTS_FILE)); ... } catch {}
        // ```
        if let Ok(folder) = open_folder(common_dir)
            && let Ok(mut file) = open_entry_for_reading(&folder, ENDED_BOOTS_FILE.as_ref())
            && let Ok(bytes) = read_entry_bytes(&mut file, SMALL_FILE_LIMIT)
        {
            // What: `from_utf8_lossy` reads the bytes as text, replacing what is not text.
            // Why:  A damaged line must not lose the lines around it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const line of bytes.toString('utf8').split('\n')) { ... }
            // ```
            for line in String::from_utf8_lossy(bytes.as_slice()).lines() {
                if let Some(boot) = boot_of_line(line) {
                    boots.push(boot);
                }
            }
        }
        // What: `Self { boots }` builds the value; no trailing `;` would return it too.
        // Why:  Hand the list to the pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { boots };
        // ```
        return Self {
            boots,
        };
    }

    /// What:
    ///  What a record's holder is:
    ///  the commit service's judgement,
    ///  and gone where that judgement is unknown,
    ///  the record's boot is one the person stated and it is not the boot now running.
    /// Why:
    ///  A boot that is over ended every process in it,
    ///  whatever machine ID or namespace the record names.
    ///  The running boot is judged as before even when the file names it,
    ///  and so is everything on a computer whose boot ID cannot be read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function stateOf(pid: number, identity: string): HolderState
    /// ```
    pub(crate) fn state_of(
        &self,
        pid: i64,
        identity: &str,
    ) -> HolderState {
        // What: `&(pid, identity.to_owned())` lends a pair holding an owned copy of the text; `Some` says it is there.
        // Why:  That is the shape the shared judgement takes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const judged = holderState([pid, identity]);
        // ```
        let judged: HolderState = holder_state(Some(&(pid, identity.to_owned())));
        // What: `!=` compares the two answers.
        // Why:  A proven answer is never overruled by a file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (judged !== 'unknown') return judged;
        // ```
        if judged != HolderState::Unknown {
            return judged;
        }
        // What: `match` takes the boot part out of the `Option`: `Some(boot)` when the record names one, else `None`.
        // Why:  A record that names no boot cannot be one of the stated boots.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const boot = splitIdentity(identity).boot; if (boot === undefined) return judged;
        // ```
        let Some(boot) = split_identity(identity).boot else {
            return judged;
        };
        let current: &str = current_boot_id();
        // What: `.contains(&...)` asks whether the list holds an equal text; `String::from` makes the owned copy it takes.
        // Why:  Over means: stated, and not the boot this computer runs now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const over = current !== '' && boot !== current && boots.includes(boot);
        // ```
        let over: bool =
            !current.is_empty() && boot != current && self.boots.contains(&String::from(boot));
        return if over { HolderState::Gone } else { judged };
    }
}
