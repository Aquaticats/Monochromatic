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

The work rests on `main` at `6aa71be9f2c239a98dba1bbe02b09d62ffb692d4`,
and the branch merged `origin/main` seven times as it moved,
the last of them when `origin/main` was `3f004457e8`.
Five of those merges touched no file of this crate:
the third at `972ee2d731c0c67fa5c3e11d8c9476294334ca31`,
the fourth at `a6a8b97f7f`,
the fifth at `118ef396f7`,
the sixth at `c02c86ca6f`,
and the seventh at `3f004457e8`.
`origin/main` moves every few minutes on this machine,
so a merge made after the last one recorded here may touch the crate again;
the branch's own history is the record of which merges there were.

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

Not run by this round:
the re-install itself,
because it downloads from the network and this round runs no install.
Another round measured it while this one worked,
and §8 names where.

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
- The draft of 2026-11-30T21:21:21-05:00 put an amendment note inline in the Trace passage and on L-2;
  this page's rule puts what is no longer true here instead,
  and this subsection is where the rule itself is stated.
  What the draft said that still holds is kept;
  what could not be kept are its line numbers,
  which rounds since have moved.
- This round leaves its own record at `doc/prune-names-the-android-copy-it-keeps-for-want-of-a-marker-2026-12-01.md`,
  with the copy line,
  the README's two ways out of the state,
  and the attribution.

## 6. The controls, red first

Red and green are logs in the scratch folder's `keep/`,
and the two suites are `cargo nextest` runs of the package's own tasks,
with the test names read from their output.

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

The two end-to-end controls are in `tests/toolchain.rs`:
  `the_prune_names_an_unmarked_android_copy_no_known_lock_names_and_deletes_nothing` and
  `the_marked_android_copy_still_goes_while_the_unmarked_one_is_named_and_kept`,
  with the silence of a named copy in `the_prune_says_nothing_about_an_unmarked_android_copy_a_known_lock_names`.

The plants,
each made against the committed tree in
`the_version_directories_under_the_toolchain_root.rs` and restored with `git restore`:

- Plant one,
  the keeper names nothing (`kept.push(copy.path.clone())` taken out),
  which is the state before this round:
  five of the thirteen controls failed
  (`an_unmarked_copy_no_known_lock_names_is_named`,
  `an_unmarked_copy_in_a_folder_a_known_lock_names_at_another_version_is_named`,
  `the_named_copies_are_in_name_order`,
  `the_prune_names_an_unmarked_android_copy_no_known_lock_names_and_deletes_nothing`,
  and `the_marked_android_copy_still_goes_while_the_unmarked_one_is_named_and_kept`),
  and the two that assert a silence stayed green.
  The log is `keep/plant-one-nothing-is-named.log`.
- Plant two,
  the walk stops skipping a version a known lock names
  (its `versions.contains` guard taken out):
  the two controls that a named copy is not named failed,
  `an_unmarked_copy_a_known_lock_names_is_not_named` and
  `the_prune_says_nothing_about_an_unmarked_android_copy_a_known_lock_names`,
  and the other eleven stayed green.
  The log is `keep/plant-two-a-named-version-is-judged.log`.
- Plant three,
  the keeper's marker branch taken out
  (`copy.finish.has_completion_marker`):
  all thirteen stayed green,
  which said the controls that hold that branch proved nothing.
  The reason is that with no known lock naming the folder,
  the walk's second read of a copy's finish reads the marker alone,
  so it caught the marked copies the keeper would otherwise have named.
  `a_marked_copy_missing_a_program_its_lock_declares_is_not_named` was written for the state only that branch guards,
  a marked copy in a folder a lock names at another version,
  that lost the program the lock declares.
  It failed against plant three while the seven beside it stayed green.
  The log is `keep/plant-three-a-marked-copy-is-named.log`.
  That control is its own commit,
  whose message says what the plant showed.

- Plant four,
  the second read of a copy's finish taken out
  (the keeper asks again whether the marker is there now):
  `a_copy_whose_marker_arrived_after_the_listing_is_not_named` failed,
  its message being "the copy carries the marker now,
  so no line may say it carries none",
  and the eight beside it stayed green.
  The log is `keep/plant-four-marker-arrived-after-the-listing.log`.
  The case is a copy the listing found unmarked,
  which another install marked before this run reached its line,
  and which no longer holds the program the known lock declares,
  so the lock's own finish question alone would have let the line through.
- No control exercises a copy whose finish changes between the two reads of the *deletion*,
  which §8 says.

## 7. The tasks run

Package:
`package/mpm-shadow/cli`.
Every task ran through `mise run`,
in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`,
and a `TasksMax` of 1,024 or 2,048 for the tasks that compile.

- `mise run //package/mpm-shadow/cli:build`,
  twice:
  once for the build this branch started from and once for the one it leaves.
  The first answered `Finished \`release\` profile [optimized] target(s) in 1m 33s`,
  and its binary's `--version` is `mpm-shadow 0.2.7-alpha.32`,
  which is the version this round started from:
  it changes no version.
- `mise run //package/mpm-shadow/cli:lint:types`,
  which is `cargo check` then `cargo clippy --release --all-targets -- --deny warnings`,
  after the change and again after the merge.
  No finding either time.
  `keep/clippy.log` and `keep/clippy-after-merge.log`.
- `mise run //package/mpm-shadow/cli:test`,
  the whole suite,
  and again after the merge:
  `Summary [  47.157s] 1366 tests run: 1366 passed, 6 skipped` before it,
  `Summary [  46.944s] 1371 tests run: 1371 passed, 6 skipped` after it,
  then `Summary [  46.934s] 1372 tests run: 1372 passed, 6 skipped`,
  and `Summary [  46.729s] 1381 tests run: 1381 passed, 6 skipped` after the second merge,
  the nine more being the five tests `main` gained first,
  the control the plant below added,
  and the four the crate gained with `main`'s environment work.
  The last four merges touched no file of this crate,
  and the suite and clippy ran once more after the fourth:
  `Summary [  47.030s] 1381 tests run: 1381 passed, 6 skipped`,
  with clippy finding nothing.
  `keep/tests-full-suite-after-fourth-merge.log` and `keep/clippy-after-fourth-merge.log`.
  The fifth merge added one document to this crate and no code,
  and the sixth and seventh added none of it at all,
  so those runs stand for all three;
  the suite was run once more over the tree the sixth merge left,
  and answered `Summary [  56.339s] 1381 tests run: 1381 passed, 6 skipped`
  (`keep/tests-full-suite-final-run.log`).
  `keep/tests-full-suite.log`,
  `keep/tests-full-suite-after-merge.log`,
  `keep/tests-full-suite-final.log`,
  `keep/tests-full-suite-after-second-merge.log` and `keep/tests-full-suite-after-third-merge.log` hold each run.
  The suite and test names below are read from that output,
  and `keep/tests-full-suite.log` and `keep/tests-full-suite-after-merge.log` hold it whole.
  The tests this round adds are in two places:
  - `monochromatic-mpm-shadow::toolchain`,
    with `the_marked_android_copy_still_goes_while_the_unmarked_one_is_named_and_kept`,
    `the_prune_names_an_unmarked_android_copy_no_known_lock_names_and_deletes_nothing` and
    `the_prune_says_nothing_about_an_unmarked_android_copy_a_known_lock_names`;
  - `toolchain::prune_cargo::kept_copies_no_known_lock_names_tests`,
    as a module of nine:
    `a_copy_that_carries_the_completion_marker_is_not_named`,
    `a_go_shaped_copy_is_not_named_because_its_route_writes_no_marker`,
    `a_marked_copy_missing_a_program_its_lock_declares_is_not_named`,
    `a_copy_whose_marker_arrived_after_the_listing_is_not_named`,
    `an_unmarked_copy_a_known_lock_names_is_not_named`,
    `an_unmarked_copy_in_a_folder_a_known_lock_names_at_another_version_is_named`,
    `an_unmarked_copy_no_known_lock_names_is_named`,
    `the_line_says_the_copy_is_kept_carries_no_completion_marker_and_is_removed_by_hand` and
    `the_named_copies_are_in_name_order`.
  The deletion side of the same rule is held where it was,
  in `toolchain::the_version_directories_under_the_toolchain_root_tests`,
  whose `an_unmarked_android_copy_no_known_lock_names_is_left_alone`,
  `an_unmarked_android_copy_is_left_alone_whatever_its_packages_hold` and
  `an_android_copy_with_every_declared_program_and_no_marker_is_still_left_alone` pass unchanged.
- `mise exec -- monochromatic-lint` and the repository's own linter,
  run from the worktree's root,
  on each of the three Markdown files this round touched:
  no finding in the new record and none in the read's page.
  `README.md` carries the 54 findings it carried before this round and not one more,
  which a lint of that file at `origin/main` measured the same way answers with the same 54 by message:
  53 warnings of `markdown/semantic-line-breaks-at-no-boundary` and one error of `markdown/semantic-line-breaks`,
  the error on a line this round did not write.
  The lines this round wrote carried none after the mend:
  the first pass found 40 errors in the new record and five findings in the README passages,
  every one of them a break at a place this repository's rule about line breaks does not accept,
  and each was mended by moving the break or by making the quoted line a fenced `text` block.
  `keep/markdown-lint-readme.log` and `keep/markdown-lint-readme-on-main.log`.
- `pandoc --from=gfm --to=html5` on each of the three,
  then read:
  the new record's headings,
  lists and its one fenced block render as such,
  the README's new fenced block renders as a `pre` element and each bullet as one paragraph,
  and the note on the read's page renders between the sentence that ends the Android subsection and the heading
  that follows it.

## 8. What was not verified, and why

- The re-install that would mark such a copy was not run.
  It downloads the command-line tools archive and whatever packages the plan names,
  so it is a network run this round did not make,
  and the two ways out the README now names rest on `install_android_sdk`'s own steps,
  read at `src/toolchain/install_rust_android.rs:190` for the download,
  `:227` for the removal of `cmdline-tools/<version>` and `:274` for the marker,
  and on `observe_android_sdk` at `src/toolchain/observe/what_the_file_system_holds.rs:113-115`.
  Another round measured that re-install while this one worked,
  so the passage is no longer reasoned alone:
  `doc/an-android-install-measured-for-convergence-a-second-installs-price-and-the-package-records-order-2026-12-01.md`
  forced the re-run exactly that way,
  by removing the copy's `cmdline-tools/<version>` directory and running the install,
  on a rented machine,
  and measured it at 0.1425 to 0.1767 of a cold install's time and 0.1526 to 0.1532 of its bytes.
  That record is another round's and unapproved too,
  and this round did not repeat it.
- That no install runs over an unmarked copy unasked rests on the same two reads and on the `continue` in
  `sync/the_sync_itself.rs`,
  not on a run of `install` over the fixture:
  an install of that plan would reach for the network for its other steps.
  The gate read that found the sentence false reasoned it the same way and said so.
- The marker a concurrent install writes between the listing and the line is exercised by a control,
  `a_copy_whose_marker_arrived_after_the_listing_is_not_named`,
  which states the two snapshots itself rather than racing a real install.
  A copy whose finish changes between the deletion's own two reads is exercised by no control,
  because nothing here can hold a copy still between two reads;
  that branch is read and not run,
  and §6 says so.
- The order in which `android sdk` writes `package.xml` was not measured by this round.
  The copy the line names is the one that holds every one of those records,
  which is what `cc957b238e`'s observer asks before it reads a copy as installed.

## 9. What this round chose that the task did not decide

- The line is keyed to the copy,
  and it names every copy this walk keeps for want of a marker,
  not only those under `android-sdk`.
  The way not taken is to gate it on the folder's name,
  which costs a second list of the routes that write a marker and reads as though an `archive` copy an earlier
  release unpacked in place were someone else's silence.
  What this way costs is a line about a copy of another route,
  which is in the same state and is equally the person's to remove.
- The three things the task asks the line to say are one sentence with three clauses,
  so standard error stays one line per copy,
  as the folder line is.
- Its second clause says the copy's own finish does not show,
  rather than repeating the folder line's `--lock` remedy,
  because no lock's being read can make an unmarked copy dwindle:
  what ends it is a person's deletion.
- The walk's version loop became `the_copies_the_walk_judges`,
  and the deletion now reads that answer rather than the listing.
  The way not taken is a second function that repeats the walk's five reasons for skipping a folder,
  which is what the folder line's file does,
  and which costs two places that can drift apart about which copies exist.
  This way costs a change to the deletion's own shape in a round that deletes nothing new,
  paid for by leaving the two-read finish check and the removal word for word where they were.
- The keeper asks again whether the marker is there now,
  before it asks whether the copy's finish shows.
  A second-pass review of this change,
  run through the advisor tool with three questions about the moved loop,
  the keeper's guards and the line's place before the first deletion,
  showed that the one finish question alone let the line through for a copy another install had marked after the
  listing and could still keep,
  because that question reads the marker through the program this run's lock declares.
  That review is labelled a second pass and never an independent one:
  this round did not establish the vendor of the model that answered.
  The way not taken is the one finish question alone,
  which costs a line that says a marked copy carries no marker.
  What this costs is a second read of the directory per kept copy,
  and no deletion changes for it:
  the copy is kept either way.
- The keeper asks `holds_only_the_go_bin`,
  the walk's own question,
  rather than comparing a copy's folder name against the routes that write a marker:
  a copy whose whole content is a `bin` directory is the shape that question answers,
  and a missing marker says nothing about it.

## 10. What was not run, and why

- No release,
  no publish and no workflow dispatch:
  they are not this round's to run.
- No `mise run toolchain:install` and no `pnpm install` in the worktree.
- No container and no rented machine.
  This crate's own check,
  clippy and tests ran on the workstation,
  as the project's decision allows for it,
  and no scan of a rented machine was needed because this round rented none.
- No `mpm`,
  `mpm-shadow` or `mise` verb that installs,
  upgrades,
  prunes or removes anything on this workstation.
  Every `mpm-shadow` this round ran was the worktree's own build,
  in a throwaway account of the round's scratch folder.
- No `sudo`,
  no `systemctl`,
  no system bus,
  no guest and no `virsh`.
  No command of this round started,
  stopped or changed a service,
  a mount or a ZFS pool.

## 11. Processes, units, containers and guests left

None.
Every scope this round started answered `systemctl --user list-units` with nothing left:
the names of the fourteen scopes this round started are not in that list,
read from the `Running as unit` line of each:
`run-p4151034`,
`run-p143012`,
`run-p185709`,
`run-p219355`,
`run-p290273`,
`run-p334176`,
`run-p352489`,
`run-p353736`,
`run-p356439`,
`run-p706835`,
`run-p816222`,
`run-p1084685`,
`run-p1172749` and `run-p1249831`.
`ps` shows no process of this round:
the only processes whose working directory is this worktree are this run's own `pi`
and the driver that started it,
which are the run itself and not work it left.
No container and no guest was started.
The scratch folder holds the throwaway accounts,
the fixture programs and the logs,
and expires a day after its last change;
its `keep/` holds the report's copy,
the logs of every run,
and the plants' red output.
