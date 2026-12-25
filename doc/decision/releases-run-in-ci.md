# Rust crate releases run in CI

## Status

Accepted,
2026-11-01,
owner-chosen.
This decision is in force.
It is implemented by `.github/workflows/crate-release.yml`,
`.github/workflows/cargo-publish.yml` and `package/crate-release/cli`.
Its first two runs,
read with `gh run view` on 2026-11-01:
the dry run `41287463221` of forbidden-strings 0.6.1 succeeded,
and the real run `41303293802` failed at its push step,
about five minutes after it was created,
because `main` had moved ("Why a release publishes a named commit").

Changed on 2026-12-24:
a release publishes a named commit from a release branch,
and merges the version bump into `main` afterwards.
**Written by Claude**;
the owner has neither accepted nor rejected the sections written for that change.

## Context

Releasing a Rust crate (`forbidden-strings`,
`monochromatic-git-policy-cli`) ran on the owner's machine:
the `release` mise task of the crate edited the manifests and the exact pins of the crate,
ran `cargo check` and `cargo publish --dry-run` in a capped systemd unit,
and committed;
a person then pushed,
and the push started `.github/workflows/cargo-publish.yml`,
which compares `Cargo.toml` before and after and publishes.
The checks compile the crate,
and the scanner's `build.rs` makes that compile heavy.

## Owner's words

The repository owner,
on 2026-11-01:

> Why are we even running the release on our own maachine at all?

The owner then chose the option "Release from CI".
The option text the owner saw was:

> Add a `workflow_dispatch` release workflow (crate,
> from,
> to,
> note) that runs the existing release script on a GitHub
> runner,
> commits and pushes the bump to main;
> `cargo-publish.yml` then publishes as today.
> Locally I only dispatch it
> and watch.

The owner also wrote:

> I approve all the releases this sesion.

and

> main is not sacred,
> so as the private registry.

## Decision

A release of a crate that `package/crate-release/cli/releasable-crates.json` lists runs on a GitHub runner.
Locally a person,
or a program that tested a commit,
only dispatches it and watches it.
Nothing is compiled on the developer machine.

- The crate's `release` Pants target runs `package/crate-release/cli/bin/dispatch-release.ts`,
  which settles the commit to release,
  refuses what the workflow would refuse,
  makes the branch `release/<crate>-<version>` at the commit,
  starts `crate-release.yml` with `gh workflow run` and prints the run URL.
  `release.wait` runs `await-release.ts`,
  which follows the release run,
  then the `cargo-publish.yml` run it started,
  then checks crates.io and the GitHub release.
- The workflow's `release` job runs `prepare-release.ts` from the dispatched ref,
  checks out the named commit,
  runs `release.ts --crate <name> --host runner` with the arguments of the registry,
  then `push-release.ts`,
  which puts the bump on the release branch.
  Its `publish` job dispatches `cargo-publish.yml` on that branch.
- The `merge-release` job of the publish run merges the bump into `main`
  once the version is out,
  and deletes the release branch.
- The arguments of each crate live in the registry file only.
  Reading them out of each package's former task file was rejected because the local task no longer carries them,
  and a data file in each package was rejected because finding a crate would need a scan
  and the workflow's `choice` list needs one enumeration anyway.
  A unit test (`release-workflow.unit.test.ts`) compares the workflow's `crate` choices with the registry
  and the registry with the repository.
- The workflow is mise-free (`doc/decision/mise-free-ci.md`):
  `.github/actions/pants-setup` installs Node and pnpm,
  `rustup` installs the toolchain,
  and the lockfile refresh that used a task is `cargo update --workspace` in a directory.
- Only `workflow_dispatch` starts it.
  Releases of one crate share the concurrency group `crate-release-{crate}`,
  and dry runs of one crate `crate-release-rehearsal-{crate}`,
  because two of one crate would move the same branch.
  Releases of different crates move nothing in common and run at once;
  until 2026-12-24 every real release shared one group,
  because each advanced `main`.
  The release workflow and the separate `cargo-publish` workflow use disjoint group names.
  Each group sets `queue: max` and `cancel-in-progress: false` to preserve pending and running work.
  The [cancellation record](../troubleshooting/simultaneous-cargo-publish-rehearsals-cancelled-before-any-job-starts.md)
  describes the lost dispatch that the default queue allowed.
  Codex checked the independent groups on 2026-12-13T13:31:54+00:00.
  The release jobs in mpm run `49115833528` and pnpm run `49115833568` started in the same second.
  Both succeeded,
  at 13:32:56 and 13:32:54 UTC respectively.
  Each skipped publication.
  This checks overlap between different crates.
  It does not exercise cancellation within a single group.
  Owner review remains open.
  The token has no permission by default;
  the `release` job holds `contents: write` and `actions: read`,
  and the `publish` job holds `actions: write`.
  A real release dispatched on a ref other than `main` fails at its first step.
- `from` must equal the crate's current version at the named commit.
  The release command refuses any other value with the manifest and both versions named,
  and with `--host runner` it also refuses a crate that already holds `to`.
- `dry-run` does everything except publish,
  tag and change `main`:
  it bumps on a trial branch,
  and starts a publish run that rehearses the publish and the merge
  and deletes its branches.

## Why a release publishes a named commit

Until 2026-12-24 a release followed `main`:
`crate-release.yml` built what `main` held when it started,
put the bump on `main`,
and started `cargo-publish.yml` on `main`.
`main` moves every few minutes and a release takes long,
so three comparisons of watched paths
(before the dispatch,
at the push of the bump and at the publish)
made up for the movement,
and each refused when a path of the crate had changed.
The real run `41303293802` lost that race at its push.
A release was also refused for source nobody had a quarrel with,
and a session promised to hold back commits in twelve crates while a release gate ran,
which the owner answered with
"that smells like a poor workaround of a deeper problem."
(`doc/decision/no-commit-hold-between-a-release-dispatch-and-its-publication.md`).

The repair takes the movement away instead of comparing across it:
the release branch starts at the named commit and nothing else writes to it,
so the run that publishes holds the commit plus the bump whatever `main` does meanwhile,
and the three comparisons are gone.
The guard against publishing source nobody tested is now
that the publish run is the named commit plus the bump and nothing else
(`package/crate-release/cli/src/release-run-guard.ts`).

Choices made for it,
with what each gives up:

- The publish runs the workflow,
  actions and programs of the released commit,
  because a run on a branch takes that branch's files.
  A commit from before a gate of the release would be published without it,
  so `release-machinery-generation.json` carries a generation that is raised with such a gate,
  and an earlier one is refused.
  It is raised too when the release job calls a program of the released commit differently,
  because the job's steps come from the dispatched branch and the programs from the commit.
  A release cannot go back further than the last raise.
- The dispatch command makes the release branch,
  with the person's token.
  The token of a job is refused a branch at much older commits
  ([record](../troubleshooting/github-refuses-a-job-token-a-branch-at-an-older-commit-with-other-workflow-files.md)).
  A release of such a commit cannot be started from the workflow's page on GitHub.
- The bump reaches `main` by a merge and not by a second commit of the same edit,
  so the commit the tag and the attestations name is in the history of `main`.
- The merge is computed in the checkout and made through the git data API,
  not by GitHub's merge call,
  which refused the job's token a branch that starts at a much older commit
  ([record](../troubleshooting/github-refuses-a-job-token-a-branch-at-an-older-commit-with-other-workflow-files.md)).
  The job makes the merge again when `main` moved before the update.
- The release job tries a reference at the named commit before anything is published,
  for a crate whose release creates a tag,
  because the job that creates the tag holds the same token.
  A commit much older in its workflow files is refused there,
  although GitHub might have accepted the tag itself.
- The merge comes after the publish.
  Merged before,
  the push that carries it would publish `main`'s tree under the released version.
  A push that carries a release branch merged by hand before its publish ended fails that crate,
  and publishes nothing of it.
- A merge can conflict in version lines and lock files,
  and a dependent that `main` gained meanwhile can pin the version the release left without conflicting.
  The job refuses both,
  naming the files and the commands,
  and a person merges.
  Until then the version is out and `main` does not know it,
  which the next release and the push publish allow for
  (`package/crate-release/cli/README.md`,
  "The merge into the default branch").
  The second case is what the removed path comparisons also caught.
- A version that goes neither to crates.io nor to a GitHub release,
  such as an alpha of a library,
  has no publish job.
  Its release is the bump on `main`,
  so the merge does not ask for one.
- A release branch can be made anew while an older publish run of it is run again,
  which would put two sources under one version.
  So each upload and each GitHub release of a run from a release branch first asks whether the branch still points at
  the run's commit,
  and a run that finds its version on crates.io passes over it only when the published `.crate` records its own commit
  (`package/monorepo-task/core-exec/src/crate-release-source-checks.ts`).
  A publication cannot be taken back,
  which is why this is checked at the moment of publishing and not only when the run is planned.

## Why the push is an API commit

Branch protection on `main` requires signed commits.
Measured on 2026-11-01 with read-only `gh api repos/Aquaticats/Monochromatic/branches/main/protection`:
`required_signatures.enabled` is true,
`enforce_admins.enabled` is false,
and the response lists no pull request review requirement;
the latest commit of `main` reports `verification.verified: true`.
A runner has no signing key,
and no repository secret holds one,
so an unsigned commit pushed with `git push` would be refused.
The GraphQL mutation `createCommitOnBranch` is documented,
by the schema's own description,
as follows:

> Commits made using this mutation are automatically signed by GitHub if supported and will be marked as verified in the
> user interface.

(read with a `__type(name: "Mutation")` introspection query through `gh api graphql` on 2026-11-01).
`push-release.ts` therefore rebuilds the local release commit as that mutation:
on the parent that was checked out,
the named commit,
with the same subject and the whole contents of the files it changes,
on the release branch,
with `expectedHeadOid` set to that parent,
so GitHub refuses it when anything else wrote to the branch.
The commit is authored by the credential that sends it,
which is `github-actions[bot]`.
`main` receives it in a merge commit that the publish run makes through the git data API,
which GitHub signs too.

## A release that runs while this lands

A release started before the change landed runs the old `crate-release.yml`,
which puts the bump on `main` and starts `cargo-publish.yml` on `main`,
which is by then the new one.
The new `detect` job refuses that publish run when `main` moved past the bump,
because the run is not built from the named commit,
and the release is left without its publish.
It is saved without releasing again:

1.  find the bump the release run logged as `PUSHED <commit>`;
2.  make the branch at it:
    `git push origin <bump>:refs/heads/release/<crate>-<version>`;
3.  start the publish on that branch:
    `gh workflow run cargo-publish.yml --ref release/<crate>-<version> -f crate=<crate> -f release-commit=<bump> -f dry-run=false`.

Both guards accept it,
read in `release-run-guard.ts`:
the bump is one commit on `main` that changes only what a bump writes,
on a branch named for its crate and version.
The merge job then finds that `main` holds the bump and deletes the branch.
The change is landed only while no `crate-release` or `cargo-publish` run is queued or running,
so this is for a run that slips in between.

## Why the publish is dispatched

Events caused by the repository's `GITHUB_TOKEN` start no workflow,
except `workflow_dispatch` and `repository_dispatch`
([GitHub documentation][token-trigger-rule],
text fragment confirmed in a browser on 2026-11-01).
The commit from the push step therefore starts nothing,
and the `publish` job starts the publish with
`gh workflow run cargo-publish.yml --ref release/<crate>-<version>`
and `actions: write`,
passing the bump as `release-commit`.
`cargo-publish.yml` reads the crate's version from the commit it runs on,
and it sets `dry-run` as the release run's,
because its default is true.

crates.io does not look at the branch:
its trusted publishing compares the repository,
its owner's ID,
the workflow's file name and the environment
(`src/controllers/trustpub/tokens/exchange/mod.rs` of `rust-lang/crates.io`,
read 2026-12-24).

A `workflow_call` of `cargo-publish.yml` was rejected.
A called workflow checks out the caller's commit,
which is the commit before the bump,
so every checkout step of a three-thousand-line workflow would need a ref,
and crates.io Trusted Publishing is configured for the workflow filename `cargo-publish.yml`
(`doc/runbook/publish-crate-first-time.md`).
A personal access token that makes the push start the workflow was rejected,
because the repository rule is to use `GITHUB_TOKEN` and the existing secrets only.

## Consequences

- The push of the bump and the merge of it start no workflow,
  so the checks that run on `push` to `main`
  (the scanner scan,
  for one) skip them.
  They run on the next push.
- A publish that fails leaves `main` as it was.
  The release branch stays for its run to be repeated,
  and the recovery is in the package README.
- An attestation of a released archive names `refs/heads/release/<crate>-<version>` as its reference.
  `gh attestation verify --repo` does not compare it
  (`pkg/cmd/attestation/verify/policy.go` of `cli/cli` 2.108.0,
  read 2026-12-24).
- A release publish saves no build cache,
  because the publish action saves one only on `main`
  (`doc/decision/ci-caching.md`).
- The local `--host local` mode of the release command still exists,
  compiles the crate on the machine that runs it,
  and is used by no task.

## Limits

- Proven on GitHub by dry runs on 2026-12-24 and 25,
  from a branch and not from `main`:
  the release branch,
  the signed bump on it,
  the publish run that refuses anything else,
  its tests and dry publish,
  the merge commit made through the git data API with the job's token,
  signed,
  into a throwaway branch
  (runs `51746406591` and `51746636709`),
  and the reference the release job tries before a release that creates a tag
  (run `51746409845`,
  whose branch `release/tag-check-monochromatic-search-shadow-0.2.3-alpha.19`
  the repository's activity log shows `github-actions[bot]` creating and deleting).
  The runs before the merge call was replaced
  (`51725406124`,
  `51727223636`)
  also released a commit behind the head of the dispatched branch.
- Seen in a real release on 2026-12-25:
  `monochromatic-git-policy-cli` 0.6.1-alpha.143 was published by run `51730315635` from
  `release/git-policy-cli-0.6.1-alpha.143`,
  a branch pushed by hand under the workflows as they were before this change,
  with its bump on `main` already.
  The job's token made the tag at the head of that branch,
  the attestation named the branch,
  and `gh attestation verify --repo` passed it.
  The workflow files of the tagged commit were those of `main`,
  so the run says nothing about a tag where they differ.
- Seen in the first real release that names its commit,
  `monochromatic-before-enter` 0.1.0-alpha.13 on 2026-12-25
  (publish run `51778011033`):
  the build,
  the GitHub release,
  and the merge of the signed bump into `main` under its branch protection,
  while other commits had moved `main`
  (merge `2e63e997191`).
  An alpha goes to GitHub alone and is not tested in its publish run,
  so the steps for crates.io were skipped there.
- Not seen yet,
  and no dry run can show it:
  a tag where the workflow files differ from those of `main`
  (the release job tries a branch in its place),
  and crates.io's trusted publishing from a release branch.
  The first release that is no alpha does.
- Nothing checks that a named commit holds the source of the release before it,
  so a release of an older commit publishes a higher version with older source.
- A release branch merged and deleted by hand while its version is only partly released
  lets the next push publish the rest from `main`.
- No dry run reaches an upload or a GitHub release,
  so the checks made right before them are proven by tests with stand-ins,
  and the published crate's commit record was read on real crates from crates.io on 2026-12-25.
- The merge's search for other pins reads dependencies written under the crate's own name,
  not renamed ones,
  and reads manifests,
  not lockfiles.

[token-trigger-rule]: https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow#:~:text=events%20triggered%20by%20the%20GITHUB_TOKEN%20will%20not%20create%20a%20new%20workflow%20run
