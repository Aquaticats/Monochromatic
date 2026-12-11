# The last six ZFS add and add-grants guest children take `spawn_owned`, measured on a rented guest

Status:
unapproved and non-final.
Only the project owner declares completion.

What this records:
one round of issue 6474,
the six child starts of the two ZFS add guest test files that were still bare,
the shape each took,
why the two started through `runuser` needed a measured answer rather than a reading,
one assertion of that arm this round had to mend before its own add could be proven,
and the one rented OVH guest that proved every moved arm.

Every log this page names stands in the run's own `keep/` folder:
`keep/guest-logs-ad-zfs-1/` for the guest's,
and `keep/` for the probes,
the linter's findings,
and the listing taken after the machine was destroyed.

## What moved

The ledger `src/source_guard/test_children_not_yet_owned.txt` held 16 site lines when the round began,
and 10 when it ended
(`grep --count --invert-match '^#\|^$'` of that file).
The six lines the round deleted are the four for
`the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_guest_tests.rs`,
and the two for `.../binary_zfs_add_grants_guest_tests.rs`.

Each of the six starts now goes through
`monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned`:

- `binary_zfs_add_guest_tests.rs:679`,
  `Fixture::run_add`,
  the whole add from the claimed slot to a verified fill,
  mounted while it runs;
- `binary_zfs_add_guest_tests.rs:1269`,
  `a_kill_at_each_phase_leaves_that_state_and_the_next_add_resumes`,
  the add its own switch kills at one step;
- `binary_zfs_add_guest_tests.rs:1391`,
  `a_full_pool_at_the_snapshot_leaves_the_claim_the_slot_and_the_registration`,
  the add held at its capture while the pool is filled;
- `binary_zfs_add_guest_tests.rs:1500`,
  `Fixture::run_add_at`,
  the add of a named commit-ish that the dirty-checkout arm drives;
- `binary_zfs_add_grants_guest_tests.rs:987`,
  `run_add_as_the_account`,
  the whole add run as the delegated account with the companion;
- `binary_zfs_add_grants_guest_tests.rs:1074`,
  `run_add_as_the_account_without_the_companion`,
  the same add with the companion's own check out of the way.

At the base `70ffa2481c` those six starts stood at lines 671,
1261,
1382,
1490,
978,
and 1064,
which `keep/guest-logs-ad-zfs-1/guard-red.log` names whole.

## Why no site needed `spawn_for_the_process_lifetime`

`doc/troubleshooting/pdeathsig-fires-when-the-parent-thread-ends.md` records that a child started
from a worker thread is killed by `PR_SET_PDEATHSIG` the moment that thread returns,
which is why an earlier round moved the fixture services onto `spawn_for_the_process_lifetime`.

None of the six sites has that shape.
Every one is called from the test body itself:
`Fixture::run_add` and `Fixture::run_add_at` from each arm that drives them,
the kill arm's own start from `a_kill_at_each_phase_leaves_that_state_and_the_next_add_resumes`,
the held add from `a_full_pool_at_the_snapshot_leaves_the_claim_the_slot_and_the_registration`,
and the two account starts from `the_add_as_the_delegated_account_makes_a_clone_that_inherits_legacy`.
Each test runs on the thread nextest gives it for the whole of its run,
so the parent-death signal is the process's own,
and the thread's end is the test's end.

## The two grants sites: `runuser` keeps the group `spawn_owned` made

The other four sites start the wrapper directly.
The two grants sites start `/usr/sbin/runuser --user ubuntu -- /usr/bin/env …`,
so the process `spawn_owned` makes a group leader is `runuser`,
and not the add,
and whether the ownership reaches the add at all is a question about `runuser`.

`util-linux`'s `login-utils/su-common.c` answers it,
with `if (request_same_session || !command || !su->pwd->pw_uid) su->same_session = 1;`
and `if (!su->same_session) setsid();`.
An invocation of `runuser --user <account> -- <program>` passes no `-c`/`--command`,
so `command` is null,
`same_session` is 1,
no `setsid` runs,
and the program the account runs stays in the group `spawn_owned` made for `runuser`.

The rented guest measured that,
and the two consequences beside it,
`keep/probe-runuser-in-ad-zfs-1.log`:

```text
arm one, the group kill:
  runuser: 148384  148382  148384  148379 S    root     runuser --user ubuntu -- /bin/sh -c sleep 300
  behind it: 148385  148384  148384  148379 S    ubuntu   /bin/sh -c sleep 300
  after killpg(148384, SIGKILL): runuser alive=False program alive=False
arm two, the parent-death signal, which reaches only runuser:
  runuser: 148391  148382  148391  148379 S    root     runuser --user ubuntu -- /bin/sh -c sleep 300
  behind it: 148392  148391  148391  148379 S    ubuntu   /bin/sh -c sleep 300
  after SIGKILL to runuser alone: program alive=True
```

The program behind `runuser` keeps `runuser`'s process group,
and the session the test gave it,
and `killpg` on that group ends both.
What the group kill buys these two sites is therefore the whole add.
What it does not buy is the killed-process case:
the parent-death signal reaches `runuser` alone,
because a `fork` clears it for the child that becomes the account,
so a test binary ended by `SIGKILL` leaves the add running as the account.
That gap is smaller than what stood before this round,
which was no ownership at all,
and it is named here rather than papered over.

## The waits that name the group

A child `spawn_owned` starts leads a process group of its own,
whose number is its own process number,
and `support_observation_bound::wait_under_bound` takes that group,
so a child that reaches its bound ends with everything it started.
`None` there means a child that leads no group,
so both files' `output_of_the_started_child` now passes the number:

```text
let group: libc::pid_t =
    libc::pid_t::try_from(child.id()).expect("a process ID fits the pid type");
let answer: Answer = wait_under_bound(child, Some(group), …, b"");
```

The bound stays `COMMAND_CEILING`,
`crate::supervisor_limits::SHARED.backstop`,
the same ten minutes the crate's other ceilings carry.

## The one assertion this round mended

`the_add_makes_a_verified_clone_and_a_second_add_refuses` ended on an assertion that the clone's
`.claude/cli-git-trash` stands after the add.
A real guest run met no such folder,
twice:
while the clone dataset stood mounted at the slot,
and in the folder the mount covers after `umount`.

The route empties it.
`finish_the_add` hands the trash to the service,
which is the service that empties it
(`worktree_trash_hand_over::hand_over_to_the_service`),
and a guest where no service answers for the new worktree empties it in the foreground,
before the command returns.
Main's own snapshot control of this same route says so,
and asserts it,
at `binary_worktree_snapshot_tests.rs`:
"the trash is gone when the command returns",
`!exists()`.

The arm now asks for that,
`assert!(!trash.exists(), "the trash is gone when the add returns")`,
with the measurement and the sibling control named above it.
Nothing else in the arm changed,
and every assertion before it passes through the arm's own add,
which is the moved `Fixture::run_add`.

## The guard, red and then green, on the guest

`checking_the_source_tree_against_the_rules::test_children_owned_tests` and its two sibling
modules were run in the guest's tree,
whose ledger holds this round's ten lines,
`keep/guest-logs-ad-zfs-1/guard-red.log`:

- the two files put back to their state at the base `70ffa2481c`,
  so the tree is the one commit `e504e8f0d2` holds,
  red:
  `Summary [   3.906s] 6/7 tests run: 5 passed, 1 failed, 12171 skipped`,
  `RED-EXIT=100`,
  and its refusal names the two files and the count of each,
  which is the six sites the round moved:

  ```text
  the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_grants_guest_tests.rs:978: a start that goes through neither `spawn_owned` nor `own_group`, and the ledger names 0 of 2 sites here
  the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_guest_tests.rs:671: a start that goes through neither `spawn_owned` nor `own_group`, and the ledger names 0 of 4 sites here
  ```

- the committed files put back,
  green:
  `Summary [   1.665s] 7 tests run: 7 passed, 12171 skipped`,
  `GREEN-EXIT=0`,
  `keep/guest-logs-ad-zfs-1/guard-green.log`.

`every_test_wait_is_bounded` is green on the same tree,
`Summary [   4.657s] 20 tests run: 20 passed, 12158 skipped`,
`BOUND-EXIT=0`,
`keep/guest-logs-ad-zfs-1/wait-bound.log`.

## The guest, and what each arm printed

One machine was rented,
`ad-zfs-1`:
four vCPUs and eight GiB of memory on a 50 GB disk (the flavour `d2-8`) in BHS5,
asked for at 2026-12-11T01:09:52-05:00,
and destroyed at the end of the run:

- `create` 80 s;
- `prepare` 1027 s,
  which installs OpenZFS 2.4.4 against the guest's kernel `6.8.0-136-generic`,
  builds it,
  and installs Rust 1.100.0 and `cargo-nextest` 0.9.152;
- the pool step 11 s,
  the 1 GiB encrypted pool and the two sibling datasets the design names;
- the arms' own build 56 min 43 s at one job with `--features test-only-switches`,
  which is the crate's own invocation.

The ten arms of `zfs_add_guest::` on the pool that step made,
`keep/guest-logs-ad-zfs-1/step10-suite-switches-mended.log`:

```text
Summary [  33.030s] 10 tests run: 10 passed, 1565 skipped
```

No line of that log begins `SKIP`,
and the three arms that cannot run here say so in their own words:
`UNRUN the boot arm`,
`UNRUN the power-loss arm`,
and `UNRUN the delegated account arm`.

The delegated-account arm is the one this round's two `runuser` sites live in.
It ran alone under `CLI_GIT_ZFS_ADD_ACCOUNT_ARM=1`,
`keep/guest-logs-ad-zfs-1/account-arm.log`:

```text
the companion's own line on this guest: account companion skipped: open /proc/self/setgroups answered EACCES (errno 13); user namespaces are unavailable here
PASS [   4.640s] (1/1) monochromatic-git-policy-cli::native_binary zfs_add_guest::grants::the_add_as_the_delegated_account_makes_a_clone_that_inherits_legacy
Summary [   4.653s] 1 test run: 1 passed, 1574 skipped
```

That arm's three scenes are the three adds as the account,
each started through one of this round's two sites,
and its own assertions prove each cloned,
filled,
and recorded as the design says.

## The other checks, on the guest

The crate at the tree the arms were built from,
under the toolchain the recipe installs (Rust 1.100.0),
and under the repository's pin (`nightly-2026-12-10`,
`toolchain.lock.json`):

- `cargo check --locked --all-targets --features test-only-switches`,
  log `keep/guest-logs-ad-zfs-1/check.log`:
  `EXIT=0`,
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 12m 43s``,
  with no warning;
- `cargo +nightly-2026-12-10 clippy --locked --all-targets --features test-only-switches -- --deny warnings`,
  which is the crate's own `native:clippy:test-only-switches` line,
  log `keep/guest-logs-ad-zfs-1/clippy-nightly.log`:
  `EXIT=0`,
  ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 13m 21s``,
  with no warning and no error;
- `cargo +nightly-2026-12-10 fmt --check`,
  with the repository's root `rustfmt.toml` at the tree's root,
  log `keep/guest-logs-ad-zfs-1/fmt.log`:
  `EXIT=0`,
  printing nothing (the log is zero bytes).

The guest's own stable 1.100.0 clippy refuses the tree,
at `.../what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends/service_reply.rs:467`,
with `clippy::collapsible_match`,
a file this round does not touch.
That stable linter carries a rule the repository's pin does not,
and `keep/guest-logs-ad-zfs-1/clippy.log` keeps its refusal.

## The linter

`monochromatic-lint` 0.5.2-alpha.31 on the three touched paths,
`keep/lint-touched-files-at-the-trash-mend.jsonl`,
reports 31 findings,
all `markdown/semantic-line-breaks-at-no-boundary` warnings in the two test files' existing doc
comments (13 in `binary_zfs_add_guest_tests.rs`,
18 in `binary_zfs_add_grants_guest_tests.rs`).
That is the same count the same run reported before this round's edits,
and no finding lands on a line this round wrote,
measured against the diff's added line ranges.
The run's one error is `rust/file-order-in-folder` on `src/lib.rs`,
a file this round does not touch.

## What the recipe's step 10 could not do, all of it measured

Not this round's to mend,
and each one cost this round a run:

1. Its tarball names seven packages,
   and the crate's manifest names ten by path.
   `dependent-version-bump-check`,
   `disposable-test-folders`,
   `fix-packages-after-copying-a-folder`,
   `parallel-work-within-a-budget`,
   and `starting-and-watching-programs` are missing,
   so `cargo build` cannot resolve the manifest at all.
   This round pushed those five,
   and extracted them at `/opt/zfs-step-10-repo` first
   (`keep/guest-extract-missing-packages.log`).
2. Its build line carries no `--features test-only-switches`,
   so every `CLI_GIT_TEST_ONLY_*` variable the arms arm is compiled out
   (`doc/decision/cli-git-test-only-switches-compiled-out-of-release.md`).
   Measured:
   the kill arm's add ran to completion instead of being killed,
   and the full-pool arm's add never reached its capture,
   so the arm left `dd`'s filler in the pool,
   and every arm after it failed
   (`keep/guest-logs-ad-zfs-1/step10-suite.log`,
10 run,
6 passed,
4 failed).
   With the feature the same ten arms are 10 of 10.
3. Its suite judges the run with `grep '^test zfs_add_guest::…'`,
   and with `grep '^SKIP binary_zfs_add_guest:'`,
   which are `cargo test`'s lines.
   nextest prints `PASS` and `SKIP` rows and the tests' own output,
   so those greps would fail a green run.
   This round read the log itself.
4. Its `mvm exec` for the build dies after about fifteen minutes,
   with "Read from remote host …" followed by "Connection timed out",
   which killed the build twice.
   The build and the suite were run detached inside the guest instead.
5. The crate's lib test unit needs about 7.5 GiB.
   The guest's own kernel said so:
   `Out of memory: Killed process … (rustc) total-vm:10221596kB, anon-rss:7531796kB`.
   The guest needed an 8 GiB swapfile before that unit could be built.

## Recipe recheck at 2026-12-11T17:39:40-05:00

Codex reproduced Cargo's missing manifest on a prepared guest.
The add command now builds from the wrapper's manifest-checked snapshot with `test-only-switches`.
The detached build and Nextest run use the same target and flags.
Contrary to the prediction about the third failure,
the new run with `--no-capture` printed both libtest output and Nextest's own `PASS` rows.
The driver requires the exact pass rows and checks the messages for the separately invoked cases.
Removing a required result from each real log made the check fail.
Omitting its guard made that same log pass again.

The [guest record](zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md)
separates the cases that ran from the ones which reported `UNRUN`.
The delegated add passed in its own invocation.
The boot and power-cut cases stayed unmeasured.

## What this round did not do

- The ledger's other ten lines are other rounds':
  three for `binary_zfs_holder_scan_guest_tests.rs`,
  five for `binary_zfs_sweep_guest_tests.rs`,
  one for `binary_zfs_unmount_guest_tests.rs`,
  and the one permanent exception of
  `running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/transaction_git_tests.rs`.
- The recipe's five gaps above are recorded and not mended.
- The trash hand-over's own design is not judged here:
  the arm now asks what the route does,
  and what the sibling control already asserts.

## The machine, and that nothing of this round is left

One machine was rented under this round's prefix `ad-`,
and the listing taken after its destruction answers that no VM begins it.
The listing itself stands in the run's `keep/` folder and is not quoted here:
this project keeps no line of a listing of rented machines in a committed file.
No process,
unit,
container,
or guest of this round's is left standing,
and no ZFS command ran on this workstation.
