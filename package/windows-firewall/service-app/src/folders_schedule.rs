//! What:
//!     Which files could need a look at their signature.
//! Why:
//!     Reading a signature reads the whole file,
//!     so it is done only where a decision depends on it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // `signatureMightBeNeeded` and `versionRootsForPath` of ServiceCore.
//! ```

/// What:
///     `crate::core::ServiceCore` is the core state these methods read.
/// Why:
///     The scheduling methods live beside the core type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::folders::lowercase_name` gives the name of a file in small letters.
/// Why:
///     A program keeps its name through an update,
///     so another name needs no signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lowercaseName } from './folders.ts';
/// ```
use crate::folders::lowercase_name;
/// What:
///     `crate::paths::version_roots` lists the folders above the version folders in a path.
/// Why:
///     A new version of a program appears beside the old one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { versionRoots } from './paths.ts';
/// ```
use crate::paths::version_roots;
/// What:
///     `wfwc_rule_core::{ Target, WindowsPath, follows_update }` are the rule targets and path matching.
/// Why:
///     Signature need is decided from program answers and update following.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Target, WindowsPath, followsUpdate } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Target,
    WindowsPath,
    follows_update,
};

/// What the service asks about signatures.
impl ServiceCore {
    /// What:
    ///     `signature_might_be_needed` says whether one scanned file could match a stored program answer by update.
    /// Why:
    ///     Signatures cost reading the whole file,
    ///     so only files that could depend on one are read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// signatureMightBeNeeded(path: WindowsPath): boolean
    /// ```
    pub fn signature_might_be_needed(
        &self,
        candidate: &WindowsPath,
    ) -> bool {
        let file_name: Option<String> = lowercase_name(candidate.as_str());
        for rule in &self.data.rules {
            let Target::Program {
                path: stored_path,
                signer: Some(company),
                ..
            } = &rule.target
            else {
                continue;
            };
            if candidate == stored_path {
                return true;
            }
            let stored_name: String = match stored_path.file_name() {
                Some(name) => name.to_lowercase(),
                None => continue,
            };
            if file_name.as_deref() != Some(stored_name.as_str()) {
                continue;
            }
            if follows_update(
                stored_path,
                Some(company.as_str()),
                candidate,
                Some(company.as_str()),
            ) {
                return true;
            }
        }
        return false;
    }
    /// What:
    ///     `version_paths_under_root` lists the version roots a program rule watches.
    /// Why:
    ///     The driver arms a watcher for the place where a program's version folders appear.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// versionPathsUnderRoot(root: WindowsPath): WindowsPath[]
    /// ```
    pub fn version_roots_for_path(path: &WindowsPath) -> Vec<WindowsPath> {
        return version_roots(path);
    }
}
