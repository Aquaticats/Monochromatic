# Current work on the Git wrapper Rust port

## Scope at 2026-12-21T21:00:57-05:00

[Issue 6360][issue] is active.
The [owner's decision][scope] records the November choices and the expanded December scope.
Pi compared the [original deletion list][plan] with the current paths.
Codex verified the original answer and counted tracked files independently at `510c6a18617`
using `git ls-files` and the newline count of each TypeScript source.

- The November list still names 145 current files with 36,239 lines.
- A further 655 files have 229,119 lines.
- The total is 800 files with 265,358 lines.
  The `bin` folder has 607 files and `e2e` has 193.
  The unit tests account for 177 of those files.
- Outside the count are the 12 TypeScript files of `cli.fuzz`
  and the shared mutation package's 129 TypeScript files.
  The shared package still has independent users.

The original file names are useful when comparing behavior.
They no longer describe a safe deletion order.
The new files include both dependencies and consumers of the initial list.
Check references and tests at each removal.
The initial work creates the accepted sidecars and exercises the TypeScript on fixed inputs.
A runner or a test stays in service until both versions have passed the same controls.
The current reference includes the resolved caller settings and the interrupted-add control of issue 7159.
Keep the capture commit separate from the port and the removal commit.

## Choosing replay inputs at 2026-12-21T21:00:57-05:00

The [accepted plan][plan] requires the owner to choose the size of the fixed seed set.
The recorded run for seed 1 on 2026-10-14 had 36 passing and 2 skipped scenarios.
No duration or success rate is inferred for the current suite.
[The parser](../../package/git-policy/cli/e2e/seeded-random-fixture.ts) accepts unsigned 32-bit decimal values.
The [chosen inputs][scope] retain seed 1 and exercise the lower and upper accepted values.
This checks boundary inputs as well as the historical example with three full suite runs per comparison arm.
A larger set including additional interior seeds exercises more scheduling choices at the cost of more complete runs.
The approved set is `0`,
`1` and `4294967295`.
No scenario will be deleted on the strength of an unverified comparison.

## Import order at 2026-12-21T21:51:36-05:00

Codex parsed the [inventory](git-wrapper-port-typescript-imports-2026-12-21.json) at `a7c5042df55`.
Each entry of `files` has its checkout path,
line count and an array of zero-based indexes into `files` for the imports in scope.
`consumerFirst` is an array of groups in which each consumer precedes its dependencies outside its own group.
Keep each cycle together unless a change has broken that cycle.

The input was `git ls-files` for TypeScript,
including `.mts` and `.cts`,
in the wrapper,
fuzz and shared mutation packages.
`parseSync` from `rolldown/utils` found the static imports,
re-exports and literal dynamic imports.
The shared engine's `./ts` and `./ts/*` exports resolve to `src/index.ts` and `src/*`.
All 941 files parsed with no unresolved relative imports or computed dynamic imports.
The 3,367 edges include 45 through the shared engine's package name.
Of 276 files with no incoming edge in this set,
54 are outside the test file names.

Codex computed strongly connected components using walks over the graph and its reverse.
Checking every edge against the resulting order gave 914 groups with six cycles.
The largest cycle spans 16 source placement files.
The search excludes commands in `BUILD` files,
shell text,
generated paths and other packages' entry points.
Check those and rerun the source comparison before removing an implementation.

## Rust checks and controls at 2026-12-21T21:51:16-05:00

Codex added the standalone workspaces and checked their locks and library bindings.
The initial Cargo checks for the benchmark and concurrent suite each took 115.6 seconds in parallel.
These are cold observations,
not a speed comparison.
The wrapper's lock check and file enforcement passed after the workspace pins were registered.
Pi supplied the reference inputs and the seeded and latency implementations in `fc6ef8e18fd` and `f87292823fb`.
The seeded control detected changed hash arithmetic and a lost step position.
The latency controls detected a changed pair key,
a bound error and a changed verdict order.
These checks cover pure calculations.
The full scenario and benchmark runners are separate work.

The original release comparison passed the live declarations through `//:test`.
Codex ran the original again on disposable inputs,
then forced `disagreements` to return an empty list.
The second binary and stale list checks failed.
Forcing the Rust comparison to return no findings after `cdc03e69d7e` failed both fixture suites.
The active `test.unit` dependency in `3af15d15c18` runs the Rust check against the live declarations too.
The explicit result handling in `13a3becd6c4` passed Clippy and all four nextest checks with zero skips.
These results record implementation work and cite no new owner acceptance.

## Release guard removal at 2026-12-21T22:15:15-05:00

The last state with the TypeScript release test was `bf20eb7acf5`.
Codex checked the incoming references,
committed the test mapping and removed `bin/native-release-bins.unit.test.ts` in `2c38ce7c745`.
The package type check,
file enforcement and the four Rust comparisons passed after removal.
One original file is retired.
A new TypeScript test for the active push observer is also in scope until ported.

## Concurrent checks at 2026-12-21T22:27:04-05:00

The [original catalog and reports][seed-results] preserve all 39 scenarios on each chosen seed.
[Issue 7161][concurrent-defects] tracks failures in the running TypeScript suite that the port must address.
The service writes a push ID with the object name and a digest of the branch name.
The observer treated the suffix as part of the object name.
Codex reproduced the mismatch for both settled and claimed jobs,
then corrected the reader and checked missing,
duplicated and foreign work.

In a live replay the client exited with the job still pending while a maintenance item had been claimed.
The updated observer waits for the service to claim the push or reach a terminal state.
In a focused seed `0` run both service kills passed through the full claim lease.
The elapsed times were 120,541 ms with a follow-up and 120,408 ms without another wake.

The caller could run a test editor via `env node`.
Git failed to start the same editor with `env: 'node': Permission denied`.
The same Git invocation passed when its test script named the container's Node executable.
The suite now uses the interpreter that started it and retains the start of the diagnostic.
Codex verified the editor trailer,
branch switch and both foreign lock checks.
Killing an editor now reaches each intended marker and exposed leftover scratch directories.
These findings still require a complete run after repairs.

## Combining sidecar behavior at 2026-12-21T22:49:50-05:00

Pi supplied Rust ports of the base image functions,
trace miner,
gate proof and gate verdict readers.
Codex replaced the extra hash code with the wrapper's digest and lowercase encoder.
The integrated trace and gate runs at `c379c678752` each passed 43 tests.
Their executable callers still need the complete failure and cleanup checks.

Pi supplied the concurrent invariant checks and shared container arguments.
The combined concurrent sidecar passed 60 tests after integration.
The shared container code passed 63 mutation engine tests and all 43 Git container checks.
Codex removed the disconnected copy and checked the generated locks,
sidecar builds and file enforcement.
No mutation campaign ran.
No owner acceptance of the implementation is recorded.

## Repaired concurrent reference and integrated readers at 2026-12-21T23:54:34-05:00

Codex kept [the original failures][seed-results] and [the corrected reports][current-results].
The TypeScript source at `18ac538f812` produced the same catalog for seeds `0`,
`1` and `4294967295`.
Each report has 37 passes and two skips for an older Git.
The repaired probes now observe the branch identity,
the live push claim and each killed client's abandoned scratch.
The scratch control ages only disposable abandoned files and asks the actual sweep to collect them.
Pi is checking the retained commit against the branch history separately from a pruning record
and against the identity observed when recovery finishes.
These checks precede the Rust comparison of each scenario.

Pi supplied the workload and trace readers,
observations,
hook and editor executables,
container arguments,
guest commands,
placement and lock readers and shared mutation code.
Codex combined them in `392d0f685a7`.
The integrated nextest checks passed 388 container tests,
106 concurrent tool tests and 262 shared mutation tests with zero skips.
The Rust Cargo fixture executable and the literal source fixtures are part of these checks.
The results cover components.
They do not prove a complete Rust catalog replay or a live campaign.

At `ec6b6c876e6` the wrapper has 606 TypeScript files under `bin` and 207 under `e2e`.
Comparing `git ls-files` with `git diff --name-status 510c6a18617 ec6b6c876e6`
shows the one release test removed and 14 TypeScript additions from the suite repair.
Every addition remains in scope.
Codex checked the merged branches on both local and remote `main` before removing the completed working refs.
No owner acceptance of the new implementation is recorded.

[current-results]: ../../package/git-policy/cli.e2e/fixtures/concurrent-commit-suite/current-service/README.md

[seed-results]: ../../package/git-policy/cli.e2e/fixtures/concurrent-commit-suite/before-repair/README.md
[concurrent-defects]: https://github.com/Aquaticats/Monochromatic/issues/7161

[issue]: https://github.com/Aquaticats/Monochromatic/issues/6360
[scope]: ../decision/git-wrapper-typescript-port-and-current-scope.md
[plan]: git-policy-cli-typescript-to-rust.md

## Integrating the runners at 2026-12-22T02:30:33-05:00

The readers and operations in `747ca53425c` include 48 matching local and remote branch tips.
Pi supplied the reference captures,
Rust operations and controls.
Codex compared each branch to its scope,
recovered the implementation files left outside five earlier commits by the repository refusal,
combined the declarations and checked the integration.
The merge touched only the four Git sidecars and the shared mutation engine.
The TypeScript implementations still serve the commands whose Rust bindings are incomplete.

The integrated selections initially passed 210 concurrent tool tests,
338 shared mutation tests,
60 benchmark tests and 18 Git mutation tests.
The initial container selection passed 1,329 out of 1,344.
The failures exposed helpers using today's Rust row for a historical tag,
index digests for two reformatted Markdown files,
and a fixture tree excluded by `target/` and `meta.json`.
Codex restored the original lock from the capture revision,
verified its digest against the vector,
preserved the fixture tree under inert names and checked that only Markdown whitespace changed.
The live command expectations prove the original tag before varying the Rust argument and digest.
The corrected selections passed 80 movement cases,
12 image and index cases and 13 command cases.
The fresh toolchain checks then passed five Git reader tests and 43 machine and gate tests.
Sharing one checked local calendar conversion fixed the incompatible declarations of `localtime_r`.
The 20 branch and timestamp checks passed.

These are overlapping selections.
They establish the components exercised by their named fixtures.
The comparisons still needed include the complete concurrent scenarios and the executable dispatch paths.
No live campaign or rental ran.
The owner has not accepted this implementation.

## Repository setup and placement comparisons at 2026-12-22T04:21:46-05:00

Pi captured the TypeScript behavior and implemented the individual readers.
Codex combined the branches and checked both declaration order and the selection of nextest binaries.
The merged readers in `5fa94abf966` passed 180 selected cases.
The final source path group passed three index checks and 37 cases in the direct and fixture binaries.
Another 422 tests in the other new binaries had names outside the first filter.
Codex selected these by binary with the original names excluded and all passed.
The combined file placement,
manifest use,
lifted library and linter checks in `d941dd868e8` passed 272 selected tests.
Both integrations retain the original line endings of captured manifest bytes.

The integration at `63a2f3e1edf` joins the repository's concrete runner to the process tracker,
the service to the requested Git directory and workers to the selected checkout.
Codex replaced the independent fixture launcher and exercised the real command path.
All ten selected repository and service tests passed.
Substituting the direct Git environment for the worker's wrapper environment broke the setup check.
Restoring the wrapper environment passed it again.
The combined run passed 78 checks including setup,
amend evidence,
service recovery,
worker plans,
shared edits and commit barriers.
The real-service test here used a private stand-in which implements the service lifecycle.

In `df84173d82a` Codex checked a real held editor in an isolated nextest process.
Direct cancellation worked,
but the timeout path saw zero active worker groups.
The control stopped and reaped its own child before failing.
At `4f635277c28` the suite and worker use one process tracker.
All 19 selected worker and process checks passed,
including scenario cancellation and an already settled child.
Codex compared both main tips and removed 61 superseded local and remote branches with no linked checkout.

No full Rust seed replay or owner acceptance is asserted by these results.
Keep the TypeScript catalog and all unmatched entry points until the corresponding live comparisons pass.

## First live Rust catalog at 2026-12-22T05:29:21-05:00

Pi ported the workload families and the container command implementations.
Codex integrated them with the repository,
service,
observer and worker tracker in `d2cc40ed300`.
Integration exposed a duplicate queued worker and an unavailable connection reader in the trace workload.
All callers now use the live worker's process ID.
The service and client interruption paths keep the actual started attempt.
The selection of 61 workload and observation tests passed.
The shared lifecycle and worker checks passed 34 cases.
The trace and socket selection passed 21.
The entries for all 39 catalog names,
including the ones the installed Git skips,
reached setup in `feat/git-policy-cli-bind-live-catalog`.
Unknown fault points were rejected before repository creation.

The first gate integration had 23 passes and two stale fixture index failures.
Codex compared the original Markdown bytes to their recorded digests.
The sequence of words and the rendered plain text were checked separately.
Only line wrapping differed.
The corrected image and index checks passed 25 cases.
The split checks in `d2cc40ed300` passed 202 selected cases.
The file and library readers combined with round five in `a09f9fe7e59` passed 169 more.
These are selections and some overlap.

The inner Rust consumer at `a8a7c0ad959` ran in the [reference image][seed-results] with Git `2.56.1`,
two CPUs,
2 GiB of memory and no network.
For each selected seed all 39 scenario names appeared in order.
Each printed workload prefix matched the [TypeScript capture][current-results].
Each run passed 36,
skipped the two scenarios for Git before 2.40 and failed one.
The run at seed 1 matched all sorted attempt exits.
Seed 0 differed in which replay attempts failed.
At the upper bound the killed baseline client exited by signal where the original client returned 0.
Keep those differences visible when comparing observations.

In [issue 7193][prune] the prune case failed at seeds 0 and 1.
In [issue 7194][foreign] a successful foreign lock case left a service directory.
Codex checked the directories before the containers ended.
They still held both captured and commit indexes.
The first process listing found 263 Git zombies and two editor zombies under the consumer as PID 1.
With Podman's init process holding PID 1 neither boundary run had those zombies when inspected.
Both still had leftovers.
The process limit events recorded no refusal on the checked runs.

An isolated prune control saw two scratch trees at client exit and none on the next check.
The wider comparison at `676b7aa9215` kept the service alive for the existing five second collection window.
The disjoint commits still left directories on all seeds.
Some index writes and staged hook operations also reported a silent service.
Codex retained the invariant and the service diagnostics.
A deterministic test at `a3eecd91d6c` held an actual deletion and the process's only blocking place.
No second removal waited for its turn and its index stayed behind.
The change at `e60152a4df1` schedules that work through the bounded slow jobs.
All ten selected tests passed,
including the original failure and the rule that an unanswered submission keeps its tree.
The candidate needs fresh image comparisons and a check of the separate service timeouts.
Keep the original consumers and independent expected catalog.
No owner acceptance or full parity is recorded here.

[prune]: https://github.com/Aquaticats/Monochromatic/issues/7193
[foreign]: https://github.com/Aquaticats/Monochromatic/issues/7194

## Comparing both checkers on live observations at 2026-12-22T06:21:24-05:00

Codex rebuilt the wrapper image with the bounded cleanup change at `e60152a4df1`.
The TypeScript and Rust consumers ran separately in that same local image with Git `2.56.1`.
Podman supplied an init process,
two CPUs,
2 GiB of memory,
a limit of 512 processes and no network.
Each consumer ran the complete catalog at seeds 0,
1 and 4294967295.
Each run reported 37 passes and the same two skips for Git before 2.40.
The scenario names,
order,
workload fingerprints,
planted failures and reasons for skipping matched.
No retained index or unanswered write recurred in this comparison.
It cannot establish that every service timeout had the same cause.

At seed 0 in `concurrent-trace-replay`,
the TypeScript workers `t13` and `t14` exited 1 and 0 respectively.
The Rust pair exited 0 and 1.
The check in `scenario-expectation-fixture.ts` accepts a reported conflict,
a commit already present or a changing branch.
At seed 4294967295 in `sigkill-offset` the TypeScript client returned 0 and the Rust client was killed.
The kill point in `scenario-sigkill-fixture-the-kill-points.ts` allows either outcome.
Neither comparison requires the operating system to choose the same winner.

A separate capture run for each consumer at each seed recorded the inputs at the checker boundary.
The Rust checks in `f83484f615f` replayed all 111 [TypeScript records][observations].
The TypeScript checker read all 111 Rust records in a disposable copy of the reference consumer.
Each direction covered 130,
129 and 128 attempts at the respective seeds.
The ordered findings matched for every record,
including the five deliberately planted faults per seed.
Adding one extra retained tree to every Rust observation changed the TypeScript result every time.
The consumer also checks the full list against an independent catalog before applying any scenario filter.
The omission,
duplicate,
unknown name and order controls passed.

The new host command and container build at `89ab3feae7c` passed the selected 19 checks and both package lints.
The standalone image must still run the compiled programs without a checkout.
Keep the TypeScript entry until the task graph and the remaining controls have been checked.
This record cites no additional owner acceptance.

[observations]: ../../package/git-policy/cli.e2e/fixtures/concurrent-commit-suite/observations/README.md

## The self-contained catalog and the trace command at 2026-12-22T07:56:49-05:00

Codex ran the public Pants task on the integrated implementation at `ca4a4ef6232`.
The final image held the Rust programs and trace.
It ran without a mounted checkout,
Node or installed Node packages.
The repaired task prints the argument separator its replay needs.
Codex also checked refusal of the first seed outside the unsigned range,
an unknown scenario and an unavailable Git version.

For Git 2.56.1 at seeds 0,
1 and 4294967295 each invocation reported 37 passes and two skips.
The scenario order,
workload fingerprints,
planted findings and version exclusions agreed with the TypeScript captures.
In the best-effort baseline the client finished before the kill arrived in this image.
The exact `sigkill-after-landing` scenario froze the service and killed the client on every seed.
The command then completed its follow-up commit.
The image is a test of the published `0.6.1-alpha.134` implementation.
The workspace moved to the next release separately.

Codex used an isolated worktree for the following controls.
The tests made no change to the separate campaign hold.

- Omitting the shadow branch base broke the same four cases in both languages.
  They were index commit,
  lint-staged,
  SSH signing and editor trailer.
  The explicit commit and amend alone had missed that change.
  Restoring the reference restored the seven selected results.
- Without the service restart,
  all six interrupted workers returned one and the follow-up returned zero.
  Both consumers reported `agents-succeed-after-restart`.
- A released hook succeeded.
  Leaving its barrier closed made both consumers stop with an error after 120 seconds.

The trace miner in `373cb4ec577` went through both public commands.
The output on 4,000 commits of the same disposable history was byte-identical at 2,742,006 bytes.
Codex compared rejected log inputs and verified an empty history failed.
The repeated option control caught a mismatch in argument handling.
The previous source is retained in the parent of `6e6ed82e785`.
No additional owner acceptance of this implementation is recorded here.

## Verifying the dependency commands at 2026-12-22T08:58:12-05:00

Pi implemented the dependency graph and remaining work readers.
Codex wired both commands at `49f92497a8f`.
Both pairs of reports gave the same status but the remaining work report counted different sets.
The TypeScript reader classified 4,805 files in the program.
The Rust reader classified 4,136.
The difference was 469 test files following their subjects,
179 module indexes with one target and 21 indexes in folders already moved.
The test was supplying a list that production callers could omit.

At `77a993b16fb` Codex withheld those extra inputs,
compared their contents separately and saw nine of 46 checks fail.
In `c706b967877` the placement reader derives the lists from the same tree it places.
The host selection passed 389 tests,
including an independent check of every classified filename.
The complete command reports then matched byte for byte.
Both `split.left` reports named 11 finished and two unfinished rounds and exited one.
Both `split.loops` reports exited zero,
including the same warning about the 30 unplaced files.
The command lints passed.

The loop command fixtures passed all 26 tests.
Pi reversed the component boundary comparison and removed the repeated-flag check independently.
The graph control failed three named tests.
The argument control failed two.
Both passed after restoration.
Codex repeated both changes in a private copy of the TypeScript inputs.
The first copy omitted the program the tests launch by filename and failed its own baseline.
Adding the program to the imported inputs made all ten original titles pass.
Changing the component boundary failed the loop cases.
Removing the flag check changed the duplicate argument refusal into a lookup at the second path.

Codex checked Pi's coverage comparison against the parsed calls and named nextest output.
The TypeScript inputs through `29e79c9631e` are the final reference before removing the independent loop group.
Keep the source character,
literal and use-declaration readers while the other commands still import them.
The graph captured on December 21 is a historical index.
Recompute imports and check callers that refer to scripts by filename before each removal.
This record cites no new owner approval.

## Measuring the release and handling failed setup at 2026-12-22T08:41:23-05:00

Codex compared both implementations in the same local container with the same installed
`0.6.1-alpha.134` executable and disposable,
remote-free 30-file repository.
Each implementation measured 30 pairs per scenario in each of three alternating runs.
Codex independently checked the scenario sequence,
round numbers,
raw pairs,
sign of the delta,
milliseconds,
median,
median absolute deviation,
95th percentile,
maximum paired deltas and verdicts for all 1,080 pairs.
All six reports passed the bound checks.
The largest paired deltas for unsigned commits ranged from 116.7 to 192.7 ms in TypeScript and
97.8 to 632.5 ms in Rust.
For signed commits the ranges were 47.1 to 154.3 ms and 46.1 to 162.4 ms respectively.
These timings do not establish that either measurement program runs the wrapper faster.

The host signing program initially refused a key inside a scratch folder.
In a private mount namespace Git could not start the signing program.
Both implementations recorded 60 failed samples per affected run.
Those reports served only as failure evidence.
No host profile changed.
The shared runner now keeps disposable keys in Cargo's build area when available.
Without Cargo it uses the private measurement directory.

The initial unsigned selection still tried to start the missing signer.
That failure and a missing wrapper also left partially prepared directories.
All three cases failed at `4c7ff70b08e`.
The repair in `d51b22056de` scopes service and signer failures to the affected measurements.
A mixed run shows the independent measurements alongside the setup error,
exits with failure and issues no complete report.
Fifty selected cases and the package lint passed after the correction.
At `634fc1d546b` both the configurable runner and the normal `native.perf` task used Rust.
The normal task built `0.6.1-alpha.135` and passed.
The configurable command ran all six scenarios with the installed release,
including the signed commits.
Its maximum signed delta was 343.5 ms.

## Cases omitted by the first guest and command adapters at 2026-12-22T09:09:09-05:00

Pi ported the guest calls,
including the adoption,
shutdown,
forced removal and measurement programs.
Codex compared the results and combined the branches.
The check used stand-ins for guests and explicit captured program arguments.
It did not start a rental or run guest scripts on the host.
The combined selection reported 157 passes and the package lint passed.

Codex checked the TypeScript lookup with empty,
local,
remote,
unknown and damaged provider records.
The first Rust test returned `mvm-machine` after the provider chose libvirt,
which answers `machine`.
At `29e79c9631e` both command builders consult the current record,
unless the caller explicitly supplied the provider.
A missing record stays quiet.
Other read and parse errors identify the path without printing the input.
The combined selection passed 119 tests.
The test now encodes records without an implicit unwrap and passed the lint.

Pi checked command startup,
stream routing,
the distinction between a missing worker and a failed status command,
and commands with a capped output or a live descendant.
Codex combined the shared implementation and the Git adapters.
The mutation tooling selection passed 30 tests with stand-ins.
The campaign remains on hold.
The container selection passed 85 of 86 tests.
Its single failure expected the tag for the recipe that still installed Node.
Codex checked the TypeScript producer and the SHA256 digest of each recipe separately.
The expected comparison now verifies the captured input reproduces the captured tag,
then computes the current suffix without using the code under test.
The recorded tag prefix,
other arguments,
exit status and streams remain checked.
All 13 cases in the affected binary passed at `5dd24ebb166`.

Codex parsed the live TypeScript sources at `29e79c9631e` and checked references by filename.
The dependency loop group in `85c3b7f754c` removed 20 files with 6,229 lines.
That commit records each original test title and its named Rust checks.
Type checking and lint passed on the 792 files remaining in the wrapper.
Keep testing each remaining caller before switching it.
No acceptance of the implementation is recorded here.

## Exercising the public commands at 2026-12-22T09:48:10-05:00

Codex ran the [ordinary concurrent task][published-7161] after the merge at `0b697af5a5f`.
With the isolated tag for this run,
Pants built the test executable of `0.6.1-alpha.135` and the new catalog image.
Seed `1` on Git `2.56.1` gave all 39 names in order,
37 passes and both skips for Git before `2.40`.
The baseline control named all five planted faults.
Garbage collection left no scratch directories at the observation point.
This was the normal seeded task on main.
The comparison of all three seeds used the self-contained catalog described in the December 22 record.

The Rust commands at `3947b50de7a` exposed a defect shared with TypeScript.
From the package folder,
both versions looked for `package/git-policy/cli` under itself.
Neither printed a reason for status `-1`.
Both resolved the manifest when given the checkout root.
The paired run of a missing directory and a valid manifest printed `-1` then `0`.

Codex committed the failing cases at `786334d2488`.
At `f5dc049c641` the task starts at the checkout root.
The command includes the system error and resolved directory if it cannot run Cargo.
The changed lines in the two captured refusals preserve every other field.
All seven manifest checks returned zero through `native.lock.check`.
The independent `lint.sidecar-locks` task passed too.

At `4a60204b09c` the build and service proof tasks use the compiled commands.
The active TypeScript checks now require the same profiles and proof order through Cargo.
They passed,
as did type checking and lint.
Two Rust command recordings still required the old Node command in the usage message.
At `9172fc6af77` the reader translates only the usage prefixes in the original recordings.
All 11 affected Rust tests and Clippy passed.
These checks replayed the proof commands in isolation.
They started no service manager on the host.

At `afd48652877` Codex added fuzz targets for the shape log,
trace,
policy events and the gate and control records.
The TypeScript option and command captures first matched the original 16 targets.
Replaying the same readers with the five additions exposed four mismatches in the Rust selection.
All 46 selected cases passed after `ec64dc372d7` registered the targets.
The standard checks used fixture inputs.
They did not run a mutation campaign.
This record cites no owner acceptance of these changes.

[published-7161]: https://github.com/Aquaticats/Monochromatic/issues/7161#issuecomment-7955403613

## Checking the timing and placement replacements at 2026-12-22T10:18:44-05:00

The TypeScript state at `61c002156af` still contains both groups.
Codex compared the actual calls and import graph against the intended removals.
Pi checked each original assertion against the Rust inputs and results.
The new [timing corpus][timing-6360] includes the original baseline,
the case that crosses a commit bound without crossing the percentile,
and the result of awaiting the first removal while the writer exits.
The new controls detected the planted differences.
The TypeScript service tests needed a shorter spelling of the same disposable runtime for their Unix sockets.
Codex verified the directory through its open descriptor and all service cases passed.
The verdict tests passed too.

The exact comparison in `5d2ef1d0348` failed six cases.
The JSON reader decoded some measured decimals to adjacent floating point values.
The test dependency in `f691e359aa7` enables `float_roundtrip`.
All 70 selected cases now pass with exact value comparisons,
including both tests of the original pending removal and both baseline readers.
The package lint passed.
The lockfile stayed unchanged.
Codex matched all 27 call sites in the performance suites to the named passing tests.
The [dated quotation record][quoted6358] still reproduces all 24 matches using its named revision.
Retire the TypeScript scanner's exception for the removed benchmark at the same time as its subject.

Pi found 55 comparisons that had checked helper answers without all the original round results.
The added tests include the paired program and library readings,
the re-export count,
nested placements and the entire claim for each changed path.
The combined selection in `f6ce93b03b6` passed 1,483 tests.
A separate selection passed the 50 tests under names the initial filter omitted.
Codex matched all 224 TypeScript test locations in the removable group to 326 distinct passing Rust names.
The work still used by the source placement and move commands stays in the checkout.
The original command comparison and the planted failures remain part of this record.
This record cites no owner acceptance of the implementation.

[timing-6360]: ../../package/git-policy/cli.bench/fixtures/complete-measurement-controls/README.md
[quoted6358]: ../../package/git-policy/cli/doc/every-commit-shape-issue-6358-names-measured-against-the-rule-2026-12-03.md

## Running the fuzz commands for real at 2026-12-22T12:02:17-05:00

Claude Code took over from Codex after its usage limit ended the session.
`3adbea37216` started the campaign and the planted controls through Rust.
All earlier checks of them had used stand-ins,
and running the public tasks exposed two defects those checks had not.

The Rust runner had no way to download `cargo-nextest`,
so a checkout without a cached archive could not build the images.
`89e01d5a2b3` downloads it over HTTPS through the client `cargo-shadow` already uses
and shares the digest check with the gate snapshot.
The first real download passed in the campaign.
The firewall rule it needs is in [its record](../troubleshooting/opensnitch-asks-for-the-fuzz-runners-download-from-github.md).

The planted run stopped at its first defect in both languages.
Thirteen of the 28 defects named files that had been renamed or text that had changed.
`48e0d0c0e68` points them at the current source,
two of them in `package/starting-and-watching-programs/core-rust`.
`every_planted_edit_matches_the_source_once` checks each edit in the ordinary tests.
The recorded results are compared with only the file and edit text translated to today's places.

The container campaign built all 21 targets and ran `rules_file` and `gate_record` for five seconds each,
with 563,061 and 523,937 executions and exit 0.
The other targets were built and not run.
All 28 planted defects were noticed.
The 55 fuzz and control tests and the package lint passed.
`9f1619372f5` removes the 12 TypeScript files.

Claude Code also ran `native-install.ts` against `install_wrapper`
and `native-gate-verdict.ts` against `gate_verdict` with the same arguments.
Exit status and both streams were identical in all 30 paired runs.
The install runs were dry runs and refusals.
None installed anything.
The verdict runs read passing,
failing and killed gates,
a log without a verdict and a missing log.
None had checks started beside the gate.
This record cites no owner acceptance of these changes.

## Running the rented checks and the guest checks for real at 2026-12-22T14:27:23-05:00

Claude Code moved `native.rented.check` and `native.rented.clippy` to `manage_remote_machine`,
which runs them in a container,
in `e378f046d74`.
There both passed on Cloud Run with 4 vCPUs and 16 GiB:
Clippy in 392 seconds and the check in 649.
With 8 GiB the compiler was killed.
All 15 compared refusals had the same exit status and streams as the TypeScript.
The first try chose this workstation's Podman and was refused by the host's AppArmor profile for Git
([record](../troubleshooting/apparmor-git-profile-denies-a-container-checkout-in-slash-checkout.md)).
The commands that need a Btrfs disk,
mounts or nested Podman stay on virtual machines.

These guest checks have passed in Rust on real guests:
shutdown and unmount,
the Sanoid schedule,
settling,
the forced act,
lost events and the doctor.
Lost events passed on Beam,
the others on this workstation or on Google Cloud.
The remaining ones failed for defects of the tests themselves,
which `test/git-policy-cli-repair-the-zfs-doctor-guest-tests` repairs and which are running again:

- Twenty test files read `/etc/hostname`,
  which is empty on Google Cloud.
  They now read the kernel's name.
- The lineage test expected a pool identifier it had not read from the pool.
- The checkout boot check never built the wrapper it installs,
  and neither did the TypeScript.
- The doctor's fixtures lost their shared mount after a remount
  ([issue 7211](https://github.com/Aquaticats/Monochromatic/issues/7211)).

Two tests described rules the wrapper no longer has.
The step 21 and 22 layouts made the checkout's mount private,
and the wrapper has required a shared one since 2026-12-16.
The slot state test expected no proof for a mounted clone that its record already identifies,
which [issue 7170](https://github.com/Aquaticats/Monochromatic/issues/7170) made the wrapper's own.

Claude Code then switched the gate launch and the main tip gate in `842be1dd9f8`.
Both languages gave the same exit status and output in 32 refusals,
and asked systemd for the same units in six starts with stand-ins.
The branch reached `main` in `2fad234dbfc` after the package checks and the repository-wide suite passed.

The real runs also exposed defects in `mvm`,
which are fixed on `main`:
it stopped at a full Google Cloud quota,
showed nothing a Cloud Run command had printed,
deleted the record of a machine made while it listed the others,
and never read the processor load.
This record cites no owner acceptance of these changes.

## The first whole gate through Rust at 2026-12-22T15:37:11-05:00

A whole gate of `eda055a941` started through `gate_scope_launch`,
and `gate_verdict` reported its result:
14,618 of 14,623 tests passed and five failed.
Two starts before it ended at once,
because the Pants task passed no systemd addresses and the gate's unit had no search path with `pants`.
The TypeScript had both defects.
`f9eb30e8786` repaired them.

None of the five failures is a fault of the wrapper:

- Two doctor tests answered for the slot's `.git` with the state of its registration,
  a reading the doctor gained later.
- One test needs a process of another account.
  In the gate's container process 1 belongs to the account that runs the tests,
  so the test now names itself as not run there.
- One file declared its own copy of the shared line feed test.
- One test expected an interrupted add to be removed without a force after its clone was made.
  `2d3147fc104` keeps such a clone,
  as the [owner's answer](../decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md)
  about unmounted clones asks.

The three TypeScript checks beside that gate could not find `pants`.
Two files build the arguments of their unit,
and both pass the search path as of `5c1390c25ee`.
Another whole gate has to show all of this passing.

The removal guest checks found two faults in the root handler,
both repaired on `fix/git-policy-cli-remove-a-clone-that-is-not-mounted`:

- [Issue 7217](https://github.com/Aquaticats/Monochromatic/issues/7217):
  a clone that was not mounted could not be removed,
  because the handler refused to unmount it.
- [Issue 7218](https://github.com/Aquaticats/Monochromatic/issues/7218):
  no force could go past a removal plan that cannot be read,
  because the handler read the same plan.

Both leave the worktree in place and destroy nothing.
They reach a person with the next wrapper release and an update of the installed root handler.

Ten of the eighteen guest checks have passed in Rust:
those the section before this one lists,
and removal lineage,
the managed Git lock,
cancel and settle,
and the deferred origin.
Slot moves,
forced removal,
adoption,
step 21 and the checkout boot have repairs and have not passed yet.

`07e0e49414e` starts the rented test,
destroy,
branch and gate commands through Rust,
on `refactor/git-policy-cli-run-the-rented-gate-in-rust`.
The branch check and the rented gate had still started TypeScript from inside the Rust programs.
All 27 compared refusals of the test and destroy commands match the TypeScript,
and 14 of 18 for the other two;
both versions refuse the remaining four,
with other words or another exit number.
This record cites no owner acceptance of these changes.

## Guest checks, the second whole gate and what is left at 2026-12-22T17:07:12-05:00

There are eighteen guest checks;
an earlier count of fifteen left out the start probe,
the propagation step and the step 22 measurements,
which had no task of their own.
Fifteen have passed in Rust on real guests.
Adoption,
the checkout boot and propagation are running again after repairs.

A second whole gate,
of `8d0ee28f748`,
ran 14,630 tests and one failed:
a release file wrote a line with `eprintln!`.
`339774a5220` repairs it,
together with the row its new file lacked in the placement data.
A gate that passes whole with its three side checks is still owed.

Forced removal and slot moves passed after `main` got the repairs of issues 7217 and 7218.
They also showed [issue 7227](https://github.com/Aquaticats/Monochromatic/issues/7227):
every removal left an empty staging folder and its claim behind.
On the last guest nine removals cleared both.
A removal run again after a kill now ends the slot's record,
because the handler answers for a clone mounted nowhere.
`README.md`,
`SPEC.md` and the removal's own report said it ended none.

The first rented gate through Rust stopped before it prepared its machine.
A Google Cloud guest called itself by its full internal domain name,
and the launcher asks for the short one.
Machines with long names had passed,
because a domain name over 64 characters is cut to the short one.
`20a08c7ced1` gives each guest its short name in `/etc/hostname`.
The same commit keeps a destroy from failing over a listing of another provider,
once the machine is gone where its record put it.

### The TypeScript that no command starts any more

`package/git-policy/cli` holds 714 TypeScript files.
No task,
workflow,
package script or live file reaches 220 of them,
65,361 lines:
the movers of source folders and files,
the readers of the split's remaining rounds,
and parts of the gate and the rented commands.
Their commands run in Rust.
Before they go,
each title of their tests is matched with a Rust test that asserts the same,
and a program checks every quoted line.

These still need work before their TypeScript can go:

- The mutation commands,
  whose campaign is on hold.
- `.github/workflows/cargo-publish.yml`,
  which starts `bin/native-release-smoke.ts`.
- Files other packages import:
  the process runner,
  the test base image,
  the fuzz base image and the nextest copy.
  They move to `package/test-container/core`,
  as rule `XPK` asks.
- Rust tests that read a TypeScript file by its path,
  among them the marker guards of the guest checks.

This record cites no owner acceptance of these changes.

## Removing the TypeScript at 2026-12-22T20:38:17-05:00

This work is on `refactor/git-policy-cli-remove-the-typescript-that-rust-replaced` and has not reached `main`.

### What went

`7c83fe020df` and `6097d5c2fc9` remove 650 TypeScript files.
Before that,
each title of their tests was matched with a Rust test that asserts the same,
a program checked every quoted line,
and the gaps were closed with new Rust tests.
Each new test was seen failing with a planted fault.

What other packages import moved to `package/test-container/core`.
`.github/workflows/cargo-publish.yml` starts `release_smoke`.
The ZFS package's guest recipe had loaded a wrapper file by its path at run time,
which no compiler sees;
it starts the wrapper's own guest command now.

The four mutation tasks start Rust.
Old and new were compared with stand-ins for `podman` and `systemd-run` on every call that starts no container:
same status,
same calls,
and the same words except for an unknown option.
No campaign ran,
because the owner's hold in [issue 6359](https://github.com/Aquaticats/Monochromatic/issues/6359) stands.
So these programs have not yet started a mutation container from their tasks.

The checkout boot check was the last command that started TypeScript.
Its Rust program passed on a real guest,
so the last 50 files went too,
with `package.json`,
`tsconfig.json` and the four `oxlint` tasks of `package/git-policy/cli`.
`lint.types` runs `cargo check` there now.
The gate starts two checks beside itself instead of three.
Seventeen of the 3,202 tests of `cli.container-tests` still compare with recordings of the third check,
the removed lint;
`test/git-policy-cli-recordings-without-the-typescript-lint` brings them in line.

### Guest checks

All eighteen have passed in Rust on real guests.
The checkout boot passed step by step on one guest,
which ended on 2026-12-22 at 21:41 local time.
It has not been run as one whole run.

What its runs found was in the tests:

- The doctor's report has a check more than the test knew (`4b90811f9ff`).
- The single step `migration` refused the boot plan an earlier step had written;
  it replaces that plan now (`36dd44b19e8`).
- The shutdown scene left a record of the worktrees folder without the checkout's dataset ID.
  A later boot gave the checkout another device number,
  38 before and 39 after,
  and the mount service refused that record.
  With only the dataset ID added,
  the same build started and attached all four clones.
  Production code always writes the ID,
  and a workstation whose number had gone from 150 to 67 had its service running.
  The scene writes the record as the release does since `39d3d8553f2`,
  which has been compiled and not yet run on a guest.
  The message of `36dd44b19e8` blames the release instead;
  a comment on that commit corrects it.
- The `changeover` arm rehearsed a finished change from 0.6.1-alpha.106 to 0.6.1-alpha.110 and is gone.
  It had switched on the ZFS event service,
  whose own pass then met the one the `refused-removal` step starts by hand.
  With that service off,
  as a run without the arm leaves it,
  the step passed.

### Rented machines

The third rented gate through Rust ran to its end:
14,630 of 14,630 tests passed on `62d64669d92`,
with the type check and the lint.
`test.unit` failed,
because three TypeScript tests expected Git where that machine has none;
those tests are removed.
A gate that passes whole is still owed.

A gate call now destroys its machine when its run ends,
as rule `RNT` in `AGENTS.md` asks.
`--keep-machine` keeps it.

### The tests on a push

No push check ran the Rust tests of the wrapper's tools.
`//package/git-policy/cli:test.unit` runs them now,
in place of the TypeScript tests,
and the push checks start that task.
On a fresh machine,
as an ordinary user,
ten of 3,917 tests failed,
eight of them over the words Git uses when a home folder is a mount of its own.
`aab9b9eecad` and `17d9bd24f62` repair them.
A second run passed all but two tests,
which start Node programs of this repository and need its installed packages.
`mvm run-commit` installs those only when the command names a Node tool or a package with a `package.json`.
The push checks install them.

### The first real run of the rented branch check

It checked a branch on a rented machine,
with 432 passing tests,
destroyed the machine,
and then failed to land the branch:
it named the settings file as a word,
and the landing command reads settings from its standard input.
The TypeScript had the same defect.
The check hands the file over correctly now,
and a test starts the real landing command.

### A mount request that nobody served

`git worktree add` once waited 30 seconds in vain while another worktree was being removed
([issue 7242](https://github.com/Aquaticats/Monochromatic/issues/7242)).
A trigger that stepped aside for a running sweep left no word that a request was waiting,
and the sweep budget held the pass that should have served it.
`6a3076c9e83` repairs that.
The lost-event guest check passes with it,
and it is on `main` as of `47301beed55`.
The issue closes when a release carries it and the installed root handler is updated.

This record cites no owner acceptance of these changes.
