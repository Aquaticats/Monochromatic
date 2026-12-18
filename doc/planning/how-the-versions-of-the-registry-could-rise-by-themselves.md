# How the versions of the registry could rise by themselves

Status:
written 2026-12-17T10:48:58-05:00 as a proposal for the owner,
and decided by the owner the same day in favor of Way 1 "Only on main".
The implementation is the opt-in `mono/changed-package-version-bump` policy,
which stays off until the coordinating session enables it after a wrapper release.
The measurements here are the proposal's own Git history measurement and anonymous registry reads;
not reviewed by another vendor.

The owner decision of 2026-09-14 in [`doc/decision/private-npm-registry.md`](../decision/private-npm-registry.md)
stands until changed:
"Versions change only by manual bumps".
The planning record behind it
([`doc/planning/private-npm-registry.md`](private-npm-registry.md),
"Change detection") quotes the choice:
"a package republishes only when its `package.json` `version` changes by a manual bump
(hand edit or changesets);
CI on `main` publishes every version the private registry lacks."
It records that the owner chose this over CI-computed snapshot versions and committed automatic bumps,
knowingly dropping "every change is reflected".
This proposal asks the owner to weigh the cost of that choice again.

## What the owner decided on 2026-12-17

Way 1:
the Git wrapper raises a version in the same commit that changes the package
([the decision](../decision/private-npm-registry.md),
section `A version rises at once when a change lands`).
The ranking of this page put Way 4 first.

## Who installs from the registry today

The known consumer is the owner's public repository `Aquaticat/labwc-config`.
It scopes `@monochromatic-dev` to pnpr in its `.npmrc`
and exempts the scope from Deno's one-day minimum dependency age
([`doc/handover/leave-bazzite-cachyos-btrfs.md`](../handover/leave-bazzite-cachyos-btrfs.md),
"Lint and TSDoc tooling for labwc-config").
The packages that repository imports resolved from an empty Deno cache
and its tests passed on 2026-09-15,
as the handover records.
The registry decision names the same consumer
and the install environments the owner chose on 2026-09-14:
the owner's development machine,
GitHub Actions CI,
and another owner machine such as `m1`.
Reads are anonymous,
so anyone who adds the scope route can install,
but no other consumer is recorded.

No package in this repository installs from pnpr.
Workspace packages import each other through `workspace:*` links and `/ts` source exports;
the pnpr README documents the route for outside consumers only.
A test or build in this repository therefore cannot notice that the registry is stale.
An open issue filed on 2026-12-17,
[#7023](https://github.com/Aquaticats/Monochromatic/issues/7023),
reports another consumer-visible defect:
`config-rolldown` installed from the registry cannot be used,
because its published `exports` point only at TypeScript source.
That is a selection and packing defect rather than version staleness,
but it is what a consumer meets today
and the next catch-up publish would publish that package again.

What a consumer notices is that installing a package still gives the last version
that somebody wrote into its manifest.
Anonymous packument reads on 2026-12-17 confirmed this for samples:
`@monochromatic-dev/or-throw-core` offers only `0.0.1`,
`@monochromatic-dev/config-typescript` only `0.0.5`,
and `@monochromatic-dev/logger-core` `0.4.6` and `0.5.0`.
The code behind those numbers is old:

- `@monochromatic-dev/or-throw-core@0.0.1` predates
  `8c9c7456d5f` ("accept functions carrying iterator protocol symbols"),
  `f53fce87a1e` ("require callable iterator protocol methods")
  and `fc46ccd063a` ("reject non-plain objects in getSize").
- `@monochromatic-dev/config-typescript@0.0.5` predates the changes to
  `package/config/typescript/tsconfig.options.json`
  that spell `${configDir}` in `exclude`
  and put `tsBuildInfoFile` outside `dist/final`;
  a consumer extending `0.0.5` still gets the old options.
- `@monochromatic-dev/logger-core@0.5.0` was bumped on 2026-12-17T01:49:03Z
  and still predates later mends such as `f7f9fc1a246`
  ("a rejecting flush hook no longer retires its sink") and `6bca8d4683e` ("own a stderr sink").

The stale set today is 148 of the 151 packages that `package/config/pnpr/config.yaml` lists,
measured 2026-12-17.
For each package I compared `origin/main` with the last commit in the current
path's history that introduced or changed the `version` line in its manifest.
Git's path history for a moved package begins at the move,
so for a moved package that commit can be the move rather than the original version bump,
and the count is a lower bound.
Following renames for one sample,
`@monochromatic-dev/or-throw-core`,
puts its version line at `caf0e2b56ef` on 2026-05-10,
not the 2026-10-29 path-history commit.
The three current packages
(`config-rolldown`,
`i18n-compose-core`,
`watch-restart-cli`) are the ones bumped at 2026-12-17T10:00:41-05:00 in `6697133f57a`.
The other 148 have at least one file changed after that baseline;
28 of those current paths date from July 2026 (`2026-07-15`,
`2026-07-16` or `2026-07-27`),
and their version lines are older.
Of the 148,
146 have a changed source,
asset or manifest file,
while `fs-path-core` and `null-record-core` changed only a README and a test file,
so the first step's reason to bump those two is file-level parity and ripple rather than a code mend.

## What stands there already

### The dependent bump rule

`mono/dependent-version-bump` is enabled at `error` in `monochromatic-git-policy-cli.config.jsonc`.
The implementation is the Rust crate `package/dependent-version-bump-check/core-rust`
and its policy entry point in
`package/git-policy/cli/src/running_every_check_in_order/checking_version_bumps_in_a_commit/`.
It reads the publishable names from `package/config/pnpr/config.yaml`,
compares each manifest's candidate `version` with `HEAD`,
and walks edges from `dependencies`,
`peerDependencies` and `optionalDependencies`,
plus `devDependencies` imported by non-test source under `src/`.
When a manifest version rises,
it patches every publishable dependent by patch from the whole transitive closure,
in the same commit,
and writes matching worktree copies when they still equal `HEAD`.
The `changeset:version` root task calls the same fix outside the wrapper.

With little work this rule is the bump and ripple engine of any way that keeps a version number in the repository:
it already has the content seam
(`tracked_paths`,
`candidate_bytes`,
`base_bytes`) on which a content-change predicate can sit,
and the way that lands a version bump gets the dependent ripple without a second graph.

### Changesets

`.changeset/config.json` sets `access: public`,
`baseBranch: main`,
`updateInternalDependencies: patch`,
and `format: false`;
its `ignore` list has 39 package names.
Thirty-eight of the 151 published packages are on that list,
all 38 of them public packages not yet cleared for npmjs release;
the other 111 published packages have `"private": true` and are not on the list.
One further entry is `@monochromatic-dev/git-policy-cli`,
which is private and not among the 151,
although `.changeset/README.md` says private packages need no entry.
The installed `@changesets/cli` 3.2.0 and `@changesets/config` 4.1.0 support
`privatePackages.version` and `privatePackages.tag`,
both false by default,
so private packages can be versioned by changesets when that flag is turned on.
`package/config/pnpr/README.md` and `.changeset/README.md` describe the current flow:
a changeset file names package names and `patch`,
`minor` or `major`;
`mise run changeset:version` runs `changeset version`,
the dependent bump fix,
and `pnpm install --lockfile-only`.

With little work `.changeset` could carry declarations of a change's effect
and its changelog for the 111 private packages.
The 38 ignored public packages still need a separate declaration path,
or deleting them from `ignore`,
which would also make them part of the public npmjs release flow.
The existing changesets action opens or updates one Version Packages pull request
and does not merge it,
so its cadence is the owner's merge cadence,
not an automatic clock.

### The npm release workflow

`.github/workflows/npm-release.yml` runs on pushes to `main`
whose paths touch `.changeset/**`,
package manifests,
changelogs or the workflow itself.
It runs the changesets action's `version` job,
which calls `task-run changeset:version`
and opens or updates the `chore(*): version packages` pull request.
It holds no pack or publish job.
Public npmjs publishing is the separate hand-started `.github/workflows/npm-publish.yml`,
which builds and tests one package,
packs it,
inspects and smoke-tests its tarball,
and publishes with npm trusted publishing.
The pnpr publisher runs from a different workflow and a different OIDC trust,
so npm-release neither publishes to pnpr nor triggers pnpr publishing by itself.
With little work its `version` job pattern and `changeset:version` task can be reused by a pnpr release job,
but the workflow's scope and human merge gate stay as they are.

### The daily update

`package/monorepo-task/core-exec` owns the daily update,
installed as the user timer `toolchain-daily-update.timer`
and run by `mise run chromapm:update:daily`.
It runs ordered groups of steps over owned files,
restores a failed group's files,
commits what changed with the group's subject,
runs package checks after commits,
and reports to the owner.
Its groups today update the repository toolchain,
the machine-global toolchain,
and the pnpm and Cargo dependency locks.
It runs on this machine in the main checkout,
not in GitHub Actions.
With little work a weekly group could run a pnpr version bump task and commit it
through the same commit and restore machinery,
with the week chosen by a clock check;
the cost is that it depends on the owner's machine and main checkout being awake,
though the timer is `Persistent=true`.

### The pnpr publisher

`.github/workflows/pnpr-publish.yml` runs `task-run //package/config/pnpr:publish`
on pushes to `main` that change a manifest,
`package/config/pnpr/config.yaml`,
the publisher source or the workflow.
`package/config/pnpr/src/publish-missing-versions.ts` reads the trusted names,
reads each package's published versions anonymously,
plans every current manifest version that pnpr lacks,
probes trust before building,
builds and packs each package,
rewrites the packed manifest,
and publishes in dependency order with `latest` moving only forward.
A version already published is never overwritten.
The workflow has `workflow_dispatch` with `only`,
`verify_image` and `rebuild_check`,
and a `pnpr-publish` concurrency group with `cancel-in-progress: false`.
With no further work it publishes the missing version of every package whose manifest version changes in a commit:
that already serves every way that lands a bump commit.
For a way that keeps no version in the manifest it needs a new trigger on source changes,
a way to decide what changed without a recorded number,
a rewritten version in the packed manifest,
and the dependency rewrite that a version bump normally carries;
that is the largest change of the four.

## How the counts were measured

Window:
`origin/main` from 2026-11-17T10:10:28-05:00 to 2026-12-17T10:10:28-05:00,
30 days,
at tip `fde4aec57e7`.
All counts come from `git log` over that window and the 151 names in `package/config/pnpr/config.yaml`.

"Built content" in the main count is a change to a non-test source file under a published package's `src/`,
a top-level source file,
or a source asset;
test files,
documentation,
build configuration and `package.json` are excluded.
Counting every `package.json` change as well gives an upper bound
that includes two repository-wide metadata sweeps
(`9bd54516b09` on 2026-11-25 for `repository` and `homepage`,
and `8e9698a252f` on 2026-12-15 for `license`),
so the source-only count is the conservative one used in this proposal.

The ripple graph is a small reimplementation of the policy's edge rule
(runtime fields plus `devDependencies` imported by non-test `src/` source);
the crate's declared planner was not run on a scratch repository.
The reimplementation gives 19 direct dependents for `or-throw-core`,
the same number the decision's 2026-09-15 runner evidence records for that package;
the rest of the graph is unverified against the crate.
Over the window's source changes it reaches 136 directly changed packages
and 143 packages when dependents are included;
with every manifest change counted it reaches 149 directly changed packages
and 151 with dependents.

Totals on `main`:

- Commits in the window:
  28,874,
  which is 6,737.3 per week at the 30-day pace.
  That count includes merge commits;
  the built-content counts in the list come from commits that list changed files.
- Commits touching any file of a published package:
  2,670.
- Commits changing built content:
  1,417,
  which is 330.6 per week.
- Direct package bump events:
  1,597,
  which is 372.6 per week;
  the largest number of direct packages in one commit is 17.
- Direct plus transitive dependent bump events:
  7,671,
  which is 1,789.9 per week.
- With every `package.json` change counted as built content:
  1,506 commits (351.4 per week),
  1,969 direct events (459.4 per week),
  and 8,404 ripple events (1,960.9 per week).

For a weekly batch I took the four complete seven-day weeks in the window.
Their committed source-change counts were 127,
297,
268 and 98;
their direct package counts were 8,
32,
34 and 24;
their published package counts including dependents were 26,
51,
52 and 53.
Their average is 197.5 commits,
24.5 direct packages and 45.5 published packages a week.
The two days from 2026-12-15T15:10:28Z to the window end held 627 source-changing commits,
125 direct packages and 139 ripple publishes;
that burst is why the 30-day rate of 330.6 commits a week is higher than the four-week average.

## The ways

### Way 1: every change of built content raises a patch when it lands

**How it works.**
A commit-time policy in the Git wrapper detects which publishable packages
have changes to the tracked inputs of their built and shipped content in the candidate tree,
raises each one's `version` by patch in the same commit,
and lets `mono/dependent-version-bump` raise the transitive dependents.
The publisher workflow already triggers on manifest changes and publishes every missing version.
A manual minor or major bump by the author is respected,
not lowered.
An author who changes a package without touching built content does not raise it.

**What it writes and where.**
The policy writes the `version` line in `package/*/*/package.json`
for each changed package and each dependent,
in the change's own commit,
and the wrapper installs the same bytes in the worktree.
No other repository file changes.
The registry receives the resulting versions from the existing publisher.

**What a reader of a version learns.**
A higher patch number means that some content of that package changed.
It does not say what changed,
whether it is a fix,
or whether it breaks an importer;
`git log -- package/<category>/<name>/package.json` finds the commit that set the number,
but there is no changelog in the package.

**A change that breaks somebody.**
It ships as a patch unless the author raises the version by hand before committing.
Nothing in the new policy distinguishes a break from a fix.
A consumer whose range admits the next patch can receive a breaking change without a signal.

**Commits and publishes in a week.**
The bump adds no commit:
it rides the 330.6 commits per week that already change built content,
and the total commits on `main` stay at 6,737.3 per week.
It publishes 372.6 directly changed package versions per week
and 1,789.9 versions per week when the existing dependent ripple is included.
With every manifest change counted,
the figures are 351.4 commits carrying a bump,
459.4 direct publishes and 1,960.9 ripple publishes per week.

**Two changes land at once.**
Two branches cut from the same base that both change one package both compute the same next patch version,
for example both raise `0.0.1` to `0.0.2`.
After one merges and publishes `0.0.2`,
the other merge either conflicts on the version line or keeps `0.0.2`,
and the publisher sees `0.0.2` already present and publishes nothing,
so the second change's content can sit on `main` without ever reaching a version.
Two changes on one package landing in sequence each get their own version,
but if the first publish run fails,
the later run publishes only the newest manifest version,
so the intermediate version never appears;
the newest content still carries both changes.

**What rules it out or limits it.**
The policy crate's seam reads tracked paths and their bytes and starts no process
(`package/dependent-version-bump-check/core-rust/README.md`),
so a commit-time rule tests changed built inputs,
not actual built output.
Hashing real built bytes would need a build after landing in a CI workflow,
which is a second commit or a publish-time decision rather than a rule of the change's own commit.
The publish volume is the largest of the ways:
about 1,790 builds and publishes a week instead of about 46.
The parallel-branch version collision loses a publish unless merge handling
re-bumps when the target version is already taken,
and that check has to read the registry or the merged branch history.
Every built-content commit pays a policy pass over changed packages and their dependency graph,
and the repository version stays the only record of what is published.

### Way 2: the publisher raises the version at publish time, and the repository keeps no number

**How it works.**
`package.json` versions in the repository never change for pnpr packages
or stay at a baseline.
The publisher detects which packages have different built content from what the registry already holds,
computes the next patch from the registry's `latest` for each changed package,
rewrites the packed manifest's `version` before upload,
and rewrites the packed dependency ranges of dependents to the versions it just published.
It must also widen the workflow trigger from manifest paths to package source paths,
or run on a schedule,
because a manifest-only push filter never sees an ordinary source change.

**What it writes and where.**
The repository receives no version commit and no manifest edit.
The only durable result is the new versions and tarballs in pnpr.
Detecting change without a version in the repository needs either rebuilding and
hashing all 151 packages against the registry's latest tarballs,
or keeping a separate content fingerprint somewhere outside the repository or in a workflow artifact;
that fingerprint is still stored state,
even though it is not a version number.

**What a reader of a version learns.**
Only that a newer patch exists on the registry.
A checkout at a commit carries the same manifest version before and after a publish,
so the version in a lockfile does not identify a repository commit or a reproducible source state.
There is no changelog and no semver signal.
The registry's publish time is the only link back to history.

**A change that breaks somebody.**
There is no repository declaration to raise a major or minor version,
so every change is a patch unless the publisher is given another signal.
A break reaches consumers as a patch.

**Commits and publishes in a week.**
The mechanism adds no repository commit;
the 6,737.3 commits per week on `main` are unchanged.
If the workflow triggers on each source-changing push,
it publishes at the source-change pace:
372.6 directly changed versions per week,
or 1,789.9 with dependent rewrites,
because every dependent whose packed range must name a new dependency version needs a new tarball and version too.
If it runs on a batch schedule,
the publish count falls toward the four-week average of 45.5,
but the content comparison still has to look at every changed package.

**Two changes land at once.**
Two pushes before a run finishes both read the same registry `latest` and can compute
the same next version for different content;
published versions are immutable,
so one upload is refused or overwritten is not allowed.
With content comparison a later run can fold both changes into one newer version,
but the first change has no version of its own.
Detection by commit range loses a failed run's changes on the next run,
because that range starts at the push after the failure.
The current workflow serialises one run at a time,
but it has no lock that makes reading `latest`,
building and publishing one transaction.

**What rules it out or limits it.**
It removes the only map from a registry version to a repository state,
and it moves both content-change detection and the dependent ripple out of the
crate that owns the ripple rule into the publisher.
It needs new state for change detection and a wider workflow trigger,
so it is not a small extension of what stands in `package/config/pnpr`.
The planning record's Change detection entry says the owner chose manual bumps
over CI-computed snapshot versions and committed automatic bumps,
knowingly dropping "every change is reflected";
it records no separate stated reason beyond that choice.

### Way 3: a run once a week raises what changed

**How it works.**
A weekly task compares each published package's current tracked inputs
with the tree at the commit that last set its current manifest version.
Every package with a difference gets a patch bump,
and the existing dependent rule adds the transitive dependents.
A single version commit lands on `main`
(or the existing publisher-style pull request is merged),
and the existing publisher publishes every missing version.
The comparison needs no stored marker:
after the bump commit,
that commit is the new baseline,
so a missed week is caught up by the next run.
The weekly clock can be a scheduled GitHub workflow that commits or opens one pull request,
or a new group in the daily update gated to a weekday on this machine.

**What it writes and where.**
One commit writes the `version` lines of the packages whose tracked inputs changed
and of their dependents in `package/*/*/package.json`.
No changeset or declaration files are added.
If it runs through the daily update,
the daily update's commit machinery writes the commit and reports its checks;
if it runs in GitHub Actions,
it must be allowed to commit to `main` or open a pull request that a person merges.

**What a reader of a version learns.**
A higher version means the package's tracked inputs changed in that weekly batch.
The number does not say which change,
whether it was a fix or a feature,
or whether it breaks an importer;
the weekly version commit lists the bumped packages and their source history.

**A change that breaks somebody.**
It is a patch.
A person who knows a change is breaking can still raise the manifest by hand before the weekly run,
and the weekly run should keep that higher version,
but nothing records why the level is higher.

**Commits and publishes in a week.**
One version commit per week when anything changed (zero when nothing did;
every week of the measured window had changes).
The four complete weeks in the measured window published 26,
51,
52 and 53 package versions including dependents,
an average of 45.5;
the two days from 2026-12-15 reached 139.
That is one publisher workflow run after the weekly commit instead of one after each change.

**Two changes land at once.**
Both changes are in the same weekly batch;
one package receives one patch bump and one published version containing both,
so no two version bumps race.
If a change lands while the weekly run is reading or writing its commit,
the run's manifest write can conflict or miss that change until the next week unless
it re-reads before committing or retries on the push;
a single run at a time,
enforced by workflow concurrency or a lock,
keeps two weekly runs from choosing the same next version.
The first commit after a manual bump sees the new baseline.

**What rules it out or limits it.**
The tree comparison is a proxy for built content:
it counts a change to any tracked file in the package,
including a README or a test,
and cannot see a change outside the package directory that a build reads.
Hashing real built bytes every week means building all 151 packages every week.
Freshness is at most one week,
the version has no semantic level and there is no changelog per package,
and it relies on a clock that must keep running and land a commit on `main`.
It is the smallest addition to what exists:
the bump can reuse the dependent-bump fix,
and the publisher needs no change.

### Way 4: a change names its own effect

**How it works.**
Every commit that changes a publishable package's built content carries a
declaration naming each affected package and its level
(`patch`,
`minor` or `major`) plus a short summary,
in changeset file format.
A release run at a chosen interval reads all pending declarations,
takes the highest level per package,
bumps its manifest,
runs the existing dependent rule for dependents,
writes a changelog entry from the summaries,
removes the consumed declarations,
and lands one version commit.
A guard at commit or push time refuses a built-content change with no declaration,
or names it for a person.
The conventional commit type alone is not enough for this repository's history:
the measured window contains many `refactor`,
`test`,
`docs`,
`style`,
`chore`,
`ci` and `Merge` subjects,
as well as a type that covers many packages at once,
so the declaration file is the part that names each package's level.

The existing changeset files and parser can hold the declaration format,
but `.changeset/config.json` cannot serve all 151 unchanged:
38 of the 151 are on its `ignore` list as public packages not cleared for npmjs,
and 111 are private and need `privatePackages.version: true`.
A separate declaration folder or config for pnpr,
or clearing those public entries from the npmjs ignore list,
is part of this way's cost.

**What it writes and where.**
The declaration file is written in the change's own commit,
under the declaration directory,
and the release commit writes the `version` lines,
a changelog for each bumped package,
and removes the consumed declaration files.
The publisher then publishes the missing versions.
The release commit can land on `main` directly from a scheduled job,
through the daily update,
or as a pull request the owner merges.

**What a reader of a version learns.**
The major,
minor or patch position is the declared effect:
a major change is one the author called breaking,
a minor adds something,
a patch fixes something.
The changelog names the summaries and commits in that version,
and the version commit groups the declarations together.

**A change that breaks somebody.**
The author declares `major` (or the repository's 0.x equivalent),
and the guard makes the declaration part of the change,
so a break is visible before a release.
An author who forgets the declaration is stopped or warned,
depending on how the guard is set;
if the guard defaults to patch,
the break again ships as a patch.

**Commits and publishes in a week.**
The declaration rides the change commit,
so it adds no commit of its own per change.
With a weekly release run,
one version commit per week and an average of 45.5 published versions per week
including dependents in the four complete weeks,
the same volume as Way 3.
If the owner merges a Version Packages pull request after every change instead,
the release commit count rises to one per changing commit,
330.6 per week,
and publishes return to 1,789.9 per week with the ripple.
The existing changesets action would also update its pull request branch on each changeset push,
which adds branch commits but no main commits until merge.

**Two changes land at once.**
Each change adds its own declaration file with a unique name,
so two branches merge without touching the same manifest version line.
The release run reads both declarations,
takes the highest level for a package that both name,
and raises it once with both summaries in the changelog.
A change that has no declaration is caught by the guard before it lands.
Two release runs at once need one lock or one workflow concurrency group;
the second sees the declarations already consumed and does nothing.

**What rules it out or limits it.**
It requires every author and agent to write a declaration whenever built content changes,
and a guard that enforces or defaults it;
a commit-time guard can test tracked paths only,
so it cannot prove the declaration covers a build output a generated file changed.
That is the most process work of the ways:
the repository makes hundreds of source-changing commits in a week,
many with broad scopes.
The changeset ignore list and the public npmjs release flow need reconciling before
`.changeset` can hold all 151 packages.

## Ranking

Ranking:
Way 4 > Way 3 > Way 1 > Way 2,
because each adjacent pair differs as follows.

- Way 4 over Way 3:
  both land one version commit a week and publish about the same 45.5 versions a week,
  but Way 4's version level says whether a change is patch,
  minor or major,
  it keeps a changelog per package,
  and it gives a breaking change a place to be named;
  Way 3 cannot tell a break from a fix.
  The cost is the declaration burden and the guard.
- Way 3 over Way 1:
  both publish every changed package with the existing ripple rule,
  but Way 3 publishes about 46 versions a week against about 1,790,
  and it lets two branch changes reach one batch without choosing the same next patch;
  Way 1 is fresher and puts every change in its own version,
  at about 39 times the build and publish volume and with a lost-update risk between branches.
- Way 1 over Way 2:
  both publish at the change pace with similar volume,
  but Way 1 keeps the version in the repository,
  maps it to the commit that set it,
  and reuses the existing dependent rule and publisher trigger;
  Way 2 removes that map,
  needs content fingerprints or full rebuilds to detect change,
  and moves the ripple into the publisher.

If immediate freshness matters more than volume,
Way 1 moves ahead of Way 3.
If the author burden of declarations is not acceptable,
Way 3 is first.

## What the first step does with the 148 that wait now

Done on 2026-12-18:
measured again that morning,
73 packages had changes after their version line,
118 with their publishable dependents.
After `main` had raised 12 of them under the new policy,
merge `f55535de0e3` (05:21:28 -05:00) raised the other 106 by one patch,
prepared in five dependency-order waves whose every package passed the publisher's build,
pack,
install and run checks first.
Publish run 50275150375 succeeded,
and the registry then served `main`'s versions
(`logger-core` 0.5.2,
`test-harness-core` 0.0.5,
`monorepo-task-pants-build` 0.0.8,
checked by `npm view`).
The rest of this section is the plan as it was written.

Whichever way is chosen,
the 148 waiting packages cannot receive one version per old change:
the old history has no declaration of effect or per-change grouping.
The first step should clear the backlog once.
One catch-up patch bump for the 148 stale packages,
followed by the existing dependent ripple,
reaches all 151 published packages:
the union of the 148 and their transitive publishable dependents is 151
(measured on the same graph).
That is one commit changing 151 manifests and one `pnpr-publish` run publishing 151 versions,
including the three packages bumped today because they are dependents of stale packages.
The two file-only stale packages are bumped with the rest in this plan;
a first step that leaves them out has to measure the union again.
One catch-up run also puts every package in one build-and-publish job.
The publisher workflow says a package that fails to build fails the run and blocks its dependents,
so one broken build stalls the backlog again,
and issue #7023 shows that the catch-up would publish at least one package unusable as installed.
Clear those packages or split the catch-up into a few dependency-order waves
before running it,
and measure that run's duration.
From that commit on,
the chosen way's rule runs from the current tree.
For Way 4 the catch-up bump is a one-time patch for every stale package because the old commits carry no declarations;
the declaration guard starts with the next change.
For Way 2 the first publisher run builds and compares all 151 packages against the registry,
publishes new patch versions for the changed content and its dependents,
and records whatever content fingerprint it needs;
the repository still receives no version commit.

## One line for each issue

The task brief names no issue.
These issues were met in the records this proposal reads and are left as they are:

- `#7023` "config-rolldown:
  installed from our registry it cannot be used,
  because it holds only TypeScript source":
  open,
  filed 2026-12-17;
  no decision or hold words in `doc/decision/`,
  `doc/handover/questions-for-the-owner.md` or `package/config/pnpr/README.md`.
- `#521` "Verify installability of every package published to pnpr":
  closed;
  `doc/decision/private-npm-registry.md` says
  "GitHub issue #521 tracks checking installability of the remaining published packages",
  with no hold.
- `#4793`:
  `doc/decision/private-npm-registry.md` says "A command is never removed silently (since 2026-12-17,
  #4793):
  the publisher refuses a package whose command it would have to remove",
  with no hold.
- `#6361`,
  `#6362`,
  `#6363`:
  titles mark them held (`held for the owner's answer`,
  `held behind pnpr's Cargo publishing`,
  `held behind layout and lint`) and name crate work,
  not npm registry versions;
  unchanged.
