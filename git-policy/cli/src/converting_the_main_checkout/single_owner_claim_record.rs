//! What:
//!  The text of one claim file and the record it reads back as:
//!  the header line,
//!  the released line,
//!  the owner's three fields,
//!  the forced act's lines and every refusal between them.
//! Why:
//!  A claim decides whether a command may work on one item,
//!  so the record these bytes give is the input of every liveness decision,
//!  and one decoder is the whole of what this command reads about an owner.
//!  `decode` and `ClaimRecord` are the pair a fuzzer reads generated claim text through,
//!  which is why both are public.
//!
//! Files beside this one,
//!  and why the claim is not one file:
//!  `single_owner_claim_purpose_note.rs` holds the note beside a claim that names its purpose,
//!  `single_owner_claim_files.rs` holds the numbered files a claim is kept in,
//!  `single_owner_claim_liveness.rs` decides whether the owner a record names still runs,
//!  and `single_owner_claim.rs` takes the claim and gives it back.
//!  `rust/max-lines` splits the claim by role,
//!  and the words of one claim file are the role a reader can hold alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ClaimRecord = { kind: 'released' } | { kind: 'owned'; pid: number; birth: string; namespace?: string };
//! const decode = (text: string): ClaimRecord | undefined => { /* ... */ };
//! ```

/// The folder names a claim file's first line is spelled with,
///  the current release's first.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::DATA_FOLDER;
/// The atomic counter that keeps two temporary claim files of one process apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a module-level counter.
/// ```
use std::sync::atomic::AtomicU64;

/// The first line of every claim file.
const CLAIM_HEADER: &str = "monochromatic-git-policy-cli owner-claim v1";

/// The line of a released claim.
const RELEASED_LINE: &str = "released";

/// The line a claim whose owner is a forced removal's detached child carries,
/// which no command's own claim writes.
const FORCED_ACT_LINE: &str = "act=forced-act";

/// The prefix of the line that says when the owner took the claim over.
/// Why:
///  A person who meets the refusal needs the moment the act began,
///  and a file's own time is a fact of the file rather than of the claim.
const SINCE_PREFIX: &str = "since=";

/// The prefix of the line in the note beside a claim that says what work the owner's claim is for.
/// Why:
///  A typed removal waits only for a removal of the same slot,
///  and a note beside the claim says whether its owner is a removal or something else
///  while the claim file itself keeps the text every released version reads.
pub(crate) const PURPOSE_PREFIX: &str = "purpose=";

/// The word for a removal a command typed.
const PURPOSE_REMOVAL: &str = "removal";

/// The word for the commit service's own removal.
const PURPOSE_SERVICE_REMOVAL: &str = "service-removal";

/// What:
///  The mode a private claim or note file is made with (`0o600`),
///  as an open option value.
/// Why:
///  Only the writer may read an owner record or its note,
///  and doctor verifies this mode before consulting one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLAIM_FILE_MODE = 0o600;
/// ```
pub(crate) const CLAIM_FILE_MODE: u32 = 0o600;

/// What:
///  The most bytes of a claim file or its note that are read.
/// Why:
///  A claim and its note are small records,
///  and a bounded read never follows an endless file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SMALL_RECORD_LIMIT = 4096;
/// ```
pub(crate) const SMALL_RECORD_LIMIT: u64 = 4096;

/// What:
///  Distinguishes the temporary claim and note files one process writes at the same instant.
/// Why:
///  Two private files beside one folder must never share a name,
///  and one counter serves both claim records and purpose notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let temporaryCounter = 0;
/// ```
pub(crate) static TEMPORARY_COUNTER: AtomicU64 = AtomicU64::new(0);

/// What:
///  What work a live owner says its claim is for.
/// Why:
///  A typed removal tells another removal of the same slot from an add,
///  a settling
///  or a conversion by this word and by nothing the owner's program name says.
///  The word stands in a note beside the claim file,
///  which names the same owner as the claim,
///  so released versions that read only the claim file trip over no line they do not know.
///  A missing note,
///  or one that names another owner,
///  reads as anything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimPurpose = 'anything-else' | 'removal' | 'service-removal';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaimPurpose {
    /// The claim says no purpose this release knows:
    /// an add,
    /// a settling,
    /// a conversion,
    /// a claim of an earlier release,
    /// or anything else.
    AnythingElse,
    /// A removal a command typed.
    Removal,
    /// The commit service's own removal.
    ServiceRemoval,
}

impl ClaimPurpose {
    /// The word the note beside the claim writes for this purpose,
    /// and nothing for anything else.
    pub(crate) fn word(self) -> Option<&'static str> {
        return match self {
            ClaimPurpose::AnythingElse => None,
            ClaimPurpose::Removal => Some(PURPOSE_REMOVAL),
            ClaimPurpose::ServiceRemoval => Some(PURPOSE_SERVICE_REMOVAL),
        };
    }

    /// The purpose a note's word names.
    /// An unknown word reads as anything else,
    /// so the refusal stays today's.
    pub(crate) fn from_word(word: &str) -> Option<ClaimPurpose> {
        if word.is_empty() {
            return None;
        }
        return Some(match word {
            PURPOSE_REMOVAL => ClaimPurpose::Removal,
            PURPOSE_SERVICE_REMOVAL => ClaimPurpose::ServiceRemoval,
            _ => ClaimPurpose::AnythingElse,
        });
    }

    /// The words a wait line names the holder by.
    pub(crate) fn holder_words(self) -> &'static str {
        return match self {
            ClaimPurpose::Removal => "another removal",
            ClaimPurpose::ServiceRemoval => "the commit service's removal",
            ClaimPurpose::AnythingElse => "another command",
        };
    }

    /// The words the one line names who removed the worktree by.
    pub(crate) fn removed_by_words(self) -> &'static str {
        return match self {
            ClaimPurpose::ServiceRemoval => "the commit service",
            ClaimPurpose::Removal | ClaimPurpose::AnythingElse => "another removal",
        };
    }
}

/// What:
///  What a claim file says,
/// as [`decode`] reads it.
/// Why:
///   A claim decides whether a command may work on one item,
/// so the record it gives is the input of every liveness decision.
/// The record is public,
/// and so is [`decode`],
/// so the fuzz sidecar
///  (`package/git-policy/cli.fuzz/src/owner_claim_record.rs`) reads generated claim text through the same decoder a
///  command does,
/// instead of a copy of its rules.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClaimRecord {
    /// The owner gave the item back.
    Released,
    /// A process owns the item:
    /// its id,
    /// birth identity and PID namespace (`-` when unknown),
    /// and the moment it took the claim over where it is a forced removal's child.
    Owned {
        /// The owner's process id,
        /// which a claim names no lower than one.
        pid: i64,
        /// The owner's birth identity,
        /// which a claim names non-empty.
        birth: String,
        /// The owner's PID namespace,
        /// absent when its own namespace is the reader's or cannot be read.
        namespace: Option<String>,
        /// What:
        ///  The moment a forced removal's detached child took the claim over,
        ///  and nothing when the owner is a command's own removal.
        /// Why:
        ///  A second command that meets this claim must be told that a forced act is in flight and
        ///  since when,
        ///  and only the owner knows the moment;
        ///  an owner of the earlier grammar writes no line for it and reads as a command's own.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// forcedActSince?: string;   // undefined for a command's own claim
        /// ```
        forced_act_since: Option<String>,
    },
}

/// The text of a claim file.
pub(crate) fn encode(record: &ClaimRecord) -> String {
    return match record {
        ClaimRecord::Released => format!("{CLAIM_HEADER}\n{RELEASED_LINE}\n"),
        ClaimRecord::Owned {
            pid,
            birth,
            namespace,
            forced_act_since,
        } => {
            // What: the three owner lines every claim of this grammar carries.
            // Why:  a released claim and an owned one are told apart by their second line alone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let text = `${CLAIM_HEADER}\npid=${pid}\nbirth=${birth}\nnamespace=${namespace ?? '-'}\n`;
            // ```
            let mut text: String = format!(
                "{CLAIM_HEADER}\npid={pid}\nbirth={birth}\nnamespace={}\n",
                namespace.as_deref().unwrap_or("-")
            );
            // What: the two lines a forced removal's child adds, and nothing for any other owner.
            // Why:  an owner of the earlier grammar writes neither,
            //  so a claim of a command's own removal keeps the exact text it always had.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (forcedActSince !== undefined) text += `${FORCED_ACT_LINE}\n${SINCE_PREFIX}${forcedActSince}\n`;
            // ```
            if let Some(since) = forced_act_since {
                text.push_str(FORCED_ACT_LINE);
                text.push('\n');
                text.push_str(SINCE_PREFIX);
                text.push_str(since);
                text.push('\n');
            }
            text
        }
    };
}

/// What:
///  The record a claim file's text holds,
/// or nothing when the text is not a claim of this command.
/// Why:
///   The two folder spellings,
/// the released line,
/// the three owner fields and every refusal between them are the whole of what this command reads about an owner,
/// so a text that reads differently here is a liveness decision from what no command wrote.
/// Public so the fuzz sidecar reads generated claims through it.
pub fn decode(text: &str) -> Option<ClaimRecord> {
    let mut lines = text.lines();
    // The files are named as before the rename, so a claim of the earlier release is found, and read in its own spelling.
    let earlier_header: String = CLAIM_HEADER.replacen(DATA_FOLDER.current, DATA_FOLDER.earlier, 1);
    let first: &str = lines.next()?;
    if first != CLAIM_HEADER && first != earlier_header {
        return None;
    }
    let second: &str = lines.next()?;
    if second == RELEASED_LINE {
        return Some(ClaimRecord::Released);
    }
    let pid: i64 = second.strip_prefix("pid=")?.parse().ok()?;
    if pid <= 0 {
        return None;
    }
    let birth: String = lines.next()?.strip_prefix("birth=")?.to_string();
    let namespace: String = lines.next()?.strip_prefix("namespace=")?.to_string();
    if birth.is_empty() {
        return None;
    }
    // What: the two lines a forced removal's child writes after the three owner lines,
    //       which an owner of the earlier grammar writes neither of.
    // Why:  a claim that names the act and no moment,
    //  or a moment and no act,
    //  is not a text this command wrote,
    //  and reading it as one would put a moment a person acts on beside no act at all.
    //  Anything else after the owner lines is no claim of this grammar either,
    //  so a line from another release cannot pass as a claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const forcedActSince = act === undefined ? undefined : readTheForcedAct(lines, act);
    // ```
    let forced_act_since: Option<String> = match lines.next() {
        None => None,
        Some(FORCED_ACT_LINE) => {
            let since: &str = lines.next()?.strip_prefix(SINCE_PREFIX)?;
            if since.is_empty() {
                return None;
            }
            Some(String::from(since))
        }
        Some(_other) => return None,
    };
    // What: the owner record with the moment where the child wrote one.
    // Why:  one decoder answers every reader of a claim, so the act and its moment arrive together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'owned', pid, birth, namespace, forcedActSince };
    // ```
    return Some(ClaimRecord::Owned {
        pid,
        birth,
        namespace: if namespace == "-" {
            None
        } else {
            Some(namespace)
        },
        forced_act_since,
    });
}
