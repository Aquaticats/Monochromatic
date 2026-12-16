//! The tests of the question whether a folder is one of a reading's mount points under either spelling.
//! Each test builds its folders under this crate's scratch folder and reaches one of them through a link it made,
//! because a link is the only other spelling a test may make without mounting anything.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};

use super::{
    Spellings,
    resolved,
};
use crate::test_scratch::scratch;

/// What:
/// `fn named(reading: &Spellings, folder: &Path) -> bool` is whether the reading names the folder,
/// which is the question a pass asks.
/// Why:
/// The answer a person's sentence is written from is the line's own spelling,
/// and the tests below ask only whether there is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = (reading: Spellings, folder: string): boolean => reading.namedPoint(folder) !== undefined;
/// ```
fn named(
    reading: &Spellings,
    folder: &Path,
) -> bool {
    return reading.named_point(folder).is_some();
}

/// What:
/// `fn naming(points: &[&Path]) -> Spellings` is one reading's mount points,
/// prepared the way a pass prepares them.
/// Why:
/// Every test here asks the same question a pass asks,
/// of a reading a host can build without mounting anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const naming = (points: string[]): Spellings => spellingsOf(points);
/// ```
fn naming(points: &[&Path]) -> Spellings {
    return Spellings::of(
        &points
            .iter()
            .map(|point| {
                return (*point).to_path_buf();
            })
            .collect::<Vec<PathBuf>>(),
    );
}

#[test]
fn one_folder_reached_through_a_link_is_the_folder_the_link_names() {
    // What: a folder, a link to it, and a path below the folder that is not there.
    // Why: this is the whole question: the kernel writes the mount point as the folder is spelled, and a person reaches it
    // through the link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(folder); symlinkSync(folder, link); assert(sameFolder(join(link, 'ws'), join(folder, 'ws')));
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("volume");
    fs::create_dir_all(&folder).expect("the folder");
    let link: PathBuf = root.path().join("link");
    symlink(&folder, &link).expect("a link to the folder");
    let through_the_link: Spellings = naming(&[&folder.join("ws")]);
    assert!(named(&through_the_link, &link.join("ws")));
    assert!(named(&through_the_link, &folder.join("ws")));
    let the_folder_itself: Spellings = naming(&[&folder]);
    assert!(named(&the_folder_itself, &link));
    assert!(named(&the_folder_itself, &folder));
}

#[test]
fn a_path_under_a_link_is_resolved_to_the_folder_and_the_part_that_is_not_there() {
    // What: `resolved` answers the link's target with the missing components kept as they were written below it.
    // Why: `realpath` answers nothing for a path that is not there, and the deepest folder that is there is the one that carries
    // the link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(folder, link); assert(resolved(join(link, 'a', 'ws')) === join(realpathSync(folder), 'a', 'ws'));
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("volume");
    fs::create_dir_all(&folder).expect("the folder");
    let link: PathBuf = root.path().join("link");
    symlink(&folder, &link).expect("a link to the folder");
    let answered: PathBuf = resolved(&link.join("a").join("ws")).expect("an answer");
    let target: PathBuf = fs::canonicalize(&folder).expect("the folder's one spelling");
    assert_eq!(
        answered,
        target.join("a").join("ws"),
        "the link is followed and what is not there is kept as it was written"
    );
}

#[test]
fn two_folders_of_one_name_under_different_parents_are_two_folders() {
    // What: the control: two folders that hold the same last name and are not one folder.
    // Why: a question that answered yes for every pair would keep every absence under every folder, and the pass would remove
    // nothing at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(!sameFolder(join(a, 'volume'), join(b, 'volume')));
    // ```
    let root = scratch();
    let one: PathBuf = root.path().join("one").join("volume");
    let other: PathBuf = root.path().join("two").join("volume");
    fs::create_dir_all(&one).expect("the first folder");
    fs::create_dir_all(&other).expect("the second folder");
    let reading: Spellings = naming(&[&one]);
    assert!(!named(&reading, &other));
    assert!(!named(&reading, &other.join("ws")));
}

#[test]
fn a_path_under_a_link_that_leads_nowhere_is_not_resolved_and_is_no_other_folder() {
    // What: a link whose target is not there, compared with the folder the link was meant to name.
    // Why: the answer has to be "not the same folder", because the pass cannot reach the target to compare it, and the rule that
    // asks about the link's own absence answers the absence itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync('/nowhere', link); assert(!sameFolder(join(link, 'ws'), join(folder, 'ws')));
    // ```
    let root = scratch();
    let link: PathBuf = root.path().join("link");
    symlink("/nowhere/to/a/folder", &link).expect("a link that leads nowhere");
    let reading: Spellings = naming(&[Path::new("/nowhere/to/a/folder/ws")]);
    assert!(!named(&reading, &link.join("ws")));
    // What: a reading that names the link's own spelling answers yes without asking the file system, and its resolved spelling is
    // nothing because the link leads nowhere.
    // Why: the bytes are the cheaper half of the question and the answer a person's sentence is written from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linksOwn = naming([link.join('ws')]); assert(linksOwn.names(link.join('ws')));
    // ```
    let links_own: Spellings = naming(&[&link.join("ws")]);
    assert!(named(&links_own, &link.join("ws")));
    assert!(!named(&links_own, Path::new("/nowhere/to/a/folder/ws")));
}
