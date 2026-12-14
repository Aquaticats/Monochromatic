//! What:
//! Tests of the record's own text:
//! the header that tells this file from any other,
//! the one line per lock,
//! a path whose name holds a space,
//! the header an earlier release wrote,
//! and the sentences a run says when it could not write a line.
//! Why:
//! The record is the only witness for a lock whose folder a later run cannot reach,
//! so a text read wrongly is either a lock read as not recorded or a record read as an answer about the wrong file,
//! and a sentence that names the record wrongly sends a person to mend the wrong thing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the lock files a run of chromapm has read or written', () => { it('names one lock a line', ...); });
//! ```

/// Imports the readings under test,
/// the write that records a lock,
/// and the file's own name so a test writes where the tool writes.
use super::{
    TheLocksThisToolHasRead,
    read_apart,
    record,
    the_file_in,
};
/// Imports the scratch-directory helper.
use crate::test_scratch::scratch;
/// Imports the file-system module.
use std::fs;
/// Imports the trait that sets a fixture folder's mode,
/// which is how a run that may not create or write the record is planted without root.
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

#[test]
fn a_path_with_a_space_is_read_back_as_the_path_it_names() {
    // What: one line whose path holds a space, and a line whose first word is not this file's.
    // Why: the path is everything after the prefix, so a reader that split the line on spaces would name a folder that
    //  does not exist.
    let directory: tempfile::TempDir = scratch();
    let file: PathBuf = the_file_in(directory.path());
    fs::write(
        &file,
        "# the lock files a run of chromapm has read or written, one to a line; delete a line when no lock will be at \
         that path again\n\
         lock /home/a folder/chromapm.lock.json\n\
         something else\n",
    )
    .expect("write the record");
    let held: TheLocksThisToolHasRead = read_apart(Some(&file));
    let TheLocksThisToolHasRead::Names(locks) = held else {
        panic!("the record is read: {held:?}");
    };
    assert_eq!(locks.len(), 1, "{locks:?}");
    assert!(
        locks.contains(&PathBuf::from("/home/a folder/chromapm.lock.json")),
        "the path is everything after the prefix: {locks:?}"
    );
}

#[test]
fn a_record_an_earlier_release_wrote_is_read_as_this_one() {
    // What: a record whose first line is the header `0.2.7-alpha.31` and every release before it wrote, naming one lock.
    // Why: every line an earlier release wrote is a lock a run read, and a lock a run read may still be behind a folder
    //  this run cannot reach; reading that file as another program's text would keep every install on the account.
    let directory: tempfile::TempDir = scratch();
    let file: PathBuf = the_file_in(directory.path());
    fs::write(
        &file,
        "# the lock files a run of mpm-shadow has read, one to a line; delete a line when no lock will be at that path \
         again\n\
         lock /home/read/chromapm.lock.json\n",
    )
    .expect("write the record");
    let held: TheLocksThisToolHasRead = read_apart(Some(&file));
    assert!(
        matches!(held, TheLocksThisToolHasRead::Names(ref locks) if locks.contains(&PathBuf::from("/home/read/chromapm.lock.json"))),
        "an earlier release's record is this tool's record: {held:?}"
    );
}

#[test]
fn a_text_with_another_header_is_not_this_record() {
    // What: a file whose first line is not this file's header, holding a line that begins with the prefix.
    // Why: a text this release reads as its own record is a text it answers "no lock was read here" from, which is the
    //  answer that lets a removal happen.
    let directory: tempfile::TempDir = scratch();
    let file: PathBuf = the_file_in(directory.path());
    fs::write(
        &file,
        "a text of another program\nlock /home/x/chromapm.lock.json\n",
    )
    .expect("write the text");
    assert!(
        matches!(
            read_apart(Some(&file)),
            TheLocksThisToolHasRead::CouldNotBeRead(_)
        ),
        "a text of another shape is a record this run cannot read"
    );
}

#[test]
fn a_record_that_is_not_there_names_no_lock_and_a_folder_is_one_this_run_cannot_read() {
    // What: no file at the path, then a folder there.
    // Why: "nothing is recorded yet" and "the record cannot be read" are the two states the rule tells apart, and a
    //  folder is the second.
    let directory: tempfile::TempDir = scratch();
    let file: PathBuf = the_file_in(&directory.path().join("nothing-here"));
    assert!(
        matches!(read_apart(Some(&file)), TheLocksThisToolHasRead::Names(locks) if locks.is_empty()),
        "a record that was never written names no lock"
    );
    let as_folder: &Path = directory.path();
    assert!(
        matches!(
            read_apart(Some(as_folder)),
            TheLocksThisToolHasRead::CouldNotBeRead(_)
        ),
        "a folder where the record belongs is a record this run cannot read"
    );
}

/// What:
/// The sentences this module answers with when it cannot use the record,
/// each of them saying what the record holds.
/// Why:
/// A person mends what a sentence names,
/// and a sentence about the locks this tool has read names a file narrower than this one,
/// so they would sooner rewrite a whole record than mend the one line the sentence is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('the sentences about the record', () => { it('name the locks a run read or wrote', ...); });
/// ```
#[test]
fn every_sentence_about_the_record_names_the_locks_a_run_read_or_wrote() {
    // What: the words the record's own header, its keep line and the README use for this file,
    //  which each of the sentences below has to carry.
    // Why: this is the only spelling that is true of a lock a run wrote and never read,
    //  which is the line `install --global` leaves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const NAMED = 'the record of the locks this tool has read or written';
    // ```
    let named: &str = "the record of the locks this tool has read or written";
    let directory: tempfile::TempDir = scratch();
    // What: a record whose first line is another program's text, which is a text this tool must not answer about a
    //  lock from.
    // Why: the two sentences a person reads about it are the `why` the reader answers with and the line `record`
    //  builds out of that `why`, so both are asked of this one text.
    let folder: PathBuf = directory.path().join("state");
    fs::create_dir_all(&folder).expect("make the state folder");
    let file: PathBuf = the_file_in(&folder);
    fs::write(&file, "a text of another program\n").expect("write the text");
    let held: TheLocksThisToolHasRead = read_apart(Some(&file));
    let TheLocksThisToolHasRead::CouldNotBeRead(why) = held else {
        panic!("a text of another shape is a record this run cannot read: {held:?}");
    };
    assert!(
        why.contains(named),
        "the reader's answer names what the record holds: {why}"
    );
    let lock: PathBuf = PathBuf::from("/a/folder/chromapm.lock.json");
    let unreadable: String = record(&folder, &lock, "chromapm store prune")
        .expect("a record this run cannot read is a sentence");
    assert!(
        unreadable.contains(named) && unreadable.contains("could not be read"),
        "the sentence names the record and why: {unreadable}"
    );
    // What: the mend and then the step to run, in that order, each naming its file.
    // Why: a sentence that said "run the command again" left a person with nothing to paste,
    //  and the record it names is the file they have to make readable.
    assert!(
        unreadable.contains(&format!(
            "make {} readable as this tool's record",
            file.display()
        )) && unreadable.contains("then run `chromapm store prune` again"),
        "the sentence names the record to mend and then the step to run: {unreadable}"
    );
    // What: a folder this account may read and not write, with no record in it yet.
    // Why: that is a first run on an account that may not make the record, and the sentence for it names the folder
    //  to put right rather than the file it could not read.
    let locked: PathBuf = directory.path().join("locked");
    fs::create_dir_all(&locked).expect("make the folder no run may write into");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o500))
        .expect("take its write bit away");
    let unmakeable: String = record(&locked.join("state"), &lock, "chromapm store prune")
        .expect("a record this run cannot make is a sentence");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o700))
        .expect("give the folder its write bit back");
    assert!(
        unmakeable.contains("cannot create") && unmakeable.contains(named),
        "the sentence names the record it could not make: {unmakeable}"
    );
    assert!(
        unmakeable.contains(&locked.join("state").display().to_string())
            && unmakeable.contains("then run `chromapm store prune` again"),
        "the sentence names the folder to put right and then the step to run: {unmakeable}"
    );
    // What: a state folder this account may read and not write, holding a record that names another lock, with a lock
    //  still to add.
    // Why: the record reads back and the folder is there, so the only step left is the write, which is the third
    //  sentence and the one a person sees after a run that reported everything else it did.
    let unwritable: PathBuf = directory.path().join("read-only");
    fs::create_dir_all(&unwritable).expect("make the state folder");
    assert_eq!(
        record(&unwritable, &lock, "chromapm store prune"),
        None,
        "the record is written while the account may write the folder"
    );
    fs::set_permissions(&unwritable, fs::Permissions::from_mode(0o500))
        .expect("take its write bit away");
    let another: PathBuf = PathBuf::from("/a/folder/other.lock.json");
    let unwritten: String = record(&unwritable, &another, "chromapm store prune")
        .expect("a record this run cannot write is a sentence");
    fs::set_permissions(&unwritable, fs::Permissions::from_mode(0o700))
        .expect("give the folder its write bit back");
    assert!(
        unwritten.contains("cannot write the record") && unwritten.contains(named),
        "the sentence names the record it could not write: {unwritten}"
    );
    assert!(
        unwritten.contains("then run `chromapm store prune` again"),
        "the sentence ends with the step to run: {unwritten}"
    );
}

/// A mixed account keeps one list of protected locks even as checkouts upgrade at different times.
#[test]
fn a_shared_record_is_still_readable_by_an_older_checkout() {
    let directory = scratch();
    let shared = directory.path().join("mpm-shadow");
    let before = Path::new("/old/toolchain.lock.json");
    let after = Path::new("/new/chromapm.lock.json");
    assert!(record(&shared, before, "chromapm install").is_none());
    assert!(record(&shared, after, "chromapm install").is_none());
    let text = fs::read_to_string(the_file_in(&shared)).expect("the shared record");
    assert_eq!(text.lines().next(), Some(super::SHARED_HEADER));
    assert!(text.contains("lock /old/toolchain.lock.json"));
    assert!(text.contains("lock /new/chromapm.lock.json"));
}

/// A later start by an old checkout cannot cause an earlier native history to vanish.
#[test]
fn protections_from_both_generations_survive_a_change_of_writer() {
    let root = scratch();
    let new = root.path().join("chromapm");
    let old = root.path().join("mpm-shadow");
    let first = Path::new("/one/chromapm.lock.json");
    let second = Path::new("/two/toolchain.lock.json");
    assert!(record(&new, first, "chromapm install").is_none());
    assert!(record(&old, second, "earlier install").is_none());
    for account in [&new, &old] {
        let history = super::super::earlier_installations::account_history(account);
        let TheLocksThisToolHasRead::Names(held) = history else {
            panic!("unreadable record")
        };
        assert!(held.contains(first) && held.contains(second));
    }
}
