//! What:
//!  Controls for cutting the paths a fixture chose out of the text a control judges.
//! Why:
//!  The cut is what keeps a control's answer about the wrapper's words,
//!  so it has to be shown taking a folder's word out and leaving the wrapper's own in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(withoutThePaths('batch 7 in the repository at /run/x/repo is held', ['/run/x'])).toBe('batch 7 in the repository at /repo is held');
//! ```

use super::without_the_paths;
use std::path::Path;

/// What:
///  A path in the middle of a sentence goes,
///  and the words on both sides of it stay.
/// Why:
///  The wrapper writes its sentence around the path it acted on,
///  and both halves of that sentence are what a control judges.
#[test]
fn a_path_goes_and_the_words_around_it_stay() {
    let said: &str = "batch 7 in the repository at /run/x/repo is held";
    assert_eq!(
        without_the_paths(said, &[Path::new("/run/x")]),
        "batch 7 in the repository at /repo is held"
    );
}

/// What:
///  A word that nothing but a folder's name supplied is not in the words a control judges.
/// Why:
///   This is the finding:
///  a run whose scratch folder was named `...-removal-refuses-a-worktree-...` failed a control that
///  forbids `refus`,
///  and the same control passed with a neutral folder.
#[test]
fn a_word_only_a_folder_supplied_is_not_judged() {
    let said: &str = "the lock /run/a-folder-that-says-refus-inside/repo/.git/index.lock was kept";
    assert!(
        !without_the_paths(said, &[Path::new("/run/a-folder-that-says-refus-inside")])
            .contains("refus")
    );
}

/// What:
///  A word the wrapper wrote beside a path stays,
///  so forbidding it still fails the control.
/// Why:
///  The cut exists to stop a folder's name from deciding a control,
///  not to stop the wrapper's own words from deciding one:
///  a helper that removed too much would make every such control pass for ever.
#[test]
fn a_word_the_wrapper_wrote_beside_a_path_stays() {
    let said: &str = "the lock /run/x/repo/.git/index.lock was not cleared";
    assert!(without_the_paths(said, &[Path::new("/run/x")]).contains("cleared"));
}
