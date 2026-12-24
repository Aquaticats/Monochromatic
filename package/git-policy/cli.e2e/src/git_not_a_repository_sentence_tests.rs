//! What:
//!  Sidecar unit tests for the Git not-a-repository sentence normalizer.
//! Why:
//!  They compare both recorded refusals and keep the parent module's private helpers in reach.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('normalizeGitNotARepositorySentence', () => { ... });
//! ```

/// What:
///  `super::*` brings every item of the parent module into scope,
///  so the checks name the normalizer and its two sentence constants directly.
///  Its sibling is any named import,
///  which would have to list each one separately.
/// Why:
///  the checks below call the normalizer and compare against both constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sentence from '../git-not-a-repository-sentence.ts';
/// ```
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
