# Issue 6385: the gates checkout, and the journal a control's service reached

Unapproved and non-final.
The owner declares completion (`AGENTS.md`,
rule `SGO`).
This file is the round's report,
brought up to date after every step.

Worktree:
`.claude/worktrees/pi-git-policy-cli-issue-6385-the-gates-checkout-is-built-by-a-fixture-git-and-no-control-hands-its-service-the-machines-journal`,
branch `test/git-policy-cli-issue-6385-the-gates-checkout-is-built-by-a-fixture-git-and-no-control-hands-its-service-the-machines-journal`.

Run started 2026-12-02T07:43:23-05:00 (`date --iso-8601=seconds`).
The work rests on `main` at `9d6aeef2e9556beb7ae2cd954da024bf49d68a84` (2026-12-02T11:45:38-05:00),
which is the second parent of the merge `4444a343a9`.

## What this rests on, and the branch's commits

The branch holds these commits,
oldest first:

- `7307e189e7` opens the report,
with a section per step
- `9ab1d02597` adds the journal controls,
the support that closes both roads,
and the two TypeScript readers
- `cc273da54d` merges `origin/main`
- `5ef1bd8241` gives the excuse its reason,
names the queue's states,
and writes the README,
the SPEC,
and the troubleshooting doc
- `c06de1bd1b` merges `origin/main`
- `e937c12d6d` makes the service controls own their children and listen on an abstract name,
and the guide names both roads
- `7acc31a5f6` merges `origin/main`
- `78ca24b9c7` reads the socket when the trigger is set,
and the stream when it is not
- `4444a343a9` merges `origin/main` at `9d6aeef2e9`
- `7d87942f9b` writes this report whole,
with every check named


## Step 1: what stands on `main`, and where the quoted reading was right or wrong

The issue is `Review the Git wrapper's test-only branches (held)` (`gh issue view 6385 --comments`).
Its own text lists three branches,
and its second comment adds four more.
The routing round's table section,
quoted in the brief,
read `main` on 2026-12-02 and found three states still there.
I checked each against `main`.

### The first state: the gate's throwaway checkout

The reading:
"`package/git-policy/cli/bin/native-gate-main-tip.unit.test.ts:127` still reads `program: 'git'`,
so the gate's throwaway checkout is built by whatever `git` is on `PATH`,
which is the installed wrapper."

The token was there,
and the claim is wrong.
`program: 'git'` stood at `native-gate-main-tip.unit.test.ts:127` on `main`,
but the run's environment was already the fixture's own:
`bin/fixture-git-environment-for-tests.ts` built it with `PATH` = the leading directories,
then `dirname(process.execPath)`,
then `/usr/bin:/bin`,
no `DBUS_SESSION_BUS_ADDRESS`,
no inherited `XDG_RUNTIME_DIR`,
and the fixture's own runtime directory where it has one.
`native-gate-main-tip.unit.test.ts` hands every `git` call `environment: fixtureGitEnvironment({...})`,
so the word `'git'` was answered by the fixture's own search path,
which holds the standing Git and no directory this repository installs the wrapper into.
The branch `fix/git-policy-cli-gate-script-unit-test-builds-its-throwaway-checkout-without-the-installed-wrapper`
had its substance on `main` already,
by another route (`0ad3a57c70`),
with its control:
`starts the standing Git for a fixture, with no bus address and a runtime directory of the fixture's own`.

Measured,
not inferred:
that control passed on `main` before I changed anything (`keep/gate-main-tip-unit-on-main-before-my-change.log`:
eight controls `[PASS]`,
exit 0).
What was left was the spelling:
`'git'` is a lookup,
and a lookup is what a wrapper install moves.

### The second state: a control's service and this machine's journal

The reading:
"a search of `package/git-policy/cli/src` for `Stdio::inherit` finds fourteen files,
and no guard over the source holds them".

Right on the count,
right that no guard held them,
and right that the state was there.
Measured on `main`:

- `rg -l 'Stdio::inherit' package/git-policy/cli/src | wc -l` answered `14`,
and `rg -n 'Stdio::inherit' package/git-policy/cli/src | wc -l` answered `19`;
all fourteen files are test-only sources (thirteen service starts,
and two other probes).
- No `source_guard` module read them:
`rg -ln journal package/git-policy/cli/src/native/source_guard/` lists guards about a fold's lock,
the raw-read guard and the printed-command guard,
and none about a service's streams.
- The support every other fixture service went through,
`binary_support_fixture_service_start.rs:54` on `main`,
removed only `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS`,
and set no standard error,
so a child of it inherited the run's.
- The service decides from exactly those facts (`Sink::choose`,
`service/journald_native_the_sink.rs`):
`stream_matches` of `$JOURNAL_STREAM` against its own standard error,
and a datagram to `JOURNAL_SOCKET = "/run/systemd/journal/socket"` (`service/journald_native_socket_target.rs`).
A second road needs no trigger:
`client_journal::target()` answers the machine's socket in any build that is not a test build,
and the fixtures start `SERVICE_PROGRAM = env!("CARGO_BIN_EXE_monochromatic-git-policy-cli")`,
where `cfg!(test)` is false.

That a run of the suite under a unit inherits the trigger is measurable here:
`printenv JOURNAL_STREAM` answers `12:1344547330`,
and a `systemd-run --user --scope` answers the same,
while this run's own standard error is another device and inode,
so a child that inherits both matches only where the run's stream really is the journal,
which is a unit.

### The third state: the package-repair control

The reading:
"the package-repair control at `binary_package_repair_tests.rs:458`...
polls the tool's own record with a 30 second patience (`wait_for_pnpm_runs`,
line 292,
`PNPM_ATTEMPT_PATIENCE` line 277).
Whether the race the issue names survives in that shape I did not establish by reading".

The line numbers are right,
the shape is wrong,
and the race is not on `main`.
`quiet_runs_the_repair_and_says_nothing_about_success` (`binary_package_repair_tests.rs:458`) calls `add(...)`,
which reaches `observe_with`,
which waits on the after-commit queue at `binary_support_observation.rs:492` (`settle_service_work(at)`);
it never calls `wait_for_pnpm_runs` (`:292`).
That wait and `PNPM_ATTEMPT_PATIENCE` (`:277`) belong to `a_failing_pnpm_never_fails_the_add` (`:488`) and its siblings.
The queue reading itself no longer races:
`settle_service_work` (`binary_support_observation_waiting_for_the_after_commit_work.rs:204`) reads the three in-flight
folders in the order a record moves through them (`A_RECORD_IN_FLIGHT_FOLDERS`,
`:54`;
`a_record_is_in_flight`,
`:101`) and requires three samples (`:229` to `:231`),
with four controls of its own,
the last two being `a_third_sample_catches_a_recovery_whose_two_renames_straddle_two_samples` (`binary_support_observation_tests.rs:1236`)
and `a_record_that_moves_between_two_reads_is_not_a_settled_queue` (`:1277`).
That is the branch's finding,
landed on `main` by another round's route.
What `main` did not hold is the invariant the branch also wrote:
the add writes the record it hands over before it returns.
I took that control.

### The branches the issue names

- `test/git-policy-cli-control-of-a-lock-held-commits-words-passes-whatever-the-fixture-path-is-named` (tip `98629b3061`)
exists,
one commit ahead of `main` by `git rev-list --count`,
and `git cherry` answers `+` for it.
- `test/git-policy-cli-planted-controls-of-the-wrapper-name-current-sources-again` (tip `4fd4458c7b`) exists,
two commits ahead,
both `+`.
- `test/git-policy-cli-tokio-mutants` (tip `85e6d2ab99`) is not on `origin` (`git rev-parse --verify origin/test/git-policy-cli-tokio-mutants`
fails).
- The three `fix/` branches the second comment adds exist:
`5bb4920aad` (24 commits ahead,
18 `+`),
`a2ab26a324` (7 ahead,
6 `+`) and `7248162765` (5 ahead,
3 `+`).
Their substance is partly on `main` by other routes,
as the two states above show.
- `b60102dea9` (`fix/git-policy-cli-settle-command-controls-pass-whatever-other-wrapper-programs-run-on-the-machine`)
exists,
5 commits ahead,
4 `+`,
and belongs to issue 6428,
not this one.

## Step 2: the controls, red

### A fixture's git is named by a path, and never by a lookup

- `builds its throwaway checkout with the standing Git, by a path and never by a lookup a wrapper install moves`
(`bin/native-gate-main-tip.unit.test.ts`).
- Red arm:
the control's own regular expression and allow-list,
run over `origin/main` 's three fixture modules (`keep/red-arm-of-the-fixture-git-program-control/read-the-program-fields.ts`).
`keep/red-arm-of-the-fixture-git-program-control/red-over-origin-main.log` ends `lookups that a wrapper install would move: 2`
and exits 1,
naming `native-gate-main-tip.unit.test.ts:127: program: 'git',` and `install-fixture-checkout-reads-for-tests.ts:46: program: 'git',`.
- Green arm:
`keep/gate-main-tip-unit-after-my-change.log`,
the file's nine controls `[PASS]`,
exit 0.
- The ordinary case still works in the same run:
the control from the branch passes,
and the new one also asks the standing Git for its version and reads no wrapper's name.

### A control's service is handed no road into this machine's journal

- `the_fixture_service_support_takes_both_roads_to_the_machines_journal_away` (`src/native/binary/binary_support_fixture_service_start_tests.rs`).
Red on `main`:
the support states nothing of `$JOURNAL_STREAM`,
so the control's reading answers `Stated::Inherited` and the assertion fails with its own words.
- `a_service_hands_its_words_to_the_journal_only_when_the_roads_are_open` (same file).
The first arm puts back the two facts a unit hands a service and reads the service's `started` entry arriving at
a socket the control bound;
the second arm takes the trigger away and reads the same line in the fixture's own log with nothing at the socket.
It is also the proof that the probe can see a difference (`AGENTS.md`,
rule `QPC`).
- `a_fixture_service_still_says_its_release_where_a_control_reads_it` (same file):
the service still says what it did,
in the stream the control gave it.
- `no_test_source_hands_a_child_the_streams_of_the_run` (`src/native/source_guard/no_test_service_is_handed_the_runs_streams_tests.rs`).
Red on `main` with nineteen sites in fourteen files.
Green after the change with four sites that stay,
each listed by file,
code line and reason,
and an entry whose line has gone is a finding,
so the list can only shrink.
The file's second test plants a start and a comment,
so the scan is shown reporting the one and not the other;
its third reads the support's own file for the two facts that close both roads.
- Green arms:
`keep/rented-test-source-guard-after-the-second-merge.log` (270 tests,
270 passed),
and the two controls in `keep/rented-test-binary-after-the-second-merge.log`.

### The add writes the record it hands over before it returns

- `the_add_writes_the_record_it_hands_over_before_it_returns` (`src/native/binary/binary_package_repair_tests.rs`).
It reads the queue at the moment the add answers,
waiting for nothing.
The invariant holds on `main` by reading (`repair/package_repair_relink.rs`'s `hand_over_with` writes the record
and then wakes the service),
so this control is green before and after the change and is not offered as a red arm.
Its pair is the queue wait it makes possible,
`settle_service_work`,
whose four controls are named in step 1.

## Step 3: the change, and what I took from the branches

### The change

- `binary/binary_support_fixture_service_start.rs` (+58/-1):
`service_command()` takes `$JOURNAL_STREAM` away,
names `CLI_GIT_TEST_ONLY_JOURNAL_SOCKET` at `journal_nobody_listens_at()` (a name of this process's own that nothing
binds),
and gives the child `the_stream_a_fixture_service_writes_to()` (`Stdio::null()`).
- `binary/binary_support_fixture_services_of_the_worktrees.rs` (+7):
the launcher that starts a service behind another program clears the environment,
so it names the socket switch itself.
- Thirteen test files that gave a service the run's standard error now take the support's stream,
and the six that start a service after `env_clear()` name the socket switch.
- `source_guard/mod.rs` (+6) declares the new guard;
`source_guard/…_tests.rs` (+288) and `binary/binary_support_fixture_service_start_tests.rs` (+417 over three commits)
are new.
- `bin/fixture-git-environment-for-tests.ts`:
`standingGitProgram = '/usr/bin/git'`,
exported.
- `bin/native-gate-main-tip.unit.test.ts` and `bin/install-fixture-checkout-reads-for-tests.ts` name `standingGitProgram`;
the gate control reads the program fields and asks the standing Git what it is.
- `README.md` and `SPEC.md` gain a sentence each,
`doc/how-to-write-this-packages-code-and-tests.md` a paragraph,
and `doc/troubleshooting/git-policy-cli-test-services-write-into-the-user-journal.md` is new.

### What I took from the branches, and what I left

From `fix/git-policy-cli-service-a-test-starts-writes-no-line-into-the-user-journal-of-the-machine`:

- Taken:
the rule that no test-only source hands a child the run's streams,
with the sites that stay listed by file,
line and reason;
the insight that the support,
not the token,
is what holds the half a token scan cannot see;
and the runtime control that opens the road and reads a service's words at a socket.
- Left:
the branch's rerouting of `record_entry_as` through the service's sink (`Sink::deliver_as`,
`line_as`,
`log_entry_as`):
about sixty lines of release code for a road the socket switch closes in one line,
for a state no run has been traced to (`AGENTS.md`,
rules `SZ1` to `SZ3`).
- Left:
its 1,224-line Rust reader of child starts,
whose own review found it passing a start that sets no stream;
the token scan plus the support's own control covers the same state far smaller.
- Left:
its 552-line troubleshooting doc;
this round's doc keeps the shape and drops the unreproduced tables.

From `fix/git-policy-cli-gate-script-unit-test-builds-its-throwaway-checkout-without-the-installed-wrapper`:

- Taken:
the program named by its path,
and a control that every fixture module names a path and that the standing Git answers without a wrapper's name.
- Left:
`bin/fixture-git-that-is-never-the-wrapper-for-tests.ts`,
a second module for what `bin/fixture-git-environment-for-tests.ts` already does on `main`,
and its 708-line unit test.

From `fix/git-policy-cli-package-repair-controls-wait-for-the-work-record-and-not-for-an-empty-queue`:

- Taken:
`the_add_writes_the_record_it_hands_over_before_it_returns`.
- Left:
its `settle_service_work_read_with`,
because that mend is on `main` in a stronger shape.

From the issue's three `test/` branches:
nothing,
because none is about the two states above.

## Step 4: the package's `README.md` and `SPEC.md` passages

- `README.md`,
beside the passage that says how the service reaches the journal:
a service this package's tests start is given neither half (a standard error of its own,
no `$JOURNAL_STREAM`,
a socket name nothing listens at),
with the troubleshooting doc named.
- `SPEC.md`,
in "Verification",
where the binary tests' services are described:
each of those services is handed neither road into this machine's journal,
naming `CLI_GIT_TEST_ONLY_JOURNAL_SOCKET` and the support's file.
- No shipped behaviour changed,
so no other passage needed a word:
the program still sends to the journal when its standard error is the journal.

## Step 5: the checks, their exit statuses, and every failure

Every call below ran in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`.

The crate's four checks ran on the rented machine,
as the decision requires;
nothing of the crate was compiled on this workstation.

- `native:rented:check`:
exit 0 after the second merge (`keep/rented-check-after-the-second-merge.log`),
whose line says which sources changed since the last unpack and shows the crate compiled after them.
- `native:rented:clippy`:
exit 0 after the second merge (`keep/rented-clippy-after-the-second-merge.log`),
no warning.
- `native:rented:test -- source_guard`:
270 tests run,
270 passed,
11911 skipped,
exit 0 (`keep/rented-test-source-guard-after-the-second-merge.log`).
- `native:rented:test:binary -- support_fixture_service_start_guard package_repair zfs_holder_scan_guest service long_runtime_directory --no-fail-fast`:
291 run,
291 passed,
1179 skipped,
exit 0 (`keep/rented-test-binary-after-the-second-merge.log`).
- `format:rust -- --check`:
exit 0,
and it printed nothing beyond its own task line (`keep/format-rust-check.log`).
- The TypeScript checks I touched:
`native-gate-main-tip.unit.test.ts`,
nine controls `[PASS]`,
exit 0 (`keep/gate-main-tip-unit-after-my-change.log`);
and the branch scan,
exit 0 (`keep/branch-scan-final.log`).

### Every failure of every run, with its kept log

1.
`keep/rented-check-first-call.log`:
the create refused with `no flavor named "c3-16-flex" is in stock in region DE1` — issue 6896's defect,
which ends at the first region.
After merging `origin/main` 's mend (`9b384691cf`) it did not recur.
2.
`keep/rented-check-second-call-after-the-region-mend.log`:
the provider's listing answered HTTP 500 three times;
`mvm` said no machine was touched.
3.
`keep/provider-listing-retries.log`:
five bounded attempts at the listing;
the fifth answered `no VM begins this round's prefix`.
4.
`keep/rented-check-yl-r1-first-call.log` and `keep/rented-check-yl-r1-second-call.log`:
a machine stood and its SSH timed out (the program said `ssh: connect to host … port 22: Connection timed out`),
twice over four minutes,
and a bounded `mvm exec` answered the same;
that machine was destroyed and is named in the prefix section below.
5.
`keep/rented-clippy-first-call.log`:
clippy failed on two type errors and one dead-code warning of my own guard,
which are mended.
6.
`keep/rented-test-source-guard-yl-r2.log`:
`every_test_wait_is_bounded` failed,
naming `binary_support_fixture_service_start_tests.rs:67: .wait( in drop`;
the drop now reaps with a bounded `try_wait`.
7.
`keep/rented-test-source-guard-second-run-yl-r2.log`:
two failures of mine — the guest arm's excuse named a line with a trailing comma the file does not hold,
and three starts in the new file went through neither `spawn_owned` nor `own_group`.
Both are mended;
they are the crate's guards working.
8.
`keep/rented-test-binary-first-run-yl-r2.log`:
`289 passed, 2 failed`,
both mine:
the service's socket path was longer than one socket address (the service said `cannot listen: path must be shorter than SUN_LEN`),
so the arms now use abstract names.
9.
`keep/rented-test-binary-after-the-final-merge.log`:
`290 passed, 1 failed`,
mine again:
a service whose standard error is the journal sends its entry as a datagram and writes nothing on its stream,
so the first arm waited for a line that was never meant to be there;
it reads the socket now.

### The rented machine's prefix, and the one that stood

The round's prefix began as `xf-`,
as the brief said.
On 2026-12-02T09:55:48-05:00 the coordinating session wrote that a page on `main` already quotes another round's
destroyed machine under that prefix,
so the branch scan reads it as a standing machine.
That machine (`xf-r1`) was destroyed,
the listing was read until `no VM begins this round's prefix` answered,
and every machine after it was named `yl-`:
`yl-r1`,
which stood and answered no SSH,
and `yl-r2`,
which ran the four checks.
`mise exec -- mvm --backend ovh list --prefix xf-` and `--prefix yl-` answer `no VM begins this round's prefix`
at the end of this round.

## Step 6: the issue's sentences, one by one

The issue's own sentences,
each quoted whole on its line and then read:

- "Held under the owner's 2026-11-18 hold on heavy worktree use."
Holds:
this round made no worktree.
- "The test-only branches of the wrapper are reviewed and merged or closed."
Not done:
I read three of them and took what still applies,
but merging or closing them is the coordinating session's act,
and the brief forbids merging.
- "Each run that touched tests was told to make a slow machine only by cutting the CPU share of the test's own container
or scope."
Holds as a statement about briefs:
this brief said the same,
and every machine call of this round ran in a capped scope.
- "I could not identify the exact branches the old description meant;
the evidence it names is in scratch folders outside the repository."
Holds as a historical statement.
- "The unmerged branches that look test-only today are `test/git-policy-cli-control-of-a-lock-held-commits-words-passes-whatever-the-fixture-path-is-named`
(tip `98629b3061`,
one ahead),
`test/git-policy-cli-planted-controls-of-the-wrapper-name-current-sources-again` (tip `4fd4458c7b`,
two ahead) and `test/git-policy-cli-tokio-mutants` (tip `85e6d2ab99`,
one ahead)."
Does not hold:
the first two are there and "one ahead" and "two ahead" are right,
but `test/git-policy-cli-tokio-mutants` is gone from `origin`,
and the list leaves out the three `fix/` branches its own second comment adds.
- "Each of those branches is reviewed and merged or closed with a reason,
and the list above is corrected."
Not done,
for the reason above:
none of the three is merged or closed,
and the correction lives in this report rather than in the issue's text.
- "Filed on 2026-11-23 from the backlog of the Git wrapper effort,
after a check against `main` that day."
Holds as a historical statement.

So no `Closes #6385` line is written:
three of the issue's own sentences do not hold.
What is left is one action the coordinating session owns,
and no code:
review the three `test/` tips (`98629b3061`,
`4fd4458c7b`,
and the missing branch),
merge or close each with a reason,
and correct the issue's list to the seven branches that exist and to what each holds.

## Step 7: what I did not verify, what I chose, and what is left

### Not verified, and why

- The release-code road I left (`client_journal::record_entry_as` sending to the machine's socket from inside a
service) is not measured:
no run has been traced to it,
and the fixture's socket switch makes it unreachable for a fixture's service,
which is what that road could reach.
One sentence,
not a round (`AGENTS.md`,
rules `SZ2` and `SZ3`).
- No whole-library run and no whole `native_binary` run:
the guide says a round runs the modules it touched and leaves the whole gate to `main` after its merges.
- The controls of the two files whose text I changed but whose subject I did not touch were not run beyond the filters
named in step 5;
the filters cover every module whose file this round changed.
- Nothing was measured on the workstation about the crate:
no compile,
no test,
no clippy there.

### What I chose, with the way not taken and its cost

- The environmental answer (a stream of its own,
the trigger removed,
a socket nothing listens at) rather than the branch's release-code rerouting.
The way not taken keeps the service's entries on the journal socket but needs `deliver_as`,
`line_as` and `log_entry_as` through the sink,
about sixty lines of release code with their controls.
- A token scan with four named excuses rather than a Rust reader of child starts.
The way not taken reads every start and its streams,
at 1,224 lines and one demonstrated hole;
the token scan has the same hole (a start that sets no stream) and says so in its top doc,
with the support's own control holding that half.
- The gate fixture names `/usr/bin/git` by path rather than gaining the branch's second module.
The way not taken leaves the lookup in place,
which is what a wrapper install moves.

### What is left

- The three `test/` tips:
reviewed here,
merged or closed by the session.
- The issue's list corrected by the session,
since the brief keeps GitHub mutations to this branch.
- One stated limit:
a test-only start that sets no stream at all passes the token scan;
only the support's control and a reviewer's eye hold that half.

### Nothing of this round is left running

Every `systemd-run --scope` this round used ended with its command,
and `systemctl --user list-units` shows no scope of the round's,
no container and no `systemd-run` unit of it,
and `ps` shows no process of the worktree beyond the Pi driver that runs this session itself.
The one unit the round's own commits leave is the wrapper's commit service for this worktree,
which the wrapper starts and retires when it is idle,
so this round neither stops nor restarts it.
The provider's listing answers `no VM begins this round's prefix` for `xf-` and for `yl-`.
