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
    if before.is_some_and(|named| {
        return crate::real_git_candidate::same_file(named, program);
    }) {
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
///  every path is escaped so the line stays one line whatever a folder is named.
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
///  and every control byte as its three-digit octal escape.
/// Why:
///   A folder may hold a space or a line break,
///  and a line that ended inside a path would name half of it and start another entry;
///  this is the spelling the kernel's own mount table gives a path,
///  which `clone_holder_scan/holder_scan_text.rs` writes and reads back (`escape_path`,
///  `unescape_path`),
///  so a reader of either line decodes both the same way.
///  It is written here rather than called from there because this folder may use no code of that one
///  (`rust/folder-uses-links`:
///  `src/native/service` has no link to `src/native/clone_holder_scan`,
///  and the allow list of tolerated uses may only shrink).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const escaped = (path: string) => path.replace(/[ \\]/g, (c) => c === ' ' ? '\\040' : '\\134');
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
    // What: The escaped text, built one byte at a time; `String` owns it (sibling `&str` would borrow `text`).
    // Why:  Every byte a line cannot carry is replaced here, so the caller can print the path in one entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let out = '';
    // ```
    let mut escaped: String = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            // A space ends the field a reader of a mount table splits on, so it is written as its octal escape.
            b' ' => escaped.push_str("\\040"),
            // A backslash would read as the start of an escape, so it is written as one too.
            b'\\' => escaped.push_str("\\134"),
            // What: Every control byte, a line break and the terminal's escape among them, as three octal digits.
            // Why:  Such a byte would end the line or drive the terminal that shows it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // control < 0x20 || control === 0x7f ? '\\' + control.toString(8).padStart(3, '0') : String.fromCharCode(control)
            // ```
            control if control < 0x20 || control == 0x7f => {
                escaped.push_str(format!("\\{control:03o}").as_str())
            }
            other => escaped.push(char::from(other)),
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

/// Controls for the line and the reading that decides it stay out of the release executable.
#[cfg(test)]
#[path = "service_provision_the_line_a_program_that_is_not_the_install_says_tests.rs"]
mod tests;
