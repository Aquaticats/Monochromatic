import {
  defaultAssetTemplates,
  defaultAttempts,
  defaultCurlMaxTimeSeconds,
  defaultCpuQuota,
  defaultFollowAttempts,
  defaultMemoryMax,
  defaultTasksMax,
  defaultPollIntervalSeconds,
  defaultReleaseHost,
  defaultRunListLimit,
  defaultTagTemplate,
  defaultUserAgent,
  defaultWorkflow,
  registryFileName,
  rehearsalBranchMarker,
  releaseBranchNamespace,
  releaseBranchOutput,
  releaseCommitOutput,
  releaseHosts,
  releaseWorkflow,
} from './constants.ts';

/**
 Usage text of the release command, written from the defaults so the text and the behavior cannot drift.
 */
export const releaseUsage: string = `Usage: crate-release --crate <name> [options] <from> <to> <note>
       crate-release --crate-name <name> --crate-dir <dir> --scope <scope> [options] <from> <to> <note>

Moves a Rust crate from version <from> to <to>, checks it, dry-runs the publish and commits the bump.
Nothing is pushed or published. Quote a <note> that has spaces; put a lone -- before a <note> that starts with a hyphen.
Releases normally run on a GitHub runner, started by crate-release-dispatch; see the README.

Either name a crate that ${registryFileName} lists:
  --crate <name>        crate name on crates.io; its directory, scope, pins, check binaries and lock directories are
                        read from ${registryFileName}, so none of the options below may be given with it

or spell the crate out:
  --crate-name <name>   crate name, as in its manifest and on crates.io
  --crate-dir <dir>     repository-relative directory of the crate (holds Cargo.toml and Cargo.lock)
  --scope <scope>       commit scope, for example git-policy/cli
  --pin-file <path>     repository-relative Cargo.toml that pins the crate exactly (=<version>); repeatable.
                        Each is moved with the crate and committed with the Cargo.lock beside it
  --check-bin <name>    build only this binary in the cargo check (default: the whole crate)
  --lock-dir <dir>      repository-relative directory whose Cargo.lock gets "cargo update --workspace" after the
                        edit; repeatable, run in order

Options:
  --host <host>         where the release runs: ${releaseHosts.join(' or ')} (default ${defaultReleaseHost}).
                        local keeps cargo offline, caps the dry run in a systemd unit and accepts a manifest that
                        already holds <to>; runner lets cargo use the network, runs the dry run directly and refuses
                        a crate that already holds <to>
  --memory-max <value>  systemd MemoryMax of the dry run on a local host (default ${defaultMemoryMax})
  --cpu-quota <value>   systemd CPUQuota of the dry run on a local host (default ${defaultCpuQuota})
  --tasks-max <value>   systemd TasksMax of the dry run on a local host, threads included (default ${defaultTasksMax})
  --unit-name <name>    systemd unit name of the dry run on a local host (default <crate-name>-publish-dry)
  --root <dir>          repository root (default: the checkout that holds this package)
  --help                print this text
`;

/**
 Usage text of the dispatch command, written from the defaults so the text and the behavior cannot drift.
 */
export const dispatchUsage: string = `Usage: crate-release-dispatch --crate <name> [options] <from> <to> <note>

Releases one commit of a crate: the one --commit names, or else the head of origin's default branch at this moment. The
commit has to be on that branch; what the branch gains afterwards changes nothing. Makes the branch
${releaseBranchNamespace}<crate>-<to> at the commit with your own GitHub token, starts the ${releaseWorkflow} workflow and
prints the URL of its run. Nothing is compiled here: the workflow bumps the version on that branch, checks it, dry-runs
the publish, commits the bump there and starts the publish workflow, which publishes from the branch and merges the bump
into the default branch afterwards. Follow it with crate-release-await. Quote a <note> that has spaces; put a lone --
before a <note> that starts with a hyphen.

Refused before anything is started: a commit the default branch does not hold or that is older than its release steps, a
version that is released already, a crate that goes to crates.io on top of a dependency that does not, and, for a crate
with a release gate of its own, a checkout that does not hold exactly the released commit. Without --commit it is also
refused while the local default branch holds commits that origin lacks.

Required:
  --crate <name>        crate name on crates.io, as ${registryFileName} lists it

Options:
  --commit <sha>        commit to release, by 7 to 40 hexadecimal digits (default: the head of the default branch)
  --dry-run             only with --ref, to try changed release steps: a release needs no dry run before it. Runs
                        everything except the publish and the change to the default branch: the bump goes to the
                        branch ${releaseBranchNamespace}${rehearsalBranchMarker}<crate>-<to>, the publish run is a rehearsal that
                        also merges into a throwaway branch, and the branches it used are deleted when it passes
  --build-and-test-only with --dry-run: start only the archive builds and crate tests, without the two Git wrapper checks
  --ref <branch>        with --dry-run, which needs it: start the release workflow of this branch, and release a commit of it
  --repo <owner/name>   repository for gh (default: read from the working directory)
  --root <dir>          repository root, where gh runs (default: the checkout that holds this package)
  --help                print this text
`;

/**
 Usage text of the command that prepares a release on a runner.
 */
export const prepareUsage: string = `Usage: crate-release-prepare --crate <name> --to <version> --commit <sha> --branch <name> --branch-head <sha> --repo <owner/name> --output <file>

Asks whether <sha> can be released as <version>: the branch the release is dispatched on holds it, it carries the release
steps of that branch's generation, and the version is not released already. Then makes the branch
${releaseBranchNamespace}<crate>-<version> at the commit, or for a dry run (DRY_RUN=true) the branch
${releaseBranchNamespace}${rehearsalBranchMarker}<crate>-<version> and a throwaway branch to merge into, and appends the release
branch's name as ${releaseBranchOutput} to <file>. The release workflow runs it before it checks out the commit.
The environment must hold GH_TOKEN, a token that may write the repository's contents.

Required:
  --crate <name>        crate name, as ${registryFileName} lists it
  --to <version>        version being released
  --commit <sha>        commit to release, a full object name
  --branch <name>       branch the release is dispatched on
  --branch-head <sha>   commit that branch pointed to at the dispatch
  --repo <owner/name>   repository
  --output <file>       workflow step output file

Options:
  --root <dir>          repository root (default: the checkout that holds this package)
  --help                print this text
`;

/**
 Usage text of the push command, written from the defaults so the text and the behavior cannot drift.
 */
export const pushUsage: string = `Usage: crate-release-push --repo <owner/name> --branch <branch> --scratch-dir <dir> [options]

Puts the head commit of this checkout on a release branch on GitHub through the GraphQL API, so that GitHub signs it: the
default branch requires signed commits, which it gets this one from by a merge, and a runner has no signing key. The
commit is built on the head's parent, which must be the commit that was checked out and the one <branch> points to, from
the head's subject and the whole contents of the files it changes. GitHub refuses it when something else wrote to the
branch meanwhile, and then nothing is sent again. The default branch is not read: a release publishes the commit it was
given, whatever the default branch holds.
The environment must hold GH_TOKEN, a token that may write the repository's contents.

Required:
  --repo <owner/name>   repository to push to
  --branch <branch>     release branch to put the commit on; it starts with ${releaseBranchNamespace}
  --scratch-dir <dir>   absolute directory for the request file, outside the checkout

Options:
  --commit-output <file> append the created commit's object name as ${releaseCommitOutput} to this workflow output
                        file, so the release workflow can hand the commit to the publish job
  --root <dir>          checkout that holds the commit (default: the checkout that holds this package)
  --help                print this text
`;

/**
 Usage text of the await command, written from the defaults so the text and the behavior cannot drift.
 */
export const awaitUsage: string = `Usage: crate-release-await --crate <name> [options] <run> <version>

Waits for the ${releaseWorkflow} run <run> (its URL or numeric id, as crate-release-dispatch printed it) to end, then for
the ${defaultWorkflow} run that it started, then checks crates.io for <version> and the GitHub release for the expected
assets. The ${defaultWorkflow} run is the one that publishes the crate and builds the archives the release holds. Every
verdict comes from what a run says about itself, never from the exit status of a watcher. Exits 0 only when the release
run ended with success, every job of the publish run that decides its release passed, crates.io has the version and the
release holds every expected asset. It ends as soon as those deciding jobs passed and the release has its files, without
waiting for the long checks beside the release; one line names checks still running with their link and the command that
waits for them, and any long check already red is named without failing the release. A deciding job that failed ends it
red at once, also while checks run. With --wait-for-checks it waits for those checks too. A rehearsal publishes
nothing: its wait finds the publish run on release/${rehearsalBranchMarker}<crate>-<version>, checks neither crates.io nor the
release assets, names both Git wrapper checks as green, red, still going or not run, and waits for them by default. With
--no-wait-for-checks it stops at the deciding jobs, as a real release wait does by default. Then it yanks every older
version of the crate on crates.io with cargo, which needs a cargo login whose
token has the yank scope; a version that does not go to crates.io yanks nothing, and neither does a crate whose entry of
${registryFileName} says "keepsOlderVersions". A crate whose entry names no GitHub release has no release assets to check, so its result rests on the
publish run and, when the version goes to crates.io, the crates.io line. A run that failed only because GitHub had no
machine for some of its jobs has those jobs started again (gh run rerun --failed) and is followed on.

Required:
  --crate <name>             crate name on crates.io, as ${registryFileName} lists it

Options:
  --workflow <file>          publish workflow file (default ${defaultWorkflow})
  --repo <owner/name>        repository for gh (default: read from the working directory)
  --attempts <count>         looks for the publish run (default ${String(defaultAttempts)})
  --poll-interval <seconds>  seconds between looks (default ${String(defaultPollIntervalSeconds)})
  --follow-attempts <count>  looks at one run before giving up on its end (default ${String(defaultFollowAttempts)})
  --tag-template <text>      release tag; {crate} and {version} are filled in (default ${defaultTagTemplate})
  --asset-template <text>    expected release asset; repeatable (default ${defaultAssetTemplates.join(' and ')})
  --user-agent <text>        User-Agent for crates.io (default ${defaultUserAgent})
  --max-time <seconds>       seconds before the crates.io request gives up (default ${String(defaultCurlMaxTimeSeconds)})
  --wait-for-checks          wait for the long checks beside the release to end too
  --no-wait-for-checks       leave a rehearsal wait at the deciding jobs, without waiting for its long checks
  --dry-run                  treat the run as a rehearsal, whose publish run is on the dry-run branch
  --build-and-test-only      with --dry-run: expect no Git wrapper checks, as the rehearsal started only builds and tests
  --root <dir>               repository root, where gh runs (default: the checkout that holds this package)
  --help                     print this text
`;

/**
 Usage text of the wait command, written from the defaults so the text and the behavior cannot drift.
 */
export const waitUsage: string = `Usage: crate-release-wait --crate-name <name> [options] <sha> <version>

Waits for the ${defaultWorkflow} run of commit <sha> to end, reading what the run says about itself, then checks
crates.io for <version> and the GitHub release for the expected assets. Exits 0 only when all three are in place; a
crate whose entry of the registry names no GitHub release has no release assets to check. Then it yanks every
older version of a crate ${registryFileName} lists on crates.io, as crate-release-await does.

Required:
  --crate-name <name>        crate name, as on crates.io

Options:
  --workflow <file>          workflow file (default ${defaultWorkflow})
  --repo <owner/name>        repository for gh (default: read from the working directory)
  --attempts <count>         looks for the run (default ${String(defaultAttempts)})
  --poll-interval <seconds>  seconds between looks (default ${String(defaultPollIntervalSeconds)})
  --follow-attempts <count>  looks at one run before giving up on its end (default ${String(defaultFollowAttempts)})
  --run-limit <count>        recent runs listed per look (default ${String(defaultRunListLimit)})
  --tag-template <text>      release tag; {crate} and {version} are filled in (default ${defaultTagTemplate})
  --asset-template <text>    expected release asset; repeatable (default ${defaultAssetTemplates.join(' and ')})
  --user-agent <text>        User-Agent for crates.io (default ${defaultUserAgent})
  --max-time <seconds>       seconds before the crates.io request gives up (default ${String(defaultCurlMaxTimeSeconds)})
  --wait-for-checks          wait for the long checks beside the release to end too
  --root <dir>               repository root, where gh runs (default: the checkout that holds this package)
  --help                     print this text
`;
