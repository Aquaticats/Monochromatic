//! What:
//!  Sidecar tests for the Git not-a-repository sentence normalizer.
//! Why:
//!  The test proves both recorded spellings become the root-folder sentence,
//!  while an unrelated refusal stays unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('normalizeGitNotARepositorySentence', () => { ... });
//! ```

/// Import every item of the parent module,
/// so the tests call the normalizer and compare its spelling constants directly.
use super::*;

/// What:
///  Checks both mount-point spellings become the root-folder sentence and the root-folder sentence stays it.
/// Why:
///  Both a recorded mount-point refusal and a recorded root-folder refusal must compare equal on either machine.
#[test]
fn both_git_not_a_repository_sentences_normalize_to_the_root_folder_sentence() {
    assert_eq!(
        normalize_git_not_a_repository_sentence(MOUNT_POINT_FORM),
        PARENT_DIRECTORIES_FORM
    );
    assert_eq!(
        normalize_git_not_a_repository_sentence(MOUNT_POINT_JOINED_FORM),
        PARENT_DIRECTORIES_FORM
    );
    assert_eq!(
        normalize_git_not_a_repository_sentence(PARENT_DIRECTORIES_FORM),
        PARENT_DIRECTORIES_FORM
    );
}

/// What:
///  Checks a different Git refusal passes through unchanged.
/// Why:
///  Folding only the two known forms keeps a real difference between Git messages a test failure.
#[test]
fn a_different_git_not_a_repository_sentence_stays_unchanged() {
    let different: &str = "fatal: not a git repository: /fixture/submodule";
    assert_eq!(
        normalize_git_not_a_repository_sentence(different),
        different
    );
}
