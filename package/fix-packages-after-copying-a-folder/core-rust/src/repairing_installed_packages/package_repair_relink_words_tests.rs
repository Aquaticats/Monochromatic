//! What:
//!  Controls for the words a person reads about a relink that was given up on:
//!  the worktree they name,
//!  the failure they quote,
//!  and every command that finishes the job.
//! Why:
//!  The notice may be the only warning of missing or stale links,
//!  so every control here names a phrase they read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! wordsFor(worktree, ['pnpm', 'toolchain'], 3, 'pnpm: exit status 1'); assert(text.includes(worktree));
//! ```

use super::words_for;
use crate::repairing_installed_packages::package_repair_pnpm::online_manual_command;
use crate::repairing_installed_packages::package_repair_relink_here::RelinkTool;
use crate::repairing_installed_packages::the_commands_a_repair_prints::MANUAL_COMMAND;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// What:
///  The words name the worktree,
///  say a tool answered and with what,
///  and name both commands the record asked for.
/// Why:
///  A person who reads only this line must be able to tell what failed and what finishes the job,
///  without a journal or a record,
///  and a count of tries alone names nothing they can change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(words.includes(worktree) && words.includes('pnpm: exit status 1') && words.includes('pnpm --dir '));
/// ```
#[test]
fn the_words_name_the_worktree_what_failed_and_every_command() {
    let root: PathBuf = fixture("relink-notice-words");
    let worktree: PathBuf = root.join("the worktree");
    let words: String = words_for(
        worktree.as_path(),
        &[RelinkTool::Pnpm, RelinkTool::Toolchain],
        3,
        Some("pnpm: exit status 1: ERR_PNPM_META_FETCH_FAIL"),
    );
    assert!(
        words.contains(worktree.to_string_lossy().as_ref()),
        "the words do not name the worktree: {words}"
    );
    assert!(
        words.contains("The last try failed with: pnpm: exit status 1: ERR_PNPM_META_FETCH_FAIL."),
        "the words do not say what failed: {words}"
    );
    assert!(
        words.contains("links may be missing")
            && words.contains("another checkout")
            && !words.contains("its links still name"),
        "a failed install can delete a copied link, and a parent package can still resolve: {words}"
    );
    assert!(
        words.contains("ERR_PNPM_META_FETCH_FAIL. Check the cause"),
        "the tool's own words run into the next sentence: {words}"
    );
    assert!(
        words.contains("3 times"),
        "the words do not say how many times the service tried: {words}"
    );
    assert!(
        words.contains("pnpm --dir "),
        "the words do not name the pnpm command: {words}"
    );
    assert!(
        words.contains(MANUAL_COMMAND),
        "the words do not name the toolchain command: {words}"
    );
    remove(root.as_path());
}

/// What:
///  The toolchain command a notice names is the root Pants target the worktree it names actually has:
///  `pants --no-pantsd run //:chromapm.install`.
/// Why:
///  A person told to run a target their checkout does not have is handed no remedy,
///  so the notice prints the one root target a checkout of this release keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile('chromapm.lock.json', '{}'); expect(wordsFor(worktree, ['toolchain'])).toContain('pants --no-pantsd run //:chromapm.install');
/// ```
#[test]
fn the_toolchain_command_is_the_root_target_the_named_worktree_has() {
    let root: PathBuf = fixture("relink-notice-toolchain-command");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(worktree.as_path()).expect("the checkout");
    std::fs::write(worktree.join("chromapm.lock.json"), b"{}\n").expect("the checkout's lock");
    let words: String = words_for(
        worktree.as_path(),
        &[RelinkTool::Toolchain],
        1,
        Some("exit status 1"),
    );
    assert!(
        words.contains("pants --no-pantsd run //:chromapm.install"),
        "a checkout is told to run the target it has: {words}"
    );
    remove(root.as_path());
}

/// What:
///  A record with no kept answer says so and points at the service's journal,
///  and claims neither that a tool failed nor that no tool ever ran.
/// Why:
///   A record killed on every try holds no answer of any tool,
///  and so does one whose reason could not be written;
///  the two cannot be told apart from the files,
/// so the words may only say what is true of both,
///  and the journal is where the rest is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = wordsFor(worktree, entry, 3, undefined); assert(words.includes("No tool's answer was kept"));
/// ```
#[test]
fn the_words_of_a_record_with_no_kept_answer_point_at_the_journal() {
    let root: PathBuf = fixture("relink-notice-no-answer");
    let worktree: PathBuf = root.join("the worktree");
    let words: String = words_for(
        worktree.as_path(),
        &[RelinkTool::Pnpm, RelinkTool::Toolchain],
        3,
        None,
    );
    assert!(words.contains("No tool's answer was kept for this record, so what stopped it is only in the commit service's journal."), "the words do not say what is known: {words}");
    assert!(
        !words.contains("would fail the same way"),
        "a record without a result cannot predict the next attempt: {words}"
    );
    assert!(
        !words.contains("The last try failed with"),
        "the words name a failure no tool gave: {words}"
    );
    assert!(
        !words.contains("no tool's answer was ever recorded"),
        "the words claim something no file can show: {words}"
    );
    remove(root.as_path());
}

/// What:
///  A missing metadata failure names the package and the online command that fetches it,
///  not the offline command that refused.
/// Why:
///  The worktree's next command must tell the person what to run,
///  and `ERR_PNPM_NO_OFFLINE_META` names a package only an online install can fetch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = wordsFor(worktree, ['pnpm'], 3, bothFailures);
/// assert(words.includes('@napi-rs/tar-freebsd-x64') && words.includes(onlineManualCommand(worktree)) && !words.includes('install --offline --frozen-lockfile'));
/// ```
#[test]
fn the_words_name_missing_package_and_the_online_command_that_fetches_it() {
    let root: PathBuf = fixture("relink-notice-missing-metadata");
    let worktree: PathBuf = root.join("the worktree");
    let both_failures: &str = "the offline install failed: pnpm: exit status 1: ERR_PNPM_NO_OFFLINE_META: Failed to resolve @napi-rs/tar-freebsd-x64 in package mirror /cache/pnpm/v12/metadata/https%3A+registry.npmjs.org/@napi-rs/tar-freebsd-x64.jsonl; the install with the network failed: pnpm: exit status 1: ERR_PNPM_RESOLVING_NPM_RESOLVER_NETWORK_ERROR: getaddrinfo ENOTFOUND registry.npmjs.org";
    let words: String = words_for(
        worktree.as_path(),
        &[RelinkTool::Pnpm],
        3,
        Some(both_failures),
    );
    assert!(
        words.contains("@napi-rs/tar-freebsd-x64"),
        "the words name no package: {words}"
    );
    let online: String = online_manual_command(worktree.as_path());
    assert!(
        words.contains(online.as_str()),
        "the words omit the online command {online}: {words}"
    );
    assert!(
        !words.contains("install --offline --frozen-lockfile"),
        "the words still offer the offline command: {words}"
    );
    assert!(
        words.contains("the offline install failed")
            && words.contains("the install with the network failed"),
        "the words omit one of the two failures: {words}"
    );
    remove(root.as_path());
}
