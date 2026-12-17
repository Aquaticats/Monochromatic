# What Pants costs in the push checks, measured on GitHub on 2026-12-17

Status:
unapproved and non-final,
written by the Pi writer run `the-push-checks-start-through-pants-without-mise`
on 2026-12-17 (America/Toronto evening of 2026-12-16).
Owner acceptance:
none recorded.
Review by another vendor:
none;
no reviewer read this page before it was committed.

## What was tried

The probe workflow `.github/workflows/pants-ci-probe.yml` lives only on branch
`docs/the-push-checks-start-through-pants-without-mise`.
A push that changes that file on that branch starts it;
it takes no secrets and requests only `contents: read`.
It brings the pilot configuration from branch `docs/what-pants-costs-with-many-checkouts-and-one-package`
(`pants.toml`,
root `BUILD`,
`package/pi-shared/model-pool/BUILD` and the generator),
installs the pinned launcher and measures four things:
how the launcher and Pants bootstrap get onto a Linux runner cold and with a warm cache,
what the Pants cache directories hold,
what Pants costs on `macos-15`,
and whether Pants is available on `windows-latest`.
The commands and their step logs are in runs `49974647533` (the first attempt)
and `49975441767` (the run whose measurements this page reports).

Every claim below rests on one of:
a real GitHub Actions invocation named by its run number,
the producer's source at the tag or file named beside it,
or a throwaway fixture repository inside a `podman` container (a stand-in for the monorepo,
named where it is used).
The timing values are single samples from one run on GitHub-hosted runners;
no interleaved control or run-to-run spread was measured,
so absolute times are context and not a timing finding.

## How Pants gets onto a runner

Pants 2.33.2 needs the `scie-pants` launcher binary.
The launcher's releases at `v0.13.4`
(`https://github.com/pantsbuild/scie-pants/releases/tag/v0.13.4`) hold `scie-pants-linux-x86_64` (11,324,603 bytes),
`scie-pants-linux-aarch64` (9,695,300 bytes),
`scie-pants-macos-aarch64` (9,147,417 bytes) and their `.sha256` files.
They hold no Windows asset and no `macos-x86_64` asset.
The probe downloads the asset with `curl`,
checks its SHA-256 against the release's `.sha256` file,
puts it in `$RUNNER_TEMP/pants-bin/pants` and adds that folder to `GITHUB_PATH`.
That is plain shell,
like the repository's composite actions,
so no external GitHub action is added to the allow-list
([mise-free CI](../decision/mise-free-ci.md)).
Pants' own installation page
(`pantsbuild/pants` tag `release_2.33.2`,
`docs/docs/getting-started/installing-pants.mdx`)
recommends either its installer script or that asset with its SHA-256.

The launcher then downloads and unpacks Pants 2.33.2 and its interpreter itself,
into `~/.cache/nce` on Linux and macOS
(`pantsbuild/pants` tag `release_2.33.2`,
`docs/docs/using-pants/using-pants-in-ci.mdx`).
On the Linux runner `pants --version` printed `Installing pantsbuild.pants==2.33.2 into a virtual environment at
/home/runner/.cache/nce/.../bindings/venvs/2.33.2`
and took 13 s (run `49975441767`,
step `Bootstrap Pants cold`).
On `macos-15` the same bootstrap took 19 s
(run `49975441767`,
step `Bootstrap Pants on macOS`).
With the saved `~/.cache/nce` restored,
`pants --version` took 2 s after a 4 s restore
(run `49975441767`,
steps `Restore the Pants bootstrap cache`
and `Bootstrap Pants with warm bootstrap cache`).
The launcher download and SHA-256 check were under one second on Linux
and one second on `macos-15`.

In the same jobs,
`task-cli-setup` took 27 s on the cold Linux job
and 19 s on the warm Linux job,
and 27 s on `macos-15`
(run `49975441767`,
step `Set up node, pnpm and the task CLI`).
That action installs Node and pnpm;
Pants does not replace it,
because the repository's task bodies still run `node` and `pnpm`.
The cold Linux job's whole duration was 84 s and the warm job's 73 s,
of which checkout was 34 s in each;
the `macos-15` job was 92 s with a 40 s checkout.
All three jobs rounded to two billed minutes each;
the Windows job was 6 s and rounded to one minute (run `49975441767`).
Run `49974647533` used two billed Linux minutes,
one macOS minute and one Windows minute;
its warm job was skipped and the first step failure is recorded under "What the two runs got wrong".

A task is not run by passing its `adhoc_tool` address as a bare argument.
`pants //package/pi-shared/model-pool:build` printed `No goals specified. Use pants help.` (run `49974647533`).
Pants' `adhoc_tool` backend runs a target when a goal asks for its generated sources
(`pantsbuild/pants` tag `release_2.33.2`,
`src/python/pants/backend/adhoc/adhoc_tool.py`,
and `src/python/pants/backend/adhoc/adhoc_tool_integration_test.py`,
which uses `export-codegen`).
With `pants export-codegen //package/pi-shared/model-pool:build`:
the cold Linux run's step took 1 s,
the warm job's first invocation 4 s and its second invocation in the same job 1 s
(run `49975441767`).
`task-run //package/pi-shared/model-pool:build` in the same cold job took 1 s.
The task body itself (`rolldown`) runs in both Pants runs,
because a local-workspace environment defaults to a session cache scope
and does not keep a successful result across invocations
(branch `docs/what-pants-costs-with-many-checkouts-and-one-package`,
`doc/planning/task-slice-pants-pilot.md`,
"What the local store saves").

## What Pants keeps through GitHub's cache

At the end of the cold Linux job (run `49975441767`,
step `Measure the Pants directories`) the directories held:

- `~/.cache/nce`:
  2,339,847,753 bytes on disk in 16,978 files.
  As a GitHub cache entry it was 174,007,530 bytes (the restore log prints `Cache Size: ~166 MB`);
  saving took 3 s and restoring 4 s.
- `~/.cache/pants`:
  1,875,968 bytes on disk in 96 files,
  all of it under `lmdb_store`;
  `named_caches` was 0 bytes.
  The GitHub cache entry was 45,597 bytes;
  saving and restoring each took 1 s.
- `.pants.d` in the workspace:
  1,766 bytes after the cold job and 2,856 bytes
  after the warm job,
  not cached and recreated in every checkout.

So the bootstrap cache is the only large entry:
174 MB compressed for 2.34 GB on disk,
and the local store saves only 45 KB and buys nothing observable here.
Restoring both entries cost 5 s of the warm job.
The repository cache cap is 10 GB
([CI caching policy](../decision/ci-caching.md),
"Size budget against the 10 GB cap").
At 2026-12-17T04:03Z the repository held 6,008,478,223 bytes in 38 entries;
at 2026-12-17T04:31Z it held 6,333,878,628 bytes in 43 entries,
of which the two entries this probe saved are `pants-probe-nce-v1` (174,007,530 bytes) and
`pants-probe-pants-v1` (45,597 bytes),
both under `refs/heads/docs/the-push-checks-start-through-pants-without-mise`.
Other runs changed the repository total in between,
so the difference is not attributed to this probe alone.
Both entries are unreadable from `main` and no instruction here allows deleting them;
the caching policy's rule that a new family over 100 MB needs a policy edit
and a `cache-prune.yml` family before it is adopted applies to the 174 MB entry.

## Can the push-checks plan ask Pants which packages a change touches?

Pants has the API:
`--changed-since=<git spec>` and `--changed-dependents=direct|transitive`
(`pantsbuild/pants` tag `release_2.33.2`,
`src/python/pants/vcs/changed.py`,
`ChangedOptions` and `find_changed_owners`).
`find_changed_owners` maps changed files to owning targets through `find_owners`,
then follows declared dependencies.
The documented older spelling `--changed-dependees` is rejected by 2.33.2 with
`Unknown flag --changed-dependees` and the suggestion `--changed-dependents`
(measured in the throwaway fixture below).

A throwaway fixture inside `podman`
(three `adhoc_tool` packages `a`,
`b`,
`c`,
with `b` declaring `//package/a:build`
and `c` declaring `//package/b:build`,
plus a document,
a root `mise.toml`
and a `package-paused/` file) gave these results:

- changing `package/a/src/main.ts` and running `pants --changed-since=<base> list` returned
  `package/a/src/main.ts:../sources`;
  `--changed-dependents=transitive` added `package/a:build`,
  `package/b:build` and `package/c:build`.
- changing only `doc/page.md`,
  only root `mise.toml`,
  or only the ignored `package-paused/` file returned no targets.
- changing only root `BUILD` returned `//:node`,
  `//:rolldown`,
  `//:workspace` and no package task.
- an untracked file `package/a/src/new.ts` returned only its `sources` target
  unless a dependent edge was declared.
- a depth-1 clone lacking the base commit exited 1 with `fatal: Invalid symmetric difference expression <base>...HEAD`.

These are fixture results,
not measurements of the monorepo's generated `BUILD` files.
Pants' Git read uses `git diff --name-status --no-renames base...HEAD`,
plus the uncommitted diff against `HEAD` and untracked files
(`pantsbuild/pants` tag `release_2.33.2`,
`src/python/pants/vcs/git.py`,
`GitWorktree.changed_files`).

What using Pants as the owner of selection would lose from the plan today:

- Shared inputs are not owned by any package target in the pilot `BUILD` files:
  `.github/workflows/`,
  `.github/actions/`,
  `package/monorepo-task/`,
  root lock and configuration files (`SHARED_INPUT_PATTERNS` in
  `package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts`).
  A change to any of those selects every check in the plan;
  Pants returned nothing for root `mise.toml`.
- The pilot generator emits `execution_dependencies` from `mise` `depends`
  and `:sources` only (`package/monorepo-task/pants-build/generate.ts` on the pilot branch).
  `adhoc_tool` has no dependency inference
  (`docs/docs/ad-hoc-tools/integrating-new-tools-without-plugins.mdx` in the Pants source).
  Workspace `workspace:*` edges and Cargo `path =` edges
  that the plan's catalogue closes over are not in the generated graph,
  so a change in a dependency package would not reach its dependents through Pants until the generator emits them.
- The plan keeps one last-passing record per check,
  carries records forward,
  starts each check's range at its own commit,
  always runs whole-tree checks such as `//package/container-limit/core:test:unit`,
  carries red Oxlint packages,
  and starts macOS and Windows jobs only for the daily run.
  Pants has one `--changed-since` or `--changed-diffspec` per invocation and no per-check record or marker state
  (`src/python/pants/vcs/changed.py`;
  `package/monorepo-task/core-exec/src/ci-push-checks-plan.ts`).
- Several checks are direct Node programs rather than package tasks
  (`forbidden-strings-cli-scan.ts`,
  the drift checks,
  `ci-push-checks-lint-changed.ts`),
  and the root task `prepare:pnpm` is one of the 71 root tasks the pilot generator does not generate;
  Pants cannot select or run those as targets today.
- Pants' `changed-since` failed on a shallow clone missing its base commit;
  the current plan deepens the checkout to the oldest record it may read
  (`ci-push-checks-history.ts`) and reports skipped commits.
  The plan's own diff is a two-commit `git diff --name-only --no-renames -z from to --`
  (`ci-push-checks-git.ts`,
  `changedPathsOf`),
  not a three-dot symmetric difference.

## Windows and macOS

The push-checks workflow runs four jobs there today
(`.github/workflows/push-checks.yml`):

- `semantic-bridge-macos` on `macos-15`,
  running the three tasks of `//package/oxlint-plugin/prefer-readonly-parameter-type`
  through `ci-push-checks-check-tasks.ts` and `task-run`.
- `semantic-bridge-windows` on `windows-latest`,
  with `git config --global core.longpaths true`,
  running the same three tasks.
- `fs-id-macos` on `macos-latest`,
  running `node package/fs-id/core/src/host-evidence.ts`.
- `fs-id-windows` on `windows-latest`,
  with the same long-paths step,
  running the same Node program.

The plan starts those four jobs only on the daily schedule,
when a path they read changed during the day;
push runs never start them
(`ci-push-checks-decision.ts`,
`OTHER_SYSTEM_REASON`).

Pants' prerequisites page says it supports Linux (x86_64 or ARM64) and macOS (Intel or Apple Silicon),
and Windows 10 only under WSL 2,
with the repository inside the Linux virtual machine
(`pantsbuild/pants` tag `release_2.33.2`,
`docs/docs/getting-started/prerequisites.mdx`).
The 2.33.2 release assets hold `cp314-darwin_arm64` and no `darwin_x86_64`
or Windows wheel,
and `scie-pants` v0.13.4 has no Windows asset.
The runner-images labels in use are `macos-15` and `macos-latest` (both arm64) and `windows-latest` (x64)
(`actions/runner-images` README,
read 2026-12-17).

On `macos-15` in run `49975441767`:
the pinned `scie-pants-macos-aarch64` launcher downloaded in 1 s,
`pants --version` bootstrapped Pants 2.33.2 in 19 s,
and `pants export-codegen //package/pi-shared/model-pool:build` failed.
The failure was in Pants' `system_binary` fingerprinting of `node_modules/.bin/rolldown`:
Pants executed the `rolldown` shim with a hermetic process environment without
`PATH` (`pantsbuild/pants` tag `release_2.33.2`,
`src/python/pants/backend/adhoc/run_system_binary.py` passes `env={}` when no runnable dependencies are declared;
`src/python/pants/engine/process.py` documents that `$PATH` is undefined by default).
The shim then reported `exec: node: not found` (exit code 127).
On the Linux runner the same shim worked because `/usr/local/bin/node` exists on the Ubuntu image;
on the macOS runner it does not.
So Pants itself starts on macOS arm64,
but a repository task whose `system_binary` is a shell shim that calls `node` needs `node` made visible to
that fingerprint process (or the generator changed to invoke `node` directly);
that fix is not yet made or measured here.

On `windows-latest` in run `49975441767`:
`https://github.com/pantsbuild/scie-pants/releases/download/v0.13.4/scie-pants-windows-x86_64` answered HTTP 404,
`pants --version` was not recognised as a command,
`wsl --status` reported default version 2,
and `wsl --list --verbose` reported `Windows Subsystem for Linux has no installed distributions.`
Pants does not run on `windows-latest` as it stands.
Keeping the Windows checks requires either a WSL 2 distribution with the checkout inside it,
or keeping those checks on a non-Pants path.

## One way I would do it, what it gives up, and the order

The way I would choose:
keep the existing `ci-push-checks` selection program and its per-check records;
Pants takes the task bodies for Linux jobs.
Each job that needs Pants installs the pinned `scie-pants` release asset with a SHA-256 check,
keeps `task-cli-setup` for Node and pnpm,
and caches only `~/.cache/nce` on `main`,
keyed by the Pants version,
the launcher version,
the runner OS and architecture,
and the hash of `pants.toml`.
The cache family is added to `doc/decision/ci-caching.md` and
`.github/workflows/cache-prune.yml` before adoption because its entry is 174 MB compressed.
Pants runs a selected task with `pants export-codegen <spec>`,
one invocation per check so each check keeps its own outcome and record;
the existing heavy-linux and check-task loops call that instead of `task-run`.
`~/.cache/pants/lmdb_store` is not cached:
it stores 45 KB and bought no reused result in the local-workspace environment.
`ci-push-checks` keeps its own Git range and catalogue,
not Pants' `--changed-since`,
until the generator emits shared inputs,
workspace and Cargo dependency edges,
and root tasks.

What this gives up:

- About 174 MB of the 10 GB cache cap per `pants.toml` or launcher version on `main`,
  plus the warm restore's 4 s in each Pants job;
  `task-cli-setup` is still paid because Pants supplies no Node or pnpm.
- Workspace-mode task results are not cached across invocations or jobs:
  the same task ran again on every Pants invocation in run `49975441767`.
- Pants captures child streams as `[INFO]` lines on stderr with stdout empty
  (pilot branch's `doc/planning/task-slice-pants-pilot.md`,
  "Streams and text"),
  so the checks that parse task output must be checked against that.
- The plan's selection is not simplified by Pants yet;
  it still reads Git and its catalogue.
  A later move to Pants `--changed-since` must first add the
  missing shared inputs and dependency edges to the generated `BUILD` files
  and answer the shallow-clone failure.
- Windows checks cannot use Pants;
  wrapping them in WSL 2 changes their environment and costs an installed distribution per job or a prepared runner.

The checks would move in this order:

1. The build and unit checks of the fast subset in `heavy-linux`
   (`build-logger-core`,
   `build-p-map`,
   `build-toml-edit-core`,
   `build-forbidden-strings-cli`,
   `build-monochromatic-lint`,
   `unit-logger-core`,
   `unit-p-map`,
   `unit-toml-edit-core`,
   `unit-forbidden-strings-cli`,
   `unit-monochromatic-lint`,
   `unit-git-policy-cli`),
   through `ci-push-checks-heavy-linux.ts`,
   together with the Oxlint package builds and the plugin-bundles build tasks
   that call `task-run` today.
   These are the plain package tasks the pilot generator most nearly covers.
2. The Linux fuzz and conformance tasks (`logger-fuzz`,
   `toml-edit-fuzz`,
   `git-policy-cli-fuzz`) and the semantic bridge tasks once the generator forwards task arguments;
   several of their lines carry `-- --budget 3000`
   and the pilot generator does not handle argument forwarding yet
   (`doc/planning/task-slice-pants-pilot.md`,
   "How far the generator reaches").
3. The remaining Linux host-evidence tasks in `host-evidence-linux`
   (`env-local-json-host`,
   `env-local-json-container`,
   `semantic-bridge-linux`) and the quick job's `container-limit/core:test:unit` once they have targets.
   The quick job runs on every push,
   so moving its one Pants task adds a Pants start to document-only pushes and comes after the conditional jobs.
4. `macos-15` and `macos-latest`:
   after `node` is made discoverable to Pants' `system_binary` fingerprint process on macOS,
   move `semantic-bridge-macos`;
   `fs-id-macos` is a direct Node program and needs no task runner.
   These run only on the daily schedule,
   so they can wait.
5. Windows (`semantic-bridge-windows`,
   `fs-id-windows`):
   `fs-id-windows` is a direct Node program;
   `semantic-bridge-windows` stays outside Pants
   until a WSL 2 distribution strategy is chosen,
   because installing WSL per job costs more than the task it would run.

The root task `prepare:pnpm` is not generated by the pilot generator.
Because `push-checks.yml` runs `task-run prepare:pnpm` in its quick and Oxlint jobs,
dropping `task-run` before root tasks exist leaves `prepare:pnpm` without a runner;
that gap is open work for the migration,
not solved here.
I would not drop `task-run` while `push-checks.yml` still starts Windows checks
and `prepare:pnpm` through it:
the decision's condition covers tasks Pants can run,
and Pants cannot run those.

## What the two runs got wrong

Run `49974647533`,
the first attempt,
did not get through a Pants task:
`pants //package/pi-shared/model-pool:build` is a target with no goal,
so Pants printed `No goals specified. Use pants help.` and exited 1.
That run also showed `task-cli-setup` on `macos-15` failing with
`native_flags[@]: unbound variable` when its default `native-binaries: all`
produced an empty `NATIVE_FLAGS` under `set -u`
(`.github/actions/task-cli-setup/action.yml`,
step `Install dependencies`).
The probe workflow avoided that by passing `native-binaries: runner` on macOS;
the action was not edited in this branch.
Run `49975441767` reran with `export-codegen` and the macOS `runner` input.
Its Windows steps are expected to report absence,
and its macOS task failed on the `rolldown` shim's missing `node` described under "Windows and macOS".
