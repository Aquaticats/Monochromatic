# @monochromatic-dev/crate-release-cli

Release helpers for Rust crates that are published to crates.io by a GitHub Actions workflow and
ship tarballs as GitHub release assets.
A release runs on a GitHub runner,
not on a developer machine:
the person releasing dispatches the `crate-release.yml` workflow and watches it.
Nothing compiles locally.
The decision,
with the owner's words,
is `doc/decision/releases-run-in-ci.md`.

The package is private and has no build output:
its executables run as TypeScript,
and tests import the sources directly.

## What it does

The commands typed in these recordings are `crate-release-dispatch` and `crate-release-await`,
the package's bin names for `node package/crate-release/cli/bin/dispatch-release.ts` and `node package/crate-release/cli/bin/await-release.ts`.
They run in an invented repository under `~/Projects/example`
that holds the invented crate `example-tool` and a local bare `origin` remote,
with an invented registry file beside the bundled package in the invented home's `node_modules`.
A labelled stand-in `gh` answers the workflow,
run,
branch,
manifest and release requests,
a labelled stand-in `curl` answers the crates.io requests,
with "no such version" until the publish run was read,
and a labelled stand-in `cargo` answers the yank,
all with sample data;
a line that starts with `gh (stand-in):` is the `gh` stand-in saying it answered.
Before the first prompt,
each scenario's shell start-up commits the sample crate and pushes it to the bare remote;
the refusal recording then commits one more change that stays unpushed.

Start a release and follow it with `crate-release-await` until it is published.
The recording starts with a `--dry-run` without `--ref`,
which the command refuses since 2027-01-02
([when a dry run is worth it](#dry-runs));
it is recorded again:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/crate-release/cli/asset/readme/release-from-preview-to-published-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/release-from-preview-to-published-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/release-from-preview-to-published-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/release-from-preview-to-published-in-zsh-still-light.svg">
<img src="asset/readme/release-from-preview-to-published-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: crate-release-dispatch previews the release of example-tool 0.2.0 to 0.2.1 with --dry-run, starts it for real from one named commit on a release branch, and crate-release-await follows the release and publish runs and prints the crates.io time, the two release archives, the yank of 0.2.0 and PUBLISHED example-tool-v0.2.1.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/crate-release/cli/asset/readme/release-from-preview-to-published-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/release-from-preview-to-published-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/release-from-preview-to-published-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/release-from-preview-to-published-in-bash-still-light.svg">
<img src="asset/readme/release-from-preview-to-published-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: crate-release-dispatch previews the release of example-tool 0.2.0 to 0.2.1 with --dry-run, starts it for real from one named commit on a release branch, and crate-release-await follows the release and publish runs and prints the crates.io time, the two release archives, the yank of 0.2.0 and PUBLISHED example-tool-v0.2.1.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/crate-release/cli/asset/readme/release-from-preview-to-published-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/release-from-preview-to-published-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/release-from-preview-to-published-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/release-from-preview-to-published-in-fish-still-light.svg">
<img src="asset/readme/release-from-preview-to-published-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: crate-release-dispatch previews the release of example-tool 0.2.0 to 0.2.1 with --dry-run, starts it for real from one named commit on a release branch, and crate-release-await follows the release and publish runs and prints the crates.io time, the two release archives, the yank of 0.2.0 and PUBLISHED example-tool-v0.2.1.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/crate-release/cli/asset/readme/release-from-preview-to-published-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/release-from-preview-to-published-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/release-from-preview-to-published-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/release-from-preview-to-published-in-pwsh-still-light.svg">
<img src="asset/readme/release-from-preview-to-published-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: crate-release-dispatch previews the release of example-tool 0.2.0 to 0.2.1 with --dry-run, starts it for real from one named commit on a release branch, and crate-release-await follows the release and publish runs and prints the crates.io time, the two release archives, the yank of 0.2.0 and PUBLISHED example-tool-v0.2.1.">
</picture>
</a>

</details>

Each dispatch command prints the `git` calls and the call that starts the workflow,
names the commit it releases and each branch it makes at that commit,
and its closing line names the address of the run it started,
which is what `crate-release-await` takes as `<run>`.
The dry run passes the workflow's `dry-run` input
and makes the two trial branches,
so that run publishes nothing and changes nothing on `main`;
the second dispatch starts the real release,
whose workflow puts the bump on `release/example-tool-0.2.1` and starts the publish run on it.
`crate-release-await` follows that publish run until every job that decides its release passed and prints what the release produced:
the commit the publish run was built from,
the time crates.io created the version,
the assets of the release tag `example-tool-v0.2.1`,
the yank of the older version ("Older versions are yanked"),
and `PUBLISHED example-tool-v0.2.1` when every deciding job passed.
It exits 0 only when every named release job of both runs passed,
crates.io holds the version,
the release holds the expected archives and the older version is yanked;
it ends without waiting for the two long Git wrapper checks beside the release unless `--wait-for-checks` is given.
A run that is red only because those checks failed still counts as passed.
A rehearsal's wait instead reads the publish run on the dry-run branch,
checks neither crates.io nor the release assets,
names both Git wrapper checks as green,
red,
still going or not run,
and waits for them by default;
`--no-wait-for-checks` stops it at the deciding jobs as a real release wait does by default.
The run outcomes,
the crates.io time and the archive names on screen are the stand-ins' sample answers.

Each picture opens the recording in a player where you can pause,
seek and copy the text.

While the local default branch holds a commit that `origin` lacks,
a dispatch without `--commit` refuses before it calls `gh`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/crate-release/cli/asset/readme/refuse-unpushed-commits-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-unpushed-commits-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-unpushed-commits-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-unpushed-commits-in-zsh-still-light.svg">
<img src="asset/readme/refuse-unpushed-commits-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: crate-release-dispatch refuses to start crate-release.yml because origin/main lacks the local commit that adds tools to the workspace, names that commit, and gives the two ways to push it.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/crate-release/cli/asset/readme/refuse-unpushed-commits-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-unpushed-commits-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-unpushed-commits-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-unpushed-commits-in-bash-still-light.svg">
<img src="asset/readme/refuse-unpushed-commits-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: crate-release-dispatch refuses to start crate-release.yml because origin/main lacks the local commit that adds tools to the workspace, names that commit, and gives the two ways to push it.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/crate-release/cli/asset/readme/refuse-unpushed-commits-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-unpushed-commits-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-unpushed-commits-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-unpushed-commits-in-fish-still-light.svg">
<img src="asset/readme/refuse-unpushed-commits-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: crate-release-dispatch refuses to start crate-release.yml because origin/main lacks the local commit that adds tools to the workspace, names that commit, and gives the two ways to push it.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/crate-release/cli/asset/readme/refuse-unpushed-commits-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-unpushed-commits-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-unpushed-commits-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-unpushed-commits-in-pwsh-still-light.svg">
<img src="asset/readme/refuse-unpushed-commits-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: crate-release-dispatch refuses to start crate-release.yml because origin/main lacks the local commit that adds tools to the workspace, names that commit, and gives the two ways to push it.">
</picture>
</a>

</details>

It names the newest commit origin lacks and the two ways to send it,
and it calls no `gh`,
so a release never publishes old source under the new version.

## Why this location and shape

- `package/crate-release/cli` follows the layout rule `package/<category>/<name>` with singular segments;
  the package name is `@monochromatic-dev/crate-release-cli`.
  The category is the activity (releasing crates),
  not a product,
  because the code serves every crate that publishes through `.github/workflows/cargo-publish.yml`.
- The commands are product-neutral:
  anything specific to one crate (its name,
  directory,
  commit scope,
  pins,
  check binaries,
  lock directories) is an option of the release command,
  never a constant in the code.
- The arguments of every releasable crate live in one data file,
  [`releasable-crates.json`](releasable-crates.json),
  because several readers need them and a copy in each would drift:
  the release command on the runner,
  the dispatch command and the await command on the developer machine,
  and the `crate` choices of the workflow,
  which a unit test compares with the file.
  The alternatives were to read the arguments out of each package's former task file,
  and to keep a data file in each package.
  The first parses a shell command line out of TOML,
  and stops working once the local task only dispatches.
  The second needs a scan of the repository to find a crate,
  and the workflow's `choice` list needs one enumeration of the crates anyway.
- The package reuses `shellQuote` and the character-set helpers of `@monochromatic-dev/shell-argument-core`
  through its `./ts/*` subpath.
  That neutral package is shared with `@monochromatic-dev/mutation-test-cli-cargo-mutants`,
  so neither tool depends on the other.

## How a release runs

A release publishes one commit:
the one the dispatch names,
or the head of origin's default branch at the moment of the dispatch.
What `main` holds afterwards changes nothing about it,
so nobody holds back a commit or a merge while a release runs.

1.  The person,
    or a program that tested a commit,
    runs the crate's `release` Pants target with `[--commit <sha>] <from> <to> <note>`.
    It runs the dispatch command,
    which checks what can be checked from this machine,
    makes the branch `release/<crate>-<to>` at the commit with the person's own GitHub token,
    starts `.github/workflows/crate-release.yml` with the commit,
    and prints the run URL
    ("Dispatch command").
2.  The `release` job first runs `bin/prepare-release.ts` from the ref the workflow was dispatched on:
    the commit is on that branch,
    it carries the release steps of that branch's generation,
    the version is not released already,
    GitHub lets the job make a reference at the commit where the crate gets a release tag
    ([why](../../../doc/troubleshooting/github-refuses-a-job-token-a-branch-at-an-older-commit-with-other-workflow-files.md)),
    and the release branch starts at the commit.
    Then it checks out the commit,
    and runs the release command with `--host runner`,
    which fails,
    naming the manifest,
    when the crate does not hold `<from>`.
3.  The push command puts the bump on the release branch through the GraphQL API,
    so GitHub signs the commit:
    `main` requires signed commits,
    which it gets this one from by a merge,
    and a runner has no signing key.
    Only this release writes to the branch,
    so a refusal for a moved branch means something else wrote there,
    and nothing is sent again.
4.  The `publish` job dispatches `.github/workflows/cargo-publish.yml` on the release branch
    with the object name of the bump as `release-commit`.
    A push made with the repository's `GITHUB_TOKEN` starts no workflow
    ([GitHub documents][token-trigger-rule] that events triggered by the `GITHUB_TOKEN` create no workflow run,
    except `workflow_dispatch` and `repository_dispatch`),
    so the dispatch is what starts the publish.
    crates.io does not look at the branch:
    its trusted publishing compares the repository,
    its owner's ID,
    the workflow's file name and the environment
    (`src/controllers/trustpub/tokens/exchange/mod.rs` of `rust-lang/crates.io`,
    read 2026-12-24).
5.  The `detect` job of that run refuses it unless it is the named commit plus the bump and nothing else:
    `release-commit` is the run's commit,
    the branch is the one of the crate and the version the commit holds,
    the commit has one parent,
    that parent is on `main`,
    the commit changes only the files a bump writes,
    and the branch still points to it.
    No job builds or publishes when it refuses.
6.  When every job passed,
    and the version is on crates.io where it goes there and tagged where the crate has a GitHub release,
    the `merge-release` job merges the bump into `main` and deletes the release branch
    ("The merge into the default branch").
    A version that goes to neither,
    such as an alpha of a library whose entry names no GitHub release,
    gets no publish job:
    the bump on `main` is its release,
    and the job merges it once the run's other jobs passed.
7.  The person runs the crate's `release:wait` task with the run URL and the version.
    It follows the release run to its end,
    finds the publish run on the release branch,
    follows that one to its end too,
    and checks crates.io and the GitHub release.
    For a version that never goes to crates.io (see "Labels and crates.io") it leaves crates.io out and says so.
    For a crate whose registry entry names no GitHub release it leaves the release assets out too and says so;
    such a release passes on the publish run and the crates.io line,
    or on the publish run alone when the version never goes to crates.io.

A crate release's tag names the commit the `cargo-publish.yml` run was dispatched on,
`github.sha`,
which is the bump on the release branch.
Every job of that run checks out that commit without another `ref`,
so the archives it builds,
the `.crate` it publishes when the version goes to crates.io,
and their provenance attestations all come from that commit,
and following the tag reaches exactly the source they were built from.
An attestation also records the run's reference,
`refs/heads/release/<crate>-<version>`.
No consumer in this repository asks for `refs/heads/main`:
`gh attestation verify --repo <owner/name>`,
which the READMEs and the runbooks give,
compares the signer's repository and owner,
and compares the reference only when `--source-ref` is passed
(`pkg/cmd/attestation/verify/policy.go` of `cli/cli` 2.108.0,
read 2026-12-24).
Measured on 2026-12-25 on an archive of `monochromatic-git-policy-cli` 0.6.1-alpha.143,
which run [51730315635][alpha-143-run] published from a release branch:
that command passed,
and with `--source-ref refs/heads/main` it refused the archive.
The bump stays reachable after the branch is gone,
through the merge on `main` and through the tag.

A release therefore runs two workflows,
and both matter to whoever waits for it:

- `.github/workflows/crate-release.yml`,
  the run `release` dispatches.
  Its `release` job checks the commit,
  bumps the version,
  checks the crate,
  dry-runs the publish and puts the bump on the release branch;
  its `publish` job dispatches the second workflow and does no publishing itself.
- `.github/workflows/cargo-publish.yml`,
  the run the `publish` job dispatches.
  It publishes the crate to crates.io,
  builds the archives
  (of a program's binaries,
  or a library's source package) and creates the GitHub release,
  so the archives a released version ships come from this run,
  never from the release run.
  Its one `detect` job decides every crate of the registry and lists the jobs of the run,
  which the other jobs read as their matrices:
  `test-crate`,
  `publish-crate` (with `publish-crate-stage-2` and `-stage-3` for a crate that builds on another the same run uploads),
  `publish-crate-alpha`,
  `build-binary`,
  `attest-binary`,
  `git-wrapper-release-check`,
  `git-wrapper-zfs-worktree-tests`,
  `create-release`,
  `create-release-alpha` and `create-release-alpha-tested`.
  A job of another crate is not listed,
  a kind of job with nothing to do is `skipped`,
  a skipped job is no failure,
  and the wait judges a release by its named release jobs,
  not by the run's conclusion:
  the two Git wrapper checks beside a release do not hold it back,
  and a run that is red because they failed still counts as published.
  A rehearsal starts both Git wrapper checks beside its release too,
  in the same run,
  unless its `build-and-test-only` input is set,
  and its wait follows them and names each one's state;
  a check whose job was skipped is named as not run.
  Such a run is red on GitHub because a check job failed,
  while its publish,
  release and merge jobs ended on their own;
  no job needs the two checks,
  so a release goes out beside them and when they are red.

Every archive is compiled with the nightly toolchain `chromapm.lock.json` names,
on the runner its registry entry names.
A crate's publish job runs the steps of `.github/actions/cargo-publish-crate`.
A release job waits for that job only where the entry's `githubRelease.waitsForPublish` is true,
which is every crate but `forbidden-strings` and `monochromatic-lint`.
Every release job waits for the crate's tests,
those two included,
except the release of an alpha whose registry entry does not set `alphasNeedTests`
("A crate's tests come before its upload and release").

For the Git wrapper and the Cargo,
chromapm,
pnpm and search shadows,
a version that stays off crates.io needs only a notice in its publish job.
It skips the Rust installation and any package cache work in that job.
The job itself must succeed because the release job requires it.
The binary builds still check out the source and install Rust.
Their checksums and attestations follow the same rules for every label.

Before the jobs were shared on 2026-12-24,
the [Git alpha.101 run](https://github.com/Aquaticats/Monochromatic/actions/runs/49195699900) took five seconds in the Git wrapper's publish job
and skipped twelve steps.
The [alpha.100 run](https://github.com/Aquaticats/Monochromatic/actions/runs/49186014279) spent 48 seconds in that job.
The times give context for two separate jobs.
The workflow still builds and verifies both Git archives.

An alpha release leaves part of that out,
in both workflows,
because it is never published to crates.io
("What an alpha release leaves out").

### The merge into the default branch

The `merge-release` job of the publish run merges the bump into `main` in its checkout with `git merge-tree`,
and makes the result on GitHub through the git data API:
`POST git/trees` with the changed files,
`POST git/commits` with the head of `main` and the bump as parents,
and `PATCH git/refs/heads/main` without force.
GitHub signs the commit it makes with the token of the job,
which `main`'s required signatures ask for,
and a change made with that token starts no workflow.
When `main` moved between the read and the update,
the job makes the merge again on the new head,
a bounded number of times.
GitHub's own merge of a branch (`POST /repos/{owner}/{repo}/merges`) is not used,
because it refuses the job's token a branch that starts at a much older commit
([record](../../../doc/troubleshooting/github-refuses-a-job-token-a-branch-at-an-older-commit-with-other-workflow-files.md)).

The job merges nothing when a job of the run failed or was cancelled,
or when the version is not out,
or when the release tag points at another commit than the bump the run published,
and keeps the release branch.
When jobs were cancelled and none failed,
such as one that reached its time limit,
the job ends red:
GitHub calls such a run cancelled,
not failed,
so nothing else would show that the release is not out.
The bump can conflict with what `main` gained since the named commit,
and only in version lines and lock files,
for example when two releases edited adjacent pins of one manifest.
A dependent that `main` gained meanwhile conflicts with nothing and still pins the version the release left,
which Cargo cannot resolve beside the new one.
So the job reads every manifest of the merged tree,
fixtures aside,
and refuses the merge while one requires another exact version of the crate through a path.
Either way the version is published,
`main` does not hold its bump,
and the job fails naming the manifests and the commands:

1.  `git fetch origin`,
    then on `main` `git merge origin/release/<crate>-<version>`;
2.  in each conflicted file keep the newer version,
    set each requirement the job named to `=<version>`,
    then run `cargo update --workspace` beside each `Cargo.lock` that names the crate;
3.  commit,
    push,
    and delete the release branch.

A dependency written under another name (`package = "<crate>"`) is not read,
as the release command does not move such a pin either.

While `main` does not hold the bump:

- the next release of the crate runs as always,
  because it names its own commit;
  its dispatch and its release job warn of the unmerged branch;
- a second release of the same version is refused,
  because crates.io lists it or its tag exists;
- a push that carries the merge publishes nothing of the version,
  because it is released already.

A push that carries the merge while the version is not released,
a branch merged by hand before its publish ended,
fails that crate:
the release branch still holds the version,
and publishing `main`'s tree under it would publish source nobody named.
A version that goes neither to crates.io nor to a GitHub release is published nowhere,
so a push that carries it is not held to that.

### When a release fails

- Before the bump is on the release branch,
  nothing changed but the branch at the named commit.
  The next release of the version makes it anew.
- The release job refuses a commit at which GitHub would refuse its token the release tag,
  which happens for a commit whose files under `.github/workflows` are much older than those of `main`.
  Nothing is published;
  name a newer commit.
- A publish run that failed leaves `main` as it was.
  Run its failed jobs again with `gh run rerun <run id> --failed`,
  or start a new run of it with
  `gh workflow run cargo-publish.yml --ref release/<crate>-<version> -f crate=<crate> -f dry-run=false -f release-commit=<bump>`,
  where `<bump>` is the commit the release run logged as `PUSHED <commit>`.
  Either way the run publishes only its own commit,
  under the checks of the next item.
- One version is never published from two commits.
  Right before an upload to crates.io and before a GitHub release is made,
  a run from a release branch refuses unless the branch still points at its commit,
  so a rerun of an old run,
  after the version was dispatched again,
  uploads and releases nothing.
  A run that finds its version on crates.io already passes over it only when the published `.crate` records its own commit
  in `.cargo_vcs_info.json`;
  otherwise it fails,
  and the version is taken:
  release a new one.
- A failure that needs other source:
  fix it on `main` and release the same version again from the new commit.
  The dispatch makes the release branch anew,
  and says which commit it held.
  It refuses when the version is on crates.io or tagged,
  and while a publish run on the branch has not ended.

### Dry runs

A release needs no dry run before it.
The release itself checks the crate and tries `cargo publish --dry-run` before it uploads anything,
and builds every archive before that,
so a dry run first only pays for the same machines twice.
It is for release steps that were changed:
`--ref <branch>` proves them before they are merged,
and `--dry-run` is refused without it.

`--dry-run` does everything a release does except publish,
tag and change `main`,
and leaves nothing behind when it passes.
The bump goes to `release/dry-run-<crate>-<to>`,
which nothing publishes from,
and the publish run on it is a rehearsal:
it tests,
packages and builds every target of the crate,
starts both Git wrapper checks when the workflow allows it,
uploads and attests nothing,
merges the bump into a throwaway branch `release/dry-run-target-<crate>-<to>`,
and deletes both branches.
A rehearsal that fails keeps the trial branch for its failed jobs to be run again;
the next dry run of the version makes it anew.
`--build-and-test-only` with `--dry-run` starts only the archive builds,
the crate tests and the speed tests,
without the ZFS suite or the release check;
a real release refuses the word and keeps both checks.
`--ref <branch>` starts the workflows of that branch,
to prove changed release steps before they are merged.

Releases of different crates run at once,
real and rehearsed.
Two releases of one crate wait for each other,
because they would move the same branch.
Both keep every waiting dispatch in the queue instead of letting an arriving one replace a pending run.
Dispatching one version twice does not publish it twice,
but the later dispatch moves the release branch while no publish run on it is unfinished,
also while the first release run is still under way:
the first run then stops at its push,
or its publish run refuses itself,
and the later release goes on.

A release publish saves no build cache:
the publish action saves one only on `main`
([cache rules](../../../doc/decision/ci-caching.md)),
so release runs restore what a push-triggered publish saved.

### A crate's tests come before its upload and release

No crate is attested,
uploaded to crates.io or released on GitHub unless its own tests passed in the publish run,
on the commit that run publishes.
An alpha is the exception unless its registry entry holds `alphasNeedTests`;
a beta,
which goes to GitHub alone like an alpha,
is tested.

An alpha whose entry does not hold `alphasNeedTests` waits for no extra work
("What an alpha release leaves out"),
so it has no `test-crate` job:

- The `detect` job plans its publish and release jobs apart,
  as `publish-crate-alpha` and `create-release-alpha`,
  which need no test job.
  So such an alpha does not wait for the tests of another crate of the same push.
- An alpha whose entry holds `alphasNeedTests`
  has its tests in the test matrix too,
  and its release is planned as `create-release-alpha-tested`,
  a job of its own that needs `test-crate` and refuses without the record `tested.<crate>`.
  Its publish job still waits for no test job,
  because it uploads nothing to crates.io.
  The release of another alpha of the same push needs none of those tests.
- It decides what is an alpha with `releaseRunsCargoCheck`,
  the function that decides whether the release command runs `cargo check`,
  and writes the answer into each matrix entry.
  The step programs read that entry and never the version.
- Each of its publish and release jobs says in one line of the log that the crate is not tested there,
  which is true of every alpha without `alphasNeedTests`.
- The push checks test a crate on `main` when its version changes.
  The release's own bump commit starts no workflow
  (`doc/decision/releases-run-in-ci.md`,
  "Consequences"),
  so they see it at a later push or scheduled run,
  after the alpha is out.
- The publish runs of different crates wait in one queue per crate,
  rehearsal and real alike,
  so one crate's long Git wrapper checks hold no other crate's release.
  A newer run of the same crate waits in its crate's group until the earlier run ends;
  before starting it,
  the publish step of `crate-release.yml` looks for an unfinished `cargo-publish.yml` run of the same crate and kind.
  Only when `merge-release`,
  the last deciding job that needs every other deciding job,
  ended and passed,
  and only a Git wrapper check of an older commit remains,
  does it reread that run and cancel it,
  print one line with its link,
  and go on;
  the checks run again for the newer commit.
  The gap left between that reread and the cancel cannot stop a release,
  because `merge-release` had already passed.
  When `merge-release` or any other deciding job is open or failed,
  it leaves the earlier run alone and the new one waits in the queue.
  A real release never counts a rehearsal run and a rehearsal never counts a real one;
  it never cancels another crate's run,
  and a failed question or cancellation stops nothing.

For every other version:

- The `detect` job plans one `test-crate` job for each crate it plans a publish job for.
- The job holds no publishing credential:
  a crate's tests and everything they compile run as code,
  and the publish jobs hold the token crates.io trusts.
  Tests run on GitHub's `ubuntu-latest`,
  unless the crate's registry entry sets `testsOnNamespaceMachine`.
  That switch gives the crate's release tests the Namespace machine with the kept build cache that the push checks'
  Rust tests use:
  16 processors and a cache volume holding the Cargo build folder,
  the crates registry and the
  file-time list.
  Only that leg runs `namespace-machine-setup`;
  every other crate's test job stays on `ubuntu-latest`.
  The step adds no time limit of its own
  (`crate-publish-test-step.ts` passes `null` to `runStreamed`,
  meaning no limit of the step);
  the task's Pants `timeout` is the bound,
  and the job's `timeout-minutes` stays the outer bound.
- It prepares the runner and runs the crate's `test` target through the programs of the Rust tests check
  of the push checks,
  from that check's tables
  (`package/monorepo-task/core-exec/src/crate-publish-test-plan.ts`):
  a crate another check covers is tested through that check's task
  (`cargo-shadow` through `test.push-check`,
  which names each test a hosted runner cannot run).
- A test target that fails,
  that Pants matches no target for,
  or whose nextest summary ran no test is red.
- A crate that passes gets a record,
  the artifact `tested.<crate>`,
  which names the commit.
  The publish job's first step and the release job's refusal ask for it.
- One crate's failure stops that crate alone.
  A crate that builds on a new version of the failed one fails on its own,
  because crates.io does not list that version.
- The release of `forbidden-strings` and of `monochromatic-lint` still does not wait for the crates.io upload
  (`waitsForPublish` is false):
  the test record is a gate of its own,
  so a refused upload of a tested version leaves their release as it was.

The `speed-crate` job beside the tests runs every speed task
that the `BUILD` files of a crate and of the `.bench` package beside it declare
(`speedTasksOf` of `crate-publish-speed-tasks.ts`),
for every version built for a release or a rehearsal,
alphas and `--build-and-test-only` included.
It exists only for crates with a speed task and no `speedCheck` job of their own,
and it runs one crate per machine prepared with that crate's runner needs,
without the stored copy of the repository because it serves a release.
Its step runs the speed tasks one after another and uploads `speed.<crate>` only when all passed;
a red speed task writes no record,
so only that crate is kept from being uploaded or released.

Two kinds of crate are published without a test run here whatever the version,
and each step that publishes one that is no alpha says `NOT TESTED` as a warning of the run:

- a crate no hosted runner can test,
  named with its reason in `ci-push-checks-rust-tests-exemptions.data.ts`;
- a crate whose entry of `releasable-crates.json` holds `notTestedBecause`,
  which only a crate without a `test` target may hold;
  none holds it now.

The tests of the Git wrapper that run here are its `test` target,
which runs its library tests and the tests that start the finished program.
Its container gate,
which its writer runs after a release,
and its `dispatchGate`,
which runs before a dispatch that is not an alpha,
run outside the publish run,
which cannot see whether either ran.

What the record does not say:

- The tests run on x86_64 Linux with glibc,
  against the crate's path dependencies in the checkout,
  not against the packaged `.crate` or the versions crates.io holds.
  The archives of other targets are built and smoke-run,
  and their tests are not run.
- `build-binary` does not wait for the tests,
  so an archive can be built,
  and `attest-binary` can attest it in a real release,
  for a commit whose tests failed.
  It stays a workflow artifact,
  and no release holds it.

## What a release preparation prints about the last checks

A crate whose registry entry names `releaseChecks` gets one line per check when its release is prepared,
from `bin/report-last-checks.ts`,
from `bin/prepare-release.ts`,
and from the release command.
Each line names the newest run that counts for the release:
its commit is contained in the release's commit,
as GitHub's compare endpoint answers `ahead` or `identical`.
Runs on other branches do not count;
when none counts,
the line says so and names the newest other run as the newest run that looked at another branch,
without its red tests.
A cancelled run,
a run whose verdict job was skipped,
and a red run whose log is gone are stepped over and counted in the same line.
The line gives the commit and time,
how many commits of the package came after it,
and either `nothing red` or the red test and stage names with the run's link.

Names come from what each run keeps:
the release check's two log artifacts,
because the verdict job's log names only Pants tasks while those logs hold nextest's `FAIL` and `Summary` lines
and the gate's stage and PID-namespace control failure lines;
and the ZFS run's `check every share and test` job log,
because no check artifact holds it,
whose nextest `FAIL` and `Summary` lines name the red tests.

Containment and the commit count use GitHub's REST API,
because the release job checks out with `fetch-depth: 1`.
The compare endpoint answers `ahead`,
`identical`,
`behind` or `diverged` and is limited to 250 commits without paging,
which does not matter for its status.
The commits endpoint lists commits touching the crate directory with `sha` and `since` the checked run's creation time,
pages of 100 until a short page.
What cannot be known is said,
never replaced with a wrong count.
The report never stops a preparation:
no finished run,
no run that counts,
GitHub not answering,
or a gone log is each said in one plain line,
bounded by one 30 second GitHub time bound and the package's rate-limit waiter.
Run it alone,
read-only,
with
`node package/crate-release/cli/bin/report-last-checks.ts --crate <name> [--commit <sha>]`.

## Labels and crates.io

The owner's rule of 2026-11-07,
verbatim:
"My thinking is to deploy all releases on pnpr,
but only publish rc and stable releases on crates.io",
with the pick "Label decides" (`doc/planning/crates-io-footprint.md`):

- a version ending `-alpha.N` or `-beta.N` never goes to crates.io;
- a version ending `-rc.N` and a plain number do.

pnpr does not serve crates yet,
so for now an alpha or a beta goes to its GitHub release only.
A GitHub release made by `cargo-publish.yml` is never flagged as a prerelease,
whatever the version,
because the `@latest` resolution of `chromapm` (`github:<owner>/<repo>@latest` with a `tagPrefix`) skips flagged and draft releases,
and the lock of this repository installs its tools that way.

The label is the first dot-separated identifier of the pre-release part,
and only the exact shape `<label>.<N>` with one number counts.
Build metadata after a plus sign is ignored.
Every other form is called unlabelled:
`-alpha` without a number,
`-rc.1.2`,
`-RC.1`,
`-dev.1`,
and a text that is no version.
An unlabelled version does not go to crates.io either,
because a crates.io publish cannot be undone and a form the rule does not name must not reach it.
The decision is made once,
in TypeScript by `src/crates-io-version-label.ts`
(`releaseLabel`,
`goesToCratesIo` and `cratesIoRoute`),
which the release command,
the dispatch command,
the wait commands
and the `detect` job of `cargo-publish.yml` all read
(the job runs `bin/detect-publish-state.ts`).
One list of versions pins it:
`src/crates-io-version-label-cases.ts`.
Before 2026-12-06 a composite action made the same decision in shell for the per-crate detect jobs,
and a unit test compared the two;
one job for the whole registry reads this module instead.

What a version that does not go to crates.io skips:

- In `cargo-publish.yml`,
  every step that touches crates.io:
  `cargo package` (it verifies against crates.io),
  the provenance attestation of the `.crate`,
  the Trusted Publishing login,
  both `cargo publish` steps,
  the wait for a `forbidden-strings` version in the index (the publish job of `monochromatic-git-policy-cli`),
  and the index check of a push of `forbidden-strings`,
  which the detect program makes for that crate alone:
  every other crate still builds and releases a version the index already lists,
  because that is how a first version is finished.
  Each step reads `toCratesIo` of the crate's own matrix entry.
  The publish job itself still runs,
  because the release job requires its record of having passed.
  The build of the binaries and the GitHub release (with the assets) run as before,
  and its notes say the version is not on crates.io.
- In the release command,
  the `cargo publish --dry-run` step,
  because it asks crates.io.
- In the wait commands,
  the crates.io lookup:
  the report says `crates.io <version>: skipped, <reason>` and the result depends on the workflow run and the GitHub release.

An alpha also leaves out the release command's `cargo check`,
which no other version does,
whether it goes to crates.io or not
("What an alpha release leaves out").

A release that does go to crates.io is refused,
by the release command on the runner before any file is edited and by the dispatch command before it spends a run,
when a crate of the registry that it depends on is not at such a version.
The dependency's own manifest and the exact pin in the released crate's manifest are both read,
a dependency written as an inline table or as a table of its own counts,
and a dependency without a version does not (a published manifest drops it).
The refusal names each dependency,
its version and the manifests that hold it.
An alpha or a beta release has no such need.

## What an alpha release leaves out

The owner's standing rule,
2026-11-11,
verbatim:

> make the release pipeline avoid running any extra work for alphas.

It stands on his earlier words,
all still in force:

> Standing rule.
> Alphas don't even have to resolve all flakes.

> Release now,
> fixes in alpha.11

> didn't I also say reviews and mutation testings don't block publishing?

An alpha is the version the label rule calls `-alpha.N` ("Labels and crates.io"),
and no other:
the release pipeline reads that one rule through `isAlphaVersion` in `src/crates-io-version-label.ts`
rather than parsing a version a second time,
and a unit test holds both callers to it.
A release of an alpha runs

- no dispatch gate.
  A crate whose registry entry names one does not wait for it,
  in a real run and in a `--dry-run` alike.
  The gate holds the checks only the developer machine can make,
  and it is the last thing before a run nothing can take back,
  which is a crates.io publish.
  A beta also never reaches crates.io and still waits for it,
  so the exemption is the owner's rule for alphas,
  not the crates.io route:
  he named alphas,
  and waiting cost 3286 seconds the last time it was measured
  (`doc/handover/cli-git-rust-implementation.md`,
  "When the btrfs controls run").
- no `cargo check`.
  The release command commits the bump without compiling the crate.
  The crate's own `Cargo.lock` is still refreshed there,
  with `cargo update --workspace` in the crate directory,
  because the bump moves the crate's own version in it
  and `cargo-publish.yml`'s `cargo build --release --locked` refuses a lockfile the bump left stale,
  with "cannot update the lock file ... because --locked was passed";
  a release that checks the crate gets that refresh for free,
  because `cargo check` rewrites the lockfile.
  What an alpha gets instead of the check depends on the crate:
  a crate that ships a binary is compiled by `cargo-publish.yml` on both Linux targets from the same commit,
  so its compile evidence comes in the publish run,
  while a library is not compiled again at all before its bump reaches `main`,
  also when its source package goes to a GitHub release,
  and the next release's check is its first compile.
  A crate with a binary that does not compile therefore fails its publish run and its bump is not merged,
  and the fix lands in the next alpha,
  which is what "fixes in alpha.11" asks for.
- no `cargo publish --dry-run`,
  which every version that never goes to crates.io leaves out.
- no test job in the publish run,
  except where the crate's registry entry holds `alphasNeedTests`
  ("A crate's tests come before its upload and release").
- no ordinary tests,
  but its speed tasks still run in the `speed-crate` job when it has any and no `speedCheck` job of its own.
  That measures the optimized build the release makes,
  as `async-prompt`'s own speed check already did,
  and a red speed task keeps the alpha from being uploaded or released.

The release command prints one `no <step>: <why>` line for each step it leaves out,
before the first step runs,
so the log of a real release and the log of its `--dry-run` describe the same run
and no step disappears without a word.

Every other version,
including a beta,
behaves exactly as it did.
The narrowing of the owner's 2026-11-10 choice
that a wrapper release waits for the btrfs controls is in `package/git-policy/cli/README.md` ("Development").

From lines 49571 to 49581 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- Release order for the wrapper:
  gate passes (`gate-exit-status=0` and the nextest summary),
  except that an alpha ships over known flaky failures.
  The owner,
  2026-11-10,
  after the next alpha had waited a day on one flaky test of 7,192:
  "It's been a whole day and you still haven't released any of the jam fixes?"
  and "Standing rule.
  Alphas don't even have to resolve all flakes."
  A gate whose only failures are tests already known to fail intermittently does not hold an alpha;
  each such failure gets its own fix as follow-up work.

## Starting a release

```bash
# Pants target of the crate: dispatches the workflow and prints the run URL
pants --no-pantsd run //package/forbidden-strings/cli:release -- 0.6.0 0.6.1 "what changed"

# follows the release run, then the publish run it started, then crates.io and the GitHub release
pants --no-pantsd run //package/forbidden-strings/cli:release.wait -- <run URL or id> 0.6.1
```

The git-policy wrapper has the same two tasks under the names `native:release` and `native:release:wait`.
`pants --no-pantsd run //package/crate-release/cli:release -- --crate <name> ...` does the same for any crate in the registry.

`--commit <sha>` names the commit to release,
such as one a gate tested:

```bash
# releases that commit, whatever main holds by now
pants --no-pantsd run //package/forbidden-strings/cli:release -- --commit <sha> 0.6.0 0.6.1 "what changed"
```

A crate that is to build on the new version of another waits for that release's merge:
the bump raises the pins of the crates in this repository that depend on it,
so the commit released has to hold it.
Releases that share no crate need not wait for one another.

## The registry

`releasable-crates.json` is an object of crates by their crates.io name,
which is also the `crate` choice of `cargo-publish.yml` and of `crate-release.yml`.
Each entry holds

- `crateDir`,
  the repository-relative directory of the crate with its `Cargo.toml` and `Cargo.lock`;
- `scope`,
  the commit scope of the release commit;
- `checkBins`,
  the binaries the check builds,
  empty to check the whole crate.
  A release builds and packs exactly these,
  so for a crate with a `githubRelease` they are every binary its `Cargo.toml` declares;
- `dispatchGate`,
  optional:
  the command a real release of the crate waits for,
  as its program and then its arguments,
  run from the crate's own directory.
  Every word must hold text and the list must not be empty,
  because a release that waits for nothing is nobody's check.
  An alpha release does not run it
  ("What an alpha release leaves out"),
  and every other release does.

The publish workflow reads these fields,
all optional:

- `githubRelease`:
  the GitHub release,
  with the archives of a program's binaries (`builds`),
  with the crate's source package (`sourcePackage`),
  or with both.
  A crate without the field has no GitHub release.
- `systemPackages`:
  the Debian packages that compiling the crate needs on a Linux runner.
- `publishCache`:
  the name in the publish job's Cargo cache key,
  empty for no cache.
- `lockedPublish`:
  whether `cargo package` and `cargo publish` run with `--locked`.
- `publishWaitsFor`:
  crates whose required version the publish job waits to see in the crates.io index.
- `heldWhenADependencyStateFails`:
  whether the crate is neither published nor released in a run that could not compute the state of a crate it builds on.
- `alphasNeedTests`:
  whether an alpha of the crate waits for its tests in the publish run,
  as every other version does;
  `monochromatic-git-policy-cli` sets it true.
- `testsOnNamespaceMachine`:
  whether the crate's release tests run on the Namespace machine with the kept build cache
  (the labels live in `src/test-runner-labels.ts`),
  instead of GitHub's `ubuntu-latest`;
  `monochromatic-git-policy-cli` sets it true.

`releaseChecks` is optional:
the GitHub checks whose last finished run a release preparation reports.
Each entry names the check,
its workflow file,
the job names it has when called from `cargo-publish.yml`,
and where a red run keeps its test and stage names.
Only `monochromatic-git-policy-cli` names it,
so every other crate asks GitHub nothing for this report.

The wait commands read `keepsOlderVersions`,
optional:
whether the crate's older versions stay on offer on crates.io once a newer one is out
("Older versions are yanked").

`githubRelease.builds` is required inside `githubRelease` unless `sourcePackage` is true,
and maps each Rust target to the runner that builds it,
in the order the matrix lists them.
The other fields of `githubRelease` default to what a new tool wants;
`src/crate-publish-settings.ts` documents each.

Only `crateDir` and `scope` are required.
Unknown fields are refused.

### A library's GitHub release

`"githubRelease": { "sourcePackage": true }` gives a library a tag and a release page for each version,
alphas included,
so that a project outside this repository can name one
(the owner on 2026-12-25,
["Teach the pipeline"](../../../doc/decision/owner-answers-of-2026-12-25-on-the-questions-backlog.md#libraries-get-github-releases-too)).
The release holds `<crate>-<version>.crate`,
which is what `cargo package` makes of the crate,
and the checksums file.
The package's provenance is attested like that of every archive.

A project takes it by unpacking it and naming the folder:

```bash
# in the project that wants the library
gh release download <crate>-v<version> --repo Aquaticats/Monochromatic --pattern '*.crate'
mkdir --parents vendor
tar --extract --gzip --file <crate>-<version>.crate --directory vendor
```

```toml
# Cargo.toml of that project
[dependencies]
<crate> = { path = "vendor/<crate>-<version>" }
```

Naming the tag as a git dependency works too,
but cargo then downloads this whole repository,
which is about a gigabyte.

- The package holds no `Cargo.lock`,
  and cargo does not compile it when it packs it.
  To write a lock file cargo looks up every dependency on crates.io,
  and an alpha of another library here is not there
  (tried on 2026-12-25 with `monochromatic-file-enforcer`:
  "no matching package named `monochromatic-desktop-notification` found").
  So it is not byte for byte the `.crate` that crates.io holds of a version that goes there too.
- A library that builds on another library of this repository asks for it by version in its package.
  A project that takes such a one names the other's folder as well,
  under `[patch.crates-io]` of its `Cargo.toml`.
- `monochromatic-desktop-notification` has such a release.
  Every other library gets one with the same line in its entry.
  Until it has one,
  its folder can be packed by hand with `cargo package --no-verify --exclude-lockfile`.

Every crate this repository publishes is registered:
the libraries `monochromatic-jsonc-edit`,
`monochromatic-dependency-catalog`,
`monochromatic-browserslist`,
`monochromatic-xml-edit`,
`monochromatic-catalog-specifier`,
`monochromatic-file-enforcer`,
`monochromatic-desktop-notification`
(never on crates.io,
so alphas only),
`forbidden-regex` and `monochromatic-zfs-request-to-openzfs-kernel-device`
(an alpha so far,
so it reaches no registry),
and the tools `forbidden-strings`,
`monochromatic-search-shadow`,
`monochromatic-nested-wayland-session`,
`monochromatic-lint`,
`monochromatic-pnpm-shadow`,
`monochromatic-podman-shadow` and `monochromatic-duplicate-prose`
(alphas so far,
so their archives are on GitHub and no registry has them),
`monochromatic-file-enforcer-cli`,
`monochromatic-cargo-shadow`,
`monochromatic-git-policy-cli` and `monochromatic-chromapm`.
`checkBins` is empty for a library and non-empty for every crate whose release has `builds`,
which a unit test in `release-workflow.unit.test.ts` holds.
The waits expect the source package of a library whose entry names a GitHub release.
For a crate whose entry names none they check no release assets:
the report says `release <tag>: none, the registry names no GitHub release for the crate`,
and the result rests on the publish run and the crates.io line,
so an alpha of such a library passes when its publish run succeeded.
The release job installs the Wayland build libraries only when the crate is `monochromatic-nested-wayland-session`,
which links them.
### How a release finds the files that pin a crate

A release reads the repository once for all its files (`src/repository-release-files.ts`).
It lists the tracked `package/**/Cargo.toml` and `**/Cargo.lock` files outside `fixtures` folders,
leaving out `package-paused/` and `package-deprecated/`.
A pin file is every manifest that depends on the crate by an exact pin at the version in the crate's own `Cargo.toml`
(a dependency line with an inline table,
or a `[dependencies.<crate>]` table,
`dev-` and `build-` included);
a manifest that pins the crate at another version is refused with its path named.
A lock directory is every directory after the crate's own whose `Cargo.lock` has a `[[package]]` block naming the crate
without a `source` line,
so it reaches the crate as a path dependency,
directly or through another crate.
The release moves each pin file with the crate and commits it with the `Cargo.lock` beside it,
refreshes each lock directory with `cargo update --workspace` and commits its `Cargo.lock`,
and commits the crate's own manifest and lockfile.
The unit test `repository-release-files.unit.test.ts` adds a path dependency to a made-up repository and sees both
answers follow.

### Adding a crate

Add one entry to `releasable-crates.json`.
For a tool that ships binaries,
copy the `monochromatic-cargo-shadow` entry and change `crateDir`,
`scope`,
`checkBins` (every binary its `Cargo.toml` declares) and `githubRelease.platforms` (a sentence of the release notes).
For a library,
copy the `monochromatic-xml-edit` entry,
and add `"githubRelease": { "sourcePackage": true }` when its versions shall have a release page
("A library's GitHub release").

Then run `node package/crate-release/cli/bin/write-workflow-crate-lists.ts`.
It writes the crate into the choices and push paths of `cargo-publish.yml` and the choices of `crate-release.yml`,
which GitHub reads before any job runs;
a unit test fails while they differ.
No job is added.

A copied entry expects the binary to print `<binary> <version>` for `--version`,
and the crate folder to hold `README.md` and `LICENSES/`.
Give the package a `test` target that runs its tests through nextest:
the publish run uploads and releases nothing of a crate whose `test-crate` job did not pass.
What the tests need of a runner goes into `ci-push-checks-rust-tests-runner-needs.data.ts`
and `rust-ubuntu-packages.ts` of `package/monorepo-task/core-exec/src`,
which the push checks read too.

Give the package `release` and `release:wait` tasks like those of `package/forbidden-strings/cli`.
The crate's first publish is by hand
([runbook](../../../doc/runbook/publish-crate-first-time.md)).

## Release command

```bash
# what the workflow runs on the runner
node bin/release.ts --crate '<name>' --host runner -- '<from>' '<to>' '<note>'

# the same with every argument spelled out, for a crate that is not in the registry
node bin/release.ts --crate-name '<name>' --crate-dir '<dir>' --scope '<scope>' '[--pin-file <Cargo.toml>]...' '[--check-bin <name>]...' '[--lock-dir <dir>]...' '[--host <local|runner>]' '<from>' '<to>' '<note>'
```

The command moves a crate from `<from>` to `<to>` and records the bump as a local commit.
It never pushes and never publishes.
In order,
it

1.  edits the `version` of the `[package]` table in `<crate-dir>/Cargo.toml`;
2.  edits the exact pin (`version = "=<from>"`) of the crate in each `--pin-file` manifest;
3.  runs `cargo check` (with one `--bin` per `--check-bin`) in the crate directory;
    an alpha runs `cargo update --workspace` there instead,
    which records the new version of the crate in its own `Cargo.lock`
    ("What an alpha release leaves out");
4.  runs `cargo update --workspace` in each `--lock-dir`,
    in order,
    which records the new version of the workspace member without moving any other locked version;
5.  runs `cargo publish --dry-run --locked --allow-dirty` in the crate directory,
    for a version that goes to crates.io ("Labels and crates.io");
6.  commits the manifests and the `Cargo.lock` beside each of them,
    and the `Cargo.lock` of each `--lock-dir`,
    with the message `chore(<scope>): release <to>: <note>`.

Every edit is computed before the first file is written,
so a refused manifest leaves all files as they were.
The first failing step stops the run with `FAILED <step> (<status>)` and exit status 1.
Each step is printed as `== <step>` and a `$ ...` line that can be pasted into a shell.

### Hosts

`--host` says where the release runs.

- `runner` is a fresh CI checkout.
  Cargo may use the network,
  because the registry cache is empty,
  and the dry run runs directly.
  A manifest that already holds `<to>` is refused with the manifest named,
  because the bump is already on the branch and committing it again would find nothing to commit.
- `local` is the default.
  Cargo works with `--offline`,
  the dry run is capped in a transient `systemd-run --user --wait --pipe` unit
  that carries all four limits the owner's rule asks of a capped unit:
  `--memory-max` (default `12G`),
  `--cpu-quota` (default `800%`),
  `--tasks-max` (default `2048`,
  threads included),
  and a fixed disk weight of 10 (`IOWeight`),
  which no option raises.
  The defaults come from a cold dry run of the largest releasable crate,
  and the evidence sits beside each value in `src/constants.ts`.
  `--unit-name` names the unit (default `<crate-name>-publish-dry`),
  and a manifest that already holds `<to>` is reported and not rewritten,
  which makes a run that failed at a later step safe to run again.
  It compiles the crate on the machine that runs it.
  The owner's decision is that releases do not run there,
  so the tasks do not use it.

### What the edits accept

- A crate or pin manifest that cannot be read is refused as bad input with its path named (exit status 2),
  never as an uncaught file error.
- The crate version is the `version` key of the `[package]` table only.
  A `rust-version` key,
  a `version` key in any other table and a dependency's version are never touched.
- The current value must equal `<from>` exactly,
  or `<to>` (no change,
  accepted on a local host only).
  Any other value,
  including a longer one that starts with `<from>` such as `0.4.21` for `0.4.2`,
  is refused with the manifest and both values named.
- A pin is the `version = "=<version>"` of a dependency on the crate,
  written either as the inline table `<crate> = { ..., version = "=<version>" }` or as a table of its own,
  `[dependencies.<crate>]` (also `[dev-dependencies.<crate>]` and `[build-dependencies.<crate>]`) with the
  `version` key on a line of its own before the next table header
  (the fuzz crates of `jsonc-edit`,
  `xml-edit` and `forbidden-strings/core` use the second form).
  Every dependency of either form in a manifest is edited together,
  and a refusal in one leaves the other unedited.
  A loose requirement such as `"0.4.2"` is refused,
  a crate whose name only starts with this crate's name is not matched,
  and so are an array of tables,
  a `[workspace.dependencies.<crate>]` table and a nested table of the crate.
  Measured 2026-11-07T05:17:51-05:00:
  this edit applied to every registered crate at once (each one patch version up)
  left `file-enforcer check` with no drift beyond the local toolchain bin-path fragment,
  so a release leaves nothing for `file-enforcer write` to correct.
- Notes are one line without control characters,
  at most 200 characters.
  Quotes,
  `$`,
  `;`,
  backticks and `--looks-like-an-option` are kept verbatim,
  because the message reaches Git and `gh` as one argument and no shell reads it.
  Put a lone `--` before a note that starts with a hyphen.

### Release options

Run the command without arguments,
or with `--help`,
for the same list with defaults.

- `--crate <name>` reads the crate directory,
  scope and check binaries from the registry,
  and finds the pin files and lock directories in the checked-out repository.
  It cannot be combined with the options that spell them out.
- `--crate-name`,
  `--crate-dir` and `--scope` are required without `--crate`:
  the crate name,
  its repository-relative directory,
  and the scope of the commit subject.
- `--pin-file <Cargo.toml>`,
  repeatable,
  names a manifest that pins the crate exactly.
- `--check-bin <name>`,
  repeatable,
  narrows the check to those binaries.
- `--lock-dir <dir>`,
  repeatable,
  names a directory whose lockfile is refreshed after the edit.
- `--host`,
  `--memory-max`,
  `--cpu-quota`,
  `--tasks-max` and `--unit-name` are described under hosts.
- `--root <dir>` overrides the repository root,
  which is otherwise found by walking up from the package to the nearest `pnpm-workspace.yaml`.

## Dispatch command

```bash
node bin/dispatch-release.ts --crate <name> [--commit <sha>] [--dry-run --ref <branch> [--build-and-test-only]] [--repo <owner/name>] <from> <to> <note>
```

The command refuses what the workflow would refuse,
before it spends a run:
a crate that is not in the registry,
versions that are not release versions or are equal,
and a note that cannot be a commit subject for the crate's scope.
Then it fetches origin's default branch and settles the commit to release:

- `--commit <sha>`,
  7 to 40 hexadecimal digits,
  names it;
  the local default branch is not read,
  so what it holds and origin lacks does not matter;
- without it,
  the head of origin's default branch,
  fixed there and then as a commit,
  and refused while the local default branch holds commits origin lacks
  ("Unpushed commits").

It refuses,
before anything is written,
a commit that the default branch does not hold,
a commit older than the release steps of that branch
([`release-machinery-generation.json`](release-machinery-generation.json)),
a version that is on crates.io or has its release tag already,
and a release that goes to crates.io on top of a dependency that does not,
reading the manifests as the commit holds them.
The publish workflow,
its actions and its programs run as the released commit holds them,
so a commit from before a gate of the release would be published without it:
the generation is raised when such a gate is added,
and when the release job calls a program of the released commit differently,
because the job's steps come from the dispatched branch and the programs from the commit,
and a commit that holds an earlier one is refused.

Then it runs the crate's gate when it has one,
makes the branch `release/<crate>-<to>` at the commit
(for a dry run,
the two trial branches),
and runs `gh workflow run crate-release.yml` with the inputs as `--raw-field` arguments,
shows what `gh` printed,
and ends with `RELEASE STARTED <run URL>`.
The branch is made here,
with the token of the person who dispatches,
because GitHub refuses the token of a workflow job a new branch at some older commits
whose files under `.github/workflows` differ from those of the default branch
([record](../../../doc/troubleshooting/github-refuses-a-job-token-a-branch-at-an-older-commit-with-other-workflow-files.md)).
A branch a broken release left is deleted and made anew,
after the version was found unreleased and no publish run on it was found unfinished.
When `gh` prints no run address,
the command reads the newest run of the release workflow on the dispatched branch that the listing read before the dispatch did not hold,
says which run it found,
and shows the `crate-release-await` command that goes on waiting;
if none appears within the named bound it says that the run address is unknown,
never names an older run,
and shows both the listing command and the wait command.
If the listing read before the dispatch got no answer,
it says afterwards that the run cannot be told and shows the listing command instead of naming one.
When `gh` gives no answer to the dispatch,
the command never sends the dispatch again:
it says that whether the release workflow started is unknown,
reads the newest run it may have started on the dispatched branch that the earlier listing did not hold,
names that run or says that none new appeared within the named bound,
and shows the command that goes on waiting.
A dispatch whose answer names the run does no listing after it.
A refusal from `gh` still ends at once with `FAILED` and is not repeated.

### The dispatch gate of a crate

A crate whose registry entry names a `dispatchGate` gets one more check,
which is the last thing between the person and a run nothing can take back:
the command runs after every refusal that costs nothing,
from the crate's own directory,
with what this machine has and a GitHub runner does not.
The gate tests this checkout,
so the checkout has to hold exactly the commit released:
`HEAD` at it and no tracked file changed,
before the gate and after it.
Anything else is refused,
naming `git switch --detach <commit>`.
The dispatch prints `Waiting for <the command>` and hands the gate its own streams,
so everything the gate prints stays visible for as long as it takes;
when the gate exits nonzero the dispatch refuses,
shows the line that names the gate and its status,
and starts nothing.
A `--dry-run` skips the gate and prints that it did,
because a dry run runs nothing the gate's evidence would cover.
An alpha release skips it in a real run too,
and prints `no dispatch gate: ...` saying so,
so a dry run of an alpha claims no missing evidence it would have had
("What an alpha release leaves out").
An alpha therefore asks nothing of the checkout.
Only `monochromatic-git-policy-cli` names one:
`run_release_host_controls` of `package/git-policy/cli.container-tests`,
the btrfs controls that cannot run in the container gate
(`package/git-policy/cli/README.md`).

### Unpushed commits

A dispatch without `--commit` releases what the person sees as the default branch,
so a local default branch with commits origin lacks would publish old source under the new version.
Before anything else,
such a dispatch

1.  asks origin for its default branch with `git ls-remote --symref origin HEAD`,
    so no branch name is written into the tool;
2.  fetches that branch into `refs/remotes/origin/<branch>` with `git fetch`;
3.  runs `git merge-base --is-ancestor refs/heads/<branch> refs/remotes/origin/<branch>`:
    status zero means origin holds the local branch.

It refuses,
exits with status 1 and starts nothing when

- origin lacks commits.
  The message gives how many local commits origin lacks,
  the short hash and subject of the newest,
  and the two ways out:
  wait for auto-push,
  or run `git push origin <branch>`;
  then run the same release command again.
  Naming a commit origin holds with `--commit` releases it without the local ones.
- a step gave no answer (offline,
  no credentials,
  no `origin`,
  no local branch of that name).
  The message names the `git` call that failed and shows Git's own message,
  because publishing unchecked is irreversible.
  Fix the cause and run the same release command again.

Each `git` call is printed as a `$` line first.
With `--commit` only the first two steps run:
the named commit is released whatever the local branch holds.

## Await command

```bash
node bin/await-release.ts --crate <name> [options] <run URL or id> <version>
```

The command

1.  checks that the given run belongs to `crate-release.yml` before following anything,
    reading the workflow's name from GitHub's answer about the run:
    a run of another workflow ends at once with `REFUSED`,
    the workflow it belongs to,
    and a line saying `release.wait` takes the run the release command printed after `RELEASE STARTED`,
    found with `gh run list --workflow=crate-release.yml --limit=1`;
    then follows the release run to its own end,
    and never the exit status of a watcher:
    `gh run watch --exit-status` exits 1 both for a run that failed and for a failure of the watcher itself,
    which reported a release that passed as failed once
    (`doc/troubleshooting/gh-run-watch-exit-status-conflates-failures.md`).
    A run that ended with success passes and is reported as such;
    a run that failed stops the wait with `RELEASE RUN FAILED`,
    the job and the step that did not pass,
    and the `gh run view <id> --log-failed` command,
    because a failed release run starts no publish;
    a run that has not ended says which jobs it is still running and is looked at again,
    for a bounded number of looks;
2.  reads when the release run was created,
    from the same answer,
    and finds the publish run:
    the earliest manually started run of `cargo-publish.yml` on `release/<crate>-<version>` created at or after it
    and built from a commit whose `Cargo.toml` of the crate holds `<version>`,
    read with `gh api` at each candidate commit,
    oldest first.
    When no run matches,
    the last result lists every run seen and why it was passed over;
3.  follows the `cargo-publish.yml` run until every job that decides its release passed or one such job failed,
    then checks crates.io (unless the version never goes there) and the GitHub release for the expected assets,
    as the wait command does.
    As soon as every deciding job passed and the release has its files it exits 0,
    without waiting for the long checks beside the release:
    it prints the release and one line naming the checks still running with their link
    and the `crate-release-await --crate <name> --wait-for-checks <run> <version>` command that waits for them.
    A deciding job that failed ends the wait red at once,
    also while checks run.
    A long check that already ended red is named plainly in that line and does not fail the release.
    A run with no long check jobs is followed to its own end as before.
    A rehearsal publishes nothing:
    its publish run is looked for on `release/dry-run-<crate>-<version>`,
    crates.io and the release assets are not checked,
    and each of the two Git wrapper checks is named green,
    red,
    still going or not run.
    A crate whose registry entry has no `releaseChecks` has no such checks:
    GitHub lists them as skipped in its run,
    and neither a rehearsal nor a release names them.
    By default a rehearsal wait follows both checks to their end and is red when one is red or not run;
    `--no-wait-for-checks` ends it at the deciding jobs instead,
    as a real release wait ends by default.
    `--build-and-test-only` with `--dry-run` expects no checks and does not wait for them,
    as a rehearsal started with that word starts neither.
    `--dry-run` names the run as a rehearsal when its branch does not.
    While a deciding job is still building the wait keeps going,
    with a line per look naming the jobs it is still running,
    until the look limit.
    The flag `--wait-for-checks` waits for the long checks to end too.

### A job GitHub had no machine for

GitHub sometimes cancels a job because no hosted runner took it,
with the run then completed with failure and the jobs that needed it skipped.
The await command names each such job,
starts the failed part of the run again with `gh run rerun <run> --failed` and goes on waiting:

```text
cargo-publish.yml run <run>: GitHub had no machine for job build-binary (monochromatic-chromapm, aarch64-apple-darwin); starting the failed jobs again: gh run rerun <run> --failed
```

When a cancelled build job leaves its archive missing,
the release job also runs and fails,
because `create-release` and `create-release-alpha` both run with `!cancelled()`
and without a condition on the build job's result.
That failure follows from the missing machine:
the release action's annotation says `The archive <name> is missing from <folder>, so the release is not made. Its build job failed or uploaded nothing; run the failed jobs again.`
(`package/monorepo-task/core-exec/src/crate-github-release-step.ts:160`),
and the await command starts that release job again with the cancelled build job
when the named archive belongs to a build job of the same run that got no machine.
The command is where this is decided,
not a condition on the release job in the workflow,
because GitHub Actions cannot skip one matrix entry of a release job on a `needs` result:
a condition on the whole job would hold back the release of every crate in a run whose builds all passed,
and a skipped step inside the job would leave the job successful,
so `gh run rerun --failed` would not run the release step after the build it needed had succeeded.
Both `create-release` and `create-release-alpha` therefore keep their condition,
and the command reads the release action's annotation on each release job that failed.
A crate whose build and release jobs passed in the same run is untouched:
its release stays made,
and only the jobs that failed are started again.

It does so for the release run and for the publish run,
only when all of these hold:

- the run concluded `failure`,
  so a run a person canceled (conclusion `cancelled`) is left alone,
  also when one of its jobs was still waiting for a machine;
- every job that did not pass,
  a failed `merge-release` aside,
  either was cancelled,
  reports no step,
  and has GitHub's annotation `The job was not acquired by Runner of type hosted even after multiple attempts`
  (`gh api repos/{owner}/{repo}/check-runs/<job>/annotations`),
  or failed with that missing-archive annotation naming an archive of such a build job;
  so one job that ran and failed,
  one that was canceled while it ran,
  or a release step that failed for any other reason ends the wait as before.

Nothing is added to the time the wait allows:
the new attempt is followed with the looks the run has left (`--follow-attempts`),
and there is no separate limit on how often jobs are started again,
because each start uses at least one look.
GitHub's answer may still show the old attempt right after the rerun,
so the command reads the run's attempt number and ignores the old one.
When annotations cannot be read,
the next look asks again.
A wait that gives up,
because the looks are used up,
`gh run rerun` was refused or the annotations stayed unreadable,
says what it did and prints the line to go on by hand.
The wait command (`release.wait.commit`) does not start jobs again.

4.  yanks the crate's older versions on crates.io,
    for a version that went there
    ("Older versions are yanked").

It exits 0 only when every part succeeded,
and its last line names the release it found,
for example `PUBLISHED monochromatic-git-policy-cli-v0.6.1-alpha.9`.

Its publish check options (`--workflow`,
`--repo`,
`--attempts`,
`--poll-interval`,
`--follow-attempts`,
`--run-limit`,
`--tag-template`,
`--asset-template`,
`--user-agent`,
`--max-time`) are those of the wait command,
`--wait-for-checks` makes it wait for the long checks beside the release as well,
and `--no-wait-for-checks` leaves a rehearsal wait at the deciding jobs
while `--dry-run` names the run as a rehearsal
and `--build-and-test-only` expects no Git wrapper checks.

## Push command

```bash
node bin/push-release.ts --repo <owner/name> --branch <release branch> --scratch-dir <dir> [--commit-output <file>]
```

The release workflow runs this after the release command.
It reads the head commit of the checkout:
its parent,
which must be the only parent and is the commit named for the release,
its subject,
and the files it changes.
It writes a `createCommitOnBranch` GraphQL request that adds exactly those files,
with their whole contents,
on top of that parent,
and sends it with `gh api graphql --input`.
GitHub signs a commit made through that mutation,
which `main` asks for when it receives it by the merge.
The environment must hold `GH_TOKEN`.
A branch outside `release/` is refused,
so the command cannot write to `main`.

GitHub refuses the commit when the branch is no longer at that parent.
Only the release writes to its branch,
so the command sends nothing again:
it says that the branch moved,
pushes nothing and fails the run.
What `main` holds is never read.

On success the command appends `release_commit=<created commit>` to the file `--commit-output` names,
which the release workflow passes as `$GITHUB_OUTPUT`,
so its `publish` job hands the bump to `cargo-publish.yml`.

## Wait command

```bash
pants --no-pantsd run //package/crate-release/cli:release.wait.commit -- --crate-name <name> [options] <sha> <version>
```

The command waits for the publish workflow run of commit `<sha>` (a prefix of at least seven hexadecimal digits),
follows the run to its own end,
then checks crates.io for `<version>` (unless the version never goes there) and the GitHub release for the expected assets.
For a crate whose registry entry names no GitHub release,
it checks no release assets and exits 0 on the run and crates.io alone;
an unlisted crate keeps the asset check.
It is for a publish that something other than the release workflow started,
such as a push to `main`.
It prints

```text
cargo-publish.yml run 40991272842: completed with success
crates.io 0.4.3: 2026-10-30T02:26:00.989331Z
release monochromatic-git-policy-cli-v0.4.3 assets: ...x86_64-unknown-linux-gnu.tar.gz, ...
PUBLISHED monochromatic-git-policy-cli-v0.4.3
```

and exits 0 only when every named release job of the run passed,
crates.io has the version,
the release holds every expected asset
and no older version is left to yank
("Older versions are yanked"),
or,
for a crate without a GitHub release,
without the assets.
A run that has not ended is reported as such and looked at again:

```text
cargo-publish.yml run <run> is still going: build-binary (monochromatic-git-policy-cli, x86_64-unknown-linux-musl) (in_progress); waiting up to 40 minutes
```

A run that failed names the job and the step that did not pass,
for example `job publish-crate (monochromatic-git-policy-cli) concluded failure at step "Publish the crate"`.
The steps of the publish action are one step of its job to GitHub,
so the run's log says which of them failed.
Otherwise the report ends with `PUBLISH CHECK FAILED: ...` naming each reason,
and exits 1.
A run that is red only because a check job beside the release failed still passes this check and prints `PUBLISHED`;
its failed check jobs are named in the report.
A run with a failed named release job,
or an unfinished run,
does not skip the checks,
so the report shows everything that is and is not in place.
A crates.io check that did not happen (a failed `curl`,
or an answer that is neither the version shape nor the API's error answer)
is reported as `crates.io <version>: could not be checked: <reason>`
and `could not check crates.io for <version>: <reason>`,
never as an unpublished version;
only the API's own error answer reads as `not found`,
with its detail in the failure list.
The GitHub release is read through `gh api`'s REST route,
`repos/<owner>/<repo>/releases/tags/<tag>`,
rather than `gh release view`,
because `gh release view` reports a spent GitHub quota or server failure as `release not found`
when its draft lookup also finds no draft,
while `gh api` prints the REST answer's own HTTP status
(`doc/troubleshooting/github-release-transfer-quota.md`).
A 404 prints as `gh: Not Found (HTTP 404)` and a quota refusal as its HTTP 403 line.
When no run appears it prints the bound that was waited,
for example `within 15 minutes`,
and the last answer it got.

The runs are listed as JSON and filtered in code;
the hash is never placed in a `gh --jq` program.

### Older versions are yanked

Both wait commands do it,
as their last step:
once the named release jobs of the publish run passed,
crates.io has the version and the release holds its files,
every older version of the crate that crates.io still offers is yanked,
one after another,
the oldest first.
Then comes the `PUBLISHED` line.

```text
crates.io 0.2.2: 2026-12-17T21:39:16.000000Z
release monochromatic-jsonc-edit-v0.2.2: none, the registry names no GitHub release for the crate
yanked monochromatic-jsonc-edit 0.2.0
yanked monochromatic-jsonc-edit 0.2.1
PUBLISHED monochromatic-jsonc-edit-v0.2.2
```

- It needs a cargo login that may yank
  (`cargo login`,
  with a token of the yank scope).
  The publish workflow cannot do this step:
  crates.io takes no yank from the token of trusted publishing.
  So a release nobody waits for with one of these commands leaves the older versions on offer;
  running the command later yanks them.
- **Older** means a lower version number.
  A mend of an old line yanks nothing newer than itself.
- **A release candidate** leaves the newest stable version on offer and yanks everything else that is older;
  the next stable release yanks that one too.
  `cargo install <crate>` takes no candidate by itself,
  so without a stable version it would find nothing.
- **Nothing is yanked** when a check of the publish failed,
  for a version that does not go to crates.io,
  for a crate the registry does not list,
  and for one whose entry says `keepsOlderVersions`,
  which are `forbidden-strings` and `forbidden-regex`.
  Nor before the crates.io index offers the new version:
  the cache in front of the index may be ten minutes old,
  so the command asks again at the poll interval.
- What a yank does:
  the version stays on crates.io and a lock file that names it keeps working.
  A new project no longer gets it,
  nor does `cargo install` without `--locked`.
  `cargo yank --undo --version <version> <crate>` takes it back.
- **A crate that pins the yanked version** can be taken only with a lock file until it is released again itself.
  Our crates pin each other,
  and both sides are kept up to date:
  release each crate the command names next.

  ```text
  monochromatic-file-enforcer 0.1.2 still asks for monochromatic-jsonc-edit =0.1.3, which is yanked now, so cargo takes it only with a lock file that names that version. Release monochromatic-file-enforcer next, so that it asks for monochromatic-jsonc-edit 0.2.2
  ```

- **crates.io limits yanks** to a burst of a hundred for each account and then one a minute.
  The command waits as long as the refusal says,
  at most two hours in one run.
- When cargo cannot yank,
  the command says what cargo said and which versions are still on offer,
  prints `YANK FAILED` instead of `PUBLISHED` and exits 1.
  The release itself is out;
  running the command again yanks the rest.

### Asking GitHub

Both commands ask GitHub's REST API with `gh api`:
the runs of a workflow,
the run,
the jobs of its latest attempt,
and the release.
An account gets a fixed number of requests an hour,
shared by everything under it,
and on 2026-12-25 they were used up and every program that needs GitHub stood still.
So:

- they look once a minute by default;
- each read after the first carries the `ETag` of the last answer in `If-None-Match`,
  and GitHub does not count an answer `304 Not Modified` against the hour
  ([GitHub documents conditional requests][conditional-requests]);
- a request refused because a rate limit is reached
  (status 403 or 429 with `x-ratelimit-remaining: 0`,
  or with a `retry-after` header) is waited out until the time the refusal's own headers name,
  and made again.
  This takes no look from the wait's bounds and is no failure of the release.
  `gh api rate_limit` is not asked:
  on 2026-12-25 it showed a number unlike the one in the refusals;
- a read that got no HTTP answer,
  such as a timeout or a dropped connection,
  is asked again after a pause that doubles,
  within the named total bound,
  and a failed answer with an HTTP status or a refusal is not asked again.
  When the bound ends without an answer the wait says the run's state is unknown and prints the `crate-release-await` command that goes on waiting;
- only a read,
  a `gh api` call with no `--method=` argument,
  is asked again after a lost answer.
  A write that changes something,
  such as a POST,
  a DELETE or a PATCH,
  whose answer was lost is sent once,
  and its failed answer goes back to the caller as it is,
  because GitHub may have done the work.
  The callers that start or cancel runs and make or move branches then say that whether the work happened is unknown,
  never that nothing happened.

### Wait options

- `--crate-name` is required.
- `--workflow <file>` (default `cargo-publish.yml`) and `--repo <owner/name>` (default:
  read by `gh` from the working directory,
  which is the repository root).
- `--attempts <count>` (default 15),
  `--poll-interval <seconds>` (default 60) and `--run-limit <count>` (default 10) bound the wait and each listing;
  the defaults wait at most 15 minutes for a run to appear.
- `--follow-attempts <count>` (default 40) and the same poll interval bound how long one run is followed to its end,
  so the defaults follow one run for 40 minutes.
  Raise it for a crate whose archive build is slower than the two releases measured on 2026-11-11,
  which took 4 minutes 38 seconds and 7 minutes 28 seconds.
- `--tag-template <text>` (default `{crate}-v{version}`) and `--asset-template <text>`,
  repeatable (default the `x86_64`
  and `aarch64` Linux tarballs,
  `{crate}-{version}-<target>.tar.gz`,
  and for a release that holds the source package `{crate}-{version}.crate`).
  Templates must hold `{version}`.
  Giving any `--asset-template` replaces the default list;
  to require the checksums file as well,
  repeat both default templates and add `--asset-template '{crate}-{version}-sha256sums.txt'`.
- `--user-agent <text>` (default `crate-release-check`) and `--max-time <seconds>` (default 30) shape the crates.io
  request.
- `--root <dir>` as for the release command.

## Source layout

- `bin/` holds the executables:
  `release.ts`,
  `dispatch-release.ts`,
  `prepare-release.ts`,
  `push-release.ts`,
  `merge-release.ts`,
  `await-release.ts`,
  `wait-publish.ts`,
  `detect-publish-state.ts` and `write-workflow-crate-lists.ts`.
  They only read the process state and spawn;
  they hold no logic.
- `src/` holds the pure builders and parsers,
  each with a unit test:
  the reader of a run's own answer,
  which is the only verdict a wait accepts
  (`run-outcome.ts`,
  tested against the answers of real runs recorded under `src/fixture/`),
  version and name validation (`version.ts`,
  `validate.ts`),
  the registry (`crate-registry.ts`,
  `crate-publish-settings.ts`,
  `registry-field-readers.ts`),
  the jobs of a publish run
  (`publish-plan.ts`,
  `publish-legs.ts`,
  `publish-order.ts`,
  `workflow-crate-lists.ts`),
  the manifest edits (`manifest-edit.ts`,
  `dependency-pin-sites.ts`,
  `toml-line.ts`),
  the commit message (`commit-message.ts`),
  the commit request of the push command (`commit-request.ts`),
  the program arguments (`release-steps.ts`,
  `service-arguments.ts`,
  `contents-arguments.ts`),
  the result parsing and formatting
  (`publish-results.ts`,
  `run-results.ts`),
  and the option parsers (`release-options.ts`,
  `dispatch-options.ts`,
  `prepare-options.ts`,
  `push-options.ts`,
  `await-options.ts`,
  `wait-options.ts`).
- The release of a named commit:
  `release-guard.ts` asks whether a commit and a version can be released,
  `release-branches-prepare.ts` makes the branches,
  `release-branch-names.ts` names them,
  `release-refs.ts` holds the calls about branches,
  tags and commits,
  `release-run-guard.ts` with `release-run-guard-step.ts` refuses a publish run that is not the named commit plus the bump,
  and `release-merge.ts` with `release-job-results.ts` and `release-merge-commit.ts` merges the bump.
- `crates-io-version-label.ts` gives a version its label and says whether it goes to crates.io,
  `crates-io-dependency-check.ts` refuses a crates.io release whose dependencies do not,
  `detect-publish-state.ts` decides the state of every crate of the registry for the workflow's one `detect` job,
  with the rules of a push in `detect-publish-push.ts`,
  and `crates-io-label-gate-workflow.unit.test.ts` checks that one job,
  that every crates.io step of the publish action is gated on the crate's own decision,
  and the names it declares against the names the workflow reads
  (`workflow-text.ts` holds the readers of workflow files that the workflow tests share);
  `detect-publish-state.unit.test.ts` runs the program the job runs for alpha,
  beta,
  rc and plain versions.
- `origin-containment.ts` builds the `git` calls of the origin check,
  parses origin's default branch and writes the refusals;
  `origin-branch-fetch.ts` fetches a branch for a named commit.
- `release-run.ts`,
  `dispatch-run.ts` with `dispatch-gate.ts`,
  `push-run.ts`,
  `await-run.ts`,
  `wait-run.ts` and `yank-older-versions.ts` (which reads the index through `older-versions-on-crates-io.ts`) orchestrate through injected readers,
  writers,
  program runners and sleepers,
  so tests drive them without touching a file,
  a network or a real program.
  `stand-in-runner.ts` answers program calls from a test's table,
  with `gh` answers captured on throwaway branches
  (`fixture/gh-answers-about-release-branches.json`).
  `cli.unit.test.ts` starts the real executables with stand-in `cargo`,
  `git`,
  `gh`,
  `curl` and `systemd-run` programs in the fixture's `.cache/chromapm-bin`
  exposure directory and first on the search path,
  in a disposable directory under `<home>/temp/agent`.
  `program-executable.ts` resolves each program from the checkout's own
  `.cache/chromapm-bin` exposure directory and the system program directories,
  never from the runner's `PATH`;
  `node` resolves to the running executable.
- `release-workflow.unit.test.ts` reads the workflow files and the repository:
  it compares the `crate` choices of `crate-release.yml` with the registry and with `cargo-publish.yml`,
  checks that each registry entry names real manifests,
  an exact pin at the crate's current version and the files a release commits,
  and keeps the workflow within the repository's shell budget and permission rules.
- No program is started through a shell.
  The only shell-facing text is the `$ ...` line printed for people,
  and it is built with `shellQuote`.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one of the run tasks with `pants --no-pantsd run //package/crate-release/cli:<task> -- ...`:
`release` dispatches,
`release.wait` follows a release,
and `release.wait.commit` waits for the publish run of a commit.
`release.run` and `release.push` are `adhoc_tool` targets that take no command-line arguments through Pants;
the release workflow runs their programs as `node bin/release.ts` and `node bin/push-release.ts`.
The package's Pants declarations mark `test.unit` workspace and session and
pass the repository environment names to the release tasks.

## Owner answers of 2026-11-10

- Asked whether the publish job's build guard on unit tests that read built output (issue 1658) should land now,
  the owner answered at 2026-11-10T09:48:06-05:00:
  "Hold until Pants (Recommended)".
  Branch `fix/pnpr-open-issues` stayed unmerged and issue 1658 stayed open until 2026-12-19.
  On 2026-12-19 the owner called that premise "invalid under our model"
  and chose "Remove guard and build steps (Recommended)";
  issues 1658 and 6637 were closed as not planned
  (`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
  section "Unit tests read the build,
  and a test task builds nothing").
  The guard and the test-task build steps it held are removed.
- Asked how the publish job should tell that a package has a build (issue 1267),
  the owner answered at 2026-11-10T08:13:03-05:00:
  "Parse the task file properly".
  So the job reads the task file with the repository's parser rather than matching text.


[alpha-143-run]: https://github.com/Aquaticats/Monochromatic/actions/runs/51730315635
[token-trigger-rule]: https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow#:~:text=events%20triggered%20by%20the%20GITHUB_TOKEN%20will%20not%20create%20a%20new%20workflow%20run
[conditional-requests]: https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api#use-conditional-requests
