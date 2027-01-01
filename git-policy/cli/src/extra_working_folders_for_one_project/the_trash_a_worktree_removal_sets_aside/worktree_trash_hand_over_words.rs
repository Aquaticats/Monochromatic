//! What:
//!  The line a person reads about a trash handed to the commit service.
//! Why:
//!  The line names the directories that were set aside and the service that empties them,
//!  and one directory is said in the singular with every verb and pronoun agreeing with it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const handedWords = (trash) => { const n = trash.manifest.entries.length; const one = n === 1; return `... took over ${trash.takenOver === 1 ? 'one directory' : `${trash.takenOver} directories`} an earlier add left ... The ${n} ${one ? 'directory' : 'directories'} left out of the new worktree ${trash.destination} ${one ? 'was' : 'were'} handed ..., which empties ${one ? 'it' : 'them'} ...`; };
//! ```

use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;

/// What:
///  The line a person reads about a trash handed to the commit service.
/// Why:
///  The line names the directories that were set aside,
///  says where its directories went,
///  and who empties them now.
///  One directory is said in the singular,
///  and every verb and pronoun agrees with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handedWords = (trash) => { const n = trash.manifest.entries.length; const one = n === 1; return `... took over ${trash.takenOver === 1 ? 'one directory' : `${trash.takenOver} directories`} an earlier add left ... The ${n} ${one ? 'directory' : 'directories'} left out of the new worktree ${trash.destination} ${one ? 'was' : 'were'} handed ..., which empties ${one ? 'it' : 'them'} ...`; };
/// ```
pub(super) fn handed_words(trash: &PendingTrash) -> String {
    let count: usize = trash.manifest.entries.len();
    let (directories, verb, pronoun): (&str, &str, &str) = match count {
        1 => ("directory", "was", "it"),
        _ => ("directories", "were", "them"),
    };
    let taken_over: String = match trash.taken_over {
        1 => String::from("one directory"),
        many => format!("{many} directories"),
    };
    return format!(
        "monochromatic-git-policy-cli: the new worktree {} took over {taken_over} that an earlier add left in the trash of the source. The {count} {directories} left out of the new worktree {} {verb} handed to the commit service, which empties {pronoun} after this command returns, one worktree's trashes at a time and at the lowest I/O priority; the add did not wait for that.",
        trash.destination.display(),
        trash.destination.display()
    );
}
