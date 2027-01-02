//! What:
//!     The names `--needs` accepts,
//!     the reasons collected for each thing a machine carries,
//!     the refusal of an unknown need name,
//!     and the token and marker readers that ask for a reason.
//! Why:
//!     Today's program names the same reasons in the same order and refuses an unknown word with the same sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-need-reasons.ts
//! ```

/// What:
///     Bring in the format trait the refusal is printed with.
///     Its sibling would be a plain `String` field the caller prints;
///     `Display` lets a caller print the refusal wherever it prints an error.
/// Why:
///     The path of the command prints the refusal as the error's message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class Error prints its message with toString()
/// ```
use std::fmt;

/// What:
///     Bring in the Android marker texts the command line is read for.
///     Its sibling would be a copy of the list,
///     which could drift from the package-file reader;
///     both readers use the one list.
/// Why:
///     A marker in the command line and a marker in a package file ask for the same SDK.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ANDROID_MARKERS } from './run-commit-package-needs.ts';
/// ```
use super::what_a_package_folder_holds::{
    ANDROID_MARKERS,
    ANDROID_NDK_MARKERS,
};

/// What:
///     Bring in the list helper that keeps one text once in command order.
///     Its sibling would be a set,
///     which would lose the order the reasons were found in.
/// Why:
///     The reasons keep command order and a repeat adds nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reasons.add(reason); // a Set keeps insertion order
/// ```
use super::words_of_a_command::push_once;

/// What:
///     Names `--needs` accepts for the things the recognition knows.
///     Its siblings would be four separate constants or a list with a description each;
///     the refusal prints these names in this order,
///     so one list says it once.
/// Why:
///     A known name adds its reason directly and an unknown one is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_NEED_NAMES = ['rust', 'npm', 'android', 'pinned-tools'] as const;
/// ```
const RUN_COMMIT_NEED_NAMES: [&str; 9] = [
    "rust",
    "npm",
    "android",
    "android-ndk",
    "pinned-tools",
    "java",
    "windows-target",
    "qml",
    "desktop",
];

/// What:
///     The refusal of a `--needs` value that is neither a known name nor a package folder of this repository.
///     Its siblings would be a plain `String` and a code enum;
///     the message is the whole answer,
///     so one text field holds it.
/// Why:
///     The caller prints one sentence naming the value and the names it accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Error(`mvm run-commit --needs does not know "${value}": ...`);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnknownNeed {
    /// The sentence naming the refused value and the names `--needs` accepts.
    message: String,
}

/// What:
///     Print the refusal as the sentence the refusal was built with.
///     Its sibling would be a derived debug print;
///     the caller prints this sentence to a person.
/// Why:
///     The command prints its error's text,
///     which today is the sentence `unknownNeedError` built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message
/// ```
impl fmt::Display for UnknownNeed {
    /// What:
    ///     Write the refusal's sentence into the formatter.
    /// Why:
    ///     The program prints the error with `{}` or `to_string()`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(error.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// What:
///     Mark the refusal as a standard error value.
///     Its sibling would be no trait,
///     so a generic `Result<_, E>` caller could not ask for `Error`;
///     this makes the refusal a normal Rust error.
/// Why:
///     A caller can propagate the refusal with `?` or print it as any other error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class extends Error
/// ```
impl std::error::Error for UnknownNeed {}

/// What:
///     The reasons collected for each thing a machine carries,
///     in the order each was first asked for.
///     Its siblings would be four separate lists or a set per thing;
///     one record with four lists keeps the four together,
///     and a list keeps insertion order like today's Set.
/// Why:
///     The machine-carries line prints each reason and its order matters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitNeedReasons = { readonly android: readonly string[]; readonly npm: readonly string[]; readonly pinnedTools: readonly string[]; readonly rust: readonly string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NeedReasons {
    /// What asked for the Android SDK and Java.
    pub android: Vec<String>,
    /// What asked for the Android NDK.
    pub android_ndk: Vec<String>,
    /// What asked for the desktop,
    /// font,
    /// media and accessibility packages.
    pub desktop: Vec<String>,
    /// What asked for only the JDK.
    pub java: Vec<String>,
    /// What asked for the repository's npm packages.
    pub npm: Vec<String>,
    /// What asked for the repository's pinned build tools.
    pub pinned_tools: Vec<String>,
    /// What asked for the Qt QML runtime.
    pub qml: Vec<String>,
    /// What asked for Rust and a C compiler.
    pub rust: Vec<String>,
    /// What asked for the Windows Rust target and its linker.
    pub windows_target: Vec<String>,
}

/// What:
///     Add one reason to the list of the thing it asks for.
/// Why:
///     Each list keeps command order and adds a reason once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reasons.rust.add(reason);
/// ```
impl NeedReasons {
    /// What:
    ///     Add one reason for the Android SDK and Java,
    ///     keeping first-asked order.
    /// Why:
    ///     A package folder,
    ///     a tool name and a marker all ask for the same Android preparation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.android.add(reason);
    /// ```
    pub(crate) fn add_android(
        &mut self,
        reason: String,
    ) {
        push_once(&mut self.android, reason);
    }

    /// What:
    ///     Add one reason for the Android NDK,
    ///     keeping first-asked order.
    /// Why:
    ///     A package folder with native code,
    ///     a native tool name and `--needs android-ndk` all ask for the NDK.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.androidNdk.add(reason);
    /// ```
    pub(crate) fn add_android_ndk(
        &mut self,
        reason: String,
    ) {
        push_once(&mut self.android_ndk, reason);
    }

    /// What:
    ///     Add one reason for the desktop,
    ///     font,
    ///     media and accessibility packages,
    ///     keeping first-asked order.
    ///     Its sibling would be a boolean flag,
    ///     which would lose the line naming what asked for the packages.
    /// Why:
    ///     `--needs desktop` asks for that preparation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.desktop.add(reason);
    /// ```
    pub(crate) fn add_desktop(
        &mut self,
        reason: String,
    ) {
        push_once(&mut self.desktop, reason);
    }

    /// What:
    ///     Add one reason for the repository's npm packages,
    ///     keeping first-asked order.
    /// Why:
    ///     A package folder,
    ///     a JavaScript tool name and `--needs` all ask for the workspace install.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.npm.add(reason);
    /// ```
    pub(crate) fn add_java(
        &mut self,
        reason: String,
    ) {
        push_once(&mut self.java, reason);
    }

    /// What:
    ///     Add one reason for the repository's npm packages,
    ///     keeping first-asked order.
    /// Why:
    ///     A package folder,
    ///     a JavaScript tool name and `--needs` all ask for the workspace install.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.npm.add(reason);
    /// ```
    pub(crate) fn add_npm(
        &mut self,
        reason: String,
    ) {
        push_once(&mut self.npm, reason);
    }

    /// What:
    ///     Add one reason for the repository's pinned build tools,
    ///     keeping first-asked order.
    /// Why:
    ///     A tool name and `--needs` both ask for the pinned toolchain alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.pinnedTools.add(reason);
    /// ```
    pub(crate) fn add_pinned_tool(
        &mut self,
        reason: String,
    ) {
        push_once(&mut self.pinned_tools, reason);
    }

    /// What:
    ///     Add one reason for Rust and a C compiler,
    ///     keeping first-asked order.
    /// Why:
    ///     A package folder,
    ///     a C tool name and `--needs` all ask for the Rust preparation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.rust.add(reason);
    /// ```
    pub(crate) fn add_qml(
        &mut self,
        reason: String,
    ) {
        push_once(&mut self.qml, reason);
    }

    /// What:
    ///     Add one reason for Rust and a C compiler,
    ///     keeping first-asked order.
    /// Why:
    ///     A package folder,
    ///     a C tool name and `--needs` all ask for the Rust preparation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.rust.add(reason);
    /// ```
    pub(crate) fn add_rust(
        &mut self,
        reason: String,
    ) {
        push_once(&mut self.rust, reason);
    }

    /// What:
    ///     Add one reason for the Windows Rust target and its linker,
    ///     keeping first-asked order.
    /// Why:
    ///     `--needs windows-target` asks for that preparation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.windowsTarget.add(reason);
    /// ```
    pub(crate) fn add_windows_target(
        &mut self,
        reason: String,
    ) {
        push_once(&mut self.windows_target, reason);
    }
}

/// What:
///     Whether one text is a need name `--needs` knows.
/// Why:
///     A known name is accepted without probing a folder,
///     and an unknown one is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isKnownNeedName('android'); // true
/// ```
pub(crate) fn is_known_need_name(value: &str) -> bool {
    return RUN_COMMIT_NEED_NAMES.contains(&value);
}

/// What:
///     Build the refusal of a need name or package folder `--needs` does not know.
/// Why:
///     Same refusal sentence as today's program names the value and what may be named instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unknownNeedError('not-a-need');
/// ```
pub(crate) fn unknown_need_error(value: &str) -> UnknownNeed {
    return UnknownNeed {
        message: format!(
            "mvm run-commit --needs does not know \"{value}\": name one of {}, or a package folder such as package/music-player/android-app",
            RUN_COMMIT_NEED_NAMES.join(", "),
        ),
    };
}

/// What:
///     The command tokens that name one of the tool words,
///     alone or as a path's program,
///     each once in command order.
/// Why:
///     A tool named by the command asks for the preparation its list names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reasonsOfWords({ tokens: ['/usr/bin/cargo', 'test'], words: ['cargo'] }); // ['/usr/bin/cargo']
/// ```
pub(crate) fn reasons_of_words(
    tokens: &[String],
    words: &[&str],
) -> Vec<String> {
    let mut reasons: Vec<String> = Vec::new();
    for token in tokens {
        // Whether this token names one of the tool words,
        // alone or as a path's program.
        let mut matches = false;
        for word in words {
            if token == word || token.ends_with(format!("/{word}").as_str()) {
                matches = true;
            }
        }
        if matches {
            push_once(&mut reasons, token.clone());
        }
    }
    return reasons;
}

/// What:
///     The tokens or marker text that asked for the Android SDK and Java.
///     Its sibling would be the raw token list including repeats;
///     the caller adds them to a list that keeps each once.
/// Why:
///     A command naming `ANDROID_HOME` or an Android Gradle plugin asks for the SDK and Java.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// androidMarkerReasons({ tokens: ['ANDROID_HOME'], text: 'ANDROID_HOME' }); // ['ANDROID_HOME']
/// ```
pub(crate) fn android_marker_reasons(
    text: &str,
    tokens: &[String],
) -> Vec<String> {
    // The first marker the command line mentions, when it mentions one.
    let mut mentioned_marker: Option<&str> = None;
    for marker in ANDROID_MARKERS {
        if text.contains(marker) {
            mentioned_marker = Some(marker);
            break;
        }
    }
    // What: stop when the command line mentions no marker at all.
    // Why: a marker ran across punctuation that the tokens dropped is still a mention of the marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mentionedMarker === undefined) return [];
    // ```
    let Some(mentioned) = mentioned_marker else {
        return Vec::new();
    };
    // The tokens that mention a marker, in command order.
    let mut marker_reasons: Vec<String> = Vec::new();
    for token in tokens {
        let mut mentions_marker = false;
        for marker in ANDROID_MARKERS {
            if token.contains(marker) {
                mentions_marker = true;
            }
        }
        if mentions_marker {
            marker_reasons.push(token.clone());
        }
    }
    if marker_reasons.is_empty() {
        return vec![String::from(mentioned)];
    }
    return marker_reasons;
}
/// What:
///     The tokens or marker text that asked for the Android NDK.
///     Its sibling is `android_marker_reasons`,
///     which asks for the wider Android SDK and Java set;
///     this one names only the NDK markers.
/// Why:
///     A command naming `ANDROID_NDK_HOME`,
///     `cargo-ndk` or `ndk-build` asks for the NDK group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// androidNdkMarkerReasons({ tokens: ['ANDROID_NDK_HOME'], text: 'ANDROID_NDK_HOME' }); // ['ANDROID_NDK_HOME']
/// ```
pub(crate) fn android_ndk_marker_reasons(
    text: &str,
    tokens: &[String],
) -> Vec<String> {
    // The first NDK marker the command line mentions, when it mentions one.
    let mut mentioned_marker: Option<&str> = None;
    for marker in ANDROID_NDK_MARKERS {
        if text.contains(marker) {
            mentioned_marker = Some(marker);
            break;
        }
    }
    // What: stop when the command line mentions no NDK marker at all.
    // Why: a marker ran across punctuation that the tokens dropped is still a mention of the marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mentionedMarker === undefined) return [];
    // ```
    let Some(mentioned) = mentioned_marker else {
        return Vec::new();
    };
    // The tokens that mention an NDK marker, in command order.
    let mut marker_reasons: Vec<String> = Vec::new();
    for token in tokens {
        let mut mentions_marker = false;
        for marker in ANDROID_NDK_MARKERS {
            if token.contains(marker) {
                mentions_marker = true;
            }
        }
        if mentions_marker {
            marker_reasons.push(token.clone());
        }
    }
    if marker_reasons.is_empty() {
        return vec![String::from(mentioned)];
    }
    return marker_reasons;
}
