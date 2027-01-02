//! What:
//!     What one command needs prepared on its machine,
//!     inferred from its words,
//!     the package folders it names and what `--needs` adds.
//! Why:
//!     A repository with a lock keeps only what the command can use,
//!     and each need keeps the reason that asked for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-work-needs.ts: runCommitNeedsOf and RunCommitNeeds
//! ```

/// What:
///     Bring in the lock search's own answer reader.
///     Its sibling is the search helper above;
///     the search itself walks the folders.
/// Why:
///     The lock root is answered by the one lock search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockRootOf } from './run-commit-work-needs.ts';
/// ```
use super::lock_root::lock_root_of;
/// What:
///     Bring in the handed-in disk answers and the lock search.
///     Its siblings would be direct file calls,
///     which this folder must not make;
///     the answers hold what the caller read at each probed path.
/// Why:
///     The nearest lock root decides the package folders the command names into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockRootOf } from './run-commit-work-needs.ts';
/// ```
use super::what_the_disk_answered::WhatTheDiskAnswered;

/// What:
///     Bring in what `--needs` adds after the words were read.
///     Its sibling would be adding those reasons here,
///     which would mix two reading orders.
/// Why:
///     The reasons `--needs` names come after the reasons the words gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { applyAddedNeeds } from './run-commit-added-needs.ts';
/// ```
use super::added_needs::apply_added_needs;
/// What:
///     Bring in the word reader,
///     the reason readers and the tool word lists.
///     Its siblings would be one list per reader passed in;
///     the word lists of this folder stay here and the readers stay beside them.
/// Why:
///     Words,
///     tokens,
///     package paths and markers each ask for a preparation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { reasonsOfWords, androidMarkerReasons } from './run-commit-need-reasons.ts';
/// ```
use super::need_reasons::{
    NeedReasons,
    UnknownNeed,
    android_marker_reasons,
    android_ndk_marker_reasons,
    is_known_need_name,
    reasons_of_words,
    unknown_need_error,
};
/// What:
///     Bring in the tool word lists.
///     Its sibling would be an argument list per preparation;
///     the lists stand in this folder,
///     and the words reader reads them in the order they are listed here.
/// Why:
///     Each tool word list asks for its preparation in a fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // C_COMPILER_WORDS and JAVASCRIPT_TOOL_WORDS above
/// ```
use super::tool_words::{
    ANDROID_NDK_TOOL_WORDS,
    ANDROID_TOOL_WORDS,
    C_COMPILER_WORDS,
    JAVASCRIPT_TOOL_WORDS,
    TASK_RUNNER_WORDS,
    TOOLCHAIN_ONLY_WORDS,
};
/// What:
///     Bring in the package folder readers.
///     Its sibling would be a copy of the manifest checks here,
///     which could drift.
/// Why:
///     A package named by the words adds the same reasons its files give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { packageKindOf, packageNeedsAndroidSdk } from './run-commit-need-reasons.ts';
/// ```
use super::what_a_package_folder_holds::{
    package_kind_of,
    package_needs_android_ndk,
    package_needs_android_sdk,
};
/// What:
///     Bring in the word and package path readers.
///     Its sibling would be reading the joined text here,
///     which would drift from the probe path list's parse.
/// Why:
///     The tokens find tool names and the package paths find package folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { packagePathsOf, wordTokensOf } from './run-commit-work-needs.ts';
/// ```
use super::words_of_a_command::{
    package_paths_of,
    word_tokens_of,
};

/// What:
///     What one command needs prepared on its machine.
///     Its siblings would be four booleans without their reasons;
///     the machine-carries line prints the reasons,
///     so both stand in one record.
/// Why:
///     The plan reads the flags and the preparation reads the lock root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitNeeds = { readonly lockRoot?: string; readonly needsCCompiler: boolean; ... };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunCommitNeeds {
    /// The worktree root holding the lock,
    /// or nothing when the command names no repository this preparation serves.
    pub lock_root: Option<String>,
    /// Whether the C compiler and its headers must be installed.
    pub needs_c_compiler: bool,
    /// Whether the workspace's dependency install must run.
    pub needs_workspace: bool,
    /// Whether the Android SDK and JDK must be installed.
    pub needs_android_sdk: bool,
    /// Whether the Android NDK must be installed.
    pub needs_android_ndk: bool,
    /// Whether only the JDK must be installed.
    pub needs_java: bool,
    /// Whether the Windows Rust target and its linker must be installed.
    pub needs_windows_target: bool,
    /// Whether the Qt QML runtime must be installed.
    pub needs_qml_runtime: bool,
    /// Whether the desktop,
    /// font,
    /// media and accessibility packages must be installed.
    pub needs_desktop: bool,
    /// Whether any pinned toolchain is needed.
    pub needs_toolchain: bool,
    /// What asked for each thing the machine carries.
    pub reasons: NeedReasons,
}

/// What:
///     The empty answer when no ancestor holds the toolchain lock.
///     Its sibling would be a refusal;
///     today's program answers four false flags and no reasons.
/// Why:
///     Without a repository lock there is nothing to prepare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { needsAndroidSdk: false, needsCCompiler: false, needsToolchain: false, needsWorkspace: false, reasons: { android: [], npm: [], pinnedTools: [], rust: [] } };
/// ```
fn needs_without_a_lock() -> RunCommitNeeds {
    return RunCommitNeeds {
        lock_root: None,
        needs_android_sdk: false,
        needs_android_ndk: false,
        needs_c_compiler: false,
        needs_desktop: false,
        needs_java: false,
        needs_qml_runtime: false,
        needs_toolchain: false,
        needs_windows_target: false,
        needs_workspace: false,
        reasons: NeedReasons::default(),
    };
}

/// What:
///     Tell what one command line needs prepared from its words and `--needs`,
///     reading the named package folders against the lock root.
///     The caller probes the lock files in `paths_of_the_lock_search` order,
///     stops at the first that stands,
///     then reads each named package file under that lock root and hands every answer in `answers`.
/// Why:
///     Same need flags,
///     reasons in the same order and the same refusal of an unknown `--needs` word
///     as today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommitNeedsOf({ root, words: ['pants', '//package/logger/core:build'], addedNeeds: [] });
/// ```
pub fn run_commit_needs_of(
    root: &str,
    words: &[String],
    added_needs: &[String],
    answers: &WhatTheDiskAnswered,
) -> Result<RunCommitNeeds, UnknownNeed> {
    // What: the lock root when an ancestor holds the lock, else stop with the empty answer.
    // Why: without a repository lock only a known `--needs` name is accepted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockRoot = await lockRootOf({ root });
    // if (lockRoot === NO_LOCK_ROOT) { ... return { ... }; }
    // ```
    let Some(lock_root) = lock_root_of(root, answers) else {
        for value in added_needs {
            if !is_known_need_name(value.as_str()) {
                return Err(unknown_need_error(value.as_str()));
            }
        }
        return Ok(needs_without_a_lock());
    };
    let text = words.join(" ");
    let tokens = word_tokens_of(text.as_str());
    let package_paths = package_paths_of(text.as_str());
    let mut reasons = NeedReasons::default();
    for path in &package_paths {
        let kind = package_kind_of(lock_root.as_str(), path.as_str(), answers);
        if kind.rust {
            reasons.add_rust(path.clone());
        }
        if kind.javascript {
            reasons.add_npm(path.clone());
        }
        if package_needs_android_sdk(path.as_str(), lock_root.as_str(), answers) {
            reasons.add_android(path.clone());
        }
        if package_needs_android_ndk(path.as_str(), lock_root.as_str(), answers) {
            reasons.add_android(path.clone());
            reasons.add_android_ndk(path.clone());
        }
    }
    for reason in reasons_of_words(tokens.as_slice(), &C_COMPILER_WORDS) {
        reasons.add_rust(reason);
    }
    for reason in reasons_of_words(tokens.as_slice(), &JAVASCRIPT_TOOL_WORDS) {
        reasons.add_npm(reason);
    }
    for reason in reasons_of_words(tokens.as_slice(), &ANDROID_TOOL_WORDS) {
        reasons.add_android(reason);
    }
    for reason in reasons_of_words(tokens.as_slice(), &ANDROID_NDK_TOOL_WORDS) {
        reasons.add_android(reason.clone());
        reasons.add_android_ndk(reason);
    }
    for reason in reasons_of_words(tokens.as_slice(), &TOOLCHAIN_ONLY_WORDS) {
        reasons.add_pinned_tool(reason);
    }
    for reason in android_marker_reasons(text.as_str(), tokens.as_slice()) {
        reasons.add_android(reason);
    }
    for reason in android_ndk_marker_reasons(text.as_str(), tokens.as_slice()) {
        reasons.add_android(reason.clone());
        reasons.add_android_ndk(reason);
    }
    if package_paths.is_empty() {
        for reason in reasons_of_words(tokens.as_slice(), &TASK_RUNNER_WORDS) {
            reasons.add_npm(reason);
        }
    }
    apply_added_needs(added_needs, lock_root.as_str(), &mut reasons, answers)?;
    let needs_c_compiler = !reasons.rust.is_empty();
    let needs_workspace = !reasons.npm.is_empty();
    let needs_android_ndk = !reasons.android_ndk.is_empty();
    let needs_android_sdk = !reasons.android.is_empty() || needs_android_ndk;
    let needs_java = !reasons.java.is_empty();
    let needs_windows_target = !reasons.windows_target.is_empty();
    let needs_qml_runtime = !reasons.qml.is_empty();
    let needs_desktop = !reasons.desktop.is_empty();
    let needs_toolchain = needs_android_sdk
        || needs_c_compiler
        || needs_desktop
        || needs_java
        || needs_qml_runtime
        || needs_windows_target
        || needs_workspace
        || !reasons.pinned_tools.is_empty();
    return Ok(RunCommitNeeds {
        lock_root: Some(lock_root),
        needs_android_sdk,
        needs_android_ndk,
        needs_c_compiler,
        needs_desktop,
        needs_java,
        needs_qml_runtime,
        needs_toolchain,
        needs_windows_target,
        needs_workspace,
        reasons,
    });
}
