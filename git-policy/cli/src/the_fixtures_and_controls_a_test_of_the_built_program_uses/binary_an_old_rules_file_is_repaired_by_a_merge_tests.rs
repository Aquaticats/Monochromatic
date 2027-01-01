//! The built program in a worktree whose rules file this release refuses,
//! while the branch it came from holds the file repaired:
//! a commit is refused and names the merge,
//! the merge is not refused,
//! and commits work again after it.

use super::commit::wrapped_commit;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    stderr_of,
};
use std::path::{
    Path,
    PathBuf,
};

/// The name of the rules file the fixture's settings name.
const RULES_FILE: &str = "rules.txt";

/// A rules file whose first section holds two rules,
/// so the second would be read as a part of the first:
/// the form the scanner refuses.
const TWO_RULES_IN_ONE_SECTION: &str = "==> first <==\nplain-word-one\n/plain-word-two/\n";

/// The same rules with a section each.
const A_SECTION_FOR_EACH_RULE: &str =
    "==> first <==\nplain-word-one\n==> second <==\n/plain-word-two/\n";

/// The settings that make the scan read the fixture's rules file.
const SETTINGS: &str = r#"{ "policies": { "security/forbidden-strings": ["error", { "builtinRules": false, "rulesFile": "rules.txt" }] } }"#;

/// Write a file and commit it with Git alone,
/// as a release from before the refusal would have let it pass.
fn committed_before_the_refusal(
    fixture: &Fixture,
    directory: &Path,
    name: &str,
    content: &str,
) {
    std::fs::write(directory.join(name), content).expect("the file to commit");
    git(fixture, directory, &["add", "--", name]);
    git(
        fixture,
        directory,
        &["commit", "--quiet", "--message", name],
    );
}

/// Commit one new file through the wrapper.
fn commit_through_the_wrapper(
    fixture: &Fixture,
    directory: &Path,
    name: &str,
) -> Observed {
    std::fs::write(directory.join(name), "work\n").expect("the file to commit");
    git(fixture, directory, &["add", "--", name]);
    return observe(
        &mut wrapped_commit(
            fixture,
            directory,
            &["commit", "--message", "feat: work", "--", name],
        ),
        b"",
    );
}

/// The refusal names the merge,
/// and the merge it names goes through and ends the refusals.
#[test]
fn a_merge_repairs_an_old_rules_file_and_the_refusal_names_it() {
    let fixture: Fixture = fixture("old-rules-file");
    let repo: PathBuf = fixture.root.join("repo");
    std::fs::create_dir(&repo).expect("the repository directory");
    git(
        &fixture,
        &repo,
        &["init", "--quiet", "--initial-branch=main"],
    );
    committed_before_the_refusal(
        &fixture,
        &repo,
        "monochromatic-git-policy-cli.config.jsonc",
        SETTINGS,
    );
    committed_before_the_refusal(&fixture, &repo, RULES_FILE, TWO_RULES_IN_ONE_SECTION);
    let topic: PathBuf = fixture.root.join("topic");
    let text: &str = topic.to_str().expect("a fixture path is text");
    git(
        &fixture,
        &repo,
        &["worktree", "add", "--quiet", "-b", "topic", text],
    );
    committed_before_the_refusal(&fixture, &topic, "earlier.txt", "work\n");
    committed_before_the_refusal(&fixture, &repo, RULES_FILE, A_SECTION_FOR_EACH_RULE);

    let refused: Observed = commit_through_the_wrapper(&fixture, &topic, "first.txt");
    let said: String = stderr_of(&refused);
    assert_ne!(
        refused.code,
        Some(0),
        "the old rules file is refused: {said}"
    );
    assert!(
        said.contains("merge that branch into this one"),
        "the way out is named: {said}"
    );

    let merged: Observed = observe(
        &mut wrapped_commit(&fixture, &topic, &["merge", "--no-edit", "main"]),
        b"",
    );
    assert_eq!(merged.code, Some(0), "{}", stderr_of(&merged));
    let held: String = std::fs::read_to_string(topic.join(RULES_FILE)).expect("the rules file");
    assert_eq!(held, A_SECTION_FOR_EACH_RULE, "{}", stderr_of(&merged));

    let after: Observed = observe(
        &mut wrapped_commit(
            &fixture,
            &topic,
            &["commit", "--message", "feat: work", "--", "first.txt"],
        ),
        b"",
    );
    assert_eq!(after.code, Some(0), "{}", stderr_of(&after));
    remove(&fixture);
}
