//! What:
//!  The pieces every reading of a worktree's own records stands on:
//!  the bound one record is read under,
//!  the words a refused read is said in,
//!  and the shape an object name has.
//! Why:
//!  Three readings of the proof a removal makes read records of a worktree being removed
//!  (`worktree_removal_keeps_git_work.rs`,
//!  `worktree_removal_detached_head.rs` and the words the proof prints),
//!  and each of them asks these three questions the same way.
//!  This file holds no reading of its own:
//!  a file that two others use keeps them from using each other,
//!  which the folder's own lint refuses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const NAME_RECORD_LIMIT = 8 * 1024 * 1024;
//! const isAnObjectName = (word) => (word.length === 40 || word.length === 64) && /^[0-9a-f]+$/.test(word);
//! ```

/// What:
///  The first of the two lengths an object name has,
///  which is the one a SHA-1 repository writes.
/// Why:
///  A name read out of a record is matched by its shape alone,
///  so the lengths are stated once here rather than typed at each reading.
///  The sibling is `SHA256_DIGITS`,
///  the other length Git writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHA1_DIGITS = 40;
/// ```
pub(super) const SHA1_DIGITS: usize = 40;

/// What:
///  The second of the two lengths an object name has,
///  which is the one a SHA-256 repository writes.
/// Why:
///  A repository may keep its objects under either hash,
///  and a record of either shape names an object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHA256_DIGITS = 64;
/// ```
pub(super) const SHA256_DIGITS: usize = 64;

/// What:
///  How many bytes of one log or record a reading takes before it treats the file as one it cannot read.
/// Why:
///  A reflog of a busy worktree is hundreds of kilobytes and a `git-rebase-todo` a few,
///  so this bound holds every record Git writes while keeping a runaway file out of memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_RECORD_LIMIT = 8 * 1024 * 1024;
/// ```
pub(super) const NAME_RECORD_LIMIT: u64 = 8 << 20;

/// What:
///  What a read that refused means to a person,
///  for a log or a record of a worktree being removed.
/// Why:
///  The sentences of this question say why nothing was proven,
///  and a refusal that names its cause is what lets the person fix it:
///  a name that is no plain file is a planted pipe or link,
///  while an input-output error is the file system's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalWords(refusal): string;
/// ```
pub(super) fn refusal_words(refusal: &crate::private_storage::ReadRefusal) -> String {
    return match refusal {
        crate::private_storage::ReadRefusal::Missing => String::from("nothing exists at that name"),
        crate::private_storage::ReadRefusal::NotRegular => {
            String::from("it is not a plain file (a named pipe, a device or a directory)")
        }
        crate::private_storage::ReadRefusal::TooLarge => {
            format!("it holds more than {NAME_RECORD_LIMIT} bytes")
        }
        crate::private_storage::ReadRefusal::Io(error) => {
            format!("the file system refused the read ({error})")
        }
    };
}

/// What:
///  An object name written the way Git writes every name it prints,
///  for every comparison a reading makes.
/// Why:
///  Git prints object names in small hexadecimal letters,
///  while a record Git wrote may hold the same name in capitals,
///  and Git itself reads both as the same object:
///  a text comparison dropped such a commit,
///  the removal went ahead,
///  and a collection took it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asGitPrintsAnObjectName = (name) => name.toLowerCase();
/// ```
pub(super) fn as_git_prints_an_object_name(name: &str) -> String {
    return name.to_ascii_lowercase();
}

/// What:
///  Whether `word` has the shape of an object name in this kind of repository.
/// Why:
///  Git writes SHA-1 names of forty digits and SHA-256 names of sixty-four,
///  and any other word in a record is text a person wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAnObjectName = (word) => (word.length === 40 || word.length === 64) && /^[0-9a-f]+$/.test(word);
/// ```
pub(super) fn is_an_object_name(word: &str) -> bool {
    let digits: usize = word.len();
    return (digits == SHA1_DIGITS || digits == SHA256_DIGITS)
        && word.bytes().all(|byte| return byte.is_ascii_hexdigit());
}
