# The relative-part control left the manager it no longer meets, and keeps a bound

Status:
**unapproved and non-final**.
The owner declares completion.
What stands here is what one round measured and did;
nothing in it is a verdict on the work.

The round:
branch `fix/git-policy-cli-the-relative-part-runtime-directory-control-names-its-hang-bounds-it-and-ends`,
taken from `main` at `de30a8fa7a` (2026-12-06),
which holds the cut of provisioning merged as `7f9be63c55`.
Its measurements ran on one rented `c3-16-flex` machine the round made and destroyed,
named `de-r1`.
Every log is in the folder beside this page,
`the-relative-part-control-left-the-manager-it-no-longer-meets-and-keeps-a-bound-evidence/`,
and the two probe scripts that read the hung test are kept there too.

## What was red

The control is `long_runtime_directory::a_first_commit_is_made_where_the_long_runtime_directory_has_a_relative_part_and_is_not_there_yet`,
a control of the executable's own target.
On `main` it did not fail:
it never ended,
and nextest ended it.
Run alone on the rented machine,
under nextest's own five minutes and nothing else:

```text
     TIMEOUT [ 300.006s] (1/1) monochromatic-git-policy-cli::native_binary long_runtime_directory::a_first_commit_is_made_where_the_long_runtime_directory_has_a_relative_part_and_is_not_there_yet
     Summary [ 300.008s] 1 test run: 0 passed, 1 timed out, 1531 skipped
```

That is the last page of `red-1-the-control-s-timed-out-run-on-de-r1-2026-12-06.txt`,
which holds the run's own part of the call:
the push,
the build of the binary,
the run and the call's closing lines.
The call's whole output is kept with the round's logs,
`red-1-the-whole-output-of-the-call-before-the-preparation-was-left-out.log`,
because the machine's preparation is the recipe's own work and its apt output names a public Ubuntu archive,
which the branch scan reads as an address;
the file's own first lines say what was left out.

## What the machine showed, thread by thread

The hang left everything the control had made in place,
so two probes read it while it hung,
which are `probe-the-hung-control-s-processes-and-threads.sh` and `probe-the-fixture-the-hung-control-left.sh`.
Their output is `the-hung-test-s-processes-and-threads-while-it-hung-on-de-r1-2026-12-06.txt` and `the-fixture-and-the-commit-the-hung-control-left-on-de-r1-2026-12-06.txt`.
Every line below is one of those two files.

The test binary's own threads,
one line each from `/proc/<pid>/task/<tid>/comm` and `/proc/<pid>/task/<tid>/wchan`,
which is the kernel's own answer about what the thread waits in:

```text
   tid 22936 comm=native_binary-c wchan=futex_wait_queue stack_first=
   tid 22937 comm=long_runtime_di wchan=futex_wait_queue stack_first=
   tid 22941 comm=binary-supervis wchan=hrtimer_nanosleep stack_first=
   tid 22954 comm=long_runtime_di wchan=__skb_wait_for_more_packets stack_first=
   tid 22955 comm=long_runtime_di wchan=pipe_read stack_first=
   tid 22956 comm=long_runtime_di wchan=futex_wait_queue stack_first=
```

The `stack_first=` field is empty because the kernel prints no stack for another process's thread here;
`wchan` is the field that answered,
and it is the kernel's own name for what the thread waits in.

Three facts come out of those files.

**The command asked no manager.**
The stand-in bus is a listening unix socket at `/home/ubuntu/temp/agent/<the fixture's folder>/rt-0/bus`,
held by the test binary on descriptor 3 (`ss --unix --listening --processes`,
and the `/proc/net/unix` rows).
No row of `/proc/net/unix` names a second end of it,
and its thread waits in `__skb_wait_for_more_packets`,
which is `accept()` on that socket.
A client that had connected would have left `accept()`,
and the stand-in would have answered a member.
It answered none.

**The commit landed through the service the command started.**
The fixture's repository holds it:
`git log` in `<fixture>/repo` reads `82a3f992f8... through a long runtime directory` above `base`,
and `a.txt` in the working tree is what that commit recorded,
so no edit is left waiting.
The service that served it is the command's own:
the program at `<fixture>/wrapper/monochromatic-git-policy-cli`,
started by the wrapper and detached (its parent is process 1),
listening at `@monochromatic-git-policy-cli/1000/cc1f9823c5c84ce6/<the instance>`,
the abstract name of the place the spelling folds to (`ss --unix`,
`/proc/net/unix`).
The fixture's own service,
which `bounded_for` starts beside every wrapped command,
listened at a socket file under `rt-1`,
in a directory the command never looked at.

**What the two waiting threads wait on.**
The test's own thread is in `futex_wait_queue`,
parked on the join of the stand-in bus's thread,
and that thread is the `__skb_wait_for_more_packets` one:
`accept()`,
on a bus no command connects to.
The two other threads are the fixture's:
one copies the fixture service's log pipe (`pipe_read`),
and one waits on a lock of the fixture's service table.
The supervisor thread sleeps in `hrtimer_nanosleep`,
watching a command that has already ended.

## Why those two names never met

The gate that decides whether this session has a service manager to ask is `manager_of_this_session` (`src/native/service/service_server_start_through_the_manager.rs`).
It answers a manager only where the runtime directory the environment named is the one the command will use,
and where the bus address names a socket whose directory is that same runtime directory (`bus_is_ours`).
The control's bus sat in a directory of its own,
`short_runtime_directory(&fixture)`,
because a bus inside the spelling would have made the directory the commit had not made yet.
So `bus_is_ours` answered false,
the gate answered no manager,
and the stand-in bus waited in `accept()` for a connection nothing makes.
That gate is the release's own choice and its module doc records it (issue 6293):
a bus that belongs to another directory is another session's manager,
and asking it would put this run's service in the account's manager.

The arrangement was stale,
and the subject stands.
The subject,
a first commit whose runtime directory carries a `..` part over a directory that is not there yet,
is a state of the program that stays:
the client's address and the service's bind are one name made from one spelling (`the_place_a_directory_names` in `src/native/service/service_address_of_a_worktree.rs`),
and the client makes its name before anything exists.
What stopped being true is the manager and the bus its start needed:
the cut of provisioning (`7f9be63c55`) deleted the layer that provisioned a service through a service manager,
and every path that provisions starts the service itself (`d2457a556a`).
The command now starts its own service (`service_server_start_by_the_wrapper.rs`),
and the address that service is given is the same function's answer,
so the two names cannot differ for the reason they once did.

## What the control does now

It starts no service of its own and names no bus:

- the holder of the spelling is the fixture's own folder,
one byte longer than the longest runtime directory whose socket still keeps the path form,
so the address is an abstract name;
- the runtime directory is `<holder>/name/missing/../run`,
and neither it nor `<holder>/name` exists when the commit starts;
- the command is the built wrapper through the fixture's `PATH`,
given that spelling as `XDG_RUNTIME_DIR` and no `DBUS_SESSION_BUS_ADDRESS` at all (`hermetic` clears the environment),
so the gate finds no manager of this session to ask and the start is the command's own;
- it asserts that the commit ended 0 and that its subject is the newest commit of the repository,
- that the directory the spelling names now stands,
at `<holder>/name/run`,
which is where its `..` steps back to,
- that the address asked of the spelling and the address asked of that place are one address,
- that the service answers there (`the_address_is_there`),
- and then asks it to retire (`end_what_answers`) and removes the fixture.

The place the `..` folds to is `<holder>/name/run` and not `<holder>/run`:
`..` steps back over `missing` to the directory that holds it.
The machine's own `readlink -f` corrected the round's first reading of that before the assertion was written,
and the assertion's message names the place.

A note of 2026-12-08 records that the ledger is a folder of files now,
`src/native/source_guard/test_waits_not_yet_bounded/`,
one `.txt` file for each source folder,
and the row this section names stood in the one file until that day.
See `doc/the-ledger-of-unbounded-test-waits-is-one-file-for-each-source-folder-2026-12-08.md`.

## The waits this control keeps, and the ledger

Two rows of `src/native/source_guard/test_waits_not_yet_bounded.txt` named this control:
its own `.output(` and its `.wait(`,
both under the function's name.
Both are deleted with the sites they named,
because the function no longer holds either call.
The wait the control makes is one call,
`output_of_within_bound(&mut command, ceiling)`,
whose ceiling is `COMMIT_BOUND_SECONDS`,
the bound every commit of this target already runs under,
and the command's own supervisor ends it at that same bound.
A wait that does not end fails with the helper's own words,
the program's name and the bound.
The wait on the service's end is `end_what_answers`,
bounded by `SOCKET_RELEASE_PATIENCE`,
which fails naming the address that still answers.
`source_guard::every_test_wait_is_bounded` reads both as bounded by a helper,
so neither needs a ledger row.

## What was deleted

`rg` over the tree showed one caller of the stand-in bus,
the control itself:

```text
src/native/binary/binary_long_runtime_directory_tests.rs:351:    let bus = super::binary_support_a_session_bus_that_answers_for_a_manager::fake_bus(
src/native/binary/binary_tests.rs:48:#[path = "binary_support_a_session_bus_that_answers_for_a_manager.rs"]
src/native/binary/binary_tests.rs:49:mod binary_support_a_session_bus_that_answers_for_a_manager;
```

and the file of the answers it gives was read by that stand-in alone:

```text
src/native/binary/binary_tests.rs:54:#[path = "binary_support_the_answers_a_session_bus_stand_in_gives.rs"]
src/native/binary/binary_tests.rs:55:mod binary_support_the_answers_a_session_bus_stand_in_gives;
src/native/binary/binary_support_a_session_bus_that_answers_for_a_manager.rs:21:use super::binary_support_the_answers_a_session_bus_stand_in_gives::{
```

Both files go,
and the two `#[path]` and `mod` pairs that registered them.

## The planted fault

The rewritten control was shown red by making the two ends of the spelling disagree again:
in an uncommitted edit,
the service was given `crate::service_address_of_a_worktree::abstract_name_of(<the instance's folder>, <the instance>)` instead of the name the client asked at,
which is the address of the runtime directory the file system has not folded.
The first attempt did not compile and its log is kept (`red-2-attempt-1-the-planted-fault-did-not-compile-on-de-r1-2026-12-06.txt`);
the second was red from the control's own assertion,
after 11.18 seconds:

```text
    thread '...' panicked at src/native/binary/binary_long_runtime_directory_tests.rs:352:5:
    assertion `left == right` failed: the commit was made: The commit service could not be set up, so this commit was not made: the commit service of this worktree was started and sent no greeting within 10 seconds, so this command was not served. ...
      left: Some(1)
     right: Some(0)
     Summary [  11.181s] 1 test run: 0 passed, 1 failed, 1531 skipped
```

That is `red-2-the-rewritten-control-under-a-planted-address-disagreement-on-de-r1-2026-12-06.txt`.
The file was restored from the copy kept for it,
and the control passed again in `green-3-the-control-alone-after-the-planted-fault-was-restored-on-de-r1-2026-12-06.txt`.

## The green runs

- the control alone,
after the mend:
`Summary [   0.569s] 1 test run: 1 passed, 1531 skipped` (`green-1-the-control-alone-on-de-r1-2026-12-06.txt`);
- its whole module,
the four controls of the file:
`Summary [   0.611s] 4 tests run: 4 passed, 1528 skipped`,
each of the four `PASS` lines named (`green-2-the-module-long-runtime-directory-on-de-r1-2026-12-06.txt`);
- its module again on the tip that holds the last merge of `main`:
`Summary [   1.314s] 4 tests run: 4 passed, 1527 skipped`
(`green-4-the-module-long-runtime-directory-on-the-merged-tip-2026-12-06.txt`).

## Every check, with its exit status

Each ran on the rented machine after the mend and,
where it says so,
again on the tip that holds the last merge of `main`:
`2d862482e0`,
merged as `f82cf6eb7d`.
The status is the call's own.

```text
check, all targets                  exit 0   green-8-the-check-on-the-merged-tip-2026-12-06.txt
clippy, all targets, -D warnings    exit 0   green-6-clippy-on-all-targets-on-the-merged-tip-2026-12-06.txt
the module long_runtime_directory   exit 0   4 of 4 passed, green-4-...-on-the-merged-tip-2026-12-06.txt
the whole source_guard module       exit 0   271 of 271 passed, no FAIL line
                                             green-10-the-whole-source-guard-module-on-the-final-tip-2026-12-06.txt
the format check of the crate       exit 0   green-9-the-format-check-after-the-last-merge-2026-12-06.txt
```

The `source_guard` run before the child-ownership fix was red and is kept as
`red-3-the-source-guard-module-refused-the-tree-the-rewrite-left-on-de-r1-2026-12-06.txt`.
It ran 271 tests,
of which 270 passed and 1 failed;
`green-5-the-whole-source-guard-module-after-the-child-ledger-fix-2026-12-06.txt` is the run that went green in the
same tree before the last merge of `main`.
The clippy and the check logs each name the crate compiled and the profile's own `Finished` line,
so neither was a call that compiled nothing.

### The last merge of `main`, and the same five checks on the tip that holds it

`main` moved again while this round worked:
`c0f49c2575` brings a change to `machine_route_facts` and to the ZFS doctor route of this crate.
So the five checks ran once more on the tip that holds it:
`603af62a0a`.

```text
check, all targets                  exit 0   final-1-the-check-on-the-tip-that-holds-the-last-merge.txt
clippy, all targets, -D warnings    exit 0   final-2-clippy-on-all-targets-on-the-tip-that-holds-the-last-merge.txt
the whole source_guard module       exit 0   271 of 271 passed, no FAIL line
                                             final-3-the-whole-source-guard-module-on-the-tip.txt
the module long_runtime_directory   exit 0   4 of 4 passed, 1527 skipped
                                             final-4-the-module-long-runtime-directory-on-the-tip.txt
format check of the crate           exit 0   final-5-the-format-check-on-the-tip.txt
```

Each of those calls unpacked this worktree's whole tree and said so in its own line,
so the crate compiled from the tip rather than from a tree an earlier call left.

### The tip that holds the last merge of `main` of this round

`main` moved once more while the round worked:
it brings a change to the candidate reader of this crate.
The last merge is `4cd2471969`.
The five checks ran again on that tip:

```text
check, all targets                  exit 0   last-1-the-check-on-the-final-tip.txt
clippy, all targets, -D warnings    exit 0   last-2-clippy-on-all-targets-on-the-final-tip.txt
the whole source_guard module       exit 0   271 of 271 passed, no FAIL line
                                             last-3-the-whole-source-guard-module-on-the-final-tip.txt
the module long_runtime_directory   exit 0   4 of 4 passed, 1527 skipped
                                             last-4-the-module-long-runtime-directory-on-the-final-tip.txt
format check of the crate           exit 0   last-5-the-format-check-on-the-final-tip.txt
```

The machine was then destroyed (`last-6-the-destroy-of-de-r1-after-the-final-tip.txt`),
and the listing the round typed answers that no VM begins its prefix
(`last-7-the-listing-of-this-round-s-machines-after-the-final-destroy.txt`).

### The round's final tip, `bd557200e1`

`main` moved twice more while those ran,
bringing a policy change and a change to the removal's surviving names of this crate,
and the round merged it once more.
The five checks then ran on `bd557200e1`,
which holds `origin/main`'s `49f4640aa5`:

```text
check, all targets                  exit 0   tip-1-the-check-on-the-round-s-final-tip.txt
clippy, all targets, -D warnings    exit 0   tip-2-clippy-on-all-targets-on-the-round-s-final-tip.txt
the whole source_guard module       exit 0   271 of 271 passed, no FAIL line
                                             tip-3-the-whole-source-guard-module-on-the-round-s-final-tip.txt
the module long_runtime_directory   exit 0   4 of 4 passed, 1527 skipped
                                             tip-4-the-module-long-runtime-directory-on-the-round-s-final-tip.txt
format check of the crate           exit 0   tip-5-the-format-check-on-the-round-s-final-tip.txt
```

Then the machine was destroyed (`tip-6-the-destroy-of-de-r1.txt`) and the listing typed afterwards answers that no
VM begins this round's prefix (`tip-7-the-listing-of-this-round-s-machines-after-the-destroy.txt`).

### The tip the round ended on

`main` then moved again with a change to this crate's `systemd_dbus` files,
and the round merged it as `5a0cffb785`.
The five checks ran once more on that tip.
Its own commit is `2a96a55d97`:

```text
check, all targets                  exit 0   end-1-the-check-on-the-tip-that-holds-the-last-merge-of-main.txt
clippy, all targets, -D warnings    exit 0   end-2-clippy-on-all-targets-on-that-tip.txt
the whole source_guard module       exit 0   272 of 272 passed, no FAIL line
                                             end-3-the-whole-source-guard-module-on-that-tip.txt
the module long_runtime_directory   exit 0   4 of 4 passed, 1527 skipped
                                             end-4-the-module-long-runtime-directory-on-that-tip.txt
format check of the crate           exit 0   end-5-the-format-check-on-that-tip.txt
```

Then the machine was destroyed (`end-6-the-destroy-of-de-r1.txt`),
and the listing typed afterwards answers that no VM begins this round's prefix
(`end-7-the-listing-of-this-round-s-machines-after-the-destroy.txt`).
`main` moved once more while this page was written,
so a later `main` is not what these logs ran against.
The commit this page rests on is the one that holds `origin/main`'s `56c1836a61`.

## The preparation's package-version text in five kept logs

The branch scan reads a dotted four-part number as an address,
and the public Ubuntu version of the `mailcap` package in the preparation lines of five kept check logs is one.
That number is not an address and names no machine,
and the scan cannot tell the two apart.
Every such text now reads `<package version>` in four lines of each of the evidence folder's five check logs:

- `end-1-the-check-on-the-tip-that-holds-the-last-merge-of-main.txt`
- `final-1-the-check-on-the-tip-that-holds-the-last-merge.txt`
- `final-8-the-module-long-runtime-directory-after-the-doc-lines-grew.txt`
- `last-1-the-check-on-the-final-tip.txt`
- `tip-1-the-check-on-the-round-s-final-tip.txt`

Nothing else in those logs changed:
every check line,
summary and path stands as the run wrote it.
The tree holds no such shape after that.

One place the scan reads still does:
the message of a commit of this round that quoted the version while recording this very change.
No later commit can take a line out of a message already made,
and the wrapper's automatic push reconciles a divergent branch by merging rather than by rewriting it,
so that one message line stands until the branch's owner decides what to do with it.
What a reader needs is that the branch's tree is clean and this page's sentences are true of the logs as they now
stand.

## The other guard this rewrite met, and its fix

`source_guard::test_children_owned_tests::no_test_file_starts_a_child_it_does_not_own` refused the tree on the
rented machine after the mend,
and its own words name the fix:
```text
binary/binary_long_runtime_directory_tests.rs: the ledger still names 1 site(s) and the file holds 0, so remove 1 ledger line(s)
```
The site was the stand-in manager's start,
which spawned the service it started and held the child itself,
and that closure went with the stand-in bus.
The line was removed from `src/native/source_guard/test_children_not_yet_owned.txt` in a commit of its own,
and the whole `source_guard` module passed afterwards.
That red is `red-3-the-source-guard-module-refused-the-tree-the-rewrite-left-on-de-r1-2026-12-06.txt`.

## What is not proved

- The control proves one place and one address from one spelling.
It proves nothing about a service manager:
no manager is asked and no bus is named.
- The fixture's own service in `rt-1` is started by `bounded_for` for every wrapped command of this target;
it took no part in this commit,
and the control does not assert anything about it.
- The machine's own figures measure the machine and decide nothing.

## The quotations, checked

Every block quoted above was checked against the file it was copied from by `check-this-page-s-quotations.sh`,
whose output is `check-this-page-s-quotations-2026-12-06.txt` beside this page:
it ends `QUOTATION-FAILURES=0`.
The three `rg` lines were checked against `main`'s own files at `de30a8fa7a`,
because the mend deleted the files they name in the same round.
