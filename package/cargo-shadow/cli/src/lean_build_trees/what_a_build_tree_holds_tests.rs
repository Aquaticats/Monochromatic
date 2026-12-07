//! The control of the read this module asks a tag's first bytes with.
//! Why:
//! The tag question reads the entry's own record first,
//! answers an entry of that name that is a symbolic link as no tag,
//! and only then reads the bytes the file begins with.
//! A regular tag file replaced by a link between those two reads is read through the link
//! unless the reader that reads the bytes refuses a link at its open,
//! and then a directory of a person's is judged a tree nothing identifies
//! and removed once it is past the idle bar.
//! No control can stage that swap:
//! it happens inside one function,
//! between two calls,
//! and this crate has no injection point there.
//! So the control is about the reader,
//! exactly as the tag question calls it:
//! a file that begins with the specification's header stands behind a link at the tag's name,
//! and the reader asked for the header's length answers an error rather than those bytes.

/// Files,
/// the error a read answers,
/// the call that makes a link,
/// and paths.
use std::{
    fs,
    io,
    os::unix::fs::symlink,
    path::{
        Path,
        PathBuf,
    },
};

/// The tag's name,
/// and the header the specification requires a tag to begin with.
use super::{
    CACHE_DIRECTORY_TAG_FILE,
    CACHE_DIRECTORY_TAG_SIGNATURE,
};
/// The reader that answers the first bytes of the file at a path,
/// and refuses a symbolic link at it.
use crate::lean_text::read_unlinked_small_bytes;
/// One empty folder of this control's own,
/// removed when the test ends.
use crate::test_scratch::scratch;

/// What:
/// `fn the_bytes_the_header_file_answers(header_file: &Path) -> Vec<u8>` is what the reader answers for the regular file that
/// stands behind the link this control makes,
/// asked for exactly the header's length.
/// Why:
/// It is the control's positive arm:
/// the same bytes and the same bound that are refused through the link are read from the regular file,
/// so an arm that answered an error for a reason other than the link would show here,
/// and a read of the file behind the link is proven able to answer the header at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theBytesTheHeaderFileAnswers = (headerFile: string): Buffer => readUnlinkedSmallBytes(headerFile, CACHE_DIRECTORY_TAG_SIGNATURE.length);
/// ```
fn the_bytes_the_header_file_answers(header_file: &Path) -> Vec<u8> {
    // What: `read_unlinked_small_bytes(&header_file, CACHE_DIRECTORY_TAG_SIGNATURE.len())` asks that reader for exactly the
    // header's length from the regular file itself, and `.expect(..)` ends the control naming the read if it refuses.
    // Why: a reader that refused the regular file too would answer the arm below an error for the file's sake and not the link's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readUnlinkedSmallBytes(headerFile, CACHE_DIRECTORY_TAG_SIGNATURE.length)
    // ```
    return read_unlinked_small_bytes(header_file, CACHE_DIRECTORY_TAG_SIGNATURE.len())
        .expect("a regular file that begins with the header is read");
}

/// What:
/// `fn the_entry_at_the_tags_name_is_a_link(tag: &Path)` fails the control unless the entry at the tag's name is a symbolic link
/// and says which path it checked.
/// Why:
/// The state the read is being asked about is the entry's kind,
/// so a fixture whose entry had become a regular file would make the control prove something else:
/// the record read asks the entry itself and never the file a link names,
/// and the whole answer under test rests on the entry being a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theEntryAtTheTagsNameIsALink = (tag: string): void => { if (!lstatSync(tag).isSymbolicLink()) throw new Error(`the entry at the tag's name is a symbolic link: ${tag}`); };
/// ```
fn the_entry_at_the_tags_name_is_a_link(tag: &Path) {
    // What: `fs::symlink_metadata(&tag)` reads the record of the entry at that name itself, where `fs::metadata` would answer the
    // record of the file a link names, and `.expect(..)` ends the control if the entry cannot be read.
    // Why: the entry's own record is the only answer that says a link stands there, and the tag question reads the same one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = lstatSync(tag);
    // ```
    let own: fs::Metadata = fs::symlink_metadata(tag).expect("the entry's own record");
    // What: `.file_type().is_symlink()` is true when that record's kind is a symbolic link, and the assertion below states the
    // fixture is that kind.
    // Why: the arm after this one is about a link, and a regular file at the name would answer a different question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(own.isSymbolicLink(), `the entry at the tag's name is a symbolic link: ${tag}`);
    // ```
    assert!(
        own.file_type().is_symlink(),
        "the entry at the tag's name is a symbolic link: {tag:?}"
    );
}

/// The state the merge note of `62698be27d` named as one no run has met:
/// a regular file at the tag's name that does not begin with the header,
/// replaced by a symbolic link to a file that does,
/// in the instant between the entry's record and the read of its first bytes.
/// The record read answers a link as no tag,
/// and the read that follows it must refuse a link at its open,
/// or the bytes behind the link answer for a file the directory does not hold at that name,
/// the directory is judged a tree nothing identifies,
/// and it is removed once it is past the idle bar with whatever the person keeps in it.
/// The read is asked for exactly the header's length,
/// which is the number the tag question asks it for,
/// and the file behind the link begins with the header,
/// so a read that follows the link answers those bytes and the assertion below is what fails.
#[test]
fn the_read_of_a_tags_first_bytes_answers_an_error_for_a_link_rather_than_the_bytes_it_names() {
    // What: `root` is one empty folder of this control's own, removed when the test ends, and every path below is inside it.
    // Why: the control writes a file and a link, which must not land in any folder another test reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch();
    // ```
    let root = scratch();
    // What: `header_file` is the regular file the link will name, beside the folder that holds the link, and `fs::write` puts the
    // header's own bytes in it, with `.expect(..)` ending the control if they cannot be written.
    // Why: the file must begin with the header, or a read through the link would answer the same for a reason this control is not
    // about, and a regular file of exactly the header is the state the arm below proves is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const headerFile = join(root.path(), 'a-file-that-begins-with-the-header'); writeFileSync(headerFile, CACHE_DIRECTORY_TAG_SIGNATURE);
    // ```
    let header_file: PathBuf = root.path().join("a-file-that-begins-with-the-header");
    fs::write(&header_file, CACHE_DIRECTORY_TAG_SIGNATURE)
        .expect("a file that begins with the header");
    // What: `read_from_the_file_itself` is the reader's answer for that regular file, asked for the header's length.
    // Why: it is the arm that proves the reader, the bound and the file's bytes can answer the header, so the refusal below is
    // about the entry being a link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readFromTheFileItself = theBytesTheHeaderFileAnswers(headerFile);
    // ```
    let read_from_the_file_itself: Vec<u8> = the_bytes_the_header_file_answers(&header_file);
    // What: `.as_bytes()` is the header string as the bytes a file holds, and `assert_eq!` compares the reader's answer with them.
    // Why: a read of a regular file of the header must answer exactly those bytes, or this control would prove nothing about the
    // read that is refused below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepStrictEqual(readFromTheFileItself, Buffer.from(CACHE_DIRECTORY_TAG_SIGNATURE, 'ascii'));
    // ```
    assert_eq!(
        read_from_the_file_itself,
        CACHE_DIRECTORY_TAG_SIGNATURE.as_bytes(),
        "a regular file that begins with the header is read as those bytes"
    );
    // What: `tree` is a folder standing where a build tree's folder stands, made with `fs::create_dir_all`, which `.expect(..)`
    // ends the control naming if it cannot make it.
    // Why: the link must be an entry of a folder, at the name the tag question looks for, and that folder is the entry's parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = join(root.path(), 'a-folder-whose-tag-was-swapped-for-a-link'); mkdirSync(tree, { recursive: true });
    // ```
    let tree: PathBuf = root
        .path()
        .join("a-folder-whose-tag-was-swapped-for-a-link");
    fs::create_dir_all(&tree).expect("the folder standing where a build tree's folder stands");
    // What: `tag` is that folder's entry named `CACHEDIR.TAG`, which the two calls below make a link.
    // Why: the name is the one the tag question joins into the path it reads, so the state is the entry at that name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tag = join(tree, CACHE_DIRECTORY_TAG_FILE);
    // ```
    let tag: PathBuf = tree.join(CACHE_DIRECTORY_TAG_FILE);
    // What: `symlink(&header_file, &tag)` makes the entry at that name a symbolic link naming the header file, borrowing both
    // paths, and `.expect(..)` ends the control naming the call if the link cannot be made.
    // Why: this is the state the read is asked about: an entry that is a link at a name a regular tag file could stand at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(headerFile, tag);
    // ```
    symlink(&header_file, &tag).expect("a link standing at the tag's name");
    // What: `the_entry_at_the_tags_name_is_a_link(&tag)` states that the fixture's entry is a link before the read is asked.
    // Why: the arm below is about the entry's kind, so the kind is checked rather than assumed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theEntryAtTheTagsNameIsALink(tag);
    // ```
    the_entry_at_the_tags_name_is_a_link(&tag);
    // What: `asked` is the reader's own answer for that name, asked for exactly the header's length.
    // Why: it is the call the tag question makes after the entry's record, and its answer is the whole of this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = readUnlinkedSmallBytes(tag, CACHE_DIRECTORY_TAG_SIGNATURE.length); // wrapped in try/catch
    // ```
    let asked: io::Result<Vec<u8>> =
        read_unlinked_small_bytes(&tag, CACHE_DIRECTORY_TAG_SIGNATURE.len());
    // What: `asked.is_err()` is true when the reader refused, and the assertion fails the control when it answered bytes, printing
    // the answer it gave.
    // Why: a reader that followed the link would answer the header here,
    // and the tag question would take those bytes for a file the folder holds at that name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(asked instanceof Error, `... : ${asked}`);
    // ```
    assert!(
        asked.is_err(),
        "a tag whose name is a symbolic link is no tag, and its first bytes are not read through the link: {asked:?}"
    );
}
