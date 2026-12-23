//! The pure rules of the folder write system notification (D147).
//!
//! What:
//! `notification_content` turns a decided folder write notice into the title,
//! paragraph,
//! release-pinned help address and urgency;
//! `Ledger` decides whether a folder and situation still needs a notification;
//! and `situation_code` gives each situation the small stored number.
//! Why:
//! the wording,
//! the urgency and the once-per-folder-and-situation rule need no bus or window,
//! and the history file it persists holds only keyed hashes and small numbers,
//! never a readable folder path.

/// What:
/// `BTreeMap` holds the delivered folder keys in sorted order,
/// and `HashMap` holds the attempts of this process.
/// Why:
/// the two lookup tables keep the once-per-folder-and-situation rule in memory and across restarts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has Map built in; no import is needed.
/// ```
use std::collections::{
    BTreeMap,
    HashMap,
};
/// What:
/// `Path` is the borrowed filesystem path of the folder being announced.
/// Why:
/// the ledger reads the folder path to make its key without taking ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // paths are strings in TypeScript
/// ```
use std::path::Path;

/// What:
/// `FolderWriteFailureNotice` is the decided situation and its design text.
/// Why:
/// the content builder splits that text and reads the situation for its urgency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderWriteFailureNotice } from "./folder_write_failure";
/// ```
use crate::folder_write_failure::{
    FolderWriteFailureNotice,
    FolderWriteFailureSituation,
};
/// What:
/// `notice_view` is the shared view builder that splits the text and builds the release help address.
/// Why:
/// the notification and the Settings line must carry the same words and link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { noticeView } from "./folder_write_notice";
/// ```
use crate::folder_write_notice::notice_view;

/// What:
/// Persisted folder-situation history of the notifications on Linux.
/// Why:
/// the file lives in the app's config folder and is read and written only on Linux,
/// where the notification code posts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // imported only on Linux
/// ```
#[cfg(target_os = "linux")]
#[path = "folder_write_notification_history.rs"]
mod history;

/// What:
/// `ACTION_LEARN_MORE` is the action key of the notification's Learn more button.
/// Why:
/// `ActionInvoked` reports this key back when the person presses the button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACTION_LEARN_MORE = "learn-more";
/// ```
pub const ACTION_LEARN_MORE: &str = "learn-more";

/// What:
/// `ACTION_LABEL_LEARN_MORE` is the visible label of the notification's action.
/// Why:
/// the design names the action Learn more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACTION_LABEL_LEARN_MORE = "Learn more";
/// ```
pub const ACTION_LABEL_LEARN_MORE: &str = "Learn more";

/// What:
/// `URGENCY_LOW` is the `urgency` hint value of a low-weight notification.
/// Why:
/// the freedesktop specification numbers urgency 0 as low,
/// 1 as normal and 2 as critical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const URGENCY_LOW = 0;
/// ```
pub const URGENCY_LOW: u8 = 0;

/// What:
/// `URGENCY_NORMAL` is the `urgency` hint value of the three change messages.
/// Why:
/// D147 gives the drive-turned-read-only,
/// folder-could-be-written-before and full-drive texts the system's normal weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const URGENCY_NORMAL = 1;
/// ```
pub const URGENCY_NORMAL: u8 = 1;

/// What:
/// `EXPIRY_SERVER_DEFAULT` is the `expire_timeout` that lets the notification service choose.
/// Why:
/// the specification's -1 means the server's default;
/// the folder notice is not kept until dismissed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPIRY_SERVER_DEFAULT = -1;
/// ```
pub const EXPIRY_SERVER_DEFAULT: i32 = -1;

/// What:
/// `CAPABILITY_ACTIONS` is the `GetCapabilities` entry a server lists when it offers action buttons.
/// Why:
/// the notification includes Learn more only when the server lists this capability;
/// otherwise the text stands alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CAPABILITY_ACTIONS = "actions";
/// ```
pub const CAPABILITY_ACTIONS: &str = "actions";

/// What:
/// `FolderWriteNotificationContent` is everything one folder write notification shows.
/// Why:
/// the thread and the bus layer take the decided words,
/// link and urgency from this one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderWriteNotificationContent = "title" | "body" | "helpUrl" | "urgency";
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderWriteNotificationContent {
    /// The bold first line of the design text,
    /// shown as the notification title.
    pub title: String,
    /// The paragraph of the design text,
    /// shown whole as the notification body.
    pub body: String,
    /// The release-pinned help page address the Learn more action opens.
    pub help_url: String,
    /// The `urgency` hint:
    /// `URGENCY_NORMAL` for a change text and `URGENCY_LOW` otherwise.
    pub urgency: u8,
}

/// What:
/// `Batch` is one prepared notification with the history key and situation code it commits.
/// Why:
/// the ledger records the folder and situation only after the service accepts the notification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Batch = { folderKey: number; situationCode: number; content: FolderWriteNotificationContent };
/// ```
pub(crate) struct Batch {
    /// Keyed hash of the folder path,
    /// with no readable path in it.
    pub(crate) folder_key: u64,
    /// The small stored code of the situation.
    pub(crate) situation_code: u8,
    /// The words and urgency to send.
    pub(crate) content: FolderWriteNotificationContent,
}

/// What:
/// `Ledger` remembers which folder was last announced for which situation.
/// Why:
/// a repeat for the same folder and situation stays quiet in this process and after a restart,
/// while a changed situation is announced again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Ledger { attempted = new Map(); delivered = new Map(); entryKey?: Uint8Array; }
/// ```
pub struct Ledger {
    /// Keystore secret that turns folder paths into unguessable stored keys;
    /// `None` keeps the memory-only rule.
    entry_key: Option<[u8; 32]>,
    /// What this process already attempted,
    /// keyed by the folder hash,
    /// so a failed post is not retried for every repeat.
    attempted: HashMap<u64, u8>,
    /// What a notification service accepted,
    /// keyed by the folder hash and loaded from the history file.
    delivered: BTreeMap<u64, u8>,
}

/// Methods of `Ledger`.
impl Default for Ledger {
    /// What:
    /// `default` builds an empty in-memory ledger with no keystore secret.
    /// Why:
    /// `new` and the restore path start from this empty shape.
    fn default() -> Self {
        return Ledger {
            entry_key: None,
            attempted: HashMap::new(),
            delivered: BTreeMap::new(),
        };
    }
}

/// What:
/// `situation_code` gives each situation its own small number for the history file.
/// Why:
/// the file stores no situation text,
/// and a changed situation must be told from the previous one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function situationCode(situation: FolderWriteFailureSituation): number { ... }
/// ```
pub fn situation_code(situation: &FolderWriteFailureSituation) -> u8 {
    // What:     `match situation` maps each borrowed variant to its fixed number.
    // Why:      the mapping is one list beside the variants,
    //           so a new situation gets its own code in the same place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (situation) { ... }
    // ```
    return match situation {
        // Plain situations take the low codes.
        FolderWriteFailureSituation::Snapshot => 0,
        // The disk image gets its own code.
        FolderWriteFailureSituation::DiskImage => 1,
        // The shared folder gets its own code.
        FolderWriteFailureSituation::SharedFolder => 2,
        // The drive connected read-only gets its own code.
        FolderWriteFailureSituation::DriveConnectedReadOnly => 3,
        // The other account's folder gets its own code.
        FolderWriteFailureSituation::AnotherAccountsFolder => 4,
        // The fallback text gets its own code.
        FolderWriteFailureSituation::AnythingElse => 5,
        // The three change situations take the high codes.
        FolderWriteFailureSituation::DriveBecameReadOnly => 6,
        // The folder that could be written before gets its own code.
        FolderWriteFailureSituation::FolderCouldBeWrittenBefore => 7,
        // The full drive gets its own code.
        FolderWriteFailureSituation::FullDrive => 8,
    };
}

/// What:
/// `notification_content` builds the title,
/// paragraph,
/// help address and urgency for one decided notice.
/// Why:
/// the design puts the bold line in the title and the paragraph in the body,
/// and the three change texts take normal urgency while the others take low.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notificationContent(notice: FolderWriteFailureNotice): FolderWriteNotificationContent {
///   const view = noticeView(notice);
///   return { title: view.title, body: view.body, helpUrl: view.helpUrl, urgency: view.prominent ? 1 : 0 };
/// }
/// ```
pub fn notification_content(notice: &FolderWriteFailureNotice) -> FolderWriteNotificationContent {
    // What:     `notice_view` splits the decided text and builds the release-pinned help address.
    // Why:      the same words and link serve the notification and the Settings line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const view = noticeView(notice);
    // ```
    let view = notice_view(notice);
    // What:     `if view.prominent` picks normal urgency for the three change texts and low for the rest.
    // Why:      D147 gives only the change messages the system's normal weight.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const urgency = view.prominent ? URGENCY_NORMAL : URGENCY_LOW;
    // ```
    let urgency: u8 = if view.prominent {
        URGENCY_NORMAL
    } else {
        URGENCY_LOW
    };
    // What:     This struct owns the title, paragraph, help address and urgency. Tail expression.
    // Why:      the bus layer sends exactly these values and decides nothing itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { title: view.title, body: view.body, helpUrl: view.helpUrl, urgency };
    // ```
    return FolderWriteNotificationContent {
        title: view.title,
        body: view.body,
        help_url: view.help_url,
        urgency,
    };
}

/// What:
/// `supports_actions` says whether the server's capability list includes `actions`.
/// Why:
/// a server without the capability shows no action button,
/// so the text stands alone instead of offering a button that does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function supportsActions(capabilities: string[]): boolean { return capabilities.includes("actions"); }
/// ```
pub fn supports_actions(capabilities: &[String]) -> bool {
    // What:     The loop compares each listed capability with `CAPABILITY_ACTIONS`.
    // Why:      an older server that omits the entry gets no action button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const capability of capabilities) { if (capability === CAPABILITY_ACTIONS) return true; }
    // ```
    for capability in capabilities {
        // What:     `&str` comparison checks this one entry. Tail inside the guard.
        // Why:      the server's list is the only source of the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (capability === CAPABILITY_ACTIONS) return true;
        // ```
        if capability == CAPABILITY_ACTIONS {
            return true;
        }
    }
    // What:     `false` means no entry matched. Tail expression.
    // Why:      without the capability the text stands alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// What:
/// `notification_actions` returns the alternating key and label list for `Notify`.
/// Why:
/// the freedesktop call takes actions as key-label pairs,
/// or an empty list when the server has no action support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notificationActions(actionsSupported: boolean): string[] {
///   return actionsSupported ? [ACTION_LEARN_MORE, ACTION_LABEL_LEARN_MORE] : [];
/// }
/// ```
pub fn notification_actions(actions_supported: bool) -> Vec<&'static str> {
    // What:     The guard returns an empty owned list when the server cannot show actions.
    // Why:      an unsupported action must not be sent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!actionsSupported) return [];
    // ```
    if !actions_supported {
        return Vec::new();
    }
    // What:     `vec!` builds the two borrowed strings in key-then-label order. Tail expression.
    // Why:      the one action is Learn more and opens the help page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [ACTION_LEARN_MORE, ACTION_LABEL_LEARN_MORE];
    // ```
    return vec![ACTION_LEARN_MORE, ACTION_LABEL_LEARN_MORE];
}

/// What:
/// `folder_key` turns a folder path into an opaque 64-bit key.
/// Why:
/// the history file stores only this key,
/// keyed with the keystore secret when one is available,
/// so it holds no readable path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderKey(folder: string, secret?: Uint8Array): number { ... }
/// ```
fn folder_key(
    folder: &Path,
    secret: Option<[u8; 32]>,
) -> u64 {
    // What:     `to_string_lossy()` borrows the path as text without taking ownership.
    // Why:      the fingerprint input is text,
    //           and a non-UTF-8 path still yields a stable lossy form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folderText = folder.toString();
    // ```
    let folder_text = folder.to_string_lossy();
    // What:     `match secret` hashes the path with the keystore secret or without it.
    // Why:      the secret keeps offline readers from testing guessed folder names against the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return secret ? fingerprint(hex(secret) + ":" + folderText) : fingerprint(folderText);
    // ```
    return match secret {
        // What:     `Some(secret)` binds the present secret value.
        // Why:      the keyed form hides the folder name from anyone without the secret.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const material = hex(secret) + ":" + folderText;
        // ```
        Some(key_secret) => {
            // What:     `format!` joins the hex secret and the folder text with a colon.
            // Why:      the two inputs cannot run into each other.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const material = `${hex(secret)}:${folderText}`;
            // ```
            let material = format!("{}:{folder_text}", crate::peakcache::encode_hex(&key_secret));
            // What:     `track_fingerprint` hashes the keyed material into a 64-bit number. Tail expression.
            // Why:      the stored file needs one fixed-width opaque key.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return fingerprint(material, 0, 0);
            // ```
            truepeak_core::track_fingerprint(&material, 0, 0)
        }
        // What:     `None` means no keystore secret was available.
        // Why:      the in-memory rule still needs a stable key for this process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return fingerprint(folderText, 0, 0);
        // ```
        None => truepeak_core::track_fingerprint(&folder_text, 0, 0),
    };
}

/// Methods of `Ledger`.
impl Ledger {
    /// What:
    /// `new` builds an empty in-memory ledger.
    /// Why:
    /// tests and callers without a persisted history need the same rules without disk work.
    pub fn new() -> Self {
        return Self::default();
    }

    /// What:
    /// `restore` loads the delivered history from the config folder.
    /// Why:
    /// the notifier thread reads it once at start,
    /// away from startup and playback.
    #[cfg(target_os = "linux")]
    pub(crate) fn restore() -> Self {
        // What:     `history::entry_key()` reads the keystore secret quietly.
        // Why:      the persisted keys are domain-separated by it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entryKey = history.entryKey();
        // ```
        let entry_key = history::entry_key();
        // What:     `history::load` reads the stored folder keys and situation codes.
        // Why:      a restart keeps quiet about the folder and situation already delivered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const delivered = history.load(entryKey);
        // ```
        let delivered = history::load(entry_key);
        // What:     This struct carries the secret and the loaded map into the process ledger. Tail expression.
        // Why:      the first report checks the loaded deliveries before posting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { entryKey, attempted: new Map(), delivered };
        // ```
        return Ledger {
            entry_key,
            attempted: HashMap::new(),
            delivered,
        };
    }

    /// What:
    /// `admit` applies the once-per-folder-and-situation rule in memory.
    /// Why:
    /// the pure tests and a caller without a delivery service need the same suppression without disk or bus.
    pub fn admit(
        &mut self,
        folder: &Path,
        notice: &FolderWriteFailureNotice,
    ) -> Option<FolderWriteNotificationContent> {
        // What:     `?` returns `None` when `prepare` says this folder and situation needs no notice.
        // Why:      a repeat must stay silent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const batch = this.prepare(folder, notice); if (!batch) return undefined;
        // ```
        let batch = self.prepare(folder, notice)?;
        // What:     `insert` records the accepted folder and situation in the delivered map.
        // Why:      the next repeat is suppressed without touching the history file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.delivered.set(batch.folderKey, batch.situationCode);
        // ```
        self.delivered.insert(batch.folder_key, batch.situation_code);
        // What:     The content of the prepared batch is the notification to show. Tail expression.
        // Why:      the caller gets the title, body, link and urgency.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return batch.content;
        // ```
        return Some(batch.content);
    }

    /// What:
    /// `prepare` decides whether this folder and situation still needs a notification.
    /// Why:
    /// the worker calls it before any bus work,
    /// so a repeat neither connects nor logs.
    pub(crate) fn prepare(
        &mut self,
        folder: &Path,
        notice: &FolderWriteFailureNotice,
    ) -> Option<Batch> {
        // What:     `folder_key` hashes the path into the opaque stored key.
        // Why:      no readable path enters the ledger or the history file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = folderKey(folder, this.entryKey);
        // ```
        let key: u64 = folder_key(folder, self.entry_key);
        // What:     `situation_code` maps the decided situation to its small stored number.
        // Why:      a changed situation is told from the one already announced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const code = situationCode(notice.situation);
        // ```
        let code: u8 = situation_code(&notice.situation);
        // What:     `attempted.get(&key) == Some(&code)` checks what this process already tried.
        // Why:      a repeat in the same situation posts nothing,
        //           including after a failed post that already logged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.attempted.get(key) === code) return undefined;
        // ```
        if self.attempted.get(&key) == Some(&code) {
            tracing::debug!("folder write notification already attempted for this situation");
            return None;
        }
        // What:     `delivered.get(&key) == Some(&code)` checks what a previous run delivered.
        // Why:      a restart leaves the same folder and situation quiet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.delivered.get(key) === code) { this.attempted.set(key, code); return undefined; }
        // ```
        if self.delivered.get(&key) == Some(&code) {
            // What:     `insert` marks this situation as attempted in this process.
            // Why:      later repeats skip without checking the history again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.attempted.set(key, code);
            // ```
            self.attempted.insert(key, code);
            tracing::debug!("folder write notification already delivered for this situation");
            return None;
        }
        // What:     `insert` records this new folder-and-situation attempt.
        // Why:      repeated reports of the same situation post only once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.attempted.set(key, code);
        // ```
        self.attempted.insert(key, code);
        tracing::info!("folder write notification prepared");
        // What:     `notification_content` builds the title, body, help address and urgency.
        // Why:      the batch carries exactly what the bus layer sends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const content = notificationContent(notice);
        // ```
        let content = notification_content(notice);
        // What:     The prepared batch with its history key, situation code and content. Tail expression.
        // Why:      the worker commits it only after the service accepts the notification.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { folderKey: key, situationCode: code, content };
        // ```
        return Some(Batch {
            folder_key: key,
            situation_code: code,
            content,
        });
    }

    /// What:
    /// `delivered` remembers an accepted folder and situation and saves the history on Linux.
    /// Why:
    /// D122's rule stands here too:
    /// the service must accept the notification before the app saves the record.
    /// What:
    /// `forget` drops what this process and the history remember about one folder's situation.
    /// Why:
    /// when a write works again,
    /// a later failure of the same folder is told anew (D147).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forget(folder: string): void { this.attempted.delete(key); this.delivered.delete(key); }
    /// ```
    pub(crate) fn forget(
        &mut self,
        folder: &Path,
    ) {
        // What:     Hash the folder the same way `prepare` does.
        // Why:      both maps are keyed by that hash.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = folderKey(folder, this.entryKey);
        // ```
        let key: u64 = folder_key(folder, self.entry_key);
        // What:     Drop the folder from both maps.
        // Why:      a later failure must be told again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.attempted.delete(key); this.delivered.delete(key);
        // ```
        self.attempted.remove(&key);
        self.delivered.remove(&key);
        #[cfg(target_os = "linux")]
        history::save(&self.delivered, self.entry_key);
    }

    /// What:
    /// `pub(crate) fn delivered(&mut self, batch: Batch)` remembers an accepted folder and situation.
    /// Why:
    /// a repeat for this folder and situation stays quiet.
    pub(crate) fn delivered(&mut self, batch: Batch) {
        // What:     `insert` suggests to the reader that the delivered map now holds this situation.
        // Why:      a later repeat for this folder and situation stays quiet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.delivered.set(batch.folderKey, batch.situationCode);
        // ```
        self.delivered.insert(batch.folder_key, batch.situation_code);
        // What:     `history::save` persists the delivered map on Linux.
        // Why:      the suppression survives a restart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // history.save(this.delivered, this.entryKey);
        // ```
        #[cfg(target_os = "linux")]
        history::save(&self.delivered, self.entry_key);
    }
}

/// Tests for the pure rules in `folder_write_notification_logic_tests.rs`.
#[cfg(test)]
#[path = "folder_write_notification_logic_tests.rs"]
mod tests;
