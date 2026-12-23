//! What:
//!     Deciding whether an older `watches.json` may be trusted from its file and folder rights.
//! Why:
//!     The older service ran as the system account and created firewall rules from that file,
//!     so takeover reads it only when no ordinary account could have changed it and no link stands in its place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function checkWatchFileTrust(trust: WatchFileTrust): string[]
//! ```

/// What:
///     `WatchFileTrust` is the plain report of one older watch file and its folder.
/// Why:
///     The pure trust decision takes these facts so every branch is tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WatchFileTrust = {
///   file_is_link: boolean; folder_is_link: boolean; folder_protected: boolean;
///   file_owner_trusted: boolean; folder_owner_trusted: boolean;
///   file_foreign_writer: boolean; file_foreign_replacer: boolean; file_foreign_allow: boolean;
///   folder_foreign_writer: boolean; folder_foreign_replacer: boolean; folder_foreign_allow: boolean;
///   file_allowed_count: number; folder_allowed_count: number;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WatchFileTrust {
    /// Whether the watch file path is a regular file.
    pub file_is_regular: bool,
    /// Whether the data folder path is a directory.
    pub folder_is_directory: bool,
    /// Whether the watch file itself is a symbolic link,
    /// junction or reparse point.
    pub file_is_link: bool,
    /// Whether the data folder holding the watch file is a link or junction.
    pub folder_is_link: bool,
    /// Whether the data folder's DACL blocks inheritance from ProgramData.
    pub folder_protected: bool,
    /// Whether the watch file's owner is the system account,
    /// administrators or TrustedInstaller.
    pub file_owner_trusted: bool,
    /// Whether the data folder's owner is one of those trusted accounts.
    pub folder_owner_trusted: bool,
    /// Whether a non-privileged account has write access to the watch file.
    pub file_foreign_writer: bool,
    /// Whether a non-privileged account may delete or re-permission the watch file.
    pub file_foreign_replacer: bool,
    /// Whether the watch file allows an account outside privileged or read-only users.
    pub file_foreign_allow: bool,
    /// Whether a non-privileged account has write access to the data folder.
    pub folder_foreign_writer: bool,
    /// Whether a non-privileged account may delete or re-permission the data folder.
    pub folder_foreign_replacer: bool,
    /// Whether the data folder allows an account outside privileged or read-only users.
    pub folder_foreign_allow: bool,
    /// Count of plain allow entries on the watch file.
    pub file_allowed_count: u32,
    /// Count of plain allow entries on the data folder.
    pub folder_allowed_count: u32,
}

/// What:
///     `check_watch_file_trust` lists every reason the older watch file must not be trusted.
/// Why:
///     An empty list allows takeover;
///     any reason means nothing is taken over and the person is told why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkWatchFileTrust(trust: WatchFileTrust): string[]
/// ```
pub fn check_watch_file_trust(trust: &WatchFileTrust) -> Vec<String> {
    return trust_problems(trust, "the older watch list");
}

/// What:
///     `check_takeover_record_trust` lists every reason the takeover journal must not be trusted.
/// Why:
///     An ordinary user can create the data folder and a made-up record on a PC without wfwc.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkTakeoverRecordTrust(trust: WatchFileTrust): string[]
/// ```
pub fn check_takeover_record_trust(trust: &WatchFileTrust) -> Vec<String> {
    return trust_problems(trust, "the takeover record");
}

/// What:
///     `trust_problems` builds the refusal reasons for one file and its data folder.
/// Why:
///     Watches and the takeover record use the same owner,
///     rights and link rules and only name the file differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trustProblems(trust: WatchFileTrust, fileSubject: string): string[]
/// ```
fn trust_problems(
    trust: &WatchFileTrust,
    file_subject: &str,
) -> Vec<String> {
    // `Vec::new()` starts the refusal reasons empty.
    let mut problems: Vec<String> = Vec::new();
    if !trust.file_is_regular {
        problems.push(format!("{file_subject} is not a regular file"));
    }
    if !trust.folder_is_directory {
        problems.push("the data folder is not a directory".to_string());
    }
    if trust.file_is_link {
        problems.push(format!("{file_subject} is a link or junction"));
    }
    if trust.folder_is_link {
        problems.push("the data folder is a link or junction".to_string());
    }
    if !trust.file_owner_trusted {
        problems.push(format!("{file_subject} is owned by an untrusted account"));
    }
    if !trust.folder_owner_trusted {
        problems.push("the data folder is owned by an untrusted account".to_string());
    }
    if !trust.folder_protected {
        problems.push("the data folder inherits permissions from its parent".to_string());
    }
    if trust.file_foreign_writer {
        problems.push(format!("an ordinary account can write {file_subject}"));
    }
    if trust.file_foreign_replacer {
        problems.push(format!(
            "an ordinary account can delete or re-permission {file_subject}"
        ));
    }
    if trust.file_foreign_allow {
        problems.push(format!("{file_subject} allows an unexpected account"));
    }
    if trust.folder_foreign_writer {
        problems.push("an ordinary account can write the data folder".to_string());
    }
    if trust.folder_foreign_replacer {
        problems
            .push("an ordinary account can delete or re-permission the data folder".to_string());
    }
    if trust.folder_foreign_allow {
        problems.push("the data folder allows an unexpected account".to_string());
    }
    if trust.file_allowed_count == 0 {
        problems.push(format!("{file_subject} grants no account access"));
    }
    if trust.folder_allowed_count == 0 {
        problems.push("the data folder grants no account access".to_string());
    }
    return problems;
}

/// What:
///     `mod tests` declares the sidecar trust controls.
/// Why:
///     The trust policy is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_trust_tests.rs` beside `takeover_trust.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_trust_tests.rs"]
mod tests;
