# `prune --toolchain` names each Android copy it keeps for want of a marker

Unapproved and non-final.
The owner declares completion.
This file is the round's record.
The same text is the round's report in its scratch folder's `keep/report.md`,
which expires a day after its last change.
What this round changed,
what it measured,
what it chose,
what it left open and what it did not run are below,
one section per step of the round's task.

The task:
`prune --toolchain` says which Android copy it keeps for want of a completion marker,
the README's words about such a copy are true,
the rule the README and a test header call the owner's answer is named for what it is,
and the second-pass read of `0.2.7-alpha.31` says what merged since its Android findings.

This round is a second pass too:
one agent of the coordinating session's own vendor,
never an independent review.
Its starting point is `M2` of `doc/second-pass-read-of-0.2.7-alpha.32-of-2026-12-01.md`
and items 2 and 3 of the gate read
`/home/user/temp/agent/gate-read-of-the-shadow-tools-design-choices-2026-12-01/keep/review.md`,
which is a second pass by the same vendor and not an independent review.

The work rests on `main` at `6aa71be9f2c239a98dba1bbe02b09d62ffb692d4`.

## 1. The reproduction, before the change

Build and account.
Two builds of `package/mpm-shadow/cli` were made from this worktree:
the one this branch started from
(`mise run //package/mpm-shadow/cli:build`,
binary `0.2.7-alpha.32`,
kept as `mpm-shadow-before-the-line` in the scratch folder),
and the one the branch leaves.
Every probe below ran in a throwaway account of its own under the scratch folder,
with `HOME`,
`XDG_CONFIG_HOME` and `XDG_DATA_HOME` pinned inside that account,
`PATH=/usr/bin:/bin`,
no other variable set,
and its working directory inside the account and inside no Git repository.
The account's machine-wide plan and lock are the fixture's,
and its toolchain root is `<account>/data/monochromatic-dev/toolchain-global`.

The copy.
`android-sdk/23.0` carries what an Android install of an earlier release leaves:
`cmdline-tools/23.0/bin/{android,sdkmanager,avdmanager}`,
`platform-tools/{adb,fastboot}` with the SDK's own `package.xml` beside them,
and one `package.xml` in each of `platforms/android-37.0`,
`build-tools/37.0.0` and `ndk/29.0.13846066`.
It carries no `.mpm-shadow-installed`.
The account's machine-wide lock names no tool at all,
so no known lock names `23.0`.

What the build before this change printed,
from `keep/kept-line-dry-run-before.txt` and `keep/kept-line-real-run-before.txt`:

- the dry run and the real run both ended 0,
- both printed the empty-result line on standard output
  ("nothing to delete under ... this run found no cargo version,
  no tool version and no release archive ..."),
- and neither printed anything on standard error.
  That silence about the copy is the red.
  The copy was still there afterwards,
  whole,
  which the same log's next section shows.

## 2. The line, and the set of deleted paths

### What the line says

`prune --toolchain`,
and its dry run alike,
now print one line on standard error for each copy it keeps because none of them carries the completion marker the
`archive`,
`cargo-git` and `android-sdk` routes write last:

```text
mpm-shadow: kept <the version directory>: it carries no completion marker, so nothing shows an install of it finished,
and no lock this run reads names it at that version; delete the directory by hand if no lock of yours wants it
```

The three things the task asks for are in it:
the copy is kept,
the missing marker is why,
and removing the folder is a person's to do if no lock of theirs wants it.
It is said before the first deletion of the run and in a dry run alike,
and a dry run's own `would delete` lines are what says nothing went.

Where it comes from,
in this crate:

- `the_copies_kept_for_want_of_a_marker`
  (`src/toolchain/prune_cargo/the_version_directories_under_the_toolchain_root.rs`)
  answers the copies the walk judges and keeps:
  no completion marker at the listing,
  not a Go install's `bin` directory alone,
  and no finish showing at a second read either.
- The walk's judgement of a version no known lock names was lifted out of `prune_version_directories` into
  `the_copies_the_walk_judges`,
  and the removal now reads that answer rather than the listing,
  so the line and the deletion cannot come to disagree about which copies they are about.
  Nothing about which copies are deleted changed:
  the loop's tool-level questions and its removal are the same lines,
  moved.
- `the_kept_copy_line` holds the sentence,
  and `the_prune_itself` says it once per copy before the first deletion.

### The two lines, kept apart

`dc1a48106a` added the line about a tool folder no known lock names
(`src/toolchain/prune_cargo/the_tool_folders_no_known_lock_names.rs`),
and this round adds the line about a copy:

- That line is keyed to the folder and says a copy in it can be deleted;
  it is printed for a folder no lock this run reads names at all,
  whether or not any copy in it can be lost.
- This line is keyed to the copy and says nothing can be lost,
  because the copy is kept;
  it is printed for a copy no known lock names at its version,
  including one in a folder a lock names at another version,
  which that line never names.
- A folder can earn both lines,
  and `keep/deleted-set-after.txt` holds a run that prints both:
  the folder line for `<toolchain root>/android-sdk` and the copy line for `<toolchain root>/android-sdk/23.0`.
- Their first words differ,
  `no lock this run reads names the tool folder` against `kept`,
  so neither can be read as the other.

### The set of deleted paths, before and after

Two accounts planted identically (`keep/deleted-set-before.txt` and `keep/deleted-set-after.txt`):
an unmarked Android copy at `23.0`,
a marked one at `24.0`,
and a machine-wide lock naming no tool.

- Before:
  `deleted <toolchain root>/android-sdk/24.0`.
- After:
  `deleted <toolchain root>/android-sdk/24.0`.
  The after run also prints the kept line for `23.0`,
  which is still on disk with all nineteen of its files,
  and names nothing else.

The marked copy still goes and the unmarked one is still kept:
one deletion each,
the same path.

## 3. The README sentence, before and after

Before (`README.md`,
in the Cleanup section's bullet on the version directories the other routes install into):

```text
A copy installed before this marker existed carries none,
so it stays until an install of that version runs again;
that is every Android copy on a machine whose SDK predates the release that writes it.
```

That sentence is false:
no install runs over such a copy unasked.

The source that decides it:

- `observe_android_sdk` (`src/toolchain/observe/what_the_file_system_holds.rs:113-115`)
  answers "not installed" only when `cmdline-tools/<version>` is missing.
  A copy an earlier release installed has that directory,
  every declared program,
  and every package's `package.xml`,
  so it is observed at its locked version.
- `sync/the_sync_itself.rs:405-441`:
  a tool observed at its locked version is `current`,
  and the loop `continue`s
  before `install_tool` runs.
  So `install` leaves such a copy alone.
- `install_android_sdk` (`src/toolchain/install_rust_android.rs`) is the only writer of the marker (`:274`),
  it downloads the archive first (`:190`),
  and it removes `cmdline-tools/<version>` (`:227`) before renaming the fresh one in (`:228`).
  So the way to make such a copy marked is to remove that directory and run `install`,
  at the price of the download.
- Nothing else deletes such a copy:
  `prune --toolchain` keeps it and now says so.

After:

```text
A copy installed before this marker existed carries none,
and every Android copy on a machine whose SDK predates the release that writes it is in that state.
No install runs over it unasked:
`list` reads that copy as installed,
because its `cmdline-tools` directory, its programs and its packages' records are all there,
and an `install` then leaves it alone rather than downloading over it.
A person has two ways to end the state.
Remove that copy's `cmdline-tools/<version>` directory and run `install`,
and the next install unpacks the command-line tools again,
runs the package step and writes the marker last,
at the price of the download.
Or remove the version's directory by hand,
which is what `prune --toolchain` names the copy for in its line about it.
Taking away the marker alone changes nothing:
no command but `prune --toolchain` reads it.
```

Two more README passages were mended in the same commit:
the verb summary at the top of the `prune --toolchain` bullet says the copy line beside the folder line,
and the Cleanup bullet that lists what the walk judges holds the line's words,
what earns it,
and that it changes no decision.

Not run:
the re-install itself,
because it downloads from the network and this round runs no install.

## 4. The attribution's two places

Both said "the owner's answer of 2026-11-30".
That record is `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
and the words live in its section "The shadow tools' later questions:
what the session takes,
with the owner's veto open",
recorded 2026-11-30T20:54:38-05:00,
which says the session takes these and each stays open to the owner's veto.
It is the coordinating session's taking,
not an answer of the owner's.

- `README.md`,
  the `android-sdk` bullet of "What each route installs":
  now says the marker stays `prune --toolchain`'s to read by the decision of 2026-11-30T20:54:38-05:00,
  which the coordinating session took and the owner has not vetoed,
  cites the record and its section,
  and says the entry is the session's taking,
  never an answer of the owner's.
- `src/toolchain/the_packages_a_failed_package_step_left_tests.rs`,
  the module header:
  now names the same decision with its timestamp,
  says it is the coordinating session's taking with the owner's veto open,
  cites the record and its section,
  and says it is never an answer of the owner's.

The phrase's other uses in this crate are about the rustup deadlines and the install record,
which are real owner answers of that day,
and they are left as they are.

## 5. The note on the `0.2.7-alpha.31` read's page

`doc/second-pass-read-of-0.2.7-alpha.31-of-2026-11-30.md`.
Its own rule,
stated where the later section begins,
is that it corrects no sentence of the read,
whose words stay the reader's,
and that what the read says that is no longer true is stated in that later section instead.
So the note is a dated paragraph at the end of "Android copies are judged when they carry the marker",
under "What the read says that is no longer true",
and not an edit in the read's own Trace passage or on its L-2.

What it records:

- `cc957b238e` (2026-12-01T05:36:40-05:00) has `observe_android_sdk` read the SDK's own `package.xml` in every
  package directory the row names,
  and that leaves this finding's copy as it was,
  because the copy an earlier release installed carries every one of those records.
- `dc1a48106a` (2026-12-01T06:30:58-05:00) has `prune --toolchain` name each tool folder no known lock names,
  keyed to the folder.
- The draft of 2026-11-30T21:21:21-05:00 put those words inline in the Trace passage and on L-2;
  this page's rule puts them here instead,
  and this subsection is where the rule itself is stated.
  What the draft said that still holds is kept;
  its line numbers into the files a round has since split do not.
- This round leaves its own record at `doc/prune-names-the-android-copy-it-keeps-for-want-of-a-marker-2026-12-01.md`,
  with the copy line,
  the README's two ways out of the state,
  and the attribution.

## 6. The controls, red first

Red and green are logs in the scratch folder's `keep/`.

Behaviour,
from the built binary,
in a throwaway account each:
`before` is the build this branch started from and `after` the build it leaves.

- A copy with no marker that no lock names is named.
  Green:
  `keep/kept-line-dry-run-after.txt` and `keep/kept-line-real-run-after.txt`.
  Red:
  `keep/kept-line-dry-run-before.txt` and `keep/kept-line-real-run-before.txt` hold no line at all.
- A copy with no marker that a lock names at its version is not named and is not deleted.
  Green before and after:
  `keep/control-a-lock-names-before.txt` and `keep/control-a-lock-names-after.txt`
  each print the empty-result line and nothing on standard error,
  and the copy stayed.
  This arm cannot go red by the missing line,
  because it asserts a silence;
  the plant that makes it red is one that names a copy a lock vouches for,
  and the crate's control for that is `an_unmarked_copy_a_known_lock_names_is_not_named`
  (`src/toolchain/prune_cargo/kept_copies_no_known_lock_names_tests.rs`),
  whose red is the plant where the walk stops skipping the version a lock names.
- A copy with a marker is judged as before.
  Green before and after:
  `keep/control-marked-before.txt` and `keep/control-marked-after.txt` each deleted
  `android-sdk/23.0` and printed no kept line.
  The plant that makes the new control red is one that names a marked copy instead of leaving it to the deletion.

## 7. The tasks run

Package:
`package/mpm-shadow/cli`.
