# Issue 6385: the gates checkout, and the journal a control's service reached

Unapproved and non-final.
The owner declares completion (`AGENTS.md`,
rule `SGO`).
This file is the round's report,
brought up to date after every step.

Worktree:
`.claude/worktrees/pi-git-policy-cli-issue-6385-the-gates-checkout-is-built-by-a-fixture-git-and-no-control-hands-its-service-the-machines-journal`,
branch `test/git-policy-cli-issue-6385-the-gates-checkout-is-built-by-a-fixture-git-and-no-control-hands-its-service-the-machines-journal`.

## Step 1: what stands on `main`, and where the quoted reading was right or wrong

The issue is `Review the Git wrapper's test-only branches (held)` (`gh issue view 6385 --comments`).
Its own text lists three branches and its second comment adds four more.
The routing round's table section,
quoted in the brief,
read `main` on 2026-12-02 and found three states still there.
I checked each against `main` at the commit named in "What this rests on".

### The first state: the gate's throwaway checkout

The reading:
"`package/git-policy/cli/bin/native-gate-main-tip.unit.test.ts:127` still reads `program: 'git'`,
so the gate's throwaway checkout is built by whatever `git` is on `PATH`,
which is the installed wrapper."

The token is there and the claim is wrong.
`program: 'git'` stood at `package/git-policy/cli/bin/native-gate-main-tip.unit.test.ts:127` on `main`,
but the run's environment was already the fixture's own:
`bin/fixture-git-environment-for-tests.ts` (`main`) built it as

```ts
PATH: [
  ...leadingSearchDirectories,
  dirname(process.execPath),
  standingGitSearchPath,
].join(':'),
GIT_CONFIG_NOSYSTEM: '1',
GIT_CONFIG_GLOBAL: '/dev/null',
...(runtimeDirectory === undefined ? {} : { XDG_RUNTIME_DIR: runtimeDirectory, }),
```

with `standingGitSearchPath = '/usr/bin:/bin'`,
and `native-gate-main-tip.unit.test.ts` hands every `git` call `environment: fixtureGitEnvironment({...})`.
So the word `'git'` was answered by the fixture's own search path,
which holds the standing Git and never a directory this repository installs the wrapper into,
and not by the run's `PATH`.
The branch `fix/git-policy-cli-gate-script-unit-test-builds-its-throwaway-checkout-without-the-installed-wrapper`
had its substance on `main` already,
by another route (`0ad3a57c70 fix(git-policy/cli): a fixture's git is the standing Git, with no bus address and a runtime directory of its own`),
together with its control:
`starts the standing Git for a fixture, with no bus address and a runtime directory of the fixture's own`,
which asserts that the fixture's calls reached a stand-in,
that none carried a bus address,
that each was given the fixture's own runtime directory,
and that `git --version` of the fixture names no wrapper.

Measured,
not inferred:
that control passed on `main` before I changed anything,
in `keep/gate-main-tip-unit-on-main-before-my-change.log` (the whole file's eight controls `[PASS]`,
exit 0).

What was left of the state is the spelling:
the word `'git'` is a lookup,
and a lookup is the thing a wrapper install moves.
So I took the branch's naming:
the fixtures name `/usr/bin/git` by its path (`standingGitProgram` in `bin/fixture-git-environment-for-tests.ts`),
and a new control reads the program fields of those fixture modules.

### The second state: a control's service and this machine's journal

The reading:
"a search of `package/git-policy/cli/src` for `Stdio::inherit` finds fourteen files,
and no guard over the source holds them".

Right on the count and on the absence of a guard,
and right that the state is there.
Measured on `main`:

- `rg -l 'Stdio::inherit' package/git-policy/cli/src | wc -l` answers `14`,
and `rg -n 'Stdio::inherit' package/git-policy/cli/src | wc -l` answers `19`;
every one of the fourteen files is a test-only source (thirteen service starts,
plus `push/push_progress_tests.rs` 's disk-wait probe and `testing/test_support_tests.rs` 's parent-death middle).
- No `source_guard` module read them:
`rg -ln journal package/git-policy/cli/src/native/source_guard/` lists guards about a fold's lock,
the raw-read guard and the printed-command guard,
none about a service's streams.
- The support every other fixture service went through,
`binary_support_fixture_service_start.rs:54` on `main`,
stated only two removals:

```text
  pub fn service_command() -> Command {
      let mut command: Command = Command::new(SERVICE_PROGRAM);
      command
          .args(git_policy_cli::service_main::SERVICE_WORDS)
          .env_remove("XDG_RUNTIME_DIR")
          .env_remove("DBUS_SESSION_BUS_ADDRESS");
      return command;
  ```

with no standard error of its own,
so a child of it inherited the run's (`std::process::Command`'s default),
and with `$JOURNAL_STREAM` inherited too.
- The service decides from exactly those two:
`Sink::choose` (`service/journald_native_the_sink.rs`) answers `stream` by `stream_matches(variable, device, inode)`
of `$JOURNAL_STREAM` against its own standard error,
and sends a datagram to `JOURNAL_SOCKET = "/run/systemd/journal/socket"` (`service/journald_native_socket_target.rs`)
when it is.
A second road needs no trigger at all:
`client_journal::target()` answers the machine's socket in any build that is not a test build,
and the fixtures start `SERVICE_PROGRAM = env!("CARGO_BIN_EXE_monochromatic-git-policy-cli")`,
where `cfg!(test)` is false.

This is the state the issue's own evidence met:
"on 2026-11-14 the journal held twelve lines of a service saying its release at start from debug builds in two authors'
worktrees,
run in those agents' transient scopes,
among the lines of this machine's own services".

That a real run of the suite under a unit inherits the trigger is measurable here without renting:
`printenv JOURNAL_STREAM` answers `12:1344547330` in this run's own scope,
and the same command in a `systemd-run --user --scope` answers the same value,
while this run's own standard error is device 9 inode 281,
so a child that inherits both would match only where the run's stream really is the journal,
which is the unit of the incident.

### The third state: the package-repair control

The reading:
"the package-repair control at `src/native/binary/binary_package_repair_tests.rs:458`...
polls the tool's own record with a 30 second patience (`wait_for_pnpm_runs`,
line 292,
`PNPM_ATTEMPT_PATIENCE` line 277).
Whether the race the issue names survives in that shape I did not establish by reading".

The line numbers are right and the shape is wrong,
and the race is not on `main`.
`quiet_runs_the_repair_and_says_nothing_about_success` stands at `binary_package_repair_tests.rs:458` on `main`
and calls `add(...)`,
which is `run_wrapped` -> `observe` -> `observe_with`,
which waits on the after-commit queue at `binary_support_observation.rs:492` (`settle_service_work(at)`).
It never calls `wait_for_pnpm_runs` (`:292`):
that wait and `PNPM_ATTEMPT_PATIENCE` (`:277`) belong to `a_failing_pnpm_never_fails_the_add` (`:488`) and its siblings,
which wait for one attempt of a repair the code retries only at a claim's lease's end.

And the queue reading itself no longer has the race the reading was unsure about:
`settle_service_work` (`binary_support_observation_waiting_for_the_after_commit_work.rs:204`) reads the three in-flight
folders in the order a record moves through them (`A_RECORD_IN_FLIGHT_FOLDERS`,
`:54`;
`a_record_is_in_flight`,
`:101`) and requires three samples (`:229` to `:231`),
with four controls of its own in `binary_support_observation_tests.rs`,
the last two being `a_third_sample_catches_a_recovery_whose_two_renames_straddle_two_samples` (`:1236`) and `a_record_that_moves_between_two_reads_is_not_a_settled_queue`
(`:1277`).
That is the branch's own finding,
landed on `main` by another round's route.

What is *not* on `main` is the invariant the branch also wrote,
that the add writes the record it hands over before it returns.
`hand_over_with` (`repair/package_repair_relink.rs`) writes the record and then wakes the service,
so the invariant holds by reading,
and nothing held it.
I took the branch's control for it.

### The branches the issue names

`git branch --remotes --list 'origin/test/git-policy-cli-*'` and `'origin/fix/git-policy-cli-*'`:

- `test/git-policy-cli-control-of-a-lock-held-commits-words-passes-whatever-the-fixture-path-is-named` (tip `98629b3061`)
exists;
- `test/git-policy-cli-planted-controls-of-the-wrapper-name-current-sources-again` (tip `4fd4458c7b`) exists;
- `test/git-policy-cli-tokio-mutants` (tip `85e6d2ab99`) is not on `origin` (`git rev-parse --verify origin/test/git-policy-cli-tokio-mutants`
fails),
which is what the reading said;
- the three `fix/` branches the second comment adds (`5bb4920aad`,
`a2ab26a324`,
`7248162765`) all exist on `origin`,
and none is an ancestor of `main` (`git merge-base --is-ancestor <tip> HEAD` answers no for each).
Their substance,
though,
is partly on `main` by other routes,
as the two states above show.

## Step 2: the controls, red

Kept logs are named in each paragraph;
all of them are in the run's `keep/`.

### A fixture's git is named by a path, and never by a lookup

- `builds its throwaway checkout with the standing Git, by a path and never by a lookup a wrapper install moves`
(`bin/native-gate-main-tip.unit.test.ts`).
- Red arm,
over `origin/main` 's three fixture modules and with the control's own regular expression and allow-list,
run as `keep/red-arm-of-the-fixture-git-program-control/read-the-program-fields.ts`:
`keep/red-arm-of-the-fixture-git-program-control/red-over-origin-main.log`,
which ends `lookups that a wrapper install would move: 2` and exits 1,
naming `native-gate-main-tip.unit.test.ts:127: program: 'git',` and `install-fixture-checkout-reads-for-tests.ts:46: program: 'git',`.
- Green arm:
`keep/gate-main-tip-unit-after-my-change.log`,
the whole file's nine controls `[PASS]`,
exit 0.
- The ordinary case still works in the same run:
`starts the standing Git for a fixture, with no bus address and a runtime directory of the fixture's own` still passes,
and the new control also asks the standing Git for its version and reads no wrapper's name.

### A control's service is handed no road into this machine's journal

- `the_fixture_service_support_takes_both_roads_to_the_machines_journal_away` (`src/native/binary/binary_support_fixture_service_start_tests.rs`).
Red on `main`:
the support states nothing of `$JOURNAL_STREAM`,
so `stated(...)` answers `Stated::Inherited` and the control fails with the words it carries.
- `a_service_hands_its_words_to_the_journal_only_when_the_roads_are_open` (same file) opens the road on purpose,
reads the service's `started` line at a socket it bound,
then reads the same line in the fixture's log with nothing at the socket.
This is the "ordinary case still works" half:
it also proves the probe can see a difference (`AGENTS.md`,
rule `QPC`).
- `a_fixture_service_still_says_its_release_where_a_control_reads_it` (same file):
the service still says what it did,
in the stream the control gave it.
- `no_test_source_hands_a_child_the_streams_of_the_run` (`src/native/source_guard/no_test_service_is_handed_the_runs_streams_tests.rs`):
red on `main` with nineteen sites across fourteen files;
green after the change with the four sites that stay,
each listed with its reason.
Its second test plants a start and a comment,
so the scan is shown reporting the one and not the other,
and its third reads the support's own file for the two facts that close both roads.

### The add writes the record it hands over before it returns

- `the_add_writes_the_record_it_hands_over_before_it_returns` (`src/native/binary/binary_package_repair_tests.rs`).
It reads the queue at the moment the add answers,
waiting for nothing.
On `main` the invariant holds by reading (`hand_over_with` writes the record and then wakes),
so this control is green before and after the change:
it is the invariant the branch found unnamed,
and it is not offered as a red arm.
Its ordinary-case pair is the queue wait it makes possible:
`settle_service_work`,
whose four controls are named in step 1.

## Step 3: the change, and what I took from the branches

### The change

- `binary/binary_support_fixture_service_start.rs`:
`service_command()` now takes `$JOURNAL_STREAM` away,
names `CLI_GIT_TEST_ONLY_JOURNAL_SOCKET` at `journal_nobody_listens_at()` (an abstract name of this process's own
that nothing binds),
and gives the child `the_stream_a_fixture_service_writes_to()` (`Stdio::null()`).
Two small functions carry the two answers,
so a control that reads what its service said names the one it changes.
- `binary/binary_support_fixture_services_of_the_worktrees.rs`:
the launcher that starts a service behind another program clears the environment,
so it now names the socket switch itself.
- Thirteen test files that set `.stderr(Stdio::inherit())` on a service now take the support's stream,
and the six that start a service after `env_clear()` name the socket switch.
- Two new files:
the binary-target control above and the source guard.
- `bin/fixture-git-environment-for-tests.ts`:
`standingGitProgram = '/usr/bin/git'`,
exported.
- `bin/native-gate-main-tip.unit.test.ts` and `bin/install-fixture-checkout-reads-for-tests.ts` name `standingGitProgram`,
and the gate control reads the program fields and asks the standing Git what it is.
- `README.md`:
one sentence beside the service's journal passage.
- `SPEC.md`:
one paragraph in the "Verification" section,
where the fixtures' services are described.
- `doc/troubleshooting/git-policy-cli-test-services-write-into-the-user-journal.md` is new.

### What I took from the branches, and what I left

From `fix/git-policy-cli-service-a-test-starts-writes-no-line-into-the-user-journal-of-the-machine`:

- Taken:
the rule that no test-only source hands a child the run's streams,
with the sites that stay listed by file and code line and a reason each;
the insight that the support,
and not the token,
is what holds the half a token scan cannot see.
- Taken:
the runtime control that opens the road and reads a service's words at a socket and then reads the same start carrying
nothing.
- Left:
the branch's release-code rerouting of `record_entry_as` through the service's sink (`Sink::deliver_as`,
`line_as`,
`log_entry_as`),
about sixty lines of non-test code.
The sockets road is closed for every fixture's service by the switch the branch also relies on,
which is one line in the support,
and a state nobody has traced a run to gets no more than that (`AGENTS.md`,
rules `SZ1` to `SZ3`).
- Left:
the branch's `service_journal_isolation_starts_tests.rs`,
a 1,224-line Rust reader of child starts.
Its own review found it passing a start that sets no stream;
the token scan plus the support's own control covers the same state at a fraction of the size.
- Left:
its 552-line troubleshooting doc,
whose shape this round's doc keeps and whose unreproduced measurement tables it drops.

From `fix/git-policy-cli-gate-script-unit-test-builds-its-throwaway-checkout-without-the-installed-wrapper`:

- Taken:
the program named by its path (`standingGitProgram`),
and a control that every fixture module names a path and that the standing Git answers without a wrapper's name.
- Left:
`bin/fixture-git-that-is-never-the-wrapper-for-tests.ts`,
a second module for what `bin/fixture-git-environment-for-tests.ts` already does on `main`,
and the branch's 708-line unit test of it.
Its substance (a fixture's git named by a path,
an environment built rather than inherited) is on `main` and is held by the control `main` already has.

From `fix/git-policy-cli-package-repair-controls-wait-for-the-work-record-and-not-for-an-empty-queue`:

- Taken:
  the control `the_add_writes_the_record_it_hands_over_before_it_returns`.
- Left:
its `settle_service_work_read_with` and the empty-queue re-read,
because that mend is on `main` already in a stronger shape (three flow-ordered samples with four controls).

From the issue's own three `test/` branches:
nothing is taken,
because none of them is about the two states above,
and each is one to two commits against a `main` far ahead of it.

## Step 4: the package's `README.md` and `SPEC.md` passages

- `README.md`,
in the passage that says how the service reaches the journal:
added that a service this package's tests start is given `neither half` (a standard error of its own,
no `$JOURNAL_STREAM`,
a socket name nothing listens at),
with the troubleshooting doc named.
- `SPEC.md`,
in "Verification",
where the binary tests' services are described:
added that each of those services is handed neither road into this machine's journal,
naming `CLI_GIT_TEST_ONLY_JOURNAL_SOCKET` and the support's file.
- No shipped behaviour changed,
so no other passage needed a word:
the program still sends to the journal when its standard error is the journal.

## Step 5: the checks, their exit statuses, and every failure

Not yet written:
the rented machine's calls are still to run.

## Step 6: the issue's sentences, one by one

Not yet written.

## Step 7: what I did not verify, what I chose, and what is left

Not yet written.
