//! What:
//!  The controls of the sentence that refuses an absolute word naming no path below the worktree's top:
//!  the two states in which this reading refuses a word whose path the worktree does hold,
//!  and the sentence they print.
//! Why:
//!  The reading is lexical (`word_below_the_top`),
//!  so a word spelled through a symbolic link that names the top,
//!  and any absolute word of a worktree whose top is the filesystem root,
//!  are refused though the path they name lies inside the worktree.
//!  The sentence used to promise that real Git writes nothing at such a word either,
//!  which the second-pass read of `0.6.1-alpha.63` found untrue of the first state (its finding L7),
//!  and a person whose file the word names reads that sentence to decide whether to trust the worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = wordBelowTheTop(realTop, '', linkWord); // throws
//! expect(said).not.toContain('Real Git writes nothing');
//! ```

use super::word_below_the_top;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The sentence of refusing one path word,
///  which is the error the reading answers instead of the path.
/// Why:
///  The bytes are the reading's own answer,
///  and the sentence a person reads is what the state is here to check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = (top: string, word: string): string => { try { wordBelowTheTop(top, '', word); } catch (e) { return String(e); } throw new Error('the word was read'); };
/// ```
fn the_sentence_for(
    worktree_top: &Path,
    word: &Path,
) -> String {
    // What: one answer of `word_below_the_top`, either the path it read or the sentence it refused with.
    // Why:  a control says which of the two it got rather than unwrapping one and hiding the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = wordBelowTheTop(top, '', word);
    // ```
    let read: Result<Vec<u8>, String> = word_below_the_top(
        worktree_top.as_os_str().as_encoded_bytes(),
        b"",
        word.as_os_str().as_encoded_bytes(),
    );
    return match read {
        Ok(below) => panic!(
            "the word {} was read below the top {} as {}",
            word.display(),
            worktree_top.display(),
            String::from_utf8_lossy(below.as_slice())
        ),
        Err(said) => said,
    };
}

/// What:
///  A word spelled through a symbolic link that names the worktree's top is refused,
///  and the sentence says that this reading follows no link and that the path lies inside the worktree,
///  instead of promising what real Git does at the same word.
/// Why:
///  The top is the path Git answers for `--show-toplevel`,
///  which is the resolved one,
///  while a shell whose home folder is a link spells a word under the link's own name:
///  that is the state a person meets,
///  and the second-pass read of `0.6.1-alpha.63`'s finding L7 names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theSentenceFor(realTop, linkTop.join('tracked.txt')); expect(said).toContain('follows no symbolic link');
/// ```
#[test]
fn a_word_that_reaches_the_top_through_a_link_is_refused_with_a_sentence_about_this_reading() {
    let root: PathBuf = fixture("discard-word-through-a-link");
    // What: the worktree's own folder, and the folder a person reaches it by, which is a link to it.
    // Why:  a link is what makes the two spellings of one top differ, and nothing else in this control depends on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const real = join(root, 'real'); mkdirSync(join(real, 'inside'), { recursive: true }); symlinkSync(real, join(root, 'link'));
    // ```
    let real: PathBuf = root.join("real");
    std::fs::create_dir_all(real.join("inside")).expect("the worktree's folder");
    let link: PathBuf = root.join("link");
    std::os::unix::fs::symlink(real.as_path(), link.as_path()).expect("the link to the worktree");
    // What: the top as Git answers it, which is the real path of the folder.
    // Why:  the reading compares the word with the top it was given, so the control hands it the resolved spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const top = realpathSync(real);
    // ```
    let top: PathBuf = std::fs::canonicalize(real.as_path()).expect("the worktree's real path");
    // What: the word a person types under the link's own name, naming a file inside the worktree.
    // Why:  the file is there, which is what makes the refusal about the spelling and not about the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const word = join(link, 'inside', 'tracked.txt'); writeFileSync(word, 'x');
    // ```
    let word: PathBuf = link.join("inside").join("tracked.txt");
    std::fs::write(word.as_path(), b"x\n").expect("the person's file");
    assert!(
        std::fs::canonicalize(word.as_path())
            .expect("the file's real path")
            .starts_with(top.as_path()),
        "the file the word names stands inside the worktree: {}",
        word.display()
    );
    let said: String = the_sentence_for(top.as_path(), word.as_path());
    assert!(
        said.contains(word.to_string_lossy().as_ref()),
        "the sentence names the word it refused: {said}"
    );
    assert!(
        said.contains(top.to_string_lossy().as_ref()),
        "the sentence names the top it read the word against: {said}"
    );
    assert!(
        said.contains("follows no symbolic link"),
        "the sentence says the reading follows no link: {said}"
    );
    assert!(
        !said.contains("Real Git writes nothing"),
        "the sentence claims nothing about real Git at this word: {said}"
    );
    remove(root.as_path());
}

/// What:
///  A worktree whose top is the filesystem root leaves every absolute word outside it,
///  and the sentence says so rather than promising what real Git does.
/// Why:
///  The reading drops the empty parts of a path,
///  so a top of `/` normalises to no prefix at all,
///  and the separator that must follow the top is never there.
///  That is the second state the second-pass read of `0.6.1-alpha.63`'s finding L7 names,
///  and it is reachable without a fixture,
///  because the reading touches no filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theSentenceFor('/', '/etc/hostname'); expect(said).toContain('every absolute word is refused there');
/// ```
#[test]
fn a_word_of_a_worktree_whose_top_is_the_root_is_refused_with_the_reason_that_top_gives() {
    let word: PathBuf = PathBuf::from("/etc/hostname");
    let said: String = the_sentence_for(Path::new("/"), word.as_path());
    assert!(
        said.contains("the filesystem root"),
        "the sentence names the top that leaves no prefix: {said}"
    );
    assert!(
        said.contains("every absolute word is refused there"),
        "the sentence says which words that top refuses: {said}"
    );
    assert!(
        !said.contains("Real Git writes nothing"),
        "the sentence claims nothing about real Git at this word: {said}"
    );
}
