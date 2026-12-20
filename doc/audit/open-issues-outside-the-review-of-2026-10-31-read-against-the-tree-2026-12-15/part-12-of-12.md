# The open issues outside the 2026-10-31 review, part 12 of 12, read against the tree

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

This file is a reading of the 89 open issues in part 12 of the 1,134 open issues the 2026-10-31 whole-repository review did not file.
Each issue was read with `gh issue view`,
and what it names was read at `origin/main` `e901d647c1` (`2026-12-15T12:50:37-05:00`).
No build and no test suite were run.
No repository file was changed for this reading,
and nothing was posted to GitHub.
Each entry gives the verdict,
the issue's own evidence,
what is lost while it stays,
whether one of the three named later changes overtook it,
and any other issue in this list that says the same thing.
This document is unapproved and non-final;
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- Holds:
  35.
- No longer holds:
  51.
- Cannot tell:
  3 (issues 6800,
  6929 and 6939).
- Other answers:
  the entries also record whether a real run met each state,
  what is lost,
  whether a later change overtook it,
  and which other issue of this list says the same thing.

## 6719: pi-plugin/openai-fast red tests and lint after pi 1.7.0

### Verdict

No longer holds.
`f9afaef1f3` fixed the two unit cases for the installed pi version,
and `77a27b70a8` fixed the three `typescript(explicit-function-return-type)` findings.
The four `PI_TELEMETRY` lines the issue also called inert still stand in `advisor`,
`bash-poke`,
`model-retirement` and `qwen-token-plan-individual`.

### Real run or reader's observation

A real run met the state:
the round on 2026-11-29 measured both tasks red on `main` `3487c07d65` after merging the issue 6714 fix.

### What is lost

Time while it stays,
from a red unit suite and a red lint task on `main`.

### Later changes and other issues

No later change overtook it.
Issue 6800 names the same three openai-fast lint findings,
and issue 6954 reports a later type-check failure of the same package.

## 6720: test runner fanout and mvm file-transfer neighbour cost

### Verdict

Holds.
`package/monorepo-task/cli/src/task-script-prelude.ts` still sizes test-file workers with `availableParallelism()`,
not the cgroup's allowed processors.
The file-transfer half was mended by `6a5edaa706`,
which makes `cli-file-transfer.unit.test.ts` run two cases at a time.

### Real run or reader's observation

A real run met the state:
the round on 2026-11-29 measured 32 test files running at once under `CPUQuota=500%` and a neighbour's spawn rising from 44 to 50 ms to 290 to 506 ms beside the file-transfer file.

### What is lost

Time,
from slow neighbour process starts and wall-clock test failures under load.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6726: pi-shared/subagent-driver lint:oxlint red on main

### Verdict

No longer holds.
`ac306b8229` merged the fix that took the package's oxlint task to zero,
and `900324a270` restored zero after new code added findings again.
Issue 6800 also records that the task exits 0 after its own build.

### Real run or reader's observation

A real run met the state:
the task was run on `main` `059db1f982` and reported 104 errors and 9 warnings,
and later runs reported different totals.

### What is lost

Time while it stays,
from a red lint task and an unmeasured package on `main`.

### Later changes and other issues

No later change overtook it.
Issue 6800 says the same thing about the lint task's debt and its split.

## 6727: subagent-driver plugin refresh throws when a fixture has no plugin folder

### Verdict

No longer holds.
`d9ada8f308` makes a start in a checkout with no `package/pi-plugin` folder say nothing instead of stopping on a stack trace,
and the refresh wrapper now catches unexpected errors into a line.

### Real run or reader's observation

A real run met the state:
on `main` `059db1f982`,
running `node --test src/start-pi-run-in-a-worktree.unit.test.ts` reported `pass 0` and `fail 18`.

### What is lost

Time while it stays,
from two unit suites red on `main`.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6730: doc/troubleshooting/README.md indexes 82 of 1,031 records

### Verdict

Holds.
At `origin/main` the folder holds 1,213 `.md` files and the README links 86 distinct records of that folder.

### Real run or reader's observation

A reader's observation:
the issue measured the counts with `ls` and `grep` on `main` `059db1f982`.

### What is lost

Time for a reader who searches the troubleshooting folder for a record the index omits.

### Later changes and other issues

No later change overtook it.
Issues 6739 and 6740 also ask for entries in this same index,
for different records.

## 6733: git-policy-cli guest driver arm step and rented backend

### Verdict

Holds.
The rented backend support was improved by `af6b5b5ee3` and `7ec4c9bbae`,
but arm scripts still run `cargo nextest run` inside the guest,
as `package/git-policy/cli/e2e/removal-force-guest-arm-scripts.ts` does,
so a binary built outside the guest is still not what those arms start.

### Real run or reader's observation

A real run met the state:
the ZFS,
managed-lock,
doctor,
removal-force and forced-act round reports each record the arm line starting cargo in the guest and the driver refusing on `ovh` before a step.

### What is lost

Time and work:
arms recompile what a round pushed,
or refuse on the rented backend.

### Later changes and other issues

The split of the Git wrapper's crate moved its Rust source files;
these driver scripts stand in `package/git-policy/cli/bin` and `e2e` and stayed in place.
No other issue of this list says the same thing.

## 6736: two records call a refused push possibly delivered

### Verdict

No longer holds.
`523b77bb9f`,
merged as `acdef3ebd6`,
added dated in-place notes to both records and records what the wrapper prints for a refusal now.

### Real run or reader's observation

A real run met the state:
the issue quotes a real refused push transcript and the service journal showing the refusal.

### What is lost

A wrong statement in two records that a reader meets while it stays.

### Later changes and other issues

The split of the Git wrapper's crate moved the Rust source path the issue cited.
No other issue of this list says the same thing.

## 6737: subagent-driver test helper waits for a process number to leave its cgroup

### Verdict

No longer holds.
`ca8292ee59` and `95195a664c` added a wait that reads the process's own `/proc` state and ends on `Z` or `X`;
`work-the-run-left-running.unit.test.ts` now uses `waitForTheProcessToEnd`.

### Real run or reader's observation

A real run met the state:
the round on issue 6319 found the helper waiting on the cgroup number in its whole-suite run.

### What is lost

Time while it stays,
from a failure message about a stale number rather than the process.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6738: cargo-shadow lean age-pass tests need an atime-recording mount

### Verdict

No longer holds.
`8934797c19`,
merged as `d9d100e03b`,
makes the controls run in a private user and mount namespace with a tmpfs whenever the host mount is `noatime`,
through `a_folder_whose_mount_records_reads.rs`.

### Real run or reader's observation

A real run met the state:
a whole-suite run on this machine failed two tests with `nothing is removed by age, because the mount /home ... records no access time`.

### What is lost

Time while it stays,
from a suite red on a `noatime` mount.

### Later changes and other issues

The checkout's move to ZFS on 2026-12-13 does not undo the fixture,
which handles any `noatime` mount.
No other issue of this list says the same thing.

## 6739: a troubleshooting record is owed for the dylint-link build failure

### Verdict

Holds.
No `doc/troubleshooting` record holds `could not compile proc-macro2 (build script)` with `linking with dylint-link failed`;
the dylint records beside it cover other failures,
and `doc/troubleshooting/README.md` has no dylint entry.

### Real run or reader's observation

A real run met the state:
the round `pi-shared-subagent-driver-a-wrapper-that-answers-slowly-under-host-pressure-is-not-refused-as-no-wrapper-at-all-1` met it and kept the evidence only in its expiring report.

### What is lost

Time:
the cause and workaround leave with the scratch folder,
so a later round meets it again.

### Later changes and other issues

No later change overtook it.
Issue 6740 asks for the same kind of record for another failure,
and issue 6730 covers this index.

## 6740: a troubleshooting record is owed for rootless podman's invalid internal status

### Verdict

Holds.
No `doc/troubleshooting` record holds `invalid internal status` from rootless podman reading a paused process,
and the handover still lists the record as owed.

### Real run or reader's observation

A real run met the state:
the polkit-rule plan round met it and kept the message and control arms only in its expiring report.

### What is lost

Time:
the exact message,
cause and workaround expire with the report.

### Later changes and other issues

No later change overtook it.
Issue 6739 asks for the same kind of record for another failure,
and issue 6730 covers this index.

## 6742: subagent-driver sops fixture tests fail at 15,000 ms under load

### Verdict

Holds.
`SOPS_TIMEOUT_MS` is still `15_000` in `package/env-local-json/core/src/constants.ts`,
and the named tests and fixtures are unchanged since the issue.

### Real run or reader's observation

A real run met the state:
a whole-suite run at `CPUQuota=300%` under host load failed the four named cases with `sops --encrypt did not complete within 15,000 ms`.

### What is lost

Time while it stays,
from a loaded suite reporting failures that pass alone.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6743: a branch can add a workspace package without its pnpm-lock entry

### Verdict

Holds.
No code check on a branch was added:
the workflows still trigger on `main` pushes,
and what stands is the brief rule and the merge owner's agent check,
neither in code.

### Real run or reader's observation

A real run met the state:
the Pi round commit `2fc8771956`,
merged as `2d88ede193`,
added `package/pi-plugin/refresh-before-load` without its lock importer and stopped the main workflows with `ERR_PNPM_PACKAGE_MANAGER_NO_IMPORTER`.

### What is lost

Time and work:
`main` and its release dry runs fail until `67603bd2a5` adds the importer.

### Later changes and other issues

`chromapm` now runs the locked installs,
but the workspace lock is still `pnpm-lock.yaml` and no branch check exists.
No other issue of this list says the same thing.

## 6746: no test runs launcher and driver on one run folder

### Verdict

Holds.
`check-a-start-after-a-merge-to-the-drivers-source` (`551346a996`) starts launcher and driver on one folder,
but its throwaway checkout has no plugin refresh line,
so nothing covers the refresh-with-a-line seam or plants a new file the check does not know.

### Real run or reader's observation

A real run met the state:
from the merge `8a5b19f582` until `ff81032163`,
32 starts left a run folder holding only `pi-plugins-refresh.txt`,
which the driver refused.

### What is lost

Time and work:
starts fail with a note-only run folder while every package suite is green.

### Later changes and other issues

No later change overtook it.
Issue 6747 names the same merge and incident from the driver-working-tree side.

## 6747: every start runs the driver from the main checkout's working tree

### Verdict

Holds.
Starts still run `<checkout>/package/pi-shared/subagent-driver/src/drive-pi-subagent.ts`.
`check-a-start-after-a-merge-to-the-drivers-source` (`551346a996`) exists,
but its README says nothing runs it by itself.

### Real run or reader's observation

A real run met the state twice on 2026-11-30:
`e5082d47a9` changed a stand-in under 24 running rounds,
and `8a5b19f582` made 32 starts fail on the launcher note.

### What is lost

Time and work:
a merge changes every later start with nothing run between them.

### Later changes and other issues

No later change overtook it.
Issue 6746 names the same second incident and the same missing seam test.

## 6750: pnpm-shadow starts a published 0.1.2 copy as the real pnpm

### Verdict

No longer holds.
`88ad582ac4` (`ad1f71000a`) appends the shadow's own resolved path to `PNPM_SHADOW_GUARD`,
so a 0.1.1 or 0.1.2 copy passes over the shadow and runs the real `pnpm`.

### Real run or reader's observation

A real run met the state:
the issue's round ran the published 0.1.2 archive in a fixture and saw `pnpm list` print the loop refusal and exit 2.

### What is lost

A wrong result a user meets:
an ordinary `pnpm` verb exits 2 and the real `pnpm` never runs.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6756: pnpm-shadow has no refused-start test or status 126 arm

### Verdict

No longer holds.
`9fa4f64d00` (`0e2f884308`) added built-binary controls for the hop-limit stop and the refused-start arm,
plus the shared status 126 explanation.

### Real run or reader's observation

A reader's observation:
the issue rests on greps of `tests` and `src`,
with no program built for the finding.

### What is lost

Nothing a user meets while it stays;
the risk is an untested refusal line and exit status.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6757: pnpm-shadow README omits the two environment variables and argv[0]

### Verdict

No longer holds.
`66a9326b60` (`ed241920ef`) added the README section "What the real pnpm receives",
naming both variables,
their inheritance and the compiled `argv[0]`.

### Real run or reader's observation

A real run met the state:
the issue ran a stand-in `pnpm` printing both variables and a compiled 16,000-byte program printing `argv[0]` through the shadow.

### What is lost

A wrong statement in the README that a reader meets while it stays.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6758: four pnpm-shadow records are stale

### Verdict

No longer holds.
`44cb90bb7f` (`4629a0e9dc`) updated the task descriptions,
Cargo comment,
verb list and Cost section,
and `ee77c2bb7b` followed the verb list change.

### Real run or reader's observation

A real run met the state:
the issue ran `mise exec -- pnpm --version` and read the four cited files as they stood.

### What is lost

Time and confusion for a reader of stale measurements,
verbs and names.

### Later changes and other issues

`chromapm` replaced `mpm-shadow`,
which also removed the package the two stale `mpm-shadow` task descriptions named.
No other issue of this list says the same thing.

## 6759: pnpm-shadow treats a shebang-less pnpm differently on two start paths

### Verdict

No longer holds.
`51af271f23` (`43f0dfdf4e`) added `src/shim/starting_without_a_shell.rs`,
which calls `libc::execve` directly,
so both start paths refuse a shebang-less `pnpm` with status 126.

### Real run or reader's observation

A real run met the state:
the issue's round put an empty 0755 file named `pnpm` first on `PATH`;
an ordinary verb exited 0 and `--version` exited 126 with `Exec format error`.

### What is lost

A wrong result a user meets:
one command line runs the file and the other refuses it.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6760: pnpm-shadow carries is_same_file, which no shipped code calls

### Verdict

No longer holds.
`d0f3967504` (`32e01ac409`) deleted `src/shadow_identity/same_file.rs` from every shadow crate that carried it and updated their copies test.

### Real run or reader's observation

A reader's observation:
the issue found the dead function by `rg` and by reading its re-export and its one test.

### What is lost

Nothing a user meets;
the cost is dead code and a copied test only.

### Later changes and other issues

`chromapm` replaced `mpm-shadow`,
so the shared copies now live in the three shadow crates `cargo-shadow`,
`pnpm-shadow` and `search-shadow`.
No other issue of this list says the same thing.

## 6761: cargo-shadow starts through its own vet that answers text

### Verdict

No longer holds.
`0fe22d5606` (`696a17e93a`) makes `cargo-shadow` use the shared `shadow_identity::vetted_program::vet` and `VetRefusal`,
removes `real_binary::vet`,
and prints the common refusal shape.

### Real run or reader's observation

A reader's observation:
the issue rests on reading the call sites and grepping for `real_binary::vet`,
with no program built.

### What is lost

A wrong diagnostic a user meets on a refused `cargo-shadow` start:
a different line from the other shadows.

### Later changes and other issues

`chromapm` replaced `mpm-shadow`,
so the shared rule now covers three shadows.
No other issue of this list says the same thing.

## 6762: pnpm-shadow copies test omits search-shadow

### Verdict

No longer holds.
`9e0578a0b0` made the shared-copies test name every shadow crate and skip the crate it runs in by resolved path;
`SHADOW_CRATES` now names `cargo-shadow`,
`pnpm-shadow` and `search-shadow`.

### Real run or reader's observation

A reader's observation:
the issue found the list by reading `tests/shadow_identity_copies.rs` and the README passage.

### What is lost

Time and test coverage while it stays:
a divergent copy in the omitted crate fails only that crate's suite.

### Later changes and other issues

`chromapm` replaced `mpm-shadow`,
reducing the four shadow crates to three.
No other issue of this list says the same thing.

## 6763: pnpm-shadow alpha.2 tag points at a later merge commit

### Verdict

Holds.
`.github/workflows/cargo-publish.yml` still uses `SHA: ${{ github.sha }}` and `gh release create --target "$SHA"`,
so main moving between the release commit and the dispatch still moves the tag.
`package/crate-release/cli/README.md` does not state that a tag names the dispatch commit.

### Real run or reader's observation

A real run met the state:
the issue read `gh release view` and `git rev-list` for `monochromatic-pnpm-shadow-v0.1.3-alpha.2`,
which points at merge commit `2028f91a69` six seconds after release commit `ac73325ea6`.

### What is lost

Time for a reader who follows the release to the tag:
it lands on an unrelated merge,
though the crate bytes are the same.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6764: pnpm-shadow names the program twice in one refused-start line

### Verdict

No longer holds.
`93d93a7385` (`434d635ead`) changed the both-opens error in every shadow copy so it no longer repeats `program.display()`,
keeping both system answers.

### Real run or reader's observation

A reader's observation with fault injection:
the issue produced the state by `strace` fault injection,
not in ordinary use,
because `O_PATH` open needs no permission on the file.

### What is lost

A duplicated diagnostic a user would meet only in the rare both-opens-failed state.

### Later changes and other issues

`chromapm` replaced `mpm-shadow`,
so the shared copies now live in three shadow crates.
No other issue of this list says the same thing.

## 6765: pnpm-shadow comment calls a moved-aside program the commonest refusal

### Verdict

No longer holds.
`9fa4f64d00` (`0e2f884308`) rewrote the comment and module doc to state which states end at status 127 and which reach each refusal arm.

### Real run or reader's observation

A real run met the state:
the issue ran three fixtures (an empty folder,
a dangling link and a non-executable file),
each printing `no real pnpm found on PATH` and exiting 127.

### What is lost

Nothing a user meets;
a misleading comment misleads a maintainer only.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6772: search-shadow link writes the versioned install path

### Verdict

No longer holds.
`94d6d0f1b7` added `surviving_target`,
so `link` writes the toolchain's `current/<program name>` path and reports a repaired dangling link.
A link written by an older release is repaired by running `search-shadow link` again,
the owner's chosen documented step.

### Real run or reader's observation

A real run met the state:
the issue measured on 2026-11-30 that 128 of 416 links in 52 worktrees dangled after the upgrade from `0.2.3-alpha.1` to `0.2.3-alpha.2`.

### What is lost

A wrong result a user meets while it stays:
a search from a dangling link runs the next tool on `PATH` unshadowed,
at normal disk priority and with none of the refusals.

### Later changes and other issues

`chromapm` replaced `mpm-shadow`,
whose postinstall ran `search-shadow link` in the installing worktree only.
No other issue of this list says the same thing.

## 6785: a launcher gives up a start on a 30 s probe and logs it late

### Verdict

Holds.
`COMMAND_TIMEOUT_SECONDS = 30` still bounds every command with no retry in `package/pi-shared/subagent-driver/src/run-command.ts`,
and `startBatch` still waits for all entries before calling `keepFailure` in `batch-list.ts`.

### Real run or reader's observation

A real run met the state:
on 2026-11-30 the machine was under a mass start with load above 160,
`mise exec ... command -v node` answered status -1,
and the round start was lost with no failure log until the batch ended.

### What is lost

Time and work:
the round's start is lost,
and a watcher reads the round as not yet started for forty minutes.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6787: wg/cli-quicker has no command answering what OpenSnitch would answer

### Verdict

Holds.
`wg-quicker opensnitch-rules` still accepts only `apply`,
`status`,
`remove` and `remove-superseded` in `opensnitch-rules-command.ts`;
no per-program answer command exists.

### Real run or reader's observation

A real run met the state:
on 2026-11-30 `/usr/bin/scp` had no OpenSnitch rule and the firewall denied it 31 times while rounds that copy files to rented machines failed.

### What is lost

Time and work:
unattended hand-outs meet a firewall deny that no command can check first.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6793: the forced removal unmounts before the holder scan the design puts first

### Verdict

No longer holds.
The owner decided on 2026-12-07 (`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`),
and Round 863 merged as `2f3074d577`:
root runs the holder scan and files it before the first mount call,
and ordinary removals refuse before that call with the holders named.

### Real run or reader's observation

A reader's observation:
the issue rests on reading call sites and the accepted design at `main` `b2a3330e14`,
not on a removal run.

### What is lost

A wrong result a user meets while it stays:
a holder in another namespace is named only after the clone left its slot,
and the removal stops unmounted.

### Later changes and other issues

The split of the Git wrapper's crate moved every Rust source file the issue cites.
The checkout's move to ZFS on 2026-12-13 made ZFS worktrees live in the main checkout,
but the fix landed before it.
No other issue of this list says the same thing.

## 6798: a shadowed program shows a digit as its process name

### Verdict

No longer holds.
`8fc28fa670` starts a shadowed program through a symbolic link whose own name is the tool's name pointing at `/proc/self/fd/<n>`,
so `comm` is the tool name and `pgrep`,
`pkill` and `killall` find it.

### Real run or reader's observation

A real run met the state:
the issue measured it with the installed `0.2.3-alpha.2`,
and the package's container check hung on its `pgrep --newest --exact` lines.

### What is lost

A wrong result a user meets:
`pgrep` and `pkill` miss the shadowed process,
and the container check hangs.

### Later changes and other issues

`chromapm` replaced `mpm-shadow`,
so the shared start code now lives in three shadows.
No other issue of this list says the same thing.

## 6800: lint:oxlint red in 21 of 33 Pi packages on 227 findings

### Verdict

Cannot tell.
The exact current count is missing:
later commits cleared some findings,
including `81931e2a6a` for 50 search-fetch findings and `900324a270` for subagent-driver,
so the 227 figure is stale.
A build-first `lint:oxlint` run of all 33 packages is needed,
and this run ran no build or test suite.

### Real run or reader's observation

A real run met the state:
the issue measured 21 red packages on 227 findings on 2026-12-01,
and its comment re-measured the same result after merging `d43f2a3efb`.

### What is lost

Time while it stays:
unnamed lint debt keeps package tasks red and no workflow runs them on `main`.

### Later changes and other issues

No later change overtook it.
Issue 6726 names the same debt in subagent-driver,
now at zero,
and issue 6719 names the three openai-fast findings.

## 6805: a command's push-record reading claims what the service holds

### Verdict

No longer holds.
The round merged as `62236615ed` split `reading_in_the_service` from `reading_in_a_command`;
the command's reading now says only what it can prove,
and its test asserts the line does not say `has not handed them over yet`.

### Real run or reader's observation

A reader's observation:
the issue's finding is a second-pass read of `0.6.1-alpha.59`;
nothing was built or executed for it.

### What is lost

A wrong result a user meets:
a command prints that the service has not been handed the programs,
and a hung command leaves the push waiting with no bound.

### Later changes and other issues

The split of the Git wrapper's crate moved the source files the issue cites.
No other issue of this list says the same thing.

## 6849: cargo-shadow writes its scope start mark on descriptor 200, which dash refuses

### Verdict

No longer holds.
The round on this issue merged as `d3b3e0d611`:
`scope_start_mark.rs` now takes the descriptor number,
and the mark is written on descriptor 9,
which dash accepts.

### Real run or reader's observation

A real run met the state:
on rented Ubuntu 24.04 and 26.04 machines with dash,
the line exited 2 with `sh: 1: Syntax error: Bad fd number` and the mark pipe received 0 bytes.

### What is lost

A wrong result a user meets on a dash host:
`cargo-shadow` cannot update a stale lockfile and every bounded call fails before its program starts.

### Later changes and other issues

No later change overtook it.
Issue 6875 is the follow-up about the same mend's records and another manager refusal.

## 6867: pnpm-shadow's no-real-pnpm line names itself and omits empty folders

### Verdict

Holds.
`package/pnpm-shadow/cli/src/passed_over_line.rs` still names the shadow's own program for `IsThisShadow` on every failing run and still leaves out PATH folders with no `pnpm`.
No owner answer to the two questions is recorded.

### Real run or reader's observation

A real run met the state:
the round ran six fixtures (a dangling link,
a folder,
a 0644 file,
each with and without a stand-in behind it) and quoted the printed block.

### What is lost

A confusing diagnostic a user meets on every failing run,
which asks the reader to keep the shadow entry and does not account for every PATH folder.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6868: search-shadow's mixed terminal and redirected stream behaviour is undecided

### Verdict

Holds.
The owner's 2026-12-01 answer chose 8 MiB on each stream and did not decide the mixed shape;
the built behaviour still runs the tool as a child and caps only the redirected stream,
as `CappedStreams::of_streams` and the README state,
with no owner acceptance recorded.

### Real run or reader's observation

A real run met the state:
the round ran two controls on a real process behind `script`'s pseudo-terminal in both mixed directions,
323 tests passed on its last tree.

### What is lost

Nothing a user meets is lost today;
the built rule stands and only the owner's answer confirming or changing it is missing.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6875: cargo-shadow dash captures are not like-for-like and Ubuntu 26.04 refuses RuntimeMaxSec

### Verdict

Holds.
The comment sizing the issue records that the first three points remain gaps in the records and that no round runs for them.
The tool still asks every scope for `RuntimeMaxSec=`,
and on Ubuntu 26.04 the user manager refuses it and the run falls back to the weaker process-group path;
why and what a person sees are still unread.

### Real run or reader's observation

A real run met the state:
the round on issue 6849 met the refusal on Ubuntu 26.04 with `Unknown assignment: RuntimeMaxSec=30s` and `Cannot set property RuntimeMaxUSec, or unknown property`.

### What is lost

Time (two controls fail on that image for the image's reason) and an unknown misleading message a person on such a machine may meet.

### Later changes and other issues

No later change overtook it.
Issue 6849 is the mend whose records this issue follows up.

## 6876: the Claude subagent context script lives only in scratch

### Verdict

No longer holds.
`43ba46c325` added `report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer` to `package/pi-shared/subagent-driver` with tests,
merged as `1e1780a200`,
and `0284f636ee` points the `pi-as-subagent` skill at the task with no scratch path.

### Real run or reader's observation

A real run met the state:
the issue measured two merge owners' transcripts at about 2,360 million tokens of context over 4,531 answers.

### What is lost

Time while it stays:
the script expires under the day-old cleaner and the skill points to a scratch path.

### Later changes and other issues

No later change overtook it.
Issue 6893 also covers moving round tools from scratch into the driver package.

## 6889: mvm-cli create asks OVHcloud for an image with an empty identifier

### Verdict

No longer holds.
The code was fixed by the merge `3be219d6eb` (`fce03a61a0`):
`getImage` refuses an empty identifier and the reader returns an empty account without a request.
The issue stays open only because its first done condition,
the OVHcloud API states for an instance answer with no image,
is not documented.

### Real run or reader's observation

A real run met the state once:
a create in `BHS5` failed with `OVHcloud GET /v1/cloud/project/<project>/image/ gave no readable answer: the image's body is a list`.

### What is lost

Nothing now for the program path;
the remaining gap is a missing record of the provider's states.
While the defect stood,
one create in one region needed another region.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6893: round tools live in scratch and the day-old cleaner removed two

### Verdict

Holds.
Many commands now exist in `package/pi-shared/subagent-driver` (`start-held-batches-at-the-writers-pace`,
`start-batches-in-turn-and-say-which-rounds-did-not-start`,
`hold-a-batch-until-every-named-round-has-merged`,
`wait-for-the-rounds-a-session-acts-on`,
and `write-a-prompt-and-its-batch-entry-from-a-frame`),
but the README still says to leave the stopgap unit running and that the scratch copies stop only after the session's switch.

### Real run or reader's observation

A real run met the state:
on 2026-12-02 the cleaner removed the batch starter under a running unit,
eleven batches were logged as started while nothing started,
and a briefs folder was removed while a brief script still pointed at it.

### What is lost

Time:
rounds stand unstarted and a helper has to be rebuilt.

### Later changes and other issues

No later change overtook it.
Issue 6876 was another scratch tool moved into the same package.

## 6898: git-policy-cli rented gate lint prints a permission-denied logger line

### Verdict

No longer holds.
`d596bb8898` (`59429aa79c`) moved the gate scratch root out of `node_modules/.monochromatic`,
and the full rented gate in `ced9ff389e` showed zero EACCES lines and zero logger-file-sink errors.

### Real run or reader's observation

A real run met the state:
two whole gates on 2026-12-02 printed the `EACCES` line once each while the lint still exited 0.

### What is lost

Nothing a user meets:
only the log file on a gate machine that is destroyed minutes later.

### Later changes and other issues

The split of the Git wrapper's crate moved its Rust sources;
this gate script is under `bin` and stayed in place.
No other issue of this list says the same thing.

## 6904: a bound slot refusal control was red in one threaded run

### Verdict

No longer holds.
The comment records the premise was wrong and the fix merged as `c9bf81662c`;
the control and its sibling now assert the refusal's own advice from the constant its sentence interpolates,
confirming the cause with file and line.

### Real run or reader's observation

A real run met the state:
the round on issue 6665 saw the control fail in a threaded run on a rented machine.

### What is lost

Nothing a user meets;
a red control guards nothing and makes a module's whole run noisy.

### Later changes and other issues

The split of the Git wrapper's crate moved the source files the issue cites.
No other issue of this list says the same thing.

## 6907: renew the aquati.cat build signing key by 2028-12-02

### Verdict

Holds.
The runbook step still stands in `package/ssg/aquati.cat/HANDOVER.first-publish-setup-and-publish.md` under "In 2028,
before 2028-12-02",
with the key fingerprint expiring on 2028-12-02 and no renewal recorded.

### Real run or reader's observation

A plan:
the issue comes from the runbook,
not from a failed run.

### What is lost

Nothing until the expiry date;
after it,
every install on the origin stops because no build arrives.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6918: prefer-readonly-parameter-type prints a stack trace for task.ts

### Verdict

Holds.
`readonly-rule-visitor.ts` still catches the bridge error and calls `rl.warn` with `${error.reason}: ${caughtValueStack(error)}` for a file no TypeScript project includes,
such as each package's `task.ts`.

### Real run or reader's observation

A real run met the state:
`mise run //package/ssg/aquati.cat:lint` printed the warning and stack trace on every run while exiting 0 with zero findings.

### What is lost

A misleading diagnostic a maintainer meets on every package lint:
a stack trace that reads like a failure although nothing failed.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6919: toolchain update held node

### Verdict

No longer holds.
`chromapm.lock.json` now pins `node` `26.15.0` with its arm64-musl archive,
moved by the daily update `74d42b4b36`,
so the lookup the issue describes no longer holds.

### Real run or reader's observation

A real run met the state:
the daily update lookup failed on nights from 2026-12-04 to 2026-12-10 and held `node` at `26.13.1`.

### What is lost

Nothing now;
while it stood,
the tool stayed at the older version for nights.

### Later changes and other issues

`chromapm` replaced `mpm-shadow`;
the issue's commands and README reference `mpm-shadow` no longer exist.
No other issue of this list says the same thing.

## 6921: type checks red on main on their own source

### Verdict

Holds.
The tsdoc part was fixed by `9c75df8fcb`,
but other checks remain:
`package/config/tofu` and `package/git-clone-size/cli` still pass `stdin: { string: ... }` to `nano-spawn`,
and `package/upstream-fork/conf.fuzz` still passes `rootSchema: { properties: {} }` to `createConf`.
The two other failures (the missing container image for `package/ide/app` and `dylint_linting` on the pinned nightly) also stand.

### Real run or reader's observation

A real run met the state:
a survey round ran every distinct check the daily update found red on 2026-12-04,
built each package,
and ran each check again.

### What is lost

Time:
four checks stay red on `main` and the daily update reports them as known.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6923: every git start lists lock-holder records and walks rr-cache

### Verdict

No longer holds.
`be0d173092` added `rr-cache` and `cli-git-lock-holders` to the lock pass's `SKIPPED_FOLDERS`,
and `8b447cb8f4` bounds one reading of the record folder.
The checkout has moved to ZFS since,
and its record folder holds 125,649 files now.

### Real run or reader's observation

A real run met the state:
the issue measured about 1.2 s added to every Git command on 2026-12-05,
with 4,094 listings under `.git/rr-cache` and 1,756,015 holder records.

### What is lost

Time:
every Git command in the main checkout paid about 1.2 s before real Git started.

### Later changes and other issues

The split of the Git wrapper's crate moved the cited `lock_holder_records.rs` path,
and the checkout's move to ZFS on 2026-12-13 changed the checkout's dataset and record count.
No other issue of this list says the same thing.

## 6924: a Code Mode question closes unanswered at the 2-hour script limit

### Verdict

No longer holds for the project's loop:
`9a8b2cd9ee` landed the owner's no-rule direction,
making the stop-reminder treat a question closed by the script limit as already asked until the user types,
so it no longer blocks a stop with "Ask it with the AskUserQuestion tool".
The external Claude Code 2-hour script limit itself remains.

### Real run or reader's observation

A real run met the state:
three asks in session `85326c97` closed unanswered after two hours each,
and the stop hook then blocked the prose question and forced another ask.

### What is lost

Time and the owner's attention:
the ask-wait-close-reask loop spent three two-hour waits.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6925: translation-repair/page-pass build before lint:types fails

### Verdict

Holds.
No later commit changes the package build or records the check green;
the package files changed only by style and by the `buildAndLint:types` task addition,
and issue 6943's comment says the same check broke again for the same cause.

### Real run or reader's observation

A real run met the state:
the daily update ran the build before `lint:types` and it failed without printing a line starting with `error`.

### What is lost

Time:
the package's type check does not run and `main` carries a broken build report.

### Later changes and other issues

No later change overtook it.
Issues 6930,
6932,
6933,
6934,
6943 and 6964 report the same build/type-check failure class in other translation-repair packages.

## 6926: dependency-catalog-cli-cube report scene shows no points

### Verdict

Holds.
`package/dependency-catalog/cli-cube/src/render-html.ts` still builds its entry from `'src', 'scripts', 'controller.ts'` where the folder is `src/script`,
and no later commit changes the scene or its data.
The issue's comment leaves it open for the missing scatter points.

### Real run or reader's observation

A real run met the state:
the report was opened in headless Chromium through `agent-browser` and drew only bunched axis labels,
with 111 download probes refused with HTTP 429;
nobody looked further.

### What is lost

A wrong result a user meets:
the generated report draws no scatter points,
and the run on `main` fails on the entry path until issue 3111 is mended.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6929: package/terminal/app lint:clippy fails after the daily update

### Verdict

Cannot tell.
No later commit records a green `lint:clippy`,
and `package/terminal/app/Cargo.lock` still names `clipboard-win` 5.5.0;
a fresh clippy run is needed,
and this run ran no build or test.

### Real run or reader's observation

A real run met the state:
the daily update ran `mise run //package/terminal/app:lint:clippy` and it failed with `error: failed to download 'clipboard-win v5.5.0'`.

### What is lost

Time while it stays:
a package's clippy check is red on `main` and reported by the update.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6930: translation-repair/lane-contest build before lint:types fails

### Verdict

Holds.
No later commit changes the package build or records the check green.

### Real run or reader's observation

A real run met the state:
the daily update build failed before `lint:types` without a line starting with `error`.

### What is lost

Time:
the package's type check does not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6925,
6932,
6933,
6934,
6943 and 6964 report the same failure class.

## 6932: translation-repair/artifact-pool lint:types fails after the daily update

### Verdict

Holds.
No later commit changes the package build or records the check green.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and it failed without a line starting with `error`.

### What is lost

Time:
the package's type check does not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6925,
6930,
6933,
6934,
6943 and 6964 report the same failure class.

## 6933: translation-repair/translate-stage lint:types fails after the daily update

### Verdict

Holds.
No later commit changes the package build or records the check green.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and it failed without a line starting with `error`.

### What is lost

Time:
the package's type check does not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6925,
6930,
6932,
6934,
6943 and 6964 report the same failure class.

## 6934: translation-repair/adjudication lint:types fails after the daily update

### Verdict

Holds.
No later commit changes the package build or records the check green.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and it failed without a line starting with `error`.

### What is lost

Time:
the package's type check does not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6925,
6930,
6932,
6933,
6943 and 6964 report the same failure class.

## 6935: toolchain update held watchexec

### Verdict

No longer holds.
`chromapm.lock.json` now pins `watchexec` `2.9.1` with its Linux archives,
moved by the daily update `74d42b4b36`,
and the issue's own comment records the upstream release's empty-assets cause.

### Real run or reader's observation

A real run met the state:
the daily update lookup failed on the nights of 2026-12-10 and 2026-12-11 and held `watchexec` at `2.8.0`.

### What is lost

Nothing now;
while it stood,
the tool stayed at the older version for nights.

### Later changes and other issues

`chromapm` replaced `mpm-shadow`;
the issue's README and task references to `mpm-shadow` no longer name an existing package.
No other issue of this list says the same thing.

## 6936: five forced-removal guest arms assert stale command literals

### Verdict

No longer holds.
Round 857 merged as `70ffa2481c` (`39bd4bd00e`) and updated the six stale command literals across three forced-removal guest test files;
the rented ZFS run then passed 18 of 18 arms.

### Real run or reader's observation

A real run met the state:
on a rented OVH ZFS guest `e2e/removal-force-guest.ts arm` gave 13 passed and 5 failed on the assertion literals,
none on a removal.

### What is lost

Time:
the forced-removal guest driver is red on `main` and five arms fail before their real assertions.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6937: every_test_wait_is_bounded is red on the btrfs subvolume show call

### Verdict

No longer holds.
Round 856 (`ce58775a3e`,
tip `5056818af8`) replaced the unbounded `.output()` in `btrfs_subvolume_show` with `output_of_within_bound(&mut command, CHILD_TEST_DEADLINE)` and `Stdio::null()`,
and the control passed in later rented gates.

### Real run or reader's observation

A real run met the state:
on a rented OVHcloud machine the guard failed with the `btrfs_subvolume_show` unbounded-wait finding.

### What is lost

Time:
the source guard is red on `main` and a round running it reports a failure older than its own change.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6938: package/git-policy/cli lint:clippy fails on borsh download

### Verdict

No longer holds.
The issue's comment verifies on `main` `5172327aec` that crates.io serves `borsh-1.9.0.crate` and that the full rented release gate merged as `86b16aeb2d` built the package and passed clippy and the whole Rust suite.

### Real run or reader's observation

A real run met the state:
the daily update failed `lint:clippy` with `error: failed to download 'borsh v1.9.0'`.

### What is lost

Nothing now;
while it stood,
clippy could not build the package.

### Later changes and other issues

No later change overtook it.
Issue 6939 reports the same failed download in the fuzz sidecar.

## 6939: package/git-policy/cli.fuzz lint:types fails on borsh download

### Verdict

Cannot tell.
`package/git-policy/cli.fuzz/Cargo.lock` still names `borsh` 1.9.0,
and no log in the issue or its comments records a green `cli.fuzz` type check;
a fresh run is needed,
and this run ran no build or test.

### Real run or reader's observation

A real run met the state:
the daily update failed `lint:types` with `error: failed to download 'borsh v1.9.0'`.

### What is lost

Time while it stays:
the sidecar's type check is red on `main` and reported by the update.

### Later changes and other issues

No later change overtook it.
Issue 6938 reports the same failed download in the main package and records a later green build there.

## 6940: music-player quiet routine Ogg demuxer logs by default

### Verdict

Holds.
`package/music-player/desktop-app/src/logging.rs` still builds its fallback from `SILENT_TARGETS` (ICU only) and `DEFAULT_LEVEL` `info`;
it does not add `symphonia_format_ogg::demuxer=warn`.

### Real run or reader's observation

A real run met the state:
the installed desktop release 0.1.15 emitted four pairs of `INFO` records during a paused scan,
and `RUST_LOG=info,symphonia_format_ogg::demuxer=warn` hid them.

### What is lost

Time:
terminal output is filled with routine Ogg demuxer records on each cold scan.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6941: music-player benchmark reusing the Ogg reader across duration and peak scans

### Verdict

Holds.
The experiment is not built:
`measure_peek.rs` still opens the file through the duration probe and the true-peak worker opens it again,
and no later commit adds the prepared-reader handover.

### Real run or reader's observation

A real run met the current state:
a file-specific `strace` on a 90-second Opus fixture recorded two successful opens and 128,955 bytes returned to the duration probe.
The change itself is a plan.

### What is lost

Nothing a user meets is lost beyond scan time;
the opportunity is one fewer open and seek per uncached track.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6942: music player deck text wrong alignment

### Verdict

Holds.
No later commit changes the deck's alignment or layout,
and the issue's screenshot and follow-up question about middle-out stand unanswered.

### Real run or reader's observation

A reader's observation:
the issue is a screenshot of the running music player's deck,
not a test run.

### What is lost

A wrong result a user meets:
the deck text renders misaligned.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6943: package/translation-repair/bench lint:types fails after the daily update

### Verdict

Holds.
No later commit changes the package build or records the check green,
and the issue's comment on 2026-12-14 says the same check broke again for the same cause.

### Real run or reader's observation

A real run met the state:
`buildAndLint:types` failed without a line starting with `error` on 2026-12-12,
and the same failure recurred on 2026-12-14.

### What is lost

Time:
the package's type check does not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6925,
6930,
6932,
6933,
6934 and 6964 report the same failure class.

## 6944: package/pi-plugin/advisor lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host,
which fixes the TS2739 error in `fake-extension-host.ts`.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `../../pi-shared/extension-verification/src/fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6945 through 6961 and 6963 report the same missing `ExtensionAPI` members in the shared fake host.

## 6945: package/pi-plugin/agent-settled-notification lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944,
6946 through 6961 and 6963 report the same shared-host error.

## 6946: package/pi-plugin/ask-user-question lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944,
6945,
6947 through 6961 and 6963 report the same shared-host error.

## 6947: package/pi-plugin/bash-poke lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6946,
6948 through 6961 and 6963 report the same shared-host error.

## 6948: package/pi-plugin/cost-dismissal lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6947,
6949 through 6961 and 6963 report the same shared-host error.

## 6949: package/pi-plugin/current-time-context lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6948,
6950 through 6961 and 6963 report the same shared-host error.

## 6950: package/pi-plugin/goal lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6949,
6951 through 6961 and 6963 report the same shared-host error.

## 6951: package/pi-plugin/guardrail lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6950,
6952 through 6961 and 6963 report the same shared-host error.

## 6952: package/pi-plugin/model-retirement lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6951,
6953 through 6961 and 6963 report the same shared-host error.

## 6953: package/pi-plugin/neuralwatt lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6952,
6954 through 6961 and 6963 report the same shared-host error.

## 6954: package/pi-plugin/openai-fast lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6953,
6955 through 6961 and 6963 report the same shared-host error.

## 6955: package/pi-plugin/qwen-token-plan-individual lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6954,
6956 through 6961 and 6963 report the same shared-host error.

## 6956: package/pi-plugin/rate-limit-fallback lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6955,
6957 through 6961 and 6963 report the same shared-host error.

## 6957: package/pi-plugin/spawn lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6956,
6958 through 6961 and 6963 report the same shared-host error.

## 6958: package/pi-plugin/statusline lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6957,
6959 through 6961 and 6963 report the same shared-host error.

## 6959: package/pi-plugin/terminal-title lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6958,
6960,
6961 and 6963 report the same shared-host error.

## 6960: package/pi-plugin/thinking-default lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6959,
6961 and 6963 report the same shared-host error.

## 6961: package/pi-shared/extension-verification lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6960 and 6963 report the same shared-host error.

## 6962: package/rolldown-plugin/import-attributes lint:types fails with TS2741

### Verdict

Holds.
`package/rolldown-plugin/import-attributes/src/index.unit.test.ts` still defines `RESOLVE_OPTIONS` without `importerPhase`,
while `rolldown` remains at 1.5.0 in the lock and the issue reports that version requires the property.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2741: Property 'importerPhase' is missing ... but required in type 'ResolveIdExtraOptions'`.

### What is lost

Time:
the package's type check does not run on `main`.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6963: package/search-fetch/pi-plugin lint:types fails with TS2739

### Verdict

No longer holds.
`304b70e72b` implemented `registerPendingNamespace` and `getPendingNamespaces` on the shared fake extension host.

### Real run or reader's observation

A real run met the state:
the daily update ran `buildAndLint:types` and failed with `TS2739` in `fake-extension-host.ts`.

### What is lost

Time while it stayed:
the package's type check did not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6944 through 6961 report the same shared-host error.

## 6964: package/translation-repair/run lint:types fails after the daily update

### Verdict

Holds.
No later commit changes the package build or records the check green,
and the issue is from the 2026-12-15 daily update.

### Real run or reader's observation

A real run met the state:
`buildAndLint:types` failed without a line starting with `error`.

### What is lost

Time:
the package's type check does not run on `main`.

### Later changes and other issues

No later change overtook it.
Issues 6925,
6930,
6932,
6933,
6934 and 6943 report the same failure class.

## 6965: migrate type checking and type-aware lint to tsrs

### Verdict

Holds.
No migration to `tsrs` exists:
the repository still uses `tsc` and `oxlint-tsgolint`,
and no commit records the change.

### Real run or reader's observation

A real run met the motivating state:
the issue reports the `tsc --api` server panicking intermittently in several lint runs on 2026-12-15,
tracked as issue 6268.
The migration itself is a plan.

### What is lost

Time:
intermittent lint crashes prove nothing and cost reruns while the Go bridge stays.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6966: check Qwen 1214, qwen4-max and the thinking cap once the quota resets

### Verdict

Holds.
The check is blocked by the Qwen plan's monthly quota,
which resets at 2026-12-18 16:00 UTC,
and no answer is recorded yet.

### Real run or reader's observation

A real run met the blocking state:
every request answered `429 insufficient_quota` on 2026-12-15.
The three checks are a plan.

### What is lost

The three model changes remain unverified until the checks run,
so a wrong model or a refused `thinking_budget` field could reach users unshown.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6967: hardware-error-watch records an orderly reboot as an unclean reset

### Verdict

Holds.
The fix exists only on the unmerged branch `fix/hardware-error-watch-an-orderly-reboot-is-no-attested-reset`;
`reset.ts` on `origin/main` still answers `previous-boot-unclean` when the shutdown writer is missing.

### Real run or reader's observation

A real run met the state:
the workstation reboot on 2026-12-15 made the watcher record `attested reset-without-clean-shutdown`,
and `since-boot` still exited 1 on that line three hours later.

### What is lost

A wrong result a user meets:
an orderly reboot is recorded as hard evidence of an unclean reset and `since-boot` exits 1 falsely.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.

## 6968: hardware-error-watch counter poll is transient and does not return after a reboot

### Verdict

Holds.
`package/hardware-error/watch/systemd` ships only `hardware-error-watch.service`;
the counter poll is still a transient unit started by hand,
and the runbook still describes the hand start.

### Real run or reader's observation

A real run met the state:
after the 2026-12-15T07:01:25-05:00 reboot the poll was absent until 10:16:28,
so nothing read pool health or Btrfs error counts for three hours fifteen minutes.

### What is lost

Time and coverage:
no health or error-count reading runs after a reboot until a person starts the poll,
and a failure in that window would go unseen.

### Later changes and other issues

No later change overtook it.
No other issue of this list says the same thing.
