//! What:
//!  The settings that decide where one branch is pushed,
//!  read from one listing of the configuration:
//!  the remote the push goes to,
//!  the branches it tracks,
//!  the push mode and the configured refspecs,
//!  and the upstream those settings name.
//! Why:
//!  Every value of the multi-valued keys is needed,
//!  which a `config --get` (the last value only) cannot give;
//!  and both faces of the read,
//!  the synchronous one and the one a task of the runtime awaits,
//!  turn that one listing into one set of settings here.
//!   The upstream is read from the settings and never from the remote-tracking ref,
//!  because `git rev-parse <branch>@{upstream}` answers nothing once that ref is gone
//!  and the branch's own settings still name it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PushSettings = { branch: string; pushRemote: string; trackedRemote: string; merges: string[]; mode: string; refspecs: string[]; mirror: boolean };
//! await readPushSettings({ git, branchRef }): Promise<PushSettings | undefined>;
//! upstreamOf(settings): string | undefined;
//! ```

/// Import the configuration listing and the lookup that answers whether a key is true.
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::{
    ConfigSnapshot,
    Lookup,
};
/// Import the probe's Git runner and its two faces of one query.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query,
    run_query_awaiting,
};
/// Import the finished answer of a bounded query.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query_run_of_one_command::QueryOutput;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::SingleFlightError;
/// Import the in-process configuration listing a branch's settings can come from too.
use crate::reading_what_git_saved_on_disk::reading_git_settings_from_files::merged_configuration_listing::ListedEntry;
/// Import Git's own boolean spelling for a configured mirror.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::turning_the_text_of_a_git_settings_file_into_entries::repo_read_config_text::parse_bool;
/// Import the owned OS strings a query's arguments are made of.
use std::ffi::OsString;

/// Where the plain push goes:
/// the branch's push remote and the ref it updates there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Destination = { remote: string; mergeRef: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Destination {
    /// Remote name the push goes to.
    pub remote: String,
    /// Full ref the push updates there,
    /// for example `refs/heads/main`.
    pub merge_ref: String,
}

/// What the service does for one named branch whose upstream resolves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedPush = { kind: 'push'; remote: string; targets: string[] } | { kind: 'matching'; remote: string }
///   | { kind: 'skip'; note: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NamedPush {
    /// Push the branch to each of these refs on the remote.
    Push {
        /// The remote the push goes to.
        remote: String,
        /// The full refs that receive the branch.
        targets: Vec<String>,
    },
    /// `push.default=matching`:
    /// the plain `git push <remote>` with no refspec,
    /// so Git matches the branches itself.
    Matching {
        /// The remote the push goes to.
        remote: String,
    },
    /// Git pushes the branch nowhere or refuses;
    /// the note says why and what to do.
    Skip(String),
}

/// The settings that decide where one branch is pushed,
/// read once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushSettings = { branch: string; pushRemote: string; trackedRemote: string; merges: string[]; mode: string; refspecs: string[]; mirror: boolean };
/// ```
pub(crate) struct PushSettings {
    /// Short name of the branch.
    pub(super) branch: String,
    /// The remote the push goes to,
    /// in Git's order (`branch.<name>.pushRemote`,
    /// `remote.pushDefault`,
    /// `branch.<name>.remote`),
    /// and empty,
    /// or `.` for a branch tracked on a local branch,
    /// where those name none.
    pub(crate) push_remote: String,
    /// `branch.<name>.remote`,
    /// empty when unset.
    pub(crate) tracked_remote: String,
    /// Every `branch.<name>.merge` value,
    /// in order.
    pub(super) merges: Vec<String>,
    /// The value of `push.default`,
    /// empty when unset.
    pub(super) mode: String,
    /// Every `remote.<push remote>.push` value,
    /// in order.
    pub(super) refspecs: Vec<String>,
    /// Whether `remote.<push remote>.mirror` is true.
    pub(super) mirror: bool,
    /// Short name of the remote's default branch as `refs/remotes/<push remote>/HEAD` names it,
    /// or nothing when that ref is missing.
    pub(super) remote_default_branch: Option<String>,
}

/// Argument list from string literals and owned text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['config', '--list', ...]
/// ```
pub(crate) fn argv(parts: &[&str]) -> Vec<OsString> {
    return parts.iter().map(OsString::from).collect();
}

/// Every value of `key` in the snapshot,
/// in listing order;
/// a key written without `=` reads as an empty value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// snapshot.entries.filter((entry) => entry.key === key).map((entry) => entry.value ?? '')
/// ```
fn values_of(
    snapshot: &ConfigSnapshot,
    key: &str,
) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    for entry in snapshot.entries() {
        if entry.key != key {
            continue;
        }
        values.push(match entry.value.as_deref() {
            Some(bytes) => String::from_utf8_lossy(bytes).into_owned(),
            None => String::new(),
        });
    }
    return values;
}

/// The name Git falls back to for a branch whose remote it cannot find one from,
/// which is the remote `remote_for_branch` answers with no `branch.<name>.remote` set
/// (`builtin/push.c`,
/// `get_push_remote`).
const THE_REMOTE_GIT_FALLS_BACK_TO: &str = "origin";

/// What:
///  The remote a push of a branch goes to,
///  or empty where the settings name none and hold no `origin`.
///  `named` is the last value of `branch.<name>.pushRemote`,
///  of `remote.pushDefault` and of `branch.<name>.remote`,
///  each empty when it is not set,
///  and `holds_origin` says whether `remote.origin.url` is set.
/// Why:
///   The service's push plan and the trigger in front of the person both ask it,
///  so a merge is not handed over where the service would have nowhere to send it.
///   The order is Git's,
///  and then `origin` (`remote_get(NULL)`),
///  which counts only where the configuration holds that remote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pushRemoteOf = (named, holdsOrigin) => named.find((value) => value !== '') ?? (holdsOrigin ? 'origin' : '');
/// ```
pub(super) fn push_remote_of(
    named: [String; 3],
    holds_origin: bool,
) -> String {
    for value in named {
        if !value.is_empty() {
            return value;
        }
    }
    if holds_origin {
        return String::from(THE_REMOTE_GIT_FALLS_BACK_TO);
    }
    return String::new();
}

/// The last value of `key`,
/// empty when it is not set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// valuesOf(snapshot, key).at(-1) ?? ''
/// ```
fn last_of(
    snapshot: &ConfigSnapshot,
    key: &str,
) -> String {
    return values_of(snapshot, key).pop().unwrap_or_default();
}

///  The remote-tracking reference the branch's pushes update,
///  as `origin/main`,
///  or nothing when the settings name no single upstream branch.
/// Why:
///   The push's plan,
///  the words it is held back with and the reference it repairs all ask where its push lands,
///  and Git answers that from `branch.<name>.remote` and `branch.<name>.merge`,
///  which survive a remote-tracking ref that a fetch or a prune took away.
///   A remote of `.` is a branch tracked on a local branch,
///  and several merge values name no one upstream (Git refuses them with "multiple upstream branches,
///  refusing to push").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const upstreamOf = (settings) => { const [merge, ...rest] = settings.merges; if (merge === undefined || rest.length !== 0 || !namesARemote(settings.trackedRemote)) return undefined; const short = merge.startsWith('refs/heads/') ? merge.slice('refs/heads/'.length) : undefined; return short ? `${settings.trackedRemote}/${short}` : undefined };
/// ```
pub(crate) fn upstream_of(settings: &PushSettings) -> Option<String> {
    let [merge] = settings.merges.as_slice() else {
        return None;
    };
    // What:     The branch's name under `refs/heads`,
    //           and nothing when the value names a ref somewhere else,
    //           which no remote-tracking ref stands for.
    // Why:      `branch.<name>.merge` may hold a short name or another ref, and neither is a branch a push
    //           updates; `?` ends the answer with `None` here, which is the one ref this function can name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const short = merge.startsWith('refs/heads/') ? merge.slice('refs/heads/'.length) : undefined;
    // if (short === undefined) return undefined;
    // ```
    let short: &str = merge.strip_prefix("refs/heads/")?;
    if short.is_empty() || !names_a_remote(settings.tracked_remote.as_str()) {
        return None;
    }
    return Some(format!("{}/{short}", settings.tracked_remote));
}

///  The settings that decide where the plain push of a branch goes,
/// or nothing for a ref that is not a branch.
/// Why:
///   One listing of the configuration (`config --list -z --show-scope`,
/// answered without a Git process where the in-process reader can) gives every value of the multi-valued keys,
/// which a `config --get` (the last value only) cannot:
/// `branch.<name>.merge` and `remote.<name>.push` hold several.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readPushSettings({ git, branchRef }): Promise<PushSettings | undefined>;
/// ```
pub(super) fn read_push_settings(
    git: &PushGit,
    branch_ref: &str,
) -> Result<Option<PushSettings>, SingleFlightError> {
    let Some(name) = branch_ref.strip_prefix("refs/heads/") else {
        return Ok(None);
    };
    let arguments = argv(&["config", "--list", "-z", "--show-scope"]);
    let listing = run_query(git, &arguments)?;
    let Some(mut settings) = push_settings_of(&listing, name)? else {
        return Ok(None);
    };
    read_remote_default_branch(git, &mut settings)?;
    return Ok(Some(settings));
}

///  The same settings,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   The landing round's push asks where it may send a branch as a task,
/// and the synchronous read enters the runtime and is refused from there.
/// The question and the reading of its answer are the synchronous face's,
/// so the two cannot decide differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readPushSettingsOnTheRuntime({ git, branchRef });
/// ```
pub(crate) async fn read_push_settings_awaiting(
    git: &PushGit,
    branch_ref: &str,
) -> Result<Option<PushSettings>, SingleFlightError> {
    let Some(name) = branch_ref.strip_prefix("refs/heads/") else {
        return Ok(None);
    };
    let arguments = argv(&["config", "--list", "-z", "--show-scope"]);
    let listing = run_query_awaiting(git, &arguments).await?;
    let Some(mut settings) = push_settings_of(&listing, name)? else {
        return Ok(None);
    };
    read_remote_default_branch_awaiting(git, &mut settings).await?;
    return Ok(Some(settings));
}

/// What:
///  The short name of the remote's default branch from one `symbolic-ref` answer,
///  or nothing when `refs/remotes/<remote>/HEAD` is missing or names none.
/// Why:
///   No question is put to the remote;
///  the session reads the symbolic ref of its own repository,
///  and every face that reads the settings asks the same reference and reads the same answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultBranch = (code, stdout, remote) => code !== 0 ? undefined : stdout.trim().startsWith(`refs/remotes/${remote}/`) ? stdout.trim().slice(`refs/remotes/${remote}/`.length) || undefined : undefined;
/// ```
pub(crate) fn default_branch_of_remote_head(
    code: Option<i32>,
    stdout: &[u8],
    remote: &str,
) -> Option<String> {
    if code != Some(0) {
        return None;
    }
    let named: String = String::from_utf8_lossy(stdout).trim().to_owned();
    let prefix: String = format!("refs/remotes/{remote}/");
    let short: &str = named.strip_prefix(prefix.as_str())?;
    return (!short.is_empty()).then_some(short.to_owned());
}

/// The arguments of the one local query for `refs/remotes/<remote>/HEAD`.
/// Why:
///   Both faces of the settings read ask the same query.
fn remote_head_query(remote: &str) -> Vec<OsString> {
    let reference: String = format!("refs/remotes/{remote}/HEAD");
    return argv(&["symbolic-ref", "--quiet", reference.as_str()]);
}

/// Read the remote's default branch into `settings`.
/// Why:
///   The push decision refuses sending a branch named the remote's default branch to it unless the branch follows it.
fn read_remote_default_branch(
    git: &PushGit,
    settings: &mut PushSettings,
) -> Result<(), SingleFlightError> {
    if !names_a_remote(settings.push_remote.as_str()) {
        return Ok(());
    }
    let remote: String = settings.push_remote.clone();
    let answer: QueryOutput = run_query(git, &remote_head_query(remote.as_str()))?;
    settings.remote_default_branch =
        default_branch_of_remote_head(answer.code, answer.stdout.as_slice(), remote.as_str());
    return Ok(());
}

/// The awaited face of `read_remote_default_branch`.
/// Why:
///   A task of the runtime cannot start Git synchronously.
async fn read_remote_default_branch_awaiting(
    git: &PushGit,
    settings: &mut PushSettings,
) -> Result<(), SingleFlightError> {
    if !names_a_remote(settings.push_remote.as_str()) {
        return Ok(());
    }
    let remote: String = settings.push_remote.clone();
    let answer: QueryOutput = run_query_awaiting(git, &remote_head_query(remote.as_str())).await?;
    settings.remote_default_branch =
        default_branch_of_remote_head(answer.code, answer.stdout.as_slice(), remote.as_str());
    return Ok(());
}

///  The settings one finished configuration listing answers for `name`,
///  or nothing for a ref that is not a branch.
/// Why:
///   Both faces of the read turn one listing into one set of settings here,
/// so a value read by either is judged by the same code.
///   A branch whose settings name no remote is answered like any other,
/// with `push_remote` empty or `.`,
/// so the caller that words the skip and the caller that
///  falls back to `origin` see the same settings instead of two kinds of nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settingsOf(listing, name); // PushSettings | undefined
/// ```
pub(super) fn push_settings_of(
    listing: &QueryOutput,
    name: &str,
) -> Result<Option<PushSettings>, SingleFlightError> {
    if listing.code != Some(0) {
        return Err(SingleFlightError::Git {
            arguments: String::from("config --list -z --show-scope"),
            code: listing.code,
            stderr: String::from_utf8_lossy(&listing.stderr).into_owned(),
        });
    }
    let Some(snapshot) = ConfigSnapshot::parse(&listing.stdout, true) else {
        return Err(SingleFlightError::Git {
            arguments: String::from("config --list -z --show-scope"),
            code: listing.code,
            stderr: String::from("the listing is not in the shape `scope NUL key LF value NUL`"),
        });
    };
    return Ok(Some(push_settings_from_snapshot(&snapshot, name)));
}

/// What:
///  The same settings from the bytes of `git config --list -z --show-scope`,
///  or nothing when the listing cannot be parsed.
/// Why:
///   A query face outside the push plan reads the same settings from Git's own listing,
///  so the destination it asks about is the one the plan sends to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settingsFromListingBytes(stdout, name); // PushSettings | undefined
/// ```
pub(crate) fn push_settings_from_listing_bytes(
    listing: &[u8],
    name: &str,
) -> Option<PushSettings> {
    let snapshot: ConfigSnapshot = ConfigSnapshot::parse(listing, true)?;
    return Some(push_settings_from_snapshot(&snapshot, name));
}

/// What:
///  The same settings from the in-process configuration listing.
/// Why:
///   The push trigger reads the configuration without starting Git
///  and asks the same destination question as the plan that pushes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settingsFromListed(listed, name); // PushSettings
/// ```
pub(super) fn push_settings_from_listed(
    listed: &[ListedEntry],
    name: &str,
) -> PushSettings {
    let tracked_remote = last_listed_entry(listed, &format!("branch.{name}.remote"));
    let push_remote = push_remote_of(
        [
            last_listed_entry(listed, &format!("branch.{name}.pushremote")),
            last_listed_entry(listed, "remote.pushdefault"),
            tracked_remote.clone(),
        ],
        listed.iter().any(is_the_address_of_origin),
    );
    // What:     Everything keyed by the push remote is read only where there is one to key it by.
    // Why:      A reachable push remote owns the refspecs and mirror; another branch's do not apply.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reachable = namesARemote(pushRemote);
    // ```
    let reachable: bool = names_a_remote(push_remote.as_str());
    return PushSettings {
        branch: name.to_owned(),
        refspecs: match reachable {
            true => listed_values(listed, &format!("remote.{push_remote}.push")),
            false => Vec::new(),
        },
        mirror: match reachable {
            true => listed_bool(listed, &format!("remote.{push_remote}.mirror")),
            false => false,
        },
        merges: listed_values(listed, &format!("branch.{name}.merge")),
        mode: last_listed_entry(listed, "push.default"),
        push_remote,
        tracked_remote,
        remote_default_branch: None,
    };
}

/// What:
///  The settings one parsed configuration snapshot answers for `name`.
/// Why:
///   Both the config text and the in-process listing turn into the same settings values here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settingsFromSnapshot(snapshot, name); // PushSettings
/// ```
fn push_settings_from_snapshot(
    snapshot: &ConfigSnapshot,
    name: &str,
) -> PushSettings {
    let tracked_remote = last_of(snapshot, &format!("branch.{name}.remote"));
    let push_remote = push_remote_of(
        [
            last_of(snapshot, &format!("branch.{name}.pushremote")),
            last_of(snapshot, "remote.pushdefault"),
            tracked_remote.clone(),
        ],
        !values_of(snapshot, "remote.origin.url").is_empty(),
    );
    // What:     Everything keyed by the push remote is read only where there is one to key it by,
    //           so a branch with none holds no refspecs and no mirror and says so through `names_a_remote`.
    // Why:      `remote..push` is a key no configuration writes, and reading it would pretend this branch has
    //           a remote whose settings were merely empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reachable = namesARemote(pushRemote);
    // ```
    let reachable: bool = names_a_remote(push_remote.as_str());
    return PushSettings {
        branch: name.to_owned(),
        refspecs: match reachable {
            true => values_of(snapshot, &format!("remote.{push_remote}.push")),
            false => Vec::new(),
        },
        mirror: match reachable {
            true => matches!(
                snapshot.bool_value(&format!("remote.{push_remote}.mirror")),
                Lookup::Found(true)
            ),
            false => false,
        },
        merges: values_of(snapshot, &format!("branch.{name}.merge")),
        mode: last_of(snapshot, "push.default"),
        push_remote,
        tracked_remote,
        remote_default_branch: None,
    };
}

/// What:
///  Whether one entry of the listing is the address of the remote `origin`.
/// Why:
///  The push remote falls back to `origin` only where the repository holds that remote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheAddressOfOrigin = (item) => item.entry.key === 'remote.origin.url';
/// ```
pub(super) fn is_the_address_of_origin(item: &ListedEntry) -> bool {
    return item.entry.key == "remote.origin.url";
}

/// What:
///  Every value of `key` in an in-process listing,
///  in order.
/// Why:
///   The settings need every value of a multi-valued key,
///  as `values_of` reads them from a snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listedValues(listed, key); // string[]
/// ```
fn listed_values(
    listed: &[ListedEntry],
    key: &str,
) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    for item in listed {
        if item.entry.key != key {
            continue;
        }
        values.push(match item.entry.value.as_deref() {
            Some(bytes) => String::from_utf8_lossy(bytes).into_owned(),
            None => String::new(),
        });
    }
    return values;
}

/// What:
///  The last value of `key` in an in-process listing,
///  empty when absent.
/// Why:
///   Git uses the last value of a key,
///  as `last_of` reads it from a snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listedValues(listed, key).at(-1) ?? ''
/// ```
fn last_listed_entry(
    listed: &[ListedEntry],
    key: &str,
) -> String {
    return listed_values(listed, key).pop().unwrap_or_default();
}

/// What:
///  Whether the last value of `key` in an in-process listing is true.
/// Why:
///   A mirror remote is read with Git's own boolean spelling,
///  as `bool_value` reads it from a snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseBool(lastValue(listed, key)) === true
/// ```
fn listed_bool(
    listed: &[ListedEntry],
    key: &str,
) -> bool {
    let mut found: Option<Option<&[u8]>> = None;
    for item in listed {
        if item.entry.key == key {
            found = Some(item.entry.value.as_deref());
        }
    }
    return matches!(found, Some(value) if parse_bool(value) == Some(true));
}

/// What:
///  Whether a push remote can receive a push at all,
///  which is false for the empty text (no setting and no branch named one) and for `.` (a local branch).
/// Why:
///   Git refuses a branch whose remote is `.` or which names none ("No configured push destination"),
///  and every caller that would skip and every caller that falls back to `origin`
///  must tell that state from a remote it can use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reachable = (remote: string) => remote !== '' && remote !== '.';
/// ```
pub(crate) fn names_a_remote(push_remote: &str) -> bool {
    return !push_remote.is_empty() && push_remote != ".";
}

impl PushSettings {
    /// What:
    ///  Whether `branch.<name>.remote` and `branch.<name>.merge` name an upstream at all,
    ///  whether or not the remote-tracking ref it names is here.
    /// Why:
    ///   Git answers a branch's upstream only while that ref exists
    ///  (`git rev-parse <branch>@{upstream}` fails for a ref a fetch or a prune took away),
    ///  so a push that asks Git alone reads a branch its person tracks as one with no upstream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const namesAnUpstream = (settings: PushSettings) => settings.merges.length > 0 && namesARemote(settings.trackedRemote);
    /// ```
    pub(super) fn names_an_upstream(&self) -> bool {
        return !self.merges.is_empty() && names_a_remote(self.tracked_remote.as_str());
    }
}
