//! What:
//!  Reads the two sentences Git prints when it finds no repository as one statement.
//! Why:
//!  Git changes the sentence with the file system layout above the working folder:
//!  a search that reaches a mount point prints the mount-point sentence,
//!  while one that reaches the root folder prints the parent-directories sentence,
//!  so a recording made on one machine must compare equal on the other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const rootForm = 'fatal: not a git repository (or any of the parent directories): .git';
//! // text.replace(mountPointForm, rootForm);
//! ```

/// What:
///  The sentence Git prints when discovery meets a filesystem boundary.
/// Why:
///  Replacing this exact sentence with the root-folder sentence leaves every other Git refusal unchanged.
const MOUNT_POINT_FORM: &str = "fatal: not a git repository (or any parent up to mount point /)\nStopping at filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).";

/// What:
///  The mount-point sentence as a caller that joins Git's lines with ` | ` records it.
/// Why:
///  Some error messages keep Git's two lines joined by ` | `,
///  and both spellings name the same refusal.
const MOUNT_POINT_JOINED_FORM: &str = "fatal: not a git repository (or any parent up to mount point /) | Stopping at filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).";

/// What:
///  The sentence Git prints when discovery reaches the root folder.
/// Why:
///  Both forms map to this one recorded sentence so comparisons do not depend on the file system layout.
const PARENT_DIRECTORIES_FORM: &str = "fatal: not a git repository (or any of the parent directories): .git";

/// What:
///  `normalize_git_not_a_repository_sentence` turns both mount-point spellings into Git's root-folder sentence.
/// Why:
///  A recorded and an actual refusal compare as the same statement on either file system layout,
///  while any different Git text stays unchanged and still fails the comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // text.replace(mountPointForm, parentDirectoriesForm).replace(mountPointJoinedForm, parentDirectoriesForm);
/// ```
pub fn normalize_git_not_a_repository_sentence(text: &str) -> String {
    // What: `str::replace` returns a new `String` with both mount-point spellings changed to the root-folder sentence.
    // Why:  Both the recorded and the actual text pass through this same replacement before they are compared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.replace(mountPointForm, parentDirectoriesForm).replace(mountPointJoinedForm, parentDirectoriesForm);
    // ```
    let lines_folded: String = text.replace(MOUNT_POINT_FORM, PARENT_DIRECTORIES_FORM);
    return lines_folded.replace(MOUNT_POINT_JOINED_FORM, PARENT_DIRECTORIES_FORM);
}

/// What:
///  The module of this file's own unit tests,
///  compiled only under `#[cfg(test)]` so it is absent from the production build.
///  Its sibling is the parent module whose two constants and normalizer it checks.
/// Why:
///  the checks below compare the two recorded refusals,
///  and keeping them in this module lets them read the parent's private helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('normalizeGitNotARepositorySentence', () => { ... });
/// ```
#[cfg(test)]
mod tests {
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
        assert_eq!(normalize_git_not_a_repository_sentence(different), different);
    }
}
