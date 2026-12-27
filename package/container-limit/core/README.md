# `@monochromatic-dev/container-limit-core`

The one lowest disk weight,
and the Podman options that bound a started container or an image build.

Repository rule HXR (`AGENTS.md`) starts every container that can exhaust the host with CPU,
memory,
process and disk-weight limits.
A container sits in its own cgroup scope outside the unit of whatever launched it,
so the launcher's `IOWeight` never reaches it;
the options have to be on the container's own command line.
This package holds the weight once,
so a change of it is one edit,
and the tasks,
runners and workflows that start containers take it from here instead of spelling their own copy.

A machine whose control groups cannot hold the weight does not make every container start fail:
the package reads the existing control-group hierarchy without starting a container,
leaves the weight out where the kernel or the engine has no `io.weight`,
keeps the other limits,
and writes one line to standard error saying so.
Where the hierarchy cannot be told,
the weight stays as before.

## Exports

Import the TypeScript source with the `/ts` subpath.
A `BUILD` target script of a package without a `package.json` imports `src/index.ts` by relative path
(`../../container-limit/core/src/index.ts` from a package directory),
which node reads by stripping types;
the file imports only Node built-ins for that reason.

- `LOWEST_DISK_WEIGHT`:
  `10`,
  the lowest weight `podman run --blkio-weight` accepts.
- `diskWeightArguments()`:
  `--blkio-weight=10` and `--cgroup-conf=io.weight=10`.
  The first sets `io.bfq.weight`,
  which the BFQ scheduler reads;
  the second sets `io.weight`,
  which iocost reads.
  Each leaves the other file at the default,
  so both are passed.
  On a machine with no `io.weight` in the cgroup a container starts in,
  it returns nothing and writes one line to standard error;
  the other limits stay.
  `diskWeightSupportOf()` reports `'available'`,
  `'absent'` or `'unclear'` for the same inspection,
  which reads the cgroup files and starts no container.
  Podman with root is checked against its rootful parents and the root hierarchy,
  rootless podman against the account's user manager delegation,
  and cgroup v1 is `'absent'` because it has no `io.weight` and refuses `--cgroup-conf`.
- `containerLimitArguments({ memory, cpus, pidsLimit })`:
  the options of a started container (`podman run` or `podman create`):
  memory,
  CPUs,
  processes and the weight.
- `imageBuildLimitArguments({ memory, cpus })`:
  the options of `podman build`:
  memory and the CFS period and quota.
  `podman build` has no `--cpus`,
  no `--pids-limit` and no weight option (probed on `podman` 6.1.3 with `podman build --help`),
  so an image build cannot be put at the lowest disk weight.

- `DISK_WEIGHT_SWITCH` (`CONTAINER_LIMIT_DISK_WEIGHT`) and `DISK_WEIGHT_OFF` (`off`):
  when the variable has that value `diskWeightArguments()` and `containerLimitArguments()` leave the weight out
  without inspecting the hierarchy and without printing the absence line.
  GitHub-hosted runners do not delegate the cgroup `io` controller,
  so a container started with the weight is refused
  there (run 42447009237 of `.github/workflows/music-player-release.yml`,
  2026-11-08:
  `crun: opening file 'io.weight' for writing: No such file or directory`).
  `ide-release.yml`,
  `music-player-release.yml` and `env-local-json.yml` set the variable for their jobs
  (Note 2026-12-06T15:40:00-05:00:
  `env-local-json.yml` was deleted this day,
   and its container job is the `env-local-json-container` job of `.github/workflows/push-checks.yml`,
   which sets the same variable for the same reason);
  a developer machine never does.

- `pathDependencyFoldersOfCrate({ crate, repository })` and
  `pathDependencyClosureOfCrate({ crate, repository })`:
  the crate folders a Rust crate reads by Cargo `path` dependencies and by `#[path = "..."]`,
  `include!`,
  `include_str!` or `include_bytes!` targets outside its own folder,
  followed transitively.
- `missingPathDependencyMountsForCrate({ crate, containerCrateFolder, mounts, repository })`:
  the dependencies a container task leaves unreachable at the relative path its crate expects,
  each naming the crate,
  the dependency folder and the expected container path.
- `pathDependencyVolumeArguments({ crateFolder, containerCrateFolder, repositoryRoot, mounts })`:
  the `--volume` arguments that mount each missing dependency read-only at its expected relative place.
  Container tasks use it instead of listing path dependency mounts by hand;
  `src/crate-path-dependency-mounts.unit.test.ts` also audits every `BUILD` task that builds a Rust crate and refuses
  one that leaves a dependency unmounted.

`docker run` has `--blkio-weight` and no `--cgroup-conf`,
so the disposable registries of `.github/workflows/pnpr-publish.yml`,
which `package/config/pnpr/src/disposable-registry.ts` starts in a job that installs no dependency,
keep a literal `--blkio-weight=10`;
`src/container-start-sites.unit.test.ts` reads it and fails when it differs from the constant.

## Start sites ledger

`src/container-start-sites.unit.test.ts` lists every tracked file that starts a container or builds an image,
and fails
when a tracked file names `podman` or `docker` as a program and is not on the list,
so a new start site cannot skip the limits unnoticed.
The scan reads every extension whose comment syntax the reader knows,
which `src/source-text-without-comments.ts` holds once (`SOURCE_LANGUAGE_BY_EXTENSION`):
`.ts`,
`.mjs`,
`.toml`,
`.yml`,
`.yaml`
and `.rs`.
Each listed starter must carry one of the shared helpers or the literal options.

The list is not the whole check:
the test also reads every start the file writes,
because a file that imports a helper and never calls it in a start's own argument list once passed on the helper's
name alone
(`package-paused/terminal/app` before `bbadfac560` had `--memory=4g --cpus=4` in its old task file,
no process option and no disk weight).
`src/container-starts-in-source-text.ts` finds each start,
`src/argument-text-of-a-container-start.ts` reads the argument text that reaches the program
(an array literal after the program name,
the program name as an array literal first element,
a call that returns the arguments,
a shell command line with its continuations joined,
or the calls chained after the one that named the program,
which is how a Rust source passes them),
`src/defined-text-in-source-text.ts` and `src/imported-module-by-name.ts` follow the names that text uses to where
the arguments are written,
and `src/source-text-without-comments.ts` blanks each language's comments so a mention in one is not a start.
A Rust source is blanked by `src/rust-comments-in-source-text.ts`,
because its block comments nest,
and because its literals hold quotes and apostrophes
that a reader of another language's strings pairs together.

A Rust source starts a container through `Command::new("podman")`
followed by `.args([...])` or by one `.arg(...)` per argument,
and that call shape is the only one the scan reads as a start there:
`podman run` inside a Rust string is a message or a sample line of another file,
where the same words in a `BUILD` target or a workflow are a command line.
So a Rust source whose start the reader does not recognise,
such as one that hands a shell `-c` a command line in a string,
still lists by the program name it holds,
and its entry here says by hand what it does with the tool.

No Rust source of this repository starts a container today:
`package/podman-shadow/cli/src/lean/podman_real.rs` runs `podman images`,
`ps`,
`rmi`,
`volume ls` and `volume rm` through a command whose program and arguments its callers hand it;
`package/podman-shadow/cli/src/lean/podman_real_tests.rs` writes a stand-in program named `podman`
in a scratch folder under the build directory and runs `podman image inspect` through it;
and the other Rust sources that name the tool do so in prose,
in a sample source line,
in a doc comment,
and in the label a run summary's line opens with.

A file whose only commands read the store or the registry starts nothing:
`podman pull`,
`podman image inspect`,
`podman images`,
`podman ps`,
`podman rmi`.
The ledger lists it as a reader,
and its comment names the commands it runs.
`package/test-container/core/src/native-fuzz-base-image.ts` is one:
it pulls the tag its resolver chose,
inspects the copy the host holds,
and returns the `--build-arg` a bounded `podman build` needs.
That build is `package/git-policy/cli.fuzz/bin/fuzz-build.ts`,
which passes `buildLimitArguments(defaultContainerLimits)` and no weight option,
as `podman build` has none.
`package/linter/monochromatic-lint/bin/base-image.ts` is the same shape for the linter's test image:
it pulls the tag its resolver chose,
inspects the copy the host holds,
and returns the argument that image's build stages,
which `bin/test-container.ts` passes to its bounded `podman build`.

A start whose bound is a size decision the owner has not made is listed by path in the test
(`UNBOUNDED_SITE_DECISIONS`) with the reason,
and the paired test fails when such a path gains a bound,
so an entry leaves the list with its fix.
`doc/handover/container-limits-everywhere.md` carries the decision each one waits on.

## Verification

`pants --no-pantsd export-codegen //package/container-limit/core:test.unit` runs the tests.
`src/disk-weight-support.unit.test.ts` covers the inspection over made-up control-group folders
for rootful and rootless podman on cgroup v1 and v2,
and the synchronous reads it needs are recorded in `DECISION.sync-cgroup-reads.md`.

`src/fixture.control-groups.ts` writes a made-up hierarchy with the disk weight and one without it,
for the tests of the packages that start containers:
a test that reads this machine's hierarchy instead passes on one machine and fails on a GitHub runner,
which delegates no `io` controller to the account that runs its tests.

`src/container-start-sites.unit.test.ts` is the test that holds the ledger:
a tracked file that names `podman` or `docker` as a program and is not listed fails it,
and so does a listed path that no longer exists.
So a change that adds or renames such a file runs that task itself:
the advisory `advisory-core` workflow does run this suite,
but only when its admission gate lets a push to `main` through,
and that gate can skip one (issue 6588).
Both merges of 2026-11-28 that added such a file reached `main` with this case red:
the gate skipped the advisory job on each push
(`d3e91c5c63` at 22:08:03,
and `a489e04ddc` at 23:02:05,
both -05:00,
issue 6721),
and neither merge adds a document that names a check it ran.
Two tasks would have shown it.
One is this task,
which the wrapper's guide asks a round that adds such a file to run
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`).
The other is the root unit aggregate:
its glob keeps every file whose package declares no `test` task of its own
(`BUILD`,
`[task_templates."test:unit"]`),
and this package declares none.
