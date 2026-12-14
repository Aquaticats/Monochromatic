# An Android install measured for convergence, a second install's price, and the order of the package record

Status:
**unapproved and non-final**;
the owner declares completion.
Written on 2026-12-01 by a round that measured three things about the Android route
which had been reasoned and never run,
on a rented machine,
from the tree of `main` at `1e3fed9866`.
What is done and what is still open are named at the end.

## The answer, one line each

- **A fresh install converges.**
  `list` answered `ok android-sdk 23.0` with status 0,
  and the install over it answered `0 installed, 1 unchanged, 0 failed`,
  for every arm of the round.
  Neither was red.
- **A cold install of the Android row costs 43,710 to 45,677 ms and 1,191,709,787 to 1,193,261,472 bytes**,
  the two readings being two cold installs in two accounts of the same machine.
- **A second install over a present copy costs 0.1425 to 0.1767 of the cold install's time
  and 0.1526 to 0.1532 of its bytes**,
  forced the way the gate read gives,
  with a control that removes nothing at 0.0002 to 0.0009 of the time and no bytes at all.
- **The SDK writes a package's `package.xml` after that package's last other file,
  for every one of the four packages**,
  by the change times of the copy the route installed and by the system calls of a traced fresh install.
  The four records are written within 2 ms of each other,
  after every package's files are in place.
- So the rule merged as `cc957b238e` holds on a real install:
  the record it reads exists,
  it is written last,
  and a copy it reads as present stays present.

## What was reasoned and never run

Merge `cc957b238e` makes the Android copy read as present only when every package the lock names
holds its own `package.xml`,
and the install of that route writes its completion marker last
(`install_rust_android.rs:274`).
Three things about that rested on reasoning alone:

1. that a fresh install converges,
   which needs `list` to say `ok` and a second `install` to change nothing;
2. what a second install over a present copy costs,
   which is the price of running the route again on a machine that already holds one;
3. that the SDK's own installer writes a package's `package.xml` after that package's last file,
   which is the reasoning the new rule rests on.

The third one is the one that could be red.
If the SDK wrote no such record,
every real copy would read as absent,
`list` would say drift,
and every `install` would run the route again.

The gate read of 2026-12-01 put all three on a rented machine with network,
in a disposable account,
so that no real toolchain root is touched.
That is item 3 of that read,
under "What a build round is told,
and what is measured first".
The session took its words with the owner's veto open,
in the decision record's section "The shadow tools' design choices of 2026-12-01".

## Where it was measured

A rented machine,
billed by the hour,
made and destroyed by this round through `mvm` on the OVHcloud backend.
Its size is `b3-8-flex`:
2 vCPUs,
7,932,644 kB of memory as the guest's own record reports it,
and 50 GB of disk.
The image is the backend's own picture of Ubuntu.
No address,
machine name or account name is written here.

The account the measurement ran in was a directory of its own on that machine,
`/srv/xw/account`,
named by both `HOME` and `XDG_DATA_HOME`,
and a second cold install ran in `/srv/xw/account2`.
So each toolchain root,
SDK,
download folder and lock record sat under one of them,
and the image's own account held no toolchain.
That is what "a disposable account" comes to here:
a fresh directory,
never a real root.

The plan and the lock the machine installed from were copied out of the committed pair at `1e3fed9866`,
whose own sha256 are `3102ebd9...` for the plan and `4c24ef39...` for the lock,
and the copy holds the Android row alone.
Three arrangements were needed to measure one row,
and each is named here because it is part of what was measured:

- **`install` cannot be told to install one row.**
  `install android-sdk` names an id the plan already holds,
  and the verb then converges every row of the lock anyway:
  `run_sync_with_named` calls `sync_tools(&context, None)`
  (`the_install_entry_points.rs:121`),
  so the name selects nothing.
  The first arm of this round ran the whole lock for that reason,
  taking 71,321 ms and 1,299,641,373 bytes
  and failing on rows beside the Android one
  (a GitHub API rate limit,
  and `cargo` absent from that account).
  Its readings are kept and used for nothing.
  Every later arm ran from a scope whose plan and lock hold the Android row alone.
- **The trimmed lock needed its digest written.**
  The digest covers the decoded lock,
  and every verb that could rewrite the file reads that digest first,
  so a hand-trimmed lock is refused by the tool that would give it one.
  The round wrote it with a script of its own,
  and proved the script against the committed lock first:
  it reproduces `sha256:cdd9fa7c...` exactly.
  The tool then accepted the trimmed lock:
  `install --lockfile-only --frozen-lockfile` answered
  `toolchain lock is current: 1 tools, digest verified (/srv/xw/scope/toolchain.lock.json)`,
  and the digest it verified is `sha256:f8972d5a266069eaee3dcbd56f5628f7635f485cc59f8667aa6c794da0de0124`.
- **The machine's IPv6 route could not reach the SDK's downloads.**
  `dl.google.com` answered 404 to every path under `/android/repository/` over that route
  and 206 to the same path over IPv4,
  from the same machine,
  in the same minute.
  IPv6 was turned off on that machine for the length of the round.
  This is not a property of this repository:
  the same paths answer 206 from this workstation.

What was installed is the lock's Android row alone,
`android-sdk` at version `23.0`,
with the four packages that row names
(`toolchain.lock.json:1605-1650`):
`platforms/android-37.0`,
`build-tools/37.0.0`,
`ndk/29.0.13846066` and `platform-tools`.
The copy it left is 2,989,344,608 bytes in 21,370 files.

`mpm-shadow` itself was built on that machine from the same commit.
The crates the binary needs were copied over as an archive of the committed tree,
and `cargo build --release --locked` ran in `package/mpm-shadow/cli`,
which printed `mpm-shadow 0.2.7-alpha.32`
(sha256 of the binary `53f04969bc72571e8e5cddd7b0df57444f73cd97fbfaeec790ea06405d3d72d9`).

The machine had no Java runtime of its own:
`java` was not on its `PATH` and it had no `/usr/lib/jvm`.
`cmdline-tools/23.0/bin/android` is an ELF executable,
and the package step ran to its end on that machine with nothing installed beside the archive.
One line of Java preferences logging appeared in that step's own standard error,
so a JVM ran from somewhere the round did not trace;
whether a machine installing this row alone needs one is therefore not answered here,
only that this one installed and ran it.

## How each thing was measured

- **Convergence**:
  after the install of the row ended,
  `mpm-shadow list` and then `mpm-shadow install android-sdk` ran again,
  each with its output and its exit status kept.
  `list` exits 1 when it reads drift,
  which its own help text says,
  so a zero there is the "no drift" answer.
- **The price of a second install**:
  the observer never reads the completion marker,
  so removing only that marker leaves the copy counted as installed,
  and an `install` then does nothing.
  The re-run was therefore forced the way the gate read gives:
  the copy's `cmdline-tools/23.0` directory was removed,
  which is the directory the installer itself removes before it unpacks a fresh one
  (`install_rust_android.rs:227-233`),
  and `install android-sdk` then ran the route again.
  Bytes were counted from the machine's own interface counter,
  `/sys/class/net/<interface>/statistics/rx_bytes`,
  read immediately before and immediately after each arm.
  Time was read from `date --iso-8601=seconds` on that machine across the same span.
- **The control**:
  the same `install android-sdk` over the finished copy with nothing removed,
  which must change nothing and cost no download.
  It ran beside the arms,
  in the same round,
  on the same machine.
- **The order**:
  for the copy the install left,
  each package's `package.xml` was compared with the newest other file in that package's directory,
  by `stat`'s own change times.
  The same four packages were then installed into a scratch SDK under `strace -f -tt -y -s 0 -e trace=%file,write`,
  so that the moment a record is created and the moment the last other file is placed are both
  read from the system calls rather than from the times they left behind.

## What each arm did

The clock and the counter are the machine's own.
Every arm ran with the exit status it shows.

```text
# the arms, from the table the machine wrote
name                          start (UTC)                end (UTC)                  time        bytes received     status
cold                          2026-12-01T14:09:26+00:00  2026-12-01T14:10:12+00:00  45,677 ms   1,191,709,787 B    0
cold-2                        2026-12-01T14:15:56+00:00  2026-12-01T14:16:40+00:00  43,710 ms   1,193,261,472 B    0
list-after-the-cold-arm       2026-12-01T14:11:51+00:00  2026-12-01T14:11:51+00:00       7 ms               0 B    0
forced-1                      2026-12-01T14:11:51+00:00  2026-12-01T14:11:58+00:00   6,510 ms     182,092,963 B    0
list-after-forced-1           2026-12-01T14:11:58+00:00  2026-12-01T14:11:58+00:00       7 ms               0 B    0
control-2                     2026-12-01T14:11:58+00:00  2026-12-01T14:11:58+00:00      10 ms              66 B    0
forced-2                      2026-12-01T14:11:58+00:00  2026-12-01T14:12:06+00:00   7,725 ms     182,547,327 B    0
list-after-forced-2           2026-12-01T14:12:06+00:00  2026-12-01T14:12:06+00:00       7 ms               0 B    0
control-3                     2026-12-01T14:12:06+00:00  2026-12-01T14:12:06+00:00      14 ms              66 B    0
list-after-cold-2             2026-12-01T14:16:40+00:00  2026-12-01T14:16:40+00:00       7 ms               0 B    0
control-4                     2026-12-01T14:16:40+00:00  2026-12-01T14:16:40+00:00      40 ms               0 B    0
control-over-an-unmarked-copy  2026-12-01T14:22:58+00:00  2026-12-01T14:22:58+00:00     15 ms             132 B    0
list-over-an-unmarked-copy    2026-12-01T14:22:58+00:00  2026-12-01T14:22:58+00:00       6 ms               0 B    0
```

Two arms in the machine's table are left out of every figure here:
the attempt at `13:52:16` that found no plan,
and the attempt at `14:09:26` that the plan and the lock refused for a missing digest.
Each ended with status 1 and changed nothing.

What each arm printed:

- the cold install:
  `toolchain install: platform linux-x64, root <root>, exposure <exposure>`,
  `toolchain install: 1 installed, 0 unchanged, 0 failed`,
  `toolchain install: exported to mise: ANDROID_HOME, ANDROID_SDK_ROOT`.
- `list` after it:
  `ok      android-sdk  23.0` and `toolchain list: 1 tools in sync with toolchain.lock.json`,
  status 0.
- each forced install:
  `1 installed, 0 unchanged, 0 failed`.
- `list` after each forced install and each control:
  the same `ok` line and status 0.
- each control:
  `0 installed, 1 unchanged, 0 failed`.

### The ratios

```text
# forced arm -> cold arm
forced-1 -> cold      time 0.1425     bytes 0.1528
forced-1 -> cold-2    time 0.1489     bytes 0.1526
forced-2 -> cold      time 0.1691     bytes 0.1532
forced-2 -> cold-2    time 0.1767     bytes 0.1530

time ratio range 0.1425 to 0.1767
bytes ratio range 0.1526 to 0.1532

control -> cold (control-2, control-3, control-4, control over an unmarked copy)
time 0.000219, 0.000306, 0.000876, 0.000328
bytes 0.000000055, 0.000000055, 0, 0.000000111

run-to-run spread of the two cold installs: time 1.0450, bytes 1.001302
```

Read against that spread,
the byte ratio is the firm half of the finding:
the second install received 182,092,963 and 182,547,327 bytes
where the cold install received 1,191,709,787 and 1,193,261,472,
and the locked archive itself is 181,052,239 bytes.
So the second install re-fetched the command-line tools archive and no package at all.
The time ratio is wider than the denominator's own spread,
because the forced arm has two readings and their difference is its own:
0.1425 against 0.1767 is one arm's variance,
not the machine's.

The control is what says the ratio is the route's and not the machine's:
four installs that removed nothing took 10,
14,
40 and 15 ms,
received 66,
66,
0 and 132 bytes,
and every one of them answered `0 installed, 1 unchanged, 0 failed`.

## The order of the package record

Two readings,
on two copies,
of the same four packages.
Times are the machine's own,
UTC.

```text
# the copy the route installed: change times as `stat` reports them
package                     record created            newest other file         the record is later by
platforms/android-37.0      14:10:11.188550286        14:09:53.498094188        17.690 s
build-tools/37.0.0          14:10:11.189550271        14:09:54.863785126        16.326 s
ndk/29.0.13846066           14:10:11.190550257        14:10:10.779299779         0.411 s
platform-tools              14:10:11.190550257        14:10:11.183550357         0.007 s

# the traced fresh install, by the system calls themselves
package                     record created            last other file placed    the record is later by
platforms/android-37.0      14:20:27.828951900        14:17:58.434856441       149.394 s
build-tools/37.0.0          14:20:27.830951875        14:18:12.342660109       135.488 s
ndk/29.0.13846066           14:20:27.831951862        14:20:23.657003826         4.175 s
platform-tools              14:20:27.832951850        14:20:27.810952123         0.022 s
```

Every record is created after every other file of its own package,
in both readings,
for all four packages.
The traced capture shows what the times only suggest:
all four records are created by one process at the very end,
within 4 ms of each other,
after the last package's files are placed.
The lines that created them are four `openat(..., O_WRONLY|O_CREAT|O_TRUNC, 0666)` calls,
one after the other.

The script that reads the capture was given a control of its own first.
Two planted captures of `platform-tools` were handed to it,
one with the record created before the other two files and one with it created after them,
and it answered `the record is created 10:00:00.100000` against `last other file placed 10:00:02.100000`
for the first,
and the same two the other way round for the second.
So the reading above is one the reader can tell apart from its opposite.

The four records are also the same four files the observer reads:
`<root>/android-sdk/23.0/<package>/package.xml`,
and each is the SDK's own `repository` document,
not a file this tool wrote.

One more reading of the same copy:
the two forced arms ran at 14:11:51 and 14:11:58,
and the four records still carry the change times of 14:10:11.
So the SDK rewrote no record for a package it found already present,
and the copy kept reading as installed for that reason.

## What this shows for the rule merged as `cc957b238e`

- The record the rule reads is written by the SDK itself,
  after the package's own files,
  for every package the lock names.
  A copy whose package step ended therefore reads as present,
  which is what the rule assumes.
- A fresh install converges:
  the copy the route made reads `ok`,
  and the install over it changes nothing.
- A second install over a present copy is a real cost and a bounded one:
  15 per cent of the cold install's bytes,
  which are the command-line tools archive,
  and 14 to 18 per cent of its time.
  It is the price a copy pays only when the tools directory is taken away,
  which the shipped code does only inside an install it has already decided to run.
- The marker is not what makes the copy read as present:
  with the marker removed and every record in place,
  `install` answered `0 installed, 1 unchanged, 0 failed`,
  `list` answered `ok`,
  and no install wrote the marker back.
  That is the open limit the README names,
  read here by a run rather than by reading the code.

## What this does not show

- One machine,
  one size,
  one region,
  one image,
  one version of the lock's Android row.
  A different link,
  or a cache on the provider's side,
  was not measured;
  the two cold installs agree to 0.13 per cent of their bytes and to 4.5 per cent of their time.
- Nothing about a package step that fails part way.
  The rule's other half,
  that a package whose record was written before its files were all in place would read as finished,
  is untouched by this measurement:
  every package here was placed in full.
- Nothing about a copy whose packages the SDK records and whose install was killed before the marker:
  it was not produced here.
  The marker arm shows the reader's side of that state and not how the state arises.
- No Java runtime was installed beside the archive,
  and the machine's own account had none.
  Whether a machine that installs this row alone needs one is not answered:
  the step ran,
  and one line of Java preferences logging says a JVM ran from somewhere the round did not trace.
- `prune --toolchain` was not run:
  this round's subject is the reader and the installer,
  not the pruner.
- The sizes of the four packages were not counted apart from the whole copy of 2,989,344,608 bytes,
  and the SDK's own download figures were not compared with the interface counter's.
- Whether `android sdk install` re-fetches package metadata on every run was not traced;
  the second install's 182,092,963 bytes against the archive's 181,052,239 say it fetched
  about one megabyte besides the archive,
  and what that megabyte holds is not read.

## What the round found beside its task

These are not changes;
no source and no test was changed.

- **`install <id>` declares a tool and installs the whole lock.**
  In `verb_grammar.rs` the `TOOL` argument's help names two kinds of word:
  - a tool id the plan already holds;
  - a request the command adds to the plan first.
  That reads as though the command acts on what is named.
  What it does:
  the named id is added to the plan when it is a request,
  and the sync that follows takes every row of the lock
  (`the_install_entry_points.rs:121`:
  `sync_tools(&context, None)`).
  Measured here:
  the named arm ran every row of the lock,
  took 71,321 ms and 1,299,641,373 bytes,
  and failed on rows beside the Android one;
  the round then trimmed the plan and the lock to measure one route.
  The README's section "Adding a tool with install" says the same as the help,
  and the one sentence there that says what the reach is,
  "An id the plan holds is installed as it is and the plan is not written at all",
  says nothing about the other rows of the lock,
  so a reader can take a named install for a narrow one.
  Whether that is wrong is not this round's to decide:
  a named install that converged only the named rows would leave a machine half built,
  and `pnpm i -g <package>` writes the whole global plan the same way.
  The mend that is only words is to say,
  where the argument is described,
  that the sync then converges every row.
  A change of reach is a design question,
  and it is the owner's.
- **A trimmed lock cannot be given its digest by the tool.**
  Every verb that rewrites the lock reads the digest first,
  so a lock that needs one is refused by the command that would write it.
  This only reaches a hand-edited file,
  which is forbidden,
  so it is a note and not a defect.
- **The SDK's downloads were unreachable over one IPv6 route**
  and answered over IPv4 from the same machine in the same minute.
  It is a property of that provider's route,
  not of this repository,
  and it is written here so that a later round does not read a 404 as a missing archive.

## Where the citations stand after `main` moved

The measurements were taken from the tree of `1e3fed9866`,
and this record was written against it.
Before the branch was handed over,
`main` moved three times and each move was merged into the branch,
239 commits of `main` in all.
The paths this record cites were diffed across all three.
The Rust sources are unchanged,
so every line number here still names the same code:
`install_rust_android.rs:227-233` and `:274`,
`the_install_entry_points.rs:121`,
`verb_grammar.rs` (the `TOOL` argument's help),
`toolchain.lock.json:1605-1650` and `toolchain.plan.jsonc`.
The crate's `README.md` changed once in those three moves,
by 66 lines,
none of them in "Adding a tool with install" or on the Android route;
the sentence this record quotes from it was re-read there afterwards,
and no later move touched it.

## What is open

The measurements,
their readings and every judgement drawn from them are unapproved and non-final.
What the round did and checked is above;
what it left open is:

- the same three readings on another size,
  region or link,
  if anyone wants the ratios tighter than one machine gives them;
- a package step that fails part way,
  which is the other half of what the rule assumes;
- the two findings beside the task,
  `install <id>`'s reach and the words it is described by,
  which wait for a round of their own;
- and the marker's own question,
  which stays where the session left it:
  an unmarked copy stays kept,
  and `prune --toolchain` names it.
