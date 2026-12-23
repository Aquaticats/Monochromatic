//! What:
//!     The present-file,
//!     signature-cache and recording-setting methods of the service core.
//! Why:
//!     The cache reads and writes stay in a sibling file under the repository line limit,
//!     with the same pure decision state and no Windows call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class ServiceCore { ... }
//! ```

/// What:
///     `wfwc_rule_core::{ PresentFile, WindowsPath }` are the known file row and path value.
/// Why:
///     Present-file updates and signer lookups compare Windows paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PresentFile, WindowsPath } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    PresentFile,
    Rule,
    Signature,
    Target,
    WindowsPath,
    follows_update,
};

/// What:
///     `crate::core::ServiceCore` is the pure decision state whose cache these methods update.
/// Why:
///     Inherent methods live beside the struct module and share its public fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::SignatureCacheEntry` is the stored path,
///     size,
///     change time and signer row.
/// Why:
///     A new signature read stores one entry for the same stamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SignatureCacheEntry } from './data';
/// ```
use crate::data::SignatureCacheEntry;

/// What:
///     `present_file_still_needed` says whether any stored answer covers one known present file.
/// Why:
///     Finishing a plan forgets present files whose answers are gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function presentFileStillNeeded(file: PresentFile, rules: Rule[]): boolean
/// ```
pub(crate) fn present_file_still_needed(
    file: &PresentFile,
    rules: &[Rule],
) -> bool {
    for rule in rules {
        let matches: bool = match &rule.target {
            Target::Folder {
                path,
            } => file.path.is_in_folder(path),
            Target::Program {
                path,
                signer,
                ..
            } => {
                *path == file.path
                    || follows_update(path, signer.as_deref(), &file.path, file.signer.company())
            }
            Target::Port {
                ..
            } => false,
        };
        if matches {
            return true;
        }
    }
    return false;
}

/// The present-file,
/// signature-cache and recording methods of `ServiceCore`.
impl ServiceCore {
    /// What:
    ///     `prune_countdown_rule_ids` keeps only ids that a stored rule still has.
    /// Why:
    ///     An id whose rule ended,
    ///     was replaced or deleted must not stay in the state forever.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pruneCountdownRuleIds(): void
    /// ```
    pub(crate) fn prune_countdown_rule_ids(&mut self) {
        let mut kept: Vec<String> = Vec::new();
        for id in self.data.countdown_rule_ids.drain(..) {
            let mut live: bool = false;
            for rule in self.data.rules.iter() {
                if rule.id == id {
                    live = true;
                    break;
                }
            }
            if live {
                kept.push(id);
            }
        }
        self.data.countdown_rule_ids = kept;
    }

    /// What:
    ///     `forget_countdown_rule_id` removes one id from the answers nobody gave.
    /// Why:
    ///     Changing a countdown answer makes it the person's own decision,
    ///     so the pop-up countdown mark must not stay on the kept id.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forgetCountdownRuleId(ruleId: string): void
    /// ```
    pub(crate) fn forget_countdown_rule_id(
        &mut self,
        rule_id: &str,
    ) {
        // `Vec::new()` starts the kept ids empty; `String` owns each remaining id.
        let mut kept: Vec<String> = Vec::new();
        // `drain(..)` moves old ids out; the borrowed `rule_id` stays read-only for each comparison.
        for id in self.data.countdown_rule_ids.drain(..) {
            // `.as_str()` borrows the id text for the comparison without copying it.
            if id.as_str() == rule_id {
                continue;
            }
            kept.push(id);
        }
        self.data.countdown_rule_ids = kept;
    }

    /// What:
    ///     `signer_for_present` returns the known valid signer for one exact path.
    /// Why:
    ///     Refusal explanation and update following need the signer already read for a present file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// signerForPresent(path: WindowsPath): string | undefined
    /// ```
    pub fn signer_for_present(
        &self,
        path: &WindowsPath,
    ) -> Option<String> {
        for entry in &self.data.present {
            if entry.path == *path {
                return signature_company_text(&entry.signer);
            }
        }
        for entry in &self.data.signature_cache {
            if entry.path == *path {
                return signature_company_text(&entry.signer);
            }
        }
        return None;
    }
    /// What:
    ///     `cached_signature` returns the remembered signer when path,
    ///     size and change time all match.
    /// Why:
    ///     A signature is read again only when the file itself changed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cachedSignature(path: WindowsPath, size: number, modified: number): { signer: string | null } | undefined
    /// ```
    pub fn cached_signature(
        &self,
        path: &WindowsPath,
        size: u64,
        modified_seconds: i64,
    ) -> Option<Signature> {
        for entry in &self.data.signature_cache {
            if entry.path == *path
                && entry.size == size
                && entry.modified_seconds == modified_seconds
            {
                // `Some(entry.signer.clone())` remembers either a signer or an unsigned file for this stamp.
                return Some(entry.signer.clone());
            }
        }
        return None;
    }
    /// What:
    ///     `store_signature` remembers one file's signer at its path,
    ///     size and change time.
    /// Why:
    ///     The next check of an unchanged file costs no whole-file signature read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeSignature(path: WindowsPath, size: number, modified: number, signer: string | null): void
    /// ```
    pub fn store_signature(
        &mut self,
        path: &WindowsPath,
        size: u64,
        modified_seconds: i64,
        signer: Signature,
    ) {
        for entry in &mut self.data.signature_cache {
            if entry.path == *path {
                entry.size = size;
                entry.modified_seconds = modified_seconds;
                entry.signer = signer;
                return;
            }
        }
        self.data.signature_cache.push(SignatureCacheEntry {
            path: path.clone(),
            size,
            modified_seconds,
            signer,
        });
    }
    /// What:
    ///     `update_present_file` adds or replaces one known present file by path.
    /// Why:
    ///     A new program answer and a changed file stamp keep one row per path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// updatePresentFile(file: PresentFile): void
    /// ```
    pub fn update_present_file(
        &mut self,
        file: PresentFile,
    ) -> bool {
        for entry in &mut self.data.present {
            if entry.path == file.path {
                if *entry == file {
                    return false;
                }
                *entry = file;
                return true;
            }
        }
        self.data.present.push(file);
        return true;
    }
    /// What:
    ///     `last_folder_check` returns when one root was last checked,
    ///     or `None`.
    /// Why:
    ///     Tests and the runtime inspect the stored check time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lastFolderCheck(folder: WindowsPath): number | undefined
    /// ```
    pub fn last_folder_check(
        &self,
        folder: &WindowsPath,
    ) -> Option<i64> {
        for entry in &self.data.last_folder_checks {
            if entry.folder == *folder {
                return Some(entry.checked_at_unix_seconds);
            }
        }
        return None;
    }
    /// What:
    ///     `set_recording` records whether Windows records refused connections.
    /// Why:
    ///     State replies report the setting read or switched by the runtime.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setRecording(on: boolean): void
    /// ```
    pub fn set_recording(
        &mut self,
        on: bool,
    ) {
        self.data.recording = on;
    }
}

/// What:
///     `signature_company_text` returns a signature's company text when signed.
/// Why:
///     Both present-file and cached entries report their signer as owned text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signatureCompanyText(signature: Signature): string | undefined
/// ```
fn signature_company_text(signature: &Signature) -> Option<String> {
    let company: &str = signature.company()?;
    return Some(company.to_string());
}
