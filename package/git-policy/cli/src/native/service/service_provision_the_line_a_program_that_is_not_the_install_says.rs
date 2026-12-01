//! What:
//!  The one line a program that is not the installed wrapper says when it moves the link this account's commit
//!  service is started from:
//!  the words,
//!  and the reading that decides whether it is due.
//! Why:
//!  The owner answered on 2026-11-30
//!  that a program which is not the install says so in one line on its error output,
//!  naming the file it runs and the file the link named before,
//!  once per change of the link and never for the installed wrapper
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "Whether a program that is not the install says so when it moves the link").
//!  Any wrapper program may still point the link;
//!  nothing here refuses,
//!  and no commit changes its result because of this line.
//!  The link is one per runtime directory,
//!  and the service manager starts every worktree's service from it,
//!  so a build that points it becomes the program that lands the commits of every worktree whose service the
//!  manager starts before another command points the link back.
//!  That is what a person could not see before:
//!  the only trace was the manager's journal.
//!  The line is due when this command wrote the link and the file it named before was another file,
//!  compared by file and not by spelling,
//!  because what the manager starts is the file and a second spelling of the same program changes nothing for the
//!  person.
//!  A link that named no program is a change too:
//!  the first command of a session that points it at a build says so,
//!  which is the only time that build is named before every later command finds the link pointing at itself.
//!  Nothing is said where no install is known
//!  (`service_provision_which_program_the_install_is.rs`),
//!  because a program that cannot tell what the install is cannot say it is not it.
//!  The line goes through `crate::service_warn!`,
//!  which is the wrapper's error output for a command and the journal for the service,
//!  and never the protocol's socket nor a hook's standard output:
//!  one entry,
//!  one line,
//!  its own time at the end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (theLinkMovedToAnotherProgram(link, before, program, gitDir)) serviceWarn(theLine(link, before, program, installed));
//! ```

/// What:
///  Whether this command is to say that the link now names a program that is not the installed wrapper.
/// Why:
///  The whole decision sits in one place,
///  so the call site says what it means in one line,
///  and a control can ask the question without writing a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineIsDue(link: string, before: string | undefined, program: string, gitDir: string): boolean
/// ```
pub(crate) fn the_line_is_due(
    before: Option<&std::path::Path>,
    program: &std::path::Path,
    git_dir: &std::path::Path,
) -> Option<std::path::PathBuf> {
    // What: The installed wrapper of the repository this command runs in, or nothing when none is known.
    // Why:  A program that cannot name the install cannot say it is not it, and stays quiet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const installed = installTheRecordNames(gitDir); if (installed === undefined) return undefined;
    // ```
    let installed: std::path::PathBuf =
        crate::service_provision_which_program_the_install_is::install_the_record_names(git_dir)?;
    // What: This program and the install compared by file, through links and hard links alike.
    // Why:  An installed wrapper started through the toolchain's `current` link runs the versioned file,
    //       so the two spellings of one file must answer as one program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sameFile(program, installed)) return undefined;
    // ```
    if crate::real_git_candidate::same_file(program, installed.as_path()) {
        return None;
    }
    // What: The file the link named before, when it named this very program under another spelling.
    // Why:  Nothing changed for the person: the manager starts the same file,
    //       and saying "instead of that" would name a file that is this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (before !== undefined && sameFile(before, program)) return undefined;
    // ```
    if matches!(before, Some(named) if crate::real_git_candidate::same_file(named, program)) {
        return None;
    }
    // What: The install, handed back for the words that name it.
    // Why:  The caller prints one line and needs the file to name in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return installed;
    // ```
    return Some(installed);
}

/// What:
///  The line:
///  what happened to the link,
///  which program now serves every worktree whose service the manager starts,
///  and that nothing is asked of the person.
/// Why:
///   A person who did not know the link existed reads what moved,
///  from what to what,
///  and that the commit they were making still lands;
///  every path is escaped where a character of it would end the line or move what follows it,
///  so the line stays one line whatever a folder is named
///  and shows the rest of the name as the name spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theLine(link, before, program, installed) // 'the commit service ... link ... named ... and now names ...'
/// ```
pub(crate) fn the_line(
    link: &std::path::Path,
    before: Option<&std::path::Path>,
    program: &std::path::Path,
    installed: &std::path::Path,
) -> String {
    // What: The link's state before this command, as one clause of the sentence.
    // Why:  A link that named no program is a different fact from one that named another program,
    //       and the person can tell them apart only if the line says which it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const from = before === undefined ? 'no program' : escaped(before);
    // ```
    let from: String = match before {
        Some(path) => escaped(path),
        None => String::from("no program"),
    };
    // What: One line, with the four paths in it: the link, what it named, this program, and the install.
    // Why:  The person reads what moved and that nothing is asked of them,
    //       and the line names no remedy because there is none to run:
    //       the next command of the installed wrapper moves the link back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `this command runs ${program}, which is not the installed wrapper (${installed}): it moved ${link}, the link this account's commit service is started from, from ${from} to that program; until a command of the installed wrapper moves the link back, the service the manager starts runs ${program}, and nothing is asked of you.`;
    // ```
    return format!(
        "this command runs {}, which is not the installed wrapper ({}): it moved {}, the link this account's commit service is started from, from {} to that program; until a command of the installed wrapper moves the link back, the service the manager starts runs {}, and nothing is asked of you.",
        escaped(program),
        escaped(installed),
        escaped(link),
        from,
        escaped(program)
    );
}

/// What:
///  One path as text a line can carry:
///  a space as `\040`,
///  a backslash as `\134`,
///  every control character as the three-digit octal escape of each byte it is written with,
///  every character that could move or split the line as the same escapes,
///  and every other character as itself,
///  a character outside ASCII among them.
/// Why:
///   A folder may hold a space or a line break,
///  and a line that ended inside a path would name half of it and start another entry;
///  the escape for those is the one the kernel's own mount table gives a path,
///  which `clone_holder_scan/holder_scan_text.rs` writes and reads back (`escape_path`,
///  `unescape_path`),
///  so a reader of either line decodes both the same way.
///  A character outside ASCII is not one of those:
///  it is a letter of a name the account chose,
///  it ends no line and escapes nothing,
///  and the program's other printed paths show such a character as itself
///  (`SPEC.md`'s "Messages as printed" and `worktree/shell_quote.rs` name it too),
///  so a person reads the path that is there,
///  not two Latin-1 characters standing for its bytes
///  (issue 6807,
///  where `é` printed as `Ã©`).
///  A character that carries no width of its own but moves the text after it does act on the line
///  (a direction override,
///  a line separator),
///  and it is escaped because the line is one a person reads on a terminal and through the journal:
///  printed as itself it would reorder or split the sentence this program wrote,
///  which is the one thing the escapes of this module keep from happening.
///  It is written here rather than called from there because this folder may use no code of that one
///  (`rust/folder-uses-links`:
///  `src/native/service` has no link to `src/native/clone_holder_scan`,
///  and the allow list of tolerated uses may only shrink).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const escaped = (path: string) => [...path].map((c) => c === ' ' ? '\\040' : c === '\\' ? '\\134' : actsOnALine(c) ? bytesAsOctal(c) : c).join('');
/// ```
fn escaped(path: &std::path::Path) -> String {
    // The bytes of a path, which need not be UTF-8.
    use std::os::unix::ffi::OsStrExt as _;
    // What: The path's bytes as text, with the bytes that are not UTF-8 replaced rather than refused.
    // Why:  A name this process cannot read as text is still a name the person may recognize by its readable part,
    //       and the alternative is a line that says nothing at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = bytes.toString('utf8'); // invalid sequences become U+FFFD
    // ```
    let text: String = String::from_utf8_lossy(path.as_os_str().as_bytes()).into_owned();
    // What: The escaped text, built one character at a time; `String` owns it (sibling `&str` would borrow `text`).
    // Why:  Every character a line cannot carry is replaced here, so the caller can print the path in one entry,
    //       and every other character travels whole:
    //       one character of a name outside ASCII is one character the person reads, not its bytes read as characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let out = '';
    // ```
    let mut escaped: String = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            // A space ends the field a reader of a mount table splits on, so it is written as its octal escape.
            ' ' => escaped.push_str("\\040"),
            // A backslash would read as the start of an escape, so it is written as one too.
            '\\' => escaped.push_str("\\134"),
            // What: Every control character, a line break and the terminal's escape among them,
            //       and every character that moves or splits a line, as the three octal digits of each byte it is
            //       written with.
            // Why:  Such a character would end the line, drive the terminal that shows it, or put the rest of the
            //       sentence in a place this program did not write it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // c.isControl() || actsOnALine(c) ? [...Buffer.from(c, 'utf8')].map((b) => '\\' + b.toString(8).padStart(3, '0')).join('') : c
            // ```
            control if control.is_control() || acts_on_the_line(control) => {
                for byte in control.to_string().as_bytes() {
                    escaped.push_str(format!("\\{byte:03o}").as_str())
                }
            }
            // What: A character of the name itself, a letter outside ASCII among them, as that character.
            // Why:  Printed as its own bytes read as characters it would name another path,
            //       and a person copying or recognizing the name needs the character the folder is named with.
            other => escaped.push(other),
        }
    }
    // What: The escaped path.
    // Why:  It is the text the line holds in place of the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    return escaped;
}

/// What:
///  Whether one character takes no room of its own and moves or splits what is printed after it:
///  a direction override or one of the marks and isolates that go with it,
///  and a Unicode line or paragraph separator.
/// Why:
///   A path is a name the account chose,
///  and this program prints it in one sentence a person reads;
///  a character of those classes would reverse the order of the rest of that sentence or start a line inside it
///  while carrying no visible mark of its own,
///  so the person would read words this program never wrote.
///  Every other character outside ASCII is an ordinary one and prints as itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actsOnALine = (c: string): boolean => /[\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069\u2028\u2029]/.test(c);
/// ```
fn acts_on_the_line(character: char) -> bool {
    return matches!(
        character,
        // A line or a paragraph separator:
        // it starts a line this program did not write.
        '\u{2028}' | '\u{2029}'
            // An embedding, an override or an isolate, and the mark that ends one:
            // it reverses the order the text after it is shown in.
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}'
            // The marks that write a direction and show no character of their own.
            | '\u{061c}' | '\u{200e}' | '\u{200f}'
    );
}

/// Controls for the line and the reading that decides it stay out of the release executable.
#[cfg(test)]
#[path = "service_provision_the_line_a_program_that_is_not_the_install_says_tests.rs"]
mod tests;
