//! What:
//!  The sentences a forced `git checkout-index` or `git mv` reading answers with when it has no paths to give:
//!  an absolute word that names no path below the worktree's top,
//!  a `checkout-index` region whose option words cannot be parsed,
//!  and a `checkout-index --stdin` region whose paths the guard never reads.
//! Why:
//!  Every one of these is a reading with no answer,
//!  and a reading that says nothing must reach the person as a failure and never as "nothing is in the way",
//!  because a form let through on a guess writes over a file nothing judged.
//!  The sentences live here so the file that reads the words and the file that feeds them both stay within the
//!  linter's line bound
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // namesNoPathBelow('/repo', '/elsewhere/a.txt') names the word and the top in its sentence
//! ```

/// What:
///  The sentence that refuses one word naming no path below the worktree's top.
/// Why:
///  A person who typed the word must know which word was refused,
///  what it was read against,
///  and how to write the path so the guard can read it,
///  and the sentence says what this reading does that another reading of the same word would not,
///  so a person whose path the worktree does hold knows why this command refused it.
///  The reading is lexical (`word_below_the_top`):
///  it resolves no symbolic link,
///  and an absolute word of a worktree whose top is the filesystem root has no top to be read against,
///  so the sentence names those two states rather than promising what Git would do at the word.
///  What Git itself does at such a word is another program's behaviour,
///  and this sentence claims none of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesNoPathBelow(worktreeTop: Buffer, word: Buffer): string;
/// ```
pub(crate) fn names_no_path_below(
    worktree_top: &[u8],
    word: &[u8],
) -> String {
    // What: `String::from_utf8_lossy` borrows the bytes and answers them as text, with each byte that is not
    //       UTF-8 replaced; `.to_string()` copies that view into an owned `String` the sentence can hold.
    // Why:  the sentence is printed, and a path is bytes rather than text.
    let top: String = String::from_utf8_lossy(worktree_top).to_string();
    // What: the same reading of the word the person typed.
    // Why:  the refusal names that word exactly as it was read.
    let named: String = String::from_utf8_lossy(word).to_string();
    // What: `format!` fills the two names into the sentence and answers it as owned text.
    // Why:  the caller passes it on as the refusal's message.
    return format!(
        "monochromatic-git-policy-cli: the word `{named}` names no path below the worktree at `{top}`, and a `git \
         checkout-index` or a `git mv` writes only paths below that top, so this command was not run and nothing \
         was written. This reading compares the word with the top as text and follows no symbolic link: a word \
         spelled through a link that names the top is refused here although the path it names lies inside the \
         worktree, and a worktree whose top is the filesystem root leaves an absolute word nothing to be read \
         against, so every absolute word is refused there. Name the path as it stands from the top of the worktree."
    );
}

/// What:
///  The sentence refusing a `git checkout-index` whose option words this reading cannot parse.
/// Why:
///  A region Git refuses is a reading with no answer,
///  and that must reach the person as a failure and never as "nothing is in the way".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionWordsUnreadable(): string;
/// ```
pub(crate) fn option_words_unreadable() -> String {
    // What: `String::from(<literal>)` owns a copy of the text baked into the program.
    // Why:  the caller passes the message on as the refusal's own text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'cannot read the option words of this checkout-index';
    // ```
    return String::from(
        "monochromatic-git-policy-cli cannot read the option words of this `git checkout-index`, so it cannot \
         tell which paths the command writes, and nothing was run.",
    );
}

/// What:
///  The sentence refusing a `git checkout-index --stdin` region,
///  whose paths this guard never reads.
/// Why:
///  The paths stand on a stream the guard does not read,
///  so any answer about them would be a guess,
///  and a reading that says nothing must not read as "nothing is in the way".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stdinPathsUnreadable(): string;
/// ```
pub(crate) fn stdin_paths_unreadable() -> String {
    // What: the same owned copy of one baked-in sentence.
    // Why:  the caller answers with it instead of asking Git about paths it does not know.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'cannot read the paths a checkout-index --stdin writes';
    // ```
    return String::from(
        "monochromatic-git-policy-cli cannot read the paths a `git checkout-index --stdin` writes, so it cannot \
         tell whether one of them is an entry no repository holds.",
    );
}
