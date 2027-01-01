//! What:
//!  Whether this repository leaves `git checkout` and `git switch` free to guess a local branch
//!  from a remote-tracking branch of the same name,
//!  and which remote-tracking ref that guess would create the branch from.
//! Why:
//!  `git checkout -f topic` in a clone whose only `topic` is `refs/remotes/origin/topic`
//!  writes that remote branch's tree while `git ls-tree topic` refuses the name,
//!  so the guard has to find the same ref Git's own branch guess would use,
//!  or it reads the wrong tree and lets an ignored or untracked file be replaced.
//!  The remotes are read from Git rather than split from the refname,
//!  because a remote's own name may hold a slash.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const branch = await remoteBranchACheckoutWouldCreateFrom(facts, 'topic');
//! ```

/// Import the provider whose Git answers the questions.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// Import the captured query output and its byte helpers.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
/// Import the exact-bytes conversion for a refname Git printed.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard_written_paths::argument_from;
/// Import borrowed and owned operating-system text of raw bytes.
use std::ffi::{
    OsStr,
    OsString,
};
/// Import the byte a line of Git output ends with.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte;

/// What:
///  Whether the repository leaves `checkout`'s guess of a remote branch on.
///  `bool` is true for guessing and false for a repository or setting that turns it off.
/// Why:
///  `checkout.guess=false` makes Git refuse the short name itself,
///  so the guard must not resolve a branch Git never creates.
///  An unset key leaves the guess on,
///  and a value Git does not read as a boolean is a configuration error Git refuses itself,
///  so the guard resolves nothing there either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const on = (value) => value === undefined || value === '' || /^(true|yes|on|1)$/i.test(value.trim());
/// ```
pub(super) fn guesses_are_left_on_in_this_repository(facts: &mut GitFacts) -> Result<bool, String> {
    // Build the question with the caller's global options so it reads the same repository Git will.
    let mut arguments: Vec<OsString> = facts.global_prefix.clone();
    for token in ["--no-optional-locks", "config", "--get", "checkout.guess"] {
        arguments.push(OsString::from(token));
    }
    // Ask real Git and keep its whole captured answer.
    let output: MetadataOutput = facts.query(
        arguments,
        "the repository's answer on guessing a remote branch",
    )?;
    if !output.success {
        // A signal or a stopped read is no statement about the setting.
        if output.code.is_none() {
            return Err(String::from(
                "Git was ended by a signal while the guard asked whether this repository leaves a remote branch to be guessed, so it cannot tell what this command would write over",
            ));
        }
        // Exit 1 is Git's unset key; any other nonzero is a setting Git itself refuses.
        return Ok(output.code == Some(1));
    }
    // Lowercase the value because Git accepts several spellings of a boolean.
    let value: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_ascii_lowercase();
    if value.is_empty() {
        return Ok(true);
    }
    return Ok(matches!(value.as_str(), "true" | "yes" | "on" | "1"));
}

/// What:
///  The full remote-tracking ref a `checkout` or `switch` would create the local branch from,
///  or nothing when no single remote branch of that name is one Git would guess.
///  `Option<OsString>` is the ref or nothing.
/// Why:
///  One remote-tracking branch of that name is the branch Git creates;
///  several are an ambiguity Git refuses unless `checkout.defaultRemote` names one of them.
///  A listing that failed is a failure of the query,
///  never "no branch to guess".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // remoteBranchACheckoutWouldCreateFrom(facts, 'topic') === 'refs/remotes/origin/topic';
/// ```
pub(super) fn remote_branch_a_checkout_would_create_from(
    facts: &mut GitFacts,
    named: &OsStr,
) -> Result<Option<OsString>, String> {
    // Every configured remote's name, so a remote name with a slash splits correctly.
    let remotes: Vec<Vec<u8>> = remote_names(facts)?;
    if remotes.is_empty() {
        return Ok(None);
    }
    // Ask for every remote-tracking ref and match the tail after the remote's own name.
    let mut arguments: Vec<OsString> = facts.global_prefix.clone();
    for token in [
        "--no-optional-locks",
        "for-each-ref",
        "--format=%(refname)",
        "refs/remotes/",
    ] {
        arguments.push(OsString::from(token));
    }
    let output: MetadataOutput = facts.query(
        arguments,
        "the remote-tracking branches this repository holds",
    )?;
    if !output.success {
        return Err(String::from(
            "Git could not list the remote-tracking branches, so the guard cannot tell what this command would write over",
        ));
    }
    // Keep each candidate as its remote's name beside its full ref.
    let mut candidates: Vec<(Vec<u8>, Vec<u8>)> = Vec::<(Vec<u8>, Vec<u8>)>::new();
    for line in output.stdout.split(is_line_feed_byte) {
        let Some(short) = line.strip_prefix(b"refs/remotes/") else {
            continue;
        };
        for remote in &remotes {
            let mut wanted: Vec<u8> = remote.clone();
            wanted.push(b'/');
            wanted.extend(named.as_encoded_bytes());
            if short == wanted.as_slice() {
                candidates.push((remote.clone(), line.to_vec()));
            }
        }
    }
    if candidates.is_empty() {
        return Ok(None);
    }
    if candidates.len() == 1 {
        let mut argument: Option<OsString> = None;
        if let Some((_remote, full)) = candidates.first() {
            argument = Some(argument_from(full.as_slice()));
        }
        return Ok(argument);
    }
    // More than one remote holds the name: only checkout.defaultRemote picks one.
    let Some(default_remote) = configured_remote_to_guess_from(facts)? else {
        return Ok(None);
    };
    let mut found: Option<&(Vec<u8>, Vec<u8>)> = None;
    for candidate in candidates.iter() {
        if candidate.0.as_slice() == default_remote.as_encoded_bytes() {
            found = Some(candidate);
            break;
        }
    }
    let mut argument: Option<OsString> = None;
    if let Some((_remote, full)) = found {
        argument = Some(argument_from(full.as_slice()));
    }
    return Ok(argument);
}

/// What:
///  Every remote this repository has,
///  as Git lists them.
///  `Vec<Vec<u8>>` is a list of owned names,
///  each a remote's exact bytes.
/// Why:
///  A remote-tracking refname is `<remote>/<branch>`,
///  and a remote's own name may hold a slash,
///  so the split between the two is only knowable from the list of remotes.
///  A listing that failed is a failure,
///  never "no remote".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remotes = (facts) => facts.query(['remote']).stdout.toString().split('\n').filter(Boolean);
/// ```
fn remote_names(facts: &mut GitFacts) -> Result<Vec<Vec<u8>>, String> {
    // The caller's global options make `remote` read the repository Git will run in.
    let mut arguments: Vec<OsString> = facts.global_prefix.clone();
    for token in ["--no-optional-locks", "remote"] {
        arguments.push(OsString::from(token));
    }
    // Ask Git and read each line as one remote name.
    let output: MetadataOutput = facts.query(arguments, "the remotes this repository has")?;
    if !output.success {
        return Err(String::from(
            "Git could not list the remotes, so the guard cannot tell what this command would write over",
        ));
    }
    // Collect every non-empty line as that remote's exact bytes.
    let mut names: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    for line in output.stdout.split(is_line_feed_byte) {
        if !line.is_empty() {
            names.push(line.to_vec());
        }
    }
    return Ok(names);
}

/// What:
///  The `checkout.defaultRemote` this repository sets,
///  or nothing when it sets none.
///  `Option<OsString>` is the configured remote's name.
/// Why:
///  It decides which remote Git guesses from when several carry the branch,
///  and a value that names none of them leaves Git's own ambiguity refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remote = (facts) => { const v = facts.query(['config', '--get', 'checkout.defaultRemote']); return v.success ? v.stdout.trim() : undefined; };
/// ```
fn configured_remote_to_guess_from(facts: &mut GitFacts) -> Result<Option<OsString>, String> {
    // Ask Git for the one setting by name in the repository the command runs in.
    let mut arguments: Vec<OsString> = facts.global_prefix.clone();
    for token in [
        "--no-optional-locks",
        "config",
        "--get",
        "checkout.defaultRemote",
    ] {
        arguments.push(OsString::from(token));
    }
    // A missing key or a bad setting leaves Git its own refusal.
    let output: MetadataOutput = facts.query(
        arguments,
        "the remote this repository guesses a branch from",
    )?;
    if !output.success {
        return Ok(None);
    }
    // Drop the line feed Git ends the value with and refuse an empty value.
    let trimmed: &[u8] = output
        .stdout
        .strip_suffix(b"\n")
        .unwrap_or(output.stdout.as_slice());
    if trimmed.is_empty() {
        return Ok(None);
    }
    return Ok(Some(argument_from(trimmed)));
}
