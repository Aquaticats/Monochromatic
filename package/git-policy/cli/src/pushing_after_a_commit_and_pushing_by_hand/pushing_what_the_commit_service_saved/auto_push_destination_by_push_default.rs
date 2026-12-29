//! What:
//!  The ref `push.default` sends one branch to,
//!  or the note that says why Git sends it nowhere.
//! Why:
//!  Git's own rules decide this,
//!  and a setting it refuses,
//!  or several upstream branches,
//!  must become a skip with a note that names the setting,
//!  never a push;
//!  both faces of the push turn one decision here into one push.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function byMode(branchRef: string, settings: PushSettings): ByMode;
//! function namedByMode(branchRef: string, settings: PushSettings): NamedPush;
//! ```

/// Import the settings one branch is pushed by,
/// and the push or skip they name.
use super::auto_push_destination_by_followed_branch::{
    followed_branch_elsewhere_note,
    left_out_for_following_another_branch_elsewhere,
    simple_setting_words,
    skipped_followed_branch,
};
use super::auto_push_destination_settings::{
    Destination,
    NamedPush,
    PushSettings,
    names_a_remote,
    upstream_of,
};

/// Start of every note this module words,
/// so the terminal filter keeps it and a person sees which tool spoke.
const NOTE_PREFIX: &str = "monochromatic-git-policy-cli: auto-push: ";

/// A note for a branch that is not pushed:
/// what was seen,
/// and what to do about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: auto-push: ${branch} was not pushed: ${reason} Nothing was pushed or changed.`
/// ```
pub(crate) fn note(
    branch: &str,
    reason: &str,
) -> String {
    return format!(
        "{NOTE_PREFIX}{branch} was not pushed: {reason} Nothing was pushed or changed; the commit is saved locally."
    );
}

/// The skip of a branch,
/// with its note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ kind: 'skip', note: note(branch, reason) })
/// ```
pub(crate) fn skip(
    branch: &str,
    reason: &str,
) -> NamedPush {
    return NamedPush::Skip(note(branch, reason));
}

/// How `push.default` sends the branch when no `remote.<name>.push` refspec does.
enum ByMode {
    /// The ref the branch updates on the push remote.
    Target(String),
    /// `matching`:
    /// Git pairs the branches itself,
    /// so the plain push is run.
    Matching,
    /// Git pushes nothing or refuses;
    /// the note says why.
    Refused(NamedPush),
}

/// Which of Git's modes reaches the branch it tracks.
/// Why:
///   The two differ in one rule that decides whether the branch goes to the tracked branch or to its own name:
/// `simple` pushes to the branch it tracks only when that branch bears the branch's own name
///  (`die_push_simple` in Git's `builtin/push.c`),
///  pushes a differently named upstream under the branch's own name only to `origin` or to a push remote the person chose,
///  leaves one on any other remote out,
///  and leaves a branch named the remote's default branch out unless the branch follows it,
///  while `upstream` pushes wherever the branch tracks.
#[derive(Clone, Copy)]
enum ToUpstream<'a> {
    /// `simple`,
    /// and the value Git uses where nothing is set:
    /// a differently named upstream goes to the branch's own name on `origin` or on a chosen push remote,
    /// except for a branch named the remote's default branch.
    Simple,
    /// `upstream` or its deprecated synonym `tracking`,
    /// as the person wrote it:
    /// a differently named upstream is the destination.
    Named(&'a str),
}

///  Whether the branch's own name is the remote's default branch.
/// Why:
///   The automatic push never sends a branch to the remote's default branch unless the branch follows it;
/// the default branch is read from `refs/remotes/<remote>/HEAD`,
/// and when that is missing the names `main` and `master` count as it.
fn is_the_remote_default_branch(settings: &PushSettings) -> bool {
    return match settings.remote_default_branch.as_deref() {
        Some(default) => settings.branch == default,
        None => settings.branch == "main" || settings.branch == "master",
    };
}

///  Whether a `simple` push of this branch is refused because its own name is the remote's default branch
///  and it follows another branch.
/// Why:
///   Both the destination reading and the question about a commit's publication must know the branch is not pushed;
///  such a branch has no push destination to ask about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leftOut = (branchRef, settings) => branch(settings) === short(branchRef) && settings.namesAnUpstream() && namesARemote(settings.pushRemote) && !settings.mirror && settings.refspecs.length === 0 && settings.pushRemote === settings.trackedRemote && (settings.mode === '' || settings.mode === 'simple') && singleMerge(settings) !== own(branchRef) && isTheRemoteDefaultBranch(settings);
/// ```
pub(crate) fn left_out_for_the_remote_default_branch(
    branch_ref: &str,
    settings: &PushSettings,
) -> bool {
    let Some(short) = branch_ref.strip_prefix("refs/heads/") else {
        return false;
    };
    if short != settings.branch
        || !settings.names_an_upstream()
        || !names_a_remote(settings.push_remote.as_str())
        || settings.mirror
        || !settings.refspecs.is_empty()
        || settings.push_remote != settings.tracked_remote
        || !matches!(settings.mode.as_str(), "" | "simple")
    {
        return false;
    }
    let [merge] = settings.merges.as_slice() else {
        return false;
    };
    if !merge.starts_with("refs/heads/") || merge == "refs/heads/" {
        return false;
    }
    return follows_another_on_the_default_branch(settings, merge.as_str());
}

///  Whether a `simple` push of this branch sends nothing because of the branch it follows.
/// Why:
///   The timer trigger and the destination tracking reference ask one question,
///   so the skip of a branch named the remote's default branch and the skip of a branch following another name on an unchosen remote agree with the push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leftOut = (branchRef, settings) => leftOutForTheRemoteDefaultBranch(branchRef, settings) || leftOutForFollowingAnotherBranchElsewhere(branchRef, settings);
/// ```
pub(crate) fn left_out_for_a_simple_push(
    branch_ref: &str,
    settings: &PushSettings,
) -> bool {
    return left_out_for_the_remote_default_branch(branch_ref, settings)
        || left_out_for_following_another_branch_elsewhere(branch_ref, settings);
}

///  Whether the branch follows another branch while its own name is the remote's default branch.
/// Why:
///   The skip and the destination read share one rule so they cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const follows = (settings, merge) => merge !== `refs/heads/${settings.branch}` && isTheRemoteDefaultBranch(settings);
/// ```
fn follows_another_on_the_default_branch(
    settings: &PushSettings,
    merge: &str,
) -> bool {
    let own: String = format!("refs/heads/{}", settings.branch);
    return merge != own && is_the_remote_default_branch(settings);
}

///  The skip of a branch named the remote's default branch that follows another branch,
/// under `simple` or the setting left unset.
/// Why:
///   Sending it to its own name would publish on the remote's default branch,
/// and reconciling it would merge that branch into the branch the person pointed elsewhere;
/// the note says why and names both commands a person can choose between.
fn default_branch_note(
    settings: &PushSettings,
    merge: &str,
) -> String {
    let tracked: &str = merge.strip_prefix("refs/heads/").unwrap_or(merge);
    let remote: &str = settings.push_remote.as_str();
    return format!(
        "it tracks `{tracked}` on `{remote}`, and {}; its own name `{}` is that remote's default branch, and the automatic push never sends a branch to the remote's default branch unless the branch follows it. Push it to the branch it tracks \
with `git push {operand_remote} HEAD:{quoted_tracked}`, or to a branch of its own name on that remote with `git push {operand_remote} HEAD`. Setting `push.default` to \
`upstream` makes the first choice permanent and to `current` the second; `git help config` describes both.",
        simple_setting_words(settings.mode.as_str()),
        settings.branch,
        operand_remote =
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(remote.as_bytes()),
        quoted_tracked = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(tracked.as_bytes()),
    );
}

///  The push of a branch whose settings name no upstream at all,
///  under `simple` or the setting Git uses where nothing is set.
/// Why:
///   Git refuses that branch ("The current branch <name> has no upstream branch") unless
///  `push.autoSetupRemote` is set,
///  and the record says the service sends it to its own name on the push remote
///  and gives it an upstream with that push instead:
///  a person's commit is backed up either way,
///  and the note such a skip would print on every commit is not worth the silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// byMode('refs/heads/' + settings.branch)
/// ```
fn without_an_upstream(settings: &PushSettings) -> ByMode {
    return ByMode::Target(format!("refs/heads/{}", settings.branch));
}

///  The skip of a branch whose settings name no upstream,
///  under the setting that pushes a branch to the branch it tracks.
/// Why:
///   `upstream` names no ref to update without an upstream,
///  and Git refuses such a branch ("The current branch <name> has no upstream branch");
///  the note names the setting that refused it and both ways a person can choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// skip(branch, `\`push.default\` is \`${mode}\` ... git push ${remote} ${branch} ...`)
/// ```
fn no_upstream_note(
    settings: &PushSettings,
    mode: &str,
) -> NamedPush {
    let branch: &str = settings.branch.as_str();
    return skip(
        branch,
        &format!(
            "`push.default` is `{mode}`, which pushes a branch to the branch it tracks, and this branch tracks none, so Git refuses it \
(\"The current branch {branch} has no upstream branch\"). Push it to a branch of its own name with `git push {operand_remote} {quoted_branch}`, or set \
`push.default` to `current`.",
            operand_remote = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
                settings.push_remote.as_bytes()
            ),
            quoted_branch = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(branch.as_bytes())
        ),
    );
}

/// The target for a branch whose settings name an upstream,
/// once the push remote is the tracked one and exactly one `merge` value names a branch:
/// the branch it tracks for `upstream`,
/// and the branch's own ref for `simple`.
fn upstream_target<'a>(
    settings: &PushSettings,
    triangular: bool,
    to_upstream: ToUpstream<'a>,
) -> ByMode {
    let branch = settings.branch.as_str();
    let mode_name: &'a str = match to_upstream {
        ToUpstream::Simple => "simple",
        ToUpstream::Named(named) => named,
    };
    if triangular {
        return ByMode::Refused(skip(
            branch,
            &format!(
                "`push.default` is `{mode_name}` but its push remote `{}` is not the remote it tracks (`{}`), so Git refuses to say which \
             branch to update. Set `push.default` to `simple` or `current`, or push it with `git push {operand_remote} {quoted_branch}`.",
                settings.push_remote,
                settings.tracked_remote,
                operand_remote = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
                    settings.push_remote.as_bytes()
                ),
                quoted_branch = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(branch.as_bytes())
            ),
        ));
    }
    let [merge] = settings.merges.as_slice() else {
        return ByMode::Refused(skip(
            branch,
            &format!(
                "`branch.{branch}.merge` has {} values and `push.default` is `{mode_name}`, so Git refuses to pick one upstream branch (\"multiple upstream \
             branches, refusing to push\"). Keep one `branch.{branch}.merge` value, or set `push.default` to `current`.",
                settings.merges.len(),
            ),
        ));
    };
    if !merge.starts_with("refs/heads/") || merge == "refs/heads/" {
        return ByMode::Refused(skip(
            branch,
            &format!(
                "it tracks `{merge}`, which is not a branch under `refs/heads`. Push it yourself with `git push {operand_remote} {quoted_branch}`.",
                operand_remote = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
                    settings.push_remote.as_bytes()
                ),
                quoted_branch = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(branch.as_bytes())
            ),
        ));
    }
    return match to_upstream {
        ToUpstream::Named(_) => ByMode::Target(merge.clone()),
        ToUpstream::Simple => {
            if let Some(tracked_branch) = skipped_followed_branch(settings) {
                return ByMode::Refused(skip(
                    branch,
                    &followed_branch_elsewhere_note(settings, tracked_branch),
                ));
            }
            if follows_another_on_the_default_branch(settings, merge.as_str()) {
                return ByMode::Refused(skip(
                    branch,
                    &default_branch_note(settings, merge.as_str()),
                ));
            }
            ByMode::Target(format!("refs/heads/{branch}"))
        }
    };
}

///  The ref `push.default` sends the branch to,
/// or why Git sends it nowhere.
/// Why:
///   `current` and a push remote other than the tracked one (a triangular `simple`) use the branch's own name.
///  `upstream` on the tracked remote uses the upstream branch,
///  and `simple` on the tracked remote sends the branch to its own name,
///  whether the upstream bears that name or another,
///  except that a branch following another name on a remote that is not `origin` and was not chosen as its push remote is skipped,
///  and a branch named the remote's default branch is skipped when it follows another branch.
///  Git stops when the branch has none or several (`get_upstream_ref` in `builtin/push.c`);
///  `simple` never sends the branch to a differently named upstream and sets no upstream.
///   `nothing` and a triangular `upstream` name no single ref;
/// `matching` names none either,
/// and Git is left to match.
///   A branch whose `branch.<name>.remote` and `branch.<name>.merge` name no upstream is decided
///  before the mode is,
///  because `simple` and `upstream` both need an upstream to decide by:
///  `simple` (and the setting Git uses where nothing is set) sends it to its own name,
///  and `upstream` is the skip `no_upstream_note` words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byMode(branchRef: string, settings: PushSettings): ByMode;
/// ```
fn by_mode(
    branch_ref: &str,
    settings: &PushSettings,
) -> ByMode {
    let mode = settings.mode.as_str();
    let triangular = settings.push_remote != settings.tracked_remote;
    if settings.names_an_upstream() {
        return by_mode_with_an_upstream(branch_ref, settings, triangular);
    }
    return match mode {
        "" | "simple" => without_an_upstream(settings),
        "upstream" | "tracking" => ByMode::Refused(no_upstream_note(settings, mode)),
        _ => by_mode_with_an_upstream(branch_ref, settings, triangular),
    };
}

///  The ref `push.default` sends the branch to,
///  for a branch whose upstream the settings do name,
///  or for a mode that decides without one.
/// Why:
///   Every mode but `simple` and `upstream` decides without an upstream at all,
///  and those two have one here,
/// so a branch with an upstream reads exactly as it did before a branch with none was decided first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byModeWithAnUpstream(branchRef: string, settings: PushSettings, triangular: boolean): ByMode;
/// ```
fn by_mode_with_an_upstream(
    branch_ref: &str,
    settings: &PushSettings,
    triangular: bool,
) -> ByMode {
    let branch = settings.branch.as_str();
    let mode = settings.mode.as_str();
    return match mode {
        "current" => ByMode::Target(branch_ref.to_owned()),
        "" | "simple" if triangular => ByMode::Target(branch_ref.to_owned()),
        "" | "simple" => upstream_target(settings, triangular, ToUpstream::Simple),
        "upstream" | "tracking" => upstream_target(settings, triangular, ToUpstream::Named(mode)),
        "matching" => ByMode::Matching,
        "nothing" => ByMode::Refused(skip(
            branch,
            &format!(
                "`push.default` is `nothing`, so Git pushes no branch without a refspec. Set `push.default` to `simple` or `current`, or push it \
             with `git push {operand_remote} {quoted_branch}`.",
                operand_remote = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
                    settings.push_remote.as_bytes()
                ),
                quoted_branch = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(branch.as_bytes())
            ),
        )),
        other => ByMode::Refused(skip(
            branch,
            &format!(
                "`push.default` is `{other}`, a value Git does not accept. Set it to `simple`, `current`, `upstream` or `matching`."
            ),
        )),
    };
}

///  The destination one push's settings name,
/// or nothing when they name none.
/// Why:
///   Both faces of `read_destination` decide from the same settings here,
///  and only a branch the settings give an upstream has a remote-tracking ref the reconcile could merge into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settings.mirror || settings.refspecs.length ? undefined : byMode(branchRef, settings).kind === 'target' ? { remote, mergeRef } : undefined;
/// ```
pub(super) fn destination_of(
    branch_ref: &str,
    settings: &PushSettings,
) -> Option<Destination> {
    // What:     A branch whose settings name no upstream has no remote-tracking ref this reading can name,
    //           so there is nothing a reconcile could fetch or merge.
    // Why:      The reconcile merges the tip of the branch the rejected push targeted, and a branch nobody
    //           tracks has none; answering a destination here would name a ref the remote may not hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!namesAnUpstream(settings)) return undefined;
    // ```
    if !names_a_remote(settings.push_remote.as_str())
        || !settings.names_an_upstream()
        || settings.mirror
        || !settings.refspecs.is_empty()
    {
        return None;
    }
    return match by_mode(branch_ref, settings) {
        ByMode::Target(merge_ref) => Some(Destination {
            remote: settings.push_remote.clone(),
            merge_ref,
        }),
        ByMode::Matching | ByMode::Refused(_) => None,
    };
}

/// What:
///  The remote-tracking reference of the destination the service's push of `branch_ref` updates,
///  as `<remote>/<name>`,
///  or nothing when the branch's settings name no upstream.
/// Why:
///  Every question about a commit's publication asks the branch the service pushes to,
///  not the branch the person's branch follows;
///  a single destination the push rules name gives its remote-tracking reference,
///  and a branch the rules send nowhere in particular keeps its tracked upstream's reference as before.
///  A branch with no upstream names none either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const destination = destinationOf(branchRef, settings);
/// const ref = destination && isRemoteName(destination.remote) ? `${destination.remote}/${short(destination.mergeRef)}` : upstreamOf(settings);
/// ```
pub(crate) fn tracking_ref_of_push(
    branch_ref: &str,
    settings: &PushSettings,
) -> Option<String> {
    if left_out_for_a_simple_push(branch_ref, settings) {
        return None;
    }
    if let Some(destination) = destination_of(branch_ref, settings)
        && is_a_remote_name(destination.remote.as_str())
    {
        let short: &str = destination.merge_ref.strip_prefix("refs/heads/")?;
        return Some(format!("{}/{short}", destination.remote));
    }
    return upstream_of(settings);
}

/// What:
///  Whether `remote` is a configured remote's name rather than a URL or a path.
/// Why:
///  A push remote given as a location has no remote-tracking reference,
///  so only a plain name can name one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isRemoteName = (remote) => remote !== '' && remote !== '.' && !remote.includes(':') && !remote.startsWith('/') && !remote.startsWith('./') && !remote.startsWith('../');
/// ```
pub(super) fn is_a_remote_name(remote: &str) -> bool {
    return names_a_remote(remote)
        && !remote.contains(':')
        && !remote.starts_with('/')
        && !remote.starts_with("./")
        && !remote.starts_with("../");
}

///  The skip of a branch whose remote mirrors every ref.
/// Why:
///   Both faces of `named_push` refuse a mirrored remote with the same note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// skip(settings.branch, `remote.${settings.pushRemote}.mirror is true ...`);
/// ```
pub(super) fn mirror_skip(settings: &PushSettings) -> NamedPush {
    return skip(
        &settings.branch,
        &format!(
            "`remote.{0}.mirror` is true: Git mirrors every ref to `{0}` (and deletes the ones it lacks) and refuses a branch pushed by name, \
         which is all this service pushes. Run `git push` yourself to mirror, or unset `remote.{0}.mirror`.",
            settings.push_remote
        ),
    );
}

///  The push `push.default` names,
/// once the branch has no configured refspec to obey.
/// Why:
///   Both faces of `named_push` turn one decision of `push.default` into one push here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decided = byMode(branchRef, settings);
/// ```
pub(super) fn named_by_mode(
    branch_ref: &str,
    settings: &PushSettings,
) -> NamedPush {
    return match by_mode(branch_ref, settings) {
        ByMode::Target(target) => NamedPush::Push {
            remote: settings.push_remote.clone(),
            targets: vec![target],
        },
        ByMode::Matching => NamedPush::Matching {
            remote: settings.push_remote.clone(),
        },
        ByMode::Refused(skipped) => skipped,
    };
}
