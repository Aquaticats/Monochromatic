//! What:
//!  The preparation script of a gate or checks call,
//!  which runs beside each other the steps that need nothing from each other.
//! Why:
//!  Such a call knows what follows the preparation,
//!  so the commit's fetch and the gate's own pieces run beside it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function gateCallPrepareScriptOf({ pins, fetchedCommit }): string {}
//! ```

/// Import where the dev tools image keeps its Git and its rustup homes,
/// and the image marker's log line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remote_prepare_dev_tools } from './remote_prepare_dev_tools';
/// ```
use crate::remote_prepare_dev_tools::{
    DEV_TOOLS_GIT_PREFIX,
    DEV_TOOLS_RUSTUP_HOME,
};
/// Import the account,
/// its homes and the releases the lines name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remote_prepare_downloaded_release_constants } from './remote_prepare_downloaded_release_constants';
/// ```
use crate::remote_prepare_downloaded_release_constants::{
    RENTED_ACCOUNT_HOME,
    RENTED_GIT_RELEASE,
    RENTED_MACHINE_ACCOUNT,
    RENTED_MACHINE_ROOT,
};
/// Import the install lines the two preparations share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remote_prepare_downloaded_release_lines } from './remote_prepare_downloaded_release_lines';
/// ```
use crate::remote_prepare_downloaded_release_lines::{
    git_lfs_lines_of,
    git_manual_pages_lines_of,
    openssh_lines_of,
    pants_lines_of,
    pnpm_lines_of,
    pwsh_lines_of,
};
/// Import the gate's own pieces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remote_prepare_gate_prepare_script } from './remote_prepare_gate_prepare_script';
/// ```
use crate::remote_prepare_gate_prepare_script::{
    GATE_PIECE_NAMES,
    gate_pieces_of,
};
/// Import the words that run a command as the account,
/// and the timeline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remote_prepare_gate_script_words } from './remote_prepare_gate_script_words';
/// ```
use crate::remote_prepare_gate_script_words::{
    ACCOUNT_WORDS,
    RENTED_GATE_TIMELINE,
};
/// Import where the machine's checkout stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RENTED_REPOSITORY_DIR } from './remote_prepare_machine_constants';
/// ```
use crate::remote_prepare_machine_constants::RENTED_REPOSITORY_DIR;
/// Import the lines of the round's own preparation,
/// which this one orders anew.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remote_prepare_prepare_script } from './remote_prepare_prepare_script';
/// ```
use crate::remote_prepare_prepare_script::{
    PACKAGE_EXPORT_LINES,
    btrfs_lines_of,
    end_lines_of,
    git_lines_of,
    head_lines_of,
    machine_root_lines_of,
    package_lines_of,
};
/// Import the pinned releases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RentedMachinePins } from './remote_prepare_release_types';
/// ```
use crate::remote_prepare_release_types::RentedMachinePins;
/// Import the Rust toolchain lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rust_toolchain_lines_of } from './remote_prepare_rust_toolchain_lines';
/// ```
use crate::remote_prepare_rust_toolchain_lines::rust_toolchain_lines_of;
/// Import the step functions of a rented machine script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remote_prepare_steps_beside_each_other } from './remote_prepare_steps_beside_each_other';
/// ```
use crate::remote_prepare_steps_beside_each_other::{
    step_beside_lines_of,
    step_function_lines_of,
    step_here_lines_of,
    step_wait_line_of,
};
/// Import the builder of the lines that check out a commit,
/// and its options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rented_commit_checkout } from './rented_commit_checkout';
/// ```
use crate::rented_commit_checkout::{
    CommitCheckoutOptions,
    commit_checkout_lines_of,
};
/// Import the bound of one Git command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GIT_DEADLINE_MILLISECONDS } from './rented_commit_git_query';
/// ```
use crate::rented_commit_git_query::GIT_DEADLINE_MILLISECONDS;
/// Import the commit a call fetches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RentedFetchedCommit } from './rented_commit_source';
/// ```
use crate::rented_commit_source::RentedFetchedCommit;

/// What:
///  `commit_fetch_beside_lines_of` returns the lines that fetch and check out the call's commit
///  as the machine's account,
///  with the Git the shell variable `rented_early_git_directory` names.
///  `&RentedFetchedCommit` borrows the commit and the address it is fetched from.
/// Why:
///  They are the lines the call's own fetch step runs later,
///  which then finds the commit already checked out and proves it the same way.
///  Each Git command is bounded,
///  so a fetch that hangs cannot hold the preparation for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commitFetchBesideLinesOf(fetched: RentedFetchedCommit): string[]
/// ```
fn commit_fetch_beside_lines_of(fetched: &RentedFetchedCommit) -> Vec<String> {
    // Whole seconds one Git command may take, from the deadline the call's own Git steps have.
    let seconds: u64 = GIT_DEADLINE_MILLISECONDS / 1_000;
    // What:     `.join(" ")` glues the account words; `format!` builds the text before each `git`.
    //           The quoted variable and the `/` make `git` the program in that folder.
    // Why:      The account owns the checkout,
    //           and the Git the preparation does not replace is the one that fetches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `${ACCOUNT_WORDS.join(' ')} timeout ${seconds} "$rented_early_git_directory"/`;
    // ```
    let prefix: String = format!(
        "{} timeout {seconds} \"$rented_early_git_directory\"/",
        ACCOUNT_WORDS.join(" ")
    );
    // The new checkout folder is made by root and handed to the account.
    let before_init: Vec<String> = vec![format!(
        "chown {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {RENTED_REPOSITORY_DIR}"
    )];
    // What:     `&fetched.commit` and the other `&` values lend the texts to the line builder.
    // Why:      One builder writes the checkout for this step and for the call's own fetch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = commitCheckoutLinesOf({ repositoryDir, remoteUrl, commit, gitPrefix, beforeInitLines });
    // ```
    let mut lines: Vec<String> = commit_checkout_lines_of(&CommitCheckoutOptions {
        repository_dir: RENTED_REPOSITORY_DIR,
        remote_url: fetched.remote_url.as_str(),
        commit: fetched.commit.as_str(),
        git_prefix: prefix.as_str(),
        before_init_lines: before_init.as_slice(),
    });
    lines.push(format!(
        "echo 'RENTED-MACHINE: fetched commit {} beside the preparation'",
        fetched.commit
    ));
    return lines;
}

/// What:
///  `beside_steps_lines_of` returns the lines that start every step of the preparation which needs
///  nothing but the packages,
///  each beside the others.
///  `&RentedMachinePins` borrows the releases.
/// Why:
///  A step waits for no step it does not need.
///  The fetch of the commit starts first,
///  being the longest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function besideStepsLinesOf({ pins, fetchedCommit }): string[]
/// ```
fn beside_steps_lines_of(
    pins: &RentedMachinePins,
    fetched_commit: Option<&RentedFetchedCommit>,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    // What:     `if let Some(fetched)` runs the block only when there is a commit, and names it.
    // Why:      A call that pushes a snapshot has nothing to fetch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fetchedCommit) { ... }
    // ```
    if let Some(fetched) = fetched_commit {
        // The image's Git when it has the pinned release, else the system's, which the packages installed.
        lines.push(format!(
            "if dev_tools_has git {RENTED_GIT_RELEASE}; then rented_early_git_directory={DEV_TOOLS_GIT_PREFIX}/bin; else rented_early_git_directory=/usr/bin; fi"
        ));
        lines.extend(step_beside_lines_of(
            "commit-fetch",
            commit_fetch_beside_lines_of(fetched),
        ));
    }
    lines.extend(step_beside_lines_of(
        "git-manual-pages",
        git_manual_pages_lines_of(),
    ));
    lines.extend(step_beside_lines_of("pants", pants_lines_of(&pins.pants)));
    lines.extend(step_beside_lines_of("pwsh", pwsh_lines_of(&pins.pwsh)));
    lines.extend(step_beside_lines_of("openssh", openssh_lines_of()));
    // Later lines of this shell read the toolchain's folder, which a step beside cannot set for them.
    lines.push(format!(
        "if dev_tools_has rust {}; then export RUSTUP_HOME={DEV_TOOLS_RUSTUP_HOME}; else export RUSTUP_HOME={RENTED_ACCOUNT_HOME}/.rustup; fi",
        pins.rust
    ));
    lines.extend(step_beside_lines_of(
        "rust-toolchain",
        rust_toolchain_lines_of(pins, true),
    ));
    // What:     `for (name, body) in ..` unpacks each pair, as TS's `for (const [name, body] of ..)`.
    // Why:      The gate's own pieces need nothing from the steps started before them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, body] of gatePiecesOf(pins)) lines.push(...stepBesideLinesOf(name, body));
    // ```
    for (name, body) in gate_pieces_of(pins) {
        lines.extend(step_beside_lines_of(name, body));
    }
    return lines;
}

/// What:
///  `beside_steps_wait_lines_of` returns the waits for the steps `beside_steps_lines_of` starts,
///  in the order their results are recorded.
/// Why:
///  What follows the preparation needs every one of them.
///  A failed fetch does not end the preparation:
///  the call's own fetch step asks again and answers as it always has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function besideStepsWaitLinesOf(fetchedCommit): string[]
/// ```
fn beside_steps_wait_lines_of(fetched_commit: Option<&RentedFetchedCommit>) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    // `is_some` asks whether there is a commit, and so a fetch to collect.
    if fetched_commit.is_some() {
        lines.push(String::from("step_collect commit-fetch"));
    }
    for name in [
        "git-manual-pages",
        "pants",
        "pwsh",
        "openssh",
        "rust-toolchain",
    ] {
        lines.push(step_wait_line_of(name));
    }
    for name in GATE_PIECE_NAMES {
        lines.push(step_wait_line_of(name));
    }
    return lines;
}

/// What:
///  `gate_call_prepare_script_of` returns the preparation script of a gate or checks call.
///  `Option<&RentedFetchedCommit>` is either `None` (the call pushes a snapshot) or a borrowed commit.
/// Why:
///  Such a call knows what follows the preparation,
///  so the commit's fetch and the gate's own pieces run beside it,
///  each step is timed and named,
///  and each is waited for before the first line that needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateCallPrepareScriptOf({ pins, fetchedCommit }): string
/// ```
pub fn gate_call_prepare_script_of(
    pins: &RentedMachinePins,
    fetched_commit: Option<&RentedFetchedCommit>,
) -> String {
    let mut lines: Vec<String> = head_lines_of();
    // The timeline is this call's own, so the preparation empties it and every later script appends.
    lines.push(format!("mkdir --parents {RENTED_MACHINE_ROOT}"));
    lines.push(format!(": > {RENTED_GATE_TIMELINE}"));
    lines.extend(step_function_lines_of("the-preparation"));
    // What:     `.iter().position(..)` answers the index of the first line that passes the test.
    //           `.split_off(at)` cuts the list there and returns the second part.
    // Why:      The homes are exported at once; the packages are the first timed step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exports = all.splice(0, at);
    // ```
    let mut exports: Vec<String> = package_lines_of();
    let packages: Vec<String> = exports.split_off(PACKAGE_EXPORT_LINES);
    lines.extend(exports);
    lines.extend(step_here_lines_of("packages", packages));
    lines.extend(machine_root_lines_of());
    // The steps that need only the packages start here, beside each other and beside the lines below.
    lines.extend(beside_steps_lines_of(pins, fetched_commit));
    lines.extend(step_here_lines_of("btrfs-filesystem", btrfs_lines_of()));
    // What:     `if .. { .. } else { .. }` is an expression, like TS's `cond ? a : b`.
    // Why:      A fetch that runs with the system's Git ends before that Git is replaced.
    //           The image's Git, which the other case fetches with, is not replaced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collect = fetchedCommit ? 'if ...; then step_collect commit-fetch; fi\n' : '';
    // ```
    let collect_before_the_relink: &str = if fetched_commit.is_some() {
        "  if test \"$rented_early_git_directory\" = /usr/bin; then step_collect commit-fetch; fi\n"
    } else {
        ""
    };
    lines.extend(step_here_lines_of(
        "git",
        git_lines_of(collect_before_the_relink),
    ));
    lines.extend(step_here_lines_of("git-lfs", git_lfs_lines_of()));
    lines.extend(step_here_lines_of("pnpm", pnpm_lines_of(&pins.pnpm)));
    // Every step started beside is waited for here, before the account's files are handed over.
    lines.extend(beside_steps_wait_lines_of(fetched_commit));
    lines.extend(end_lines_of());
    return lines.join("\n");
}
