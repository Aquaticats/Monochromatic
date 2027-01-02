//! What:
//!     Builds the one line a Linux guest's POSIX shell reads from the words a caller gave after `--`,
//!     quoting each of several words so the shell reads it back as that word alone.
//! Why:
//!     Beam's and Podman's `exec` hand their shell the same line,
//!     and one word stays a whole shell line with its own pipes,
//!     lists and quoting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/exec-shell.ts: posixQuotedWord and shellLineFromWords
//! ```

/// Quote one word so a POSIX shell reads it back as that word alone.
/// What:
///     `fn posix_quoted_word(word: &str) -> String` wraps `word` in single quotes,
///     closing and reopening the quoted run around each single quote the word itself holds.
///     Its sibling is a word left unquoted,
///     which a shell splits at spaces and expands.
/// Why:
///     Today's `posixQuotedWord` quotes each word of a several-word command this way,
///     so no space,
///     quote or `$` in a word reaches the shell's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const posixQuotedWord = (word) => `'${word.replaceAll("'", "'\\''")}'`;
/// ```
pub(crate) fn posix_quoted_word(word: &str) -> String {
    // What: the word's single quotes replaced by `'\''`, wrapped in single quotes.
    // Why:  one single-quoted run cannot hold a single quote, so each one closes,
    //       escapes and reopens the run.
    return format!("'{}'", word.replace('\'', "'\\''"));
}

/// Build the line the guest's POSIX shell reads from the caller's words.
/// What:
///     `pub(crate) fn shell_line_from_words(words: &[String]) -> String` answers the one word unchanged
///     when the caller gave one,
///     else every word quoted and joined by single spaces.
///     Its sibling is today's `shellLineFromWords` for Linux,
///     which also joins a Windows guest's words without quotes.
/// Why:
///     Several words become one shell line whose first word is the command and the rest its words,
///     and one word keeps its pipes,
///     lists and quoting for the shell itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shellLineFromWords = ({ osFamily: 'linux', words }) => words.length === 1 ? words[0] : words.map(posixQuotedWord).join(' ');
/// ```
pub(crate) fn shell_line_from_words(words: &[String]) -> String {
    if words.len() == 1 {
        // What: `words[0].clone()` reads the first word and copies its owned `String`.
        //       The sibling `.as_str()` would only borrow it.
        // Why:  the caller's word list must stay whole while this function answers a new line,
        //       and one word is the whole shell line the guest's shell reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return words[0];
        // ```
        return words[0].clone();
    }
    // What: the words quoted so far, in the caller's order.
    // Why:  the shell reads each one back as its own word.
    let mut quoted: Vec<String> = Vec::with_capacity(words.len());
    for word in words {
        quoted.push(posix_quoted_word(word.as_str()));
    }
    // What: the quoted words joined by single spaces.
    // Why:  the shell splits them at those spaces into the caller's words again.
    return quoted.join(" ");
}

/// Build the line a typed `exec` sends a POSIX guest that may be a `run-commit` machine.
/// What:
///     `pub(crate) fn typed_exec_shell_line_from_words(words: &[String]) -> String` builds the caller's line as
///     `shell_line_from_words` does,
///     then puts one short prefix before it and keeps it after the prefix:
///     `f=/usr/local/lib/mvm-start-where-the-run-works; [ -x "$f" ] && exec "$f" '<line>'; <line>`.
///     The quoted copy is one word for the start file,
///     so a line holding a quote,
///     a newline,
///     a here-document,
///     a comment or a trailing `&` reaches it whole.
///     Its sibling is `shell_line_from_words` without the prefix,
///     which mvm's own calls keep.
/// Why:
///     A `run-commit` setup writes that start file executable,
///     naming the account and checkout its command ran in,
///     and the file itself switches account and folder before running the line.
///     A guest without the file falls through to the same line unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// shellLineFromWords({ osFamily: 'linux', startWhereRunWorked: true, words });
/// ```
pub(crate) fn typed_exec_shell_line_from_words(words: &[String]) -> String {
    // What: the caller's line as today's program builds it.
    // Why:  both copies of it, quoted and raw, are that one line.
    let line: String = shell_line_from_words(words);
    // What: the prefix, the caller's line quoted as one word, and the line again.
    // Why:  the start file runs the quoted copy when it stands,
    //       and the shell runs the raw copy when it does not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `f=${START_WHERE_THE_RUN_WORKED_PATH}; [ -x "$f" ] && exec "$f" ${posixQuotedWord(line)}; ${line}`
    // ```
    return format!(
        "f=/usr/local/lib/mvm-start-where-the-run-works; [ -x \"$f\" ] && exec \"$f\" {}; {}",
        posix_quoted_word(line.as_str()),
        line
    );
}
