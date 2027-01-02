//! What:
//!     A command line read as the words and package folder paths its needs come from.
//! Why:
//!     Tool names and package folders decide what a run-commit machine carries,
//!     and these are the character rules today's program reads them with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-work-needs.ts: isTokenCharacter, isPackagePathCharacter, wordTokensOf, packagePathsOf
//! ```

/// What:
///     The package-task marker in a command line.
///     Its siblings would be a regular expression and a list of known task names;
///     the marker is one exact text,
///     so it is one constant.
/// Why:
///     A package folder named by a task starts at this marker,
///     and the marker is the same one Pants tasks always write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACKAGE_MARKER = '//package/';
/// ```
const PACKAGE_MARKER: &str = "//package/";

/// What:
///     Whether one character is kept in a command word.
///     The sibling would be `char::is_alphanumeric`,
///     which keeps other scripts' letters too;
///     a word keeps only ASCII letters,
///     digits and the six punctuation marks below.
/// Why:
///     A word holds only the characters a tool name or a path is spelled with,
///     so quotes and other punctuation around a tool name fall away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isTokenCharacter('a'); // true
/// ```
fn is_token_character(character: char) -> bool {
    return character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.' | '/' | ':',);
}

/// What:
///     Whether one character can stand inside a package path.
///     Its sibling is the word character set,
///     which leaves `@` out;
///     a scoped package folder needs `@`.
/// Why:
///     A package path ends at the first character that is neither a word character nor `@`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isPackagePathCharacter('-'); // true
/// ```
fn is_package_path_character(character: char) -> bool {
    return is_token_character(character) || character == '@';
}

/// What:
///     Keep one text in a list only when it is not there yet.
///     The sibling would be a set,
///     which loses the order the texts were found in.
/// Why:
///     The reasons and the package paths keep command order,
///     and a repeat adds nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!list.includes(item)) list.push(item);
/// ```
pub(crate) fn push_once(
    list: &mut Vec<String>,
    item: String,
) {
    if !list.contains(&item) {
        list.push(item);
    }
}

/// What:
///     Split a command line into its word tokens,
///     dropping punctuation around them.
///     The sibling would be `str::split_whitespace`,
///     which splits on every space kind
///     and would not join the pieces a dropped punctuation mark separated;
///     today's program splits on a space,
///     tab or line feed and drops every other non-word character.
/// Why:
///     Tool names are compared with these tokens,
///     and a quote or a shell operator beside one must not hide it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wordTokensOf("pants --no-pantsd '//package/logger/core:build'");
/// ```
pub(crate) fn word_tokens_of(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();
    for character in text.chars() {
        if character == ' ' || character == '\t' || character == '\n' {
            if !current.is_empty() {
                // What: `std::mem::take` leaves an empty text in `current` and hands the built word back for the list.
                // Why: the next word starts empty without a second allocation.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // words.push(current); current = '';
                // ```
                words.push(std::mem::take(&mut current));
            }
        } else if is_token_character(character) {
            current.push(character);
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    return words;
}

/// What:
///     Extract the package folder paths a command line names,
///     in the order named and each once.
///     Its sibling would be a path reader of the filesystem,
///     which would read nothing here:
///     a package path is the text after a Pants marker.
/// Why:
///     Each named package folder is inspected for manifests and Android files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// packagePathsOf('pants --no-pantsd export-codegen //package/logger/core:build');
/// // ['package/logger/core']
/// ```
pub(crate) fn package_paths_of(text: &str) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    let mut segments = text.split(PACKAGE_MARKER);
    // What: skip the text before the first marker; only what follows a marker names a package.
    // Why: a marker is what starts a package path in a command line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // segments.slice(1);
    // ```
    segments.next();
    for segment in segments {
        // What: the longest run of package-path characters at the start of this segment.
        // Why: a task suffix, whitespace or punctuation after it ends the package path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const raw = segment.slice(0, firstNonPackagePathCharacter);
        // ```
        let mut raw = String::new();
        for character in segment.chars() {
            if !is_package_path_character(character) {
                break;
            }
            raw.push(character);
        }
        // What: the path before a task suffix: the text before the first colon.
        // Why: `//package/logger/core:build` names the package folder `package/logger/core`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [rest] = raw.split(':');
        // ```
        let rest: &str = raw.split(':').next().unwrap_or("");
        if !rest.is_empty() {
            let path = format!("package/{rest}");
            push_once(&mut paths, path);
        }
    }
    return paths;
}
