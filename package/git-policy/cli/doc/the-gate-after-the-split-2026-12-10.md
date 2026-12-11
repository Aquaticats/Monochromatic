# The gate after the source split, run once on a rented machine, 2026-12-10

Unapproved and non-final:
a Pi run measured this page's subject and the owner declares completion.
It is one run of the whole gate and no more,
and nothing named here was mended by the run that measured it.

## What was gated

`99408e4350df1ef3f2f93054d54d75eefa0b2e05`,
whose committer time is `2026-12-10T17:45:39-05:00`,
which is the tip of `main`,
and the tip of the run's own branch `docs/git-policy-cli-post-split-rented-gate-run`,
and which no tag names
 (`git rev-parse main`,
`git log --format='%cI' -1`,
`git tag --points-at HEAD` prints nothing).

Between the release before it,
`monochromatic-git-policy-cli-v0.6.1-alpha.67` at `287ba7dd4d`
 (`2026-12-07T14:14:05Z`),
and this commit stand 4,142 commits,
601 of them on the first-parent chain,
1,597 of them merges
 (measured:
`git rev-list --count <tag>..HEAD`,
`git rev-list --first-parent --count`,
`git rev-list --merges --count`).
The round's brief counted 3,023 commits past the tag;
the number this page measured,
with the commands above,
is 4,142.

The 13-round source layout split of this crate and the five library lifts
that the brief names are in this tree,
and this is the first whole gate the mainline has run since the split finished.

## The command as run, and its status

One call,
on a machine the call made itself,
whose name begins with the round's own prefix `gt`:

```sh
# package/git-policy/cli: the whole gate on a rented machine, one call
mise exec -- mise run //package/git-policy/cli:native:rented:gate \
  -- --backend ovh --prefix gt --flavor c3-16-flex gt-gate-1
```

The brief gave no size,
and the provider's own order,
with no size named,
takes `d2-8` (4 vCPUs,
8 GiB,
50 GB of disk) in the first region that holds it
 (`mise exec -- mvm --backend ovh sizes`).
The size this call named is the one the earlier gate pages measured at,
`c3-16-flex` (8 vCPUs,
16 GiB,
50 GB of disk),
because the gate after `0.6.1-alpha.67` peaked at 8,238 MiB on a machine of that size,
so a smaller machine would have measured a different question.

The call made the machine from the provider's catalogue image `Ubuntu 26.04`,
whose kernel the machine answered as `7.0.0-28-generic`,
and the call printed both before anything was built
 (`bin/native-rented-gate-machine-image.ts`).

Status:
 **1**,
 the call's own,
printed by the task as `[//package/git-policy/cli:native:rented:gate] ERROR task failed`.
The gate's own program ended **0**,
the four PID-namespace controls passed 4 of 4,
and two of the three TypeScript checks the call starts beside the gate did not pass:

```text
check test:unit: exit 1, so this gate is not green
check lint:types: exit 0
check lint:oxlint: exit 1, so this gate is not green
```

The call's last lines read:

```text
stage image build: 21 s
stage compile: 207 s
stage suite: 980 s
stage clippy: 59 s
gate wall time: 1293 s
gate status: 0
highest memory in use: 7992 MiB, from the machine's own /proc/meminfo
pid-namespace controls: 4 of 4 passed outside the containers on the machine, before the suite's container started
```

The machine is destroyed,
and the call's own destroy answered:

```text
git-policy rented machine: nothing of the prefix 'gt-' is left standing: 1 ended, and the listing read again named none
```

`mise exec -- mvm list --backend ovh` answers `no VMs found`,
and `mise exec -- mvm --backend ovh list --prefix gt` answers `no VM begins this round's prefix`.

## Each stage's status

The machine wrote a stamped log,
and the call read the stages out of it.
The stamped log's own lines are:

```text
stage pid-namespace controls: 228.19 s, status 0
stage base image: 21.24 s, status 0
stage compile: 217.46 s, status 0
stage suite: 980.46 s, status 0
stage clippy: 61.35 s, status 0
GATE-END=0
```

Every stage of the gate's own program passed,
and the compile is a layer of the test image rather than a step of its own,
which is why the call's summary prints it beside the four stages.
The two readings of the compile differ by 10.5 s and of Clippy by 2.4 s,
which is what the second file's once-a-second samples and the log's own stamps each cost;
this page prints both rather than picking one.

The machine's own clock places the run,
from its timeline file:

- `2026-12-10T22:59:05Z`,
  the pushed tree's unpack began,
  and `22:59:08Z`,
  the unpack ended;
- `22:59:14Z`,
  the three checks started;
- `22:59:23Z`,
  the gate started;
- `23:23:43Z`,
  the suite's last line,
  and `23:24:45Z`,
  the gate's end mark and the checks' end.

## The suite's counts

The suite's own summary line:

```text
Summary [ 979.314s] 13670 tests run: 13670 passed (7 slow), 59 skipped
```

The 13,670 tests the run selected all passed,
and these are the crate's three test targets,
counted from the log's own per-test lines:

- the library's target,
  `monochromatic-git-policy-cli`:
  12,098 tests,
  all passed;
- the executable's target,
  `monochromatic-git-policy-cli::native_binary`:
  1,571 tests,
  all passed;
- `monochromatic-git-policy-cli::native_candidates`:
  1 test,
  passed.

The 59 skipped tests are nextest's own skips,
so 13,729 tests stood in the image and 59 of them did not run.

The source guards are the 312 tests of the source tree's own module,
`checking_the_source_tree_against_the_rules`,
and every one of them ran and passed
 (measured:
the log's own lines,
deduplicated by test name).

Clippy ran after the suite in a container of its own and answered status 0.

The gate runs no formatting stage:
the crate's own `format:rust` task is where `cargo fmt --check` runs,
and no rented gate step names it,
so this run measured formatting nowhere.

## The two TypeScript checks that did not pass

The checks run beside the gate,
in the pushed tree,
as `mise run` over the package's three recorded check tasks
 (`bin/native-rented-gate-script.ts`,
`RENTED_GATE_CHECK_TASKS`).

### `test:unit`

Eleven test files failed on the machine.
Each failing file was then run again on this workstation,
on the same commit and the same files,
in one capped scope:

```sh
# package/git-policy/cli, from the repository's root, the eleven files the machine named
mise exec -- mise run //package/git-policy/cli:test:unit -- <the eleven paths>
```

Eight of the eleven files fail on the workstation too,
so their findings are the tree's and not the machine's:

- `bin/every-unit-test-file-of-bin-names-its-suite.unit.test.ts`,
  suite `every unit test file of bin gives its suite a name`,
  test `reads every unit test file beside it, and names the one whose every suite writes nothing`,
  whose finding reads
  `bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts:634 gives every describe nothing, so a passing run of it prints no line with [PASS]; give its suite a name that says what the file tests`.
- `bin/mvm-guest-backend.unit.test.ts`,
  suite `the code under e2e/`,
  test `takes its backend from the one module and never spells one at a call site of its own`,
  whose finding is the one name `guest-driver-commands-name-mise-exec.unit.test.ts`.
- `bin/native-move-every-source-folder.unit.test.ts`,
  test `places every file of the two folders a real sweep refused, so the sweep passes them`,
  with `PlacementDataError: the source folder 'testing' is not in this crate: '<the crate>/src/testing' holds nothing`.
- `bin/native-planted-controls.unit.test.ts`,
  test `every control replaces text that occurs exactly once and names a test that exists`,
  with `ENOENT: no such file or directory, open '<the crate>/src/process/process_start.rs'`.
- `bin/native-pass-one.unit.test.ts`,
  whose own top-level body throws before any test is named:
  `RustModuleFileError: no file the crate's declarations read declares a module named "repo_read_query"`.
- `bin/native-source-file-move.unit.test.ts`,
  suite `moveSourceFiles`,
  test `moves one file into a folder the tree did not hold, and writes its index, its link and the crate root's declaration`,
  with `expected false to equal true` over `src/native/third_folder/uses/testing`.
  On the machine this file's eight failures all stopped earlier,
  on the `env: 'node'` diagnostic the `moveSourceFolder` entry names,
  so this assertion is one the workstation run reached and the machine's did not.
- `bin/the-movers-checks-refuse-nothing-in-this-repositorys-own-planning-data.unit.test.ts`,
  three tests,
  each refused with
  `SourceFolderMoveRefusal: 'deciding_what_one_git_command_does::run_process' names 'run_process' in the module 'deciding_what_one_git_command_does', and 'src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_one_git_command_does.rs' declares no such item: the row places nothing`,
  and the class that message names is `SourceFolderMoveRefusalError` from 2026-12-11,
  renamed by round 852 so the repository's `unicorn(custom-error-definition)` reading accepts it,
  and the machine's run names a second row in the same refusal,
  `real_git::search_path_for_real_git` in
  `src/asking_the_commit_service_to_save_a_commit/choosing_which_git_each_start_runs/real_git.rs`.
- `bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts`,
  two failures:
  the suite-name finding the first entry quotes,
  and `reads every test file the placement data places in the repair library`,
  which expects six names and reads none.

Note of 2026-12-10:
four of the eight failures above are mended on the branch
`fix/git-policy-cli-post-split-mover-and-pass-one-unit-tests`,
and the record of what each one met and how it was mended stands in this folder,
`the-four-post-split-suites-and-the-row-that-places-nothing-2026-12-10.md`:
the two every-folder and mover-checks suites,
the file-keyed mover's suite,
and `bin/native-pass-one.unit.test.ts`.
The other four stand as this run measured them.

Three files fail on the machine and pass on the workstation.
The first is the whole `moveSourceFolder` suite:

- `bin/native-source-folder-move.unit.test.ts`,
  suite `moveSourceFolder`,
  74 failing tests,
  with this diagnostic:
  `Error: git rev-parse HEAD exited 127: env: 'node': No such file or directory`
  and `env: use -[v]S to pass options in shebang lines`.
  The fixture hands the stand-in `git` a path that begins with the stand-in folder:
  `<the stand-in folder>:/usr/bin:/bin`,
  which is what `bin/native-source-folder-move.unit.test.ts` writes in its own `gitEnvironment`,
  and the stand-in file begins `#!/usr/bin/env node`;
  on this workstation `node` stands at `/usr/bin/node`,
  and on the machine it stands at `/usr/local/bin/node`,
  which the fixture's path does not hold.

The other two read round 2 of the split,
which asks the repository's linter:

- `bin/the-crate-split-rounds-left-round-two-over-the-lifted-packages.unit.test.ts`,
  suite `roundTwo`,
  three failing tests,
  with this diagnostic:
  `NativeVerificationError: monochromatic-lint --config could not start or its output could not be read.`
- `bin/the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`,
  suite `the planted controls of the split's thirteen round predicates`,
  39 failing tests,
  each reading round 2 as not done for the reason above.

No test in this list was mended,
and no source file was changed by this run.

### `lint:oxlint`

The check failed with:

```text
Found 2226 warnings and 1070 errors.
Finished in 91.3s on 610 files with 492 rules using 8 threads.
[//package/git-policy/cli:lint:oxlint] ERROR task failed
```

The same task ran on this workstation,
on the same commit,
in a capped scope of its own,
and printed the same line and the same count:

```text
Found 2226 warnings and 1070 errors.
Finished in 55.8s on 610 files with 492 rules using 4 threads.
```

So the count is the tree's and not the machine's.
The findings are spread over the crate's own `bin/` files,
and two families stand in the log's own text:
`typescript(no-unsafe-member-access)` and `typescript(no-unsafe-assignment)`,
both over values the linter reads as `any`,
and `Unused oxlint-disable directive (no problems were reported).`
The gate after `0.6.1-alpha.67` recorded this same check as exit 0,
so this state arrived between that release and this commit.

## Issue 6898, the logger's file sink under `node_modules/.monochromatic`

The line still appears.
It stands once in the checks log and once in the gate log,
and the checks log holds it inside the oxlint diagnostic block that was being printed when it arrived:

```text
logger file sink: Project directory "/home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/node_modules/.monochromatic": EACCES: permission denied, open '/home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/node_modules/.monochromatic/2026-12-10T22-59-25.722Z.fadd298b-c4f2-4f4d-bd05-1c9f80dd5666.probe.tmp'; using fallback "/home/ubuntu/.local/state/monochromatic/log"
```

The lint went on and exited on its findings,
not on this line,
as the issue says it does.

The machine was asked for the folder's owner and mode before it was destroyed,
and answered:

```text
as=ubuntu
node=/usr/local/bin/node
drwxr-xr-x 5 root root 4096 Dec 10 23:03 /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/node_modules/.monochromatic
drwxr-xr-x 5 ubuntu ubuntu 4096 Dec 10 22:59 /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/node_modules
root root 755 /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/node_modules/.monochromatic
ubuntu ubuntu 755 /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/node_modules
```

So the folder the account is refused stands `root root 755` inside a `node_modules` the account owns,
which is why the account's lint cannot write it.
Which step makes it was not measured,
so this part of the issue's open question stays open.

## What the gate does not run

- The four controls that mount a procfs of a PID namespace of their own never run in the suite's container.
  They ran on the machine instead,
  before any container started,
  and the step reported `PID NAMESPACE CONTROLS RAN: 4 of 4`;
  the suite itself printed four `PID NAMESPACE CONTROL NOT RUN` lines,
  each naming the place it ran.
- Every control that needs a btrfs filesystem prints `BTRFS CONTROL NOT RUN` and passes,
  and this run printed 249 such lines.
  `native:test:host:btrfs` is the task that runs them,
  and no rented call starts it.
- Nine `ZFS CONTROL NOT RUN` lines,
  38 `CLONE CONTROL NOT RUN` lines,
  two `GROUP CONTROL NOT RUN` lines,
  one `LABEL CONTROL NOT RUN` line
  and two `OWNER CONTROL NOT RUN` lines stand for controls whose fixture the machine's filesystem cannot give them.
  No `STRACE CONTROL NOT RUN` line stands in this run.
- The gate runs the base image,
  the test image with its compile,
  the suite and Clippy,
  and nothing else of this package:
  no mutation campaign,
  no `e2e` task,
  no `native:test:service-manager`,
  no `native:release:host-controls` arm,
  and no fuzz campaign.

## Open items

- `test:unit` is red on `main` at this commit:
  eight files fail on the workstation as they do on the machine,
  and three more fail only on the machine.
  The first group's findings are the tree's:
  a suite that prints nothing,
  an `e2e` file that spells a backend at its own call site,
  a moved module the readers no longer find,
  a `uses` link the file mover does not write,
  and planning rows that place nothing.
- `lint:oxlint` is red on `main` at this commit with 2,226 warnings and 1,070 errors.
- The rented route's own two differences were measured and not mended:
  a fixture path of `/usr/bin:/bin` cannot find a machine's `node` at `/usr/local/bin/node`,
  and `monochromatic-lint --config` could not be started on the machine at all,
  which takes the round-2 reader and the thirteen-round reading with it.
- Issue 6898's line still appears,
  and its folder's owner and mode are now recorded;
  the step that makes the folder is not.

## What this page rests on

Every figure here is copied from the run's own log,
from a command whose exit status the run recorded,
from the workstation's repeat of the same task on the same commit,
or from `git` in the run's worktree,
and each is named beside the figure.
The run's own files,
the machine's stamped gate log,
its checks log,
its samples and its timeline,
the call's whole streamed output,
the two workstation runs and the machine's probe,
are kept in the scratch folder of the run that measured this page,
which expires a day after its last change.
The rented machine is destroyed and no `gt-` machine stands,
and no failing test was mended.
