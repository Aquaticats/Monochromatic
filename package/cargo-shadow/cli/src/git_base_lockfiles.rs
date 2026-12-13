//! Read the lockfiles for exactly the roots that still need verification.
//!
//! The reader supplies an answer for each root in order. Both kinds of install and
//! an update use the same distinction between an absent lockfile and an unreadable one.

use std::path::Path;

use super::{
    LockBaseRead,
    crate_root_spelled_for_a_person,
    git_lock_reader_at,
};

/// A comparison can ask for all pending roots once without requiring its caller to
/// own a Git checkout. A callback that reads one root at a time works as before.
pub trait ReadBaseLockfiles {
    /// Return each answer in input order, including missing and unreadable lockfiles.
    fn read_lockfiles(
        &self,
        roots: &[&str],
    ) -> Vec<LockBaseRead>;
}

impl<F: Fn(&str) -> LockBaseRead> ReadBaseLockfiles for F {
    fn read_lockfiles(
        &self,
        roots: &[&str],
    ) -> Vec<LockBaseRead> {
        return roots.iter().copied().map(self).collect();
    }
}

/// Open a reader only after determining which lockfiles have no remembered pass.
pub(crate) fn git_lockfiles_at(
    root: &Path,
    commit: &str,
) -> Box<dyn ReadBaseLockfiles> {
    return Box::new(git_lock_reader_at(root, commit));
}

/// Collect every failed root before declining the entire comparison. No part of a
/// partial baseline may select registry versions or authorize a lockfile write.
pub(crate) fn base_lockfile_texts(
    reader: &dyn ReadBaseLockfiles,
    roots: &[&str],
) -> Result<Vec<String>, String> {
    let answers: Vec<LockBaseRead> = reader.read_lockfiles(roots);
    if answers.len() != roots.len() {
        return Err(format!(
            "cargo-shadow: the verification base gave {} lockfile answers for {} crate roots, so no versions were checked. Run the command again with a reader that answers every root once in order.",
            answers.len(),
            roots.len()
        ));
    }
    let mut texts: Vec<String> = Vec::with_capacity(roots.len());
    let mut unreadable: Vec<String> = Vec::new();
    for (root, answer) in roots.iter().zip(answers) {
        match answer {
            LockBaseRead::Text(text) => texts.push(text),
            LockBaseRead::Absent => texts.push(String::new()),
            LockBaseRead::Unreadable => unreadable.push(format!(
                "cargo-shadow: the lockfile of the verification base could not be read for the crate root {}, so no version new since the base was checked against the release-age and trust policy; the warning above says what happened to that read",
                crate_root_spelled_for_a_person(root)
            )),
        }
    }
    if !unreadable.is_empty() {
        return Err(unreadable.join("\n"));
    }
    return Ok(texts);
}
