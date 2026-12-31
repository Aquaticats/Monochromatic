/**
 Defaults and fixed protocol values of the crate release helpers.

 Every value a caller may want to change has a command-line option that overrides it; the constants only name the
 defaults and the accepted shapes, so no number or text appears bare in the logic.
 */

//region Release step defaults

/**
 Memory cap, as a systemd `MemoryMax` value, of the unit that runs the publish dry run; packaging a large crate
 compiles it, which can exhaust a shared host without a cap.

 Measured on 2026-11-07, on the largest releasable crate (`monochromatic-git-policy-cli` 0.6.0) with a cold build
 directory: `cargo publish --dry-run --locked --allow-dirty` in a `systemd-run --user --scope` with `MemoryMax=40G`,
 `CPUQuota=2400%`, `TasksMax=4096` and `IOWeight=10` peaked at `memory.peak` 8738709504 bytes (8.1 GiB). The same run
 at `CPUQuota=800%` peaked at 5322653696 bytes, and the smallest crate (`monochromatic-jsonc-edit` 0.1.3) at 159973376
 bytes. 12G is about one and a half times the widest peak, and it is the value this default had before the
 measurement; raise it with `--memory-max` when a unit is killed for memory.
 */
export const defaultMemoryMax = '12G';

/**
 CPU cap, as a systemd `CPUQuota` value, of the unit that runs the publish dry run; `800%` is eight hardware threads.

 Measured on 2026-11-07 with the same cold dry run of `monochromatic-git-policy-cli` 0.6.0 as `defaultMemoryMax`: at
 `CPUQuota=800%` it took 88.5 s of wall time and 342.6 s of CPU time (3.9 threads on average), while the compile phase
 of the run at `CPUQuota=2400%` took 73 s. So eight threads cost about a fifth in wall time on the largest crate and
 leave most of the host to other work; raise it with `--cpu-quota` for a quicker release.
 */
export const defaultCpuQuota = '800%';

/**
 Task limit, as a systemd `TasksMax` value, of the unit that runs the publish dry run. A control group counts threads as
 well as processes, so the limit bounds both together.

 Measured on 2026-11-07 with the cold dry runs of `defaultMemoryMax`: `pids.peak` was 468 at `CPUQuota=2400%`, 99 at
 `CPUQuota=800%` and 33 for the smallest crate. The value, 2048, is a power of two over four times the widest peak,
 because a start that hits the limit fails with a bare `EAGAIN` that names no limit, while a runaway fork loop is still
 stopped far below the user manager's own limit. Raise it with `--tasks-max` when a unit reports that failure.
 */
export const defaultTasksMax = '2048';

/**
 Disk weight, as a systemd `IOWeight` value, of the unit that runs the publish dry run. The owner's rule (`CLAUDE.md`,
 rule RXI) is never above 10; a unit without the property gets systemd's default of 100. 10 is the value every other
 capped unit of the repository uses, and the compile writes a large build directory.
 */
export const unitIoWeight = 10;

/**
 Highest `IOWeight` a unit this package starts may carry: the owner's rule (`CLAUDE.md`, rule RXI) is never above 10.
 */
export const maximumUnitIoWeight = 10;

/**
 Suffix appended to the crate name to name the transient unit of the publish dry run when `--unit-name` is absent.
 */
export const defaultUnitSuffix = '-publish-dry';

/**
 Conventional commit type of a release commit.
 */
export const commitType = 'chore';

/**
 Longest release note, in characters, that a commit subject carries; longer notes belong in a commit body.
 */
export const maximumNoteLength = 200;

/**
 Exact-pin marker of a Cargo version requirement: `=1.2.3` accepts only that version.
 */
export const exactPinPrefix = '=';

/**
 Name of a Cargo manifest.
 */
export const manifestFileName = 'Cargo.toml';

/**
 Name of the lockfile that sits beside a Cargo manifest.
 */
export const lockFileName = 'Cargo.lock';

//endregion Release step defaults

//region Release hosts, registry and dispatch

/**
 Where a release runs. `local` is a developer machine: cargo works offline, the publish dry run is capped in a transient
 systemd unit, and a manifest that already holds the target is a safe re-run. `runner` is a fresh CI checkout: cargo
 may use the network, the dry run needs no cap, and a manifest that already holds the target means the bump is already
 on the branch, which is refused.
 */
export const releaseHosts = [
  'local',
  'runner',
] as const;

/**
 Host a release runs on when `--host` is absent.
 */
export const defaultReleaseHost = 'local';

/**
 File, beside this package's `package.json`, that holds the arguments of every crate that can be released: the one
 source the release command, the dispatch command, the wait command and the release workflow's choices all read.
 */
export const registryFileName = 'releasable-crates.json';

/**
 Workflow file that runs a release on a GitHub runner.
 */
export const releaseWorkflow = 'crate-release.yml';

/**
 Name GitHub reports for the release workflow, which its runs carry as their name and a wait compares with
 the run it was given.
 */
export const releaseWorkflowName = 'crate-release';

/**
 Name of the release and publish workflows' input that starts only the archive builds and crate tests of a dry run,
 without the two Git wrapper checks.
 */
export const buildAndTestOnlyInput = 'build-and-test-only';

/**
 Names of the release workflow's inputs, which the dispatch command fills and the workflow file declares.
 */
export const releaseWorkflowInputs = {
  crate: 'crate',
  from: 'from',
  to: 'to',
  note: 'note',
  dryRun: 'dry-run',
  buildAndTestOnly: buildAndTestOnlyInput,
  commit: 'commit',
} as const;

//endregion Release hosts, registry and dispatch

//region Release branches

/**
 What every branch a release makes starts with. A release puts its version bump on a branch of this namespace that starts
 at the commit being released, and publishes from that branch; the default branch gets the bump by a merge afterwards.
 */
export const releaseBranchNamespace = 'release/';

/**
 What follows the namespace in the name of a dry run's branch, which nothing ever publishes from for real.
 */
export const rehearsalBranchMarker = 'dry-run-';

/**
 What follows the namespace in the name of the throwaway branch a dry run merges its bump into, in place of the default
 branch.
 */
export const rehearsalTargetMarker = 'dry-run-target-';

/**
 What follows the namespace in the name of the reference the release job makes at the named commit and removes again, to
 learn before the publish whether GitHub would refuse it the release tag.
 */
export const tagCheckMarker = 'tag-check-';

/**
 What the full name of a branch reference starts with, as `GITHUB_REF` writes it.
 */
export const branchRefPrefix = 'refs/heads/';

/**
 Repository-relative path of the file that says which generation of the release steps a commit carries.

 A release runs the publish workflow, its actions and its programs as the released commit holds them, so a commit older
 than a gate of the release would be published without that gate. The generation is raised when such a gate is added,
 and a release refuses a commit whose file holds less than the file of the branch the release was dispatched on.
 */
export const releaseGenerationFile = 'package/crate-release/cli/release-machinery-generation.json';

/**
 Most times the merge of a release is made before the run gives up: the default branch moves every few minutes, and a
 merge made on a head it has left is made again. The push command's sends of one release commit had the same bound
 while it wrote to the default branch.
 */
export const releaseMergeAttempts = 6;

/**
 Words of GitHub's refusal to move a branch to a commit that does not descend from where the branch is.
 */
export const notFastForwardAnswer = 'Update is not a fast forward';

/**
 Words of GitHub's answer to the deletion of a reference that does not exist, which it gives with HTTP 422 where a read
 of the same reference answers HTTP 404.
 */
export const refMissingOnDeleteAnswer = 'Reference does not exist';

/**
 Status `gh run list` reports for a run that has ended; every other status is a run that may still act.
 */
export const runStatusCompleted = 'completed';

/**
 Runs of one release branch looked at for one that has not ended. A version branch gets one publish run, and one more for
 each attempt started by hand, so this many covers far more attempts than a version sees.
 */
export const unfinishedRunLimit = 20;

/**
 The job of `cargo-publish.yml` that has to have passed before anything is merged: it decides what the run does.
 */
export const requiredJobName = 'detect';

/**
 The last job of `cargo-publish.yml`, which merges the version bump. It ends red when a job of the run was cancelled and
 none failed, so its failure can follow from another job.
 */
export const mergeJobName = 'merge-release';

/**
 The jobs of `cargo-publish.yml` that publish a crate; a run in which none of them passed published nothing.
 */
export const publishJobNames: readonly string[] = [
  'publish-crate',
  'publish-crate-stage-2',
  'publish-crate-stage-3',
  'publish-crate-alpha',
];

/**
 The calling jobs of the two long checks beside a wrapper release, whose jobs are named `<calling job> / <job>`.
 Every other job of a run decides whether a release is out, so a job added later counts without being listed here.
 */
export const jobsNotDecidingRelease: readonly string[] = [
  'git-wrapper-release-check',
  'git-wrapper-zfs-worktree-tests',
];

//endregion Release branches

//region Origin containment before a dispatch

/**
 Name of the Git remote that holds the repository the release workflow builds from.
 */
export const originRemote = 'origin';

/**
 Exit statuses of `git merge-base --is-ancestor`: zero when the first commit is contained in the second, one when it is
 not; any other status means Git could not answer.
 */
export const ancestorStatuses = {
  contained: 0,
  notContained: 1,
} as const;

/**
 Prefix of the branch a symbolic `HEAD` reference names in the answer of `git ls-remote --symref`.
 */
export const symbolicHeadPrefix = 'ref: refs/heads/';

//endregion Origin containment before a dispatch

//region The release commit and what GitHub answers about commits

/**
 Words of GitHub's refusal of a commit whose expected head is no longer the head of the branch.
 */
export const staleHeadMessage = 'Expected branch to point to';

/**
 Name of the release job's output that carries the created commit's full object name to the publish job.
 */
export const releaseCommitOutput = 'release_commit';

/**
 Name of the release job's output that carries the release branch's name to the push and publish steps.
 */
export const releaseBranchOutput = 'release_branch';

/**
 Placeholder pair that `gh api` replaces with the owner and name of the repository of its working directory.
 */
export const workingDirectoryRepository = '{owner}/{repo}';

/**
 How a comparison of two commits stands, as the compare endpoint names it; only a head that is ahead of the base, or the
 base itself, holds the base.
 */
export const comparisonStatuses = {
  ahead: 'ahead',
  identical: 'identical',
} as const;

//endregion The release commit and what GitHub answers about commits

//region Jobs GitHub had no machine for

/**
 Message of the annotation GitHub puts on a job it cancelled because no hosted machine took it, copied from the
 annotations of job 158963612852 of run 51442259610, attempt 1 (`fixture/job-without-machine-annotations.json`). A job a
 person canceled carries another message, `The run was canceled by @<login>.` on the job seen.
 */
export const noMachineAnnotation = 'The job was not acquired by Runner of type hosted even after multiple attempts';

/**
 Start of the annotation the release job carries when a required archive is missing, copied from the annotations of
 job 161070762581 of run 52088047303, attempt 1
 (`fixture/cargo-publish-run-release-failed-on-missing-archive-annotations.json`); the step program writes it at
 `package/monorepo-task/core-exec/src/crate-github-release-step.ts:160`.
 */
export const releaseArchiveMissingAnnotationPrefix = 'The archive ';

/**
 Words between the missing archive's name and the folder it was expected in, in the annotation the release job carries
 when a required archive is missing.
 */
export const releaseArchiveMissingAnnotationMarker = ' is missing from ';

/**
 End of the annotation the release job carries when a required archive is missing, copied from the same recorded
 annotation as `releaseArchiveMissingAnnotationPrefix`.
 */
export const releaseArchiveMissingAnnotationSuffix = ', so the release is not made. Its build job failed or uploaded nothing; run the failed jobs again.';

//endregion Jobs GitHub had no machine for

//region Reads from GitHub that got no answer

/**
 Seconds before a GitHub read that got no answer (no HTTP status line) is asked again: the first pause of a schedule
 that doubles until the total bound is reached.

 Measured on 2026-12-02, GitHub's hosts stopped answering from this workstation for about nine minutes
 (`doc/troubleshooting/github-hosts-do-not-answer-for-nine-minutes-while-other-sites-do.md`), so the bound below covers
 that outage while keeping one look from waiting without end.
 */
export const githubReadRetryFirstPauseSeconds = 5;

/**
 Longest total pause, in seconds, of asking a GitHub read again when it got no answer; with the first pause above the
 pauses double and stop before this total.
 */
export const githubReadRetryBoundSeconds = 900;

/**
 Seconds before the listing of a release run that a lost dispatch may have started is read again when the listing
 holds no run yet: the first pause of a schedule that doubles within the bound below.
 */
export const dispatchedRunLookupFirstPauseSeconds = 2;

/**
 Longest total pause, in seconds, while looking for a run that a lost dispatch may have started.
 */
export const dispatchedRunLookupBoundSeconds = 60;

//endregion Reads from GitHub that got no answer

//region Publish check defaults

/**
 Workflow file whose run publishes a crate when its version changes on the default branch.
 */
export const defaultWorkflow = 'cargo-publish.yml';

/**
 Runs of the workflow looked for before the wait gives up.
 With the default interval, fifteen attempts wait fifteen minutes, which covers the runner queue and the checkout.
 */
export const defaultAttempts = 15;

/**
 Seconds between two looks for the run, and between two looks at a run that is still going. A minute, because the hour's
 GitHub requests are shared by everything under the account: on 2026-12-25 they were used up and every program that
 needs GitHub stood still.
 */
export const defaultPollIntervalSeconds = 60;

/**
 Looks used to follow one run to its own end before the wait gives up.

 With `defaultPollIntervalSeconds`, forty minutes of following per run. Measured on 2026-11-11: the release run
 `42935168319` of `monochromatic-git-policy-cli` 0.6.1-alpha.9 was created at 00:55:54Z and completed at 01:00:32Z (4
 minutes 38 seconds), and the `cargo-publish` run `42935721432` it started reached its GitHub release at 01:07:58Z,
 7 minutes 28 seconds after that run was created, across 57 jobs. Forty minutes is about five times the widest of those
 two and still bounded, so a run whose answer never says it ended ends the wait with a line naming what was still going.
 Raise it with `--follow-attempts` for a crate whose archive build is slower.
 */
export const defaultFollowAttempts = 40;

/**
 Most recent workflow runs listed on each look; a commit's run is among the latest when it was just pushed.
 */
export const defaultRunListLimit = 10;

/**
 Seconds before `curl` gives up on the crates.io answer.
 */
export const defaultCurlMaxTimeSeconds = 30;

/**
 `User-Agent` sent to crates.io, which rejects requests that do not name their caller.
 */
export const defaultUserAgent = 'crate-release-check';

/**
 Placeholder of a template that stands for the crate name.
 */
export const crateNamePlaceholder = '{crate}';

/**
 Placeholder of a template that stands for the version; every template must hold it, because without it every
 release would share one tag or one asset name.
 */
export const versionPlaceholder = '{version}';

/**
 Tag of a crate's GitHub release.
 */
export const defaultTagTemplate: string = `${crateNamePlaceholder}-v${versionPlaceholder}`;

/**
 Archive assets a crate's GitHub release is expected to hold: the x86_64 and aarch64 Linux tarballs.
 */
export const defaultAssetTemplates: readonly string[] = [
  `${crateNamePlaceholder}-${versionPlaceholder}-x86_64-unknown-linux-gnu.tar.gz`,
  `${crateNamePlaceholder}-${versionPlaceholder}-aarch64-unknown-linux-gnu.tar.gz`,
];

/**
 Asset a GitHub release that holds the crate's source package is expected to hold.
 */
export const sourcePackageAssetTemplate: string = `${crateNamePlaceholder}-${versionPlaceholder}.crate`;

/**
 Base of the crates.io API address of one crate.
 */
export const cratesIoApiBase = 'https://crates.io/api/v1/crates';

/**
 Root of the crates.io sparse index, which lists every published version of a crate and nothing else, so asking it is
 the cheapest way to learn whether a version can still be published.
 */
export const cratesIoIndexBase = 'https://index.crates.io';

/**
 What curl's message says when the index holds no file for a crate, which is how it answers about a crate that never went
 to crates.io.
 */
export const indexMissingAnswer = 'error: 404';

/**
 Fewest hexadecimal characters accepted as a commit hash, the length Git itself abbreviates to.
 */
export const minimumShaLength = 7;

/**
 Most hexadecimal characters of a commit hash.
 */
export const maximumShaLength = 40;

//endregion Publish check defaults

//region Yanking the older versions of a released crate

/**
 Name cargo knows crates.io by.
 */
export const cratesIoRegistryName = 'crates-io';

/**
 Looks at the crates.io index for the released version before the yank gives up. The index may be kept ten minutes by the
 cache in front of it (`cache-control: public,max-age=600`, read 2026-12-25), which this many looks cover at the default
 poll interval.
 */
export const indexLooks = 11;

/**
 What `cargo yank` prints when crates.io refuses a yank because the account made too many: the first for the answer of
 crates.io itself, the second for the empty one of the cache in front of it. Both are the texts of cargo's
 `crates/crates-io/lib.rs`, read 2026-12-25.
 */
export const yankLimitMarkers: readonly string[] = [
  '(status 429 ',
  'got 429',
];

/**
 Words of that answer that stand before the time from which crates.io takes a yank again
 (`src/util/errors/json.rs` of `rust-lang/crates.io`, read 2026-12-25).
 */
export const yankLimitTimeStart = 'Please try again after ';

/**
 Words of that answer that stand after the time.
 */
export const yankLimitTimeEnd = ' and see ';

/**
 Seconds after which crates.io gives an account back one yank once it used up its burst of a hundred
 (`LimitedAction::YankUnyank` in `src/rate_limiter.rs` of `rust-lang/crates.io`, read 2026-12-25).
 */
export const secondsPerYank = 60;

/**
 Seconds waited past the time crates.io names, whose clock is not this computer's.
 */
export const yankWaitMarginSeconds = 5;

/**
 Most seconds the yanks of one release wait for crates.io altogether. The largest number of versions one crate had left
 to yank was 40 (`monochromatic-git-policy-cli`, read on 2026-11-04), which takes 40 minutes at one a minute; the two
 hours the yanks of that day were given cover it with the burst used up by other work.
 */
export const yankWaitLimitSeconds = 7_200;

//endregion Yanking the older versions of a released crate

//region Release checks printed when a release is prepared

/**
 Seconds a release preparation may spend asking GitHub about the last finished runs of the crate's release checks.

 A preparation must never wait on GitHub: the report is information for whoever prepares the next release, not a gate.
 Measured on 2026-12-28 against this repository: the two checks together needed the workflow runs and jobs listings, the
 two artifacts of the last red release check, and the check job log of the last red ZFS run, and finished in a few
 seconds; 30 seconds leaves room for a slow answer while keeping a stuck GitHub call short.
 */
export const defaultLastChecksGithubSeconds = 30;

//endregion Release checks printed when a release is prepared

//region Publish workflow detection

/**
 Program of this package that computes, for every crate of the registry, the state the publish workflow's jobs gate
 on: the one `detect` job of `.github/workflows/cargo-publish.yml` runs it.
 */
export const detectProgramPath = 'package/crate-release/cli/bin/detect-publish-state.ts';

/**
 Names of the detect job's outputs that carry the jobs of a run, each a JSON list a job reads as its matrix. The publish
 jobs have one output per stage, the prefix and the stage counted from one.
 */
export const planOutputFields = {
  tests: 'crate_tests',
  publishStagePrefix: 'publish_stage_',
  alphaPublishes: 'publish_alpha',
  builds: 'build_binaries',
  releases: 'releases',
  alphaReleases: 'releases_alpha',
  testedAlphaReleases: 'releases_alpha_tested',
  speedChecks: 'speed_checks',
} as const;

/**
 Environment variable that says whether the run is a rehearsal, as the workflow's `dry-run` input gives it.
 */
export const dryRunVariable = 'DRY_RUN';

/**
 Environment variable that says whether a rehearsal builds and tests only, as the workflow's `build-and-test-only` input
 gives it.
 */
export const buildAndTestOnlyVariable = 'BUILD_AND_TEST_ONLY';

/**
 Environment variable that names the release commit the release workflow pushed, empty for every other event.
 */
export const releaseCommitVariable = 'RELEASE_COMMIT';

/**
 Environment variable GitHub sets to the repository as `owner/name`, which the release tag lookup asks about.
 */
export const repositoryVariable = 'GITHUB_REPOSITORY';

/**
 Text `gh api` prints for a resource that does not exist, which is how an absent release tag is told from a lookup that
 failed.
 */
export const notFoundAnswer = 'HTTP 404';

/**
 Words of GitHub's refusal to create a reference that exists, captured in
 `fixture/gh-answers-about-release-branches.json`.
 */
export const refAlreadyExistsAnswer = 'Reference already exists';

/**
 Words of GitHub's refusal to let a token do what its role does not include.
 */
export const refusedByRoleAnswer = 'Resource not accessible by integration';

/**
 Outputs of the detect job that report a crate whose state or release tag could not be computed, and which crates those
 are.
 */
export const detectionOutputFields = {
  failed: 'detection_failed',
  errors: 'detection_errors',
} as const;

/**
 Separator between the crate names in the `detection_errors` output.
 */
export const detectionErrorSeparator = ', ';

/**
 Name of the publish workflow's input that names the release commit the release job pushed, which the commit the
 publish run checks out must match on every path the release depends on.
 */
export const publishReleaseCommitInput = 'release-commit';

/**
 Name of the publish workflow's input that starts the two Git wrapper release checks beside a dry run.
 */
export const publishRunChecksInput = 'run-git-wrapper-release-checks';

/**
 Name of the branch a real release is dispatched on and from which a release's checks and bump run.
 */
export const defaultBranchName = 'main';

/**
 Workflow event a manual dispatch reports, the arm that publishes the crate it names whatever changed.
 */
export const dispatchEventName = 'workflow_dispatch';

/**
 Workflow event a push reports, the arm that publishes a crate whose version the push changed.
 */
export const pushEventName = 'push';

/**
 Git's existence check reads the object without printing its contents.
 */
export const gitCatFileExistsOption = '-e';

/**
 Crates whose whole publish chain stays idle when a push finds their version already on crates.io.

 `forbidden-strings` alone carried this check before 2026-12-06, and it keeps it:
 its chain builds eight archives and creates an immutable release, which is the most a duplicate version could waste.
 Every other crate must keep building and releasing a version the index already lists,
 because that is how a first version is finished: the runbook publishes 0.1.0 by hand and merges the manifests,
 and the push is what builds the archives and creates the release
 (`doc/runbook/publish-crate-first-time.md`, "Setup", step 8).
 */
export const cratesThatStayIdleForAnIndexedVersion: ReadonlySet<string> = new Set(['forbidden-strings']);

/**
 Message the detect program logs for a version the crates.io index already lists, which says why nothing publishes.
 */
export const alreadyOnCratesIoNotice = 'is already on crates.io; nothing to publish.';

/**
 Message the detect program logs for a pushed version whose release is complete, which says why nothing publishes.
 */
export const releasedAlreadyNotice = 'is released already, so this push publishes nothing of it.';

/**
 Message the detect program logs for a crate whose state it could not compute.
 */
export const detectionFailedAnnotation = 'detection failed';

//endregion Publish workflow detection

//region Programs

/**
 Program that type-checks the crate.
 */
export const cargoProgram = 'cargo';

/**
 Program that starts a capped transient unit and waits for it.
 */
export const systemdRunProgram = 'systemd-run';

/**
 Version control program that records the release commit.
 */
export const gitProgram = 'git';

/**
 GitHub command-line client.
 */
export const ghProgram = 'gh';

/**
 HTTP client that asks crates.io.
 */
export const curlProgram = 'curl';

//endregion Programs

//region Locations and exit statuses

/**
 File whose presence marks the root of this repository, searched for upward from the package directory.
 */
export const repositoryMarkerFile = 'pnpm-workspace.yaml';

/**
 Scratch location under the home directory, as path segments: scratch never lives in the system temporary directory,
 whose backing device is unknowable.
 */
export const scratchSegments = [
  'temp',
  'agent',
] as const;

/**
 Exit status of a run that stopped because its input was refused or a step failed to finish its checks.
 */
export const failureExitCode = 1;

/**
 Exit status of a run that refused its command line before doing anything.
 */
export const usageExitCode = 2;

/**
 Milliseconds in a second, for turning the poll interval into a sleep.
 */
export const millisecondsPerSecond = 1_000;

/**
 Seconds in a minute, for writing the wait bound.
 */
export const secondsPerMinute = 60;

//endregion Locations and exit statuses

//region Accepted characters

/**
 Longest version text, in characters, accepted; Cargo versions are far shorter, and the bound keeps URLs and tags small.
 */
export const maximumVersionLength = 64;

/**
 Longest text accepted as a whole number option, so the value converts to a number exactly.
 */
export const maximumWholeNumberDigits = 10;

/**
 Characters of a crate or binary name after its first character, which must be a letter.
 */
export const crateNameCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-';

/**
 Characters of a commit scope: letters, digits and the separators of a package path.
 */
export const commitScopeCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_.-/';

/**
 Characters of a systemd resource value such as `12G`, `500%` or `infinity`.
 */
export const systemdValueCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.%';

/**
 Characters of a systemd unit name part: letters, digits, underscores and hyphens.
 */
export const unitNameCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-';

/**
 Characters of a branch name this package accepts: letters, digits and the separators of a path.
 */
export const branchNameCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_.-/+';

/**
 Characters of a workflow file name.
 */
export const workflowNameCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-.';

/**
 Characters of a GitHub owner or repository name.
 */
export const repositoryPartCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-.';

/**
 Hexadecimal digits of a commit hash, lower case.
 */
export const hexadecimalCharacters = '0123456789abcdef';

/**
 Characters of a version after its numeric core: identifiers of letters, digits and hyphens.
 */
export const versionIdentifierCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-';

/**
 Characters a shell reads literally even outside quotes; a word of only these needs no quoting in a printed command.
 */
export const shellPlainCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_@%+=:,./-';

//endregion Accepted characters

/**
 Characters of a short name such as a publish cache or a speed check job.
 */
export const slugCharacters = 'abcdefghijklmnopqrstuvwxyz0123456789-';

/**
 Characters of a GitHub runner label such as `ubuntu-24.04-arm`.
 */
export const runnerLabelCharacters = 'abcdefghijklmnopqrstuvwxyz0123456789.-';

/**
 Characters of an Ubuntu package name such as `libwayland-dev`.
 */
export const systemPackageCharacters = 'abcdefghijklmnopqrstuvwxyz0123456789+.-';

/**
 The Rust targets a release archive of this repository may be built for. Apple targets are arm64 only (`AGENTS.md` rule
 `IMB`), so `x86_64-apple-darwin` is not one.
 */
export const releaseTargets: readonly string[] = [
  'x86_64-unknown-linux-gnu',
  'aarch64-unknown-linux-gnu',
  'x86_64-unknown-linux-musl',
  'aarch64-unknown-linux-musl',
  'aarch64-apple-darwin',
  'x86_64-pc-windows-msvc',
  'aarch64-pc-windows-msvc',
];

/**
 How a release's binary is checked, the first being the check of an entry that names none: the exact version line
 (`<bin> <version>`), a version line that goes on to name the shadowed tools, a JSON line naming the version, or the Git
 wrapper's own checks (`release_smoke` of `package/git-policy/cli.container-tests`).
 */
export const smokeKinds = [
  'version-line',
  'version-then-shadowed-tools',
  'version-json-line',
  'git-policy-release-smoke',
] as const;

/**
 How many publish jobs the workflow has one after another, so that a crate which builds on another is uploaded after it.
 */
export const publishStageCount = 3;

/**
 The part of a release target that says its archive is a `.zip`: the Windows targets.
 */
export const archiveExtensionOfTargetMarker = 'windows';

/**
 Extension of an archive for Linux and macOS.
 */
export const gzipArchiveExtension = '.tar.gz';

/**
 Extension of an archive for Windows.
 */
export const zipArchiveExtension = '.zip';

/**
 Extension of a crate's source package, the archive `cargo package` makes: a gzipped tar file with one folder in it,
 `<crate>-<version>`.
 */
export const sourcePackageExtension = '.crate';

/**
 What stands for the target of a source package in the matrix of the build job, whose jobs and artifacts are named by it.
 */
export const sourcePackageTarget = 'source';

/**
 Runner that packs a source package. The package is the same from every machine, so the default one makes it.
 */
export const sourcePackageRunner = 'ubuntu-latest';

/**
 What joins a crate name and a version into the name of its release tag, `<crate>-v<version>`.
 */
export const releaseTagSeparator = '-v';

/**
 Repository-relative path of the publish workflow, whose crate lists are written from the registry.
 */
export const publishWorkflowPath: string = `.github/workflows/${defaultWorkflow}`;

/**
 Repository-relative path of the release workflow, whose crate choices are written from the registry.
 */
export const releaseWorkflowPath: string = `.github/workflows/${releaseWorkflow}`;
