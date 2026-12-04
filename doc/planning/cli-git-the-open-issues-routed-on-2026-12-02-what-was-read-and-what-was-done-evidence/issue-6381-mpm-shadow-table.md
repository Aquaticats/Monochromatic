# Which of the decided removal rules `main` applies, rule by rule (issue 6381)

Unapproved and non-final:
the owner declares completion.

Read on 2026-12-02 in the worktree made from `main` at `ec77d5ed490c40fa8a16b810913fef95e55d3f73`,
which `origin/main` was merged into again at `20ae6b88a15293c41a13909f2d766ff9b205ab53` (2026-12-02T10:06:55-05:00);
`git diff --name-only ec77d5ed49 20ae6b88a1 -- package/mpm-shadow` answers nothing,
so each line cited here stands on `main` at that tip too.
Nothing was built,
run or changed:
each verdict rests on a read of the code,
the README and the branch.

Line numbers are the file's own on `main` unless a citation says a commit or the branch.
A quotation is a fenced `text` block whose first line is its citation,
and the lines after that are the cited line's whole text,
compared with the file by a script,
so a quoted line keeps its source's length and the prose wrap never touches it.

## The count

- `APPLIED`:
  2 rules.
- `DIFFERS`:
  2 rules.
- `ABSENT`:
  6 rules.
- Total judged:
  10 rules.

The ten are the entries from "Rule 1" to "Rule 10" below
(`rg -c '^## Rule '` on this file gives 10),
and each one's state is its `**State:**` line.

The list judged is the one under "mpm-shadow and cargo-shadow:"
in `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
lines 18 to 52.
Two bullets of it name `cargo-shadow` (lines 53 to 59) and are left out,
as the task says.
The other ten all concern `mpm-shadow`.

One more decided bullet of the same record,
under "Rounds fifteen to seventeen" (lines 70 to 77),
also names `mpm-shadow` and touches the removal:
an install that finds another command holding the lock of the launchers and links it is about to change
waits ten seconds and then refuses.
It is outside the named list,
so it is noted after the ten and not counted.

## How each state was read

- `APPLIED`:
  the code on `main` does what the record decided,
  and a control on `main` asserts it.
- `DIFFERS`:
  `main` has code about the same subject that does something else,
  and the rule states what.
- `ABSENT`:
  no code on `main` does anything about the subject,
  and what happens instead is said.

Where the record's bullet is too short to say what was decided,
the question it answers is given,
with the old handover's line where the question survives:
`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`,
read with `git show c84e2f1dbf:doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md`.

## Rule 1: a process that hides what it runs keeps the version it may hold

- Record,
  `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:18` and `:19`:
  ```text
  # doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:18
  - Processes that hide what they run:
    **"Age rule,
    gap accepted (Recommended)"**.
  ```
- The question it answers,
  `doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md:5778` at `c84e2f1dbf`:
  ```text
  # doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md:5778 at c84e2f1dbf
    every version kept for the hidden processes or something narrower;
  ```
  So the answer chosen is an age rule:
  a hidden process keeps a tree unless its start is shown to be strictly before the tree's birth,
  and the project accepts the gap that such a process may open a newer tree later.
- What `main` does:
  nothing asks the process table about a version.
  `prune --toolchain` deletes with `fs::remove_dir_all(path)` and no check before it,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo/what_a_failed_run_says_it_removed.rs:124`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo/what_a_failed_run_says_it_removed.rs:124
      return match fs::remove_dir_all(path) {
  ```
  The only readers of `/proc` in the crate are the shadow's own start-naming code,
  `package/mpm-shadow/cli/src/shadow_identity/start_name_directory.rs:416` and
  `package/mpm-shadow/cli/src/shadow_identity/arrival_marker.rs:247`,
  and neither looks at a toolchain version.
  The doc sentence that states this state,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo.rs:13`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo.rs:13
  //! so nothing removes a version when the last lock naming it moves on.
  ```
- Control on `main`:
  none.
  `rg -n 'holder' package/mpm-shadow/cli/src` finds the hidden-installer names and the refused-start retry,
  and no test of the crate drives a process holding a version.
  The issue records the effect on `main`:
  `a version a process works inside is deleted`.
- **State:**
  `ABSENT`.

## Rule 2: the removal's three limits

- Record,
  `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:21` to `:24`:
  ```text
  # doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:21
  - The removal's three limits (24 GiB,
    one hour,
    two seconds):
    **"Approve as proposed (Recommended)"**.
  ```
- The question it answers:
  whether the removal ships a size bound of 24 GiB,
  an age floor of one hour and a work limit of two seconds as the branch proposed them.
  What each bounds is not in the record;
  the branch's doc supplies the reading,
  and it names the age floor as a proposal,
  `package/mpm-shadow/cli/doc/toolchain-version-cleanup.md:339` at `23047b7e4016058af9b557809bbc379a60c44789`:
  ```text
  # package/mpm-shadow/cli/doc/toolchain-version-cleanup.md:339 at 23047b7e4016058af9b557809bbc379a60c44789
    **A proposal**,
    because no measurement settles it:
  ```
- What `main` does:
  the removal has no size,
  age or time limit.
  `rg -n 'SIZE_BOUND|AGE_FLOOR|WORK_LIMIT' package/mpm-shadow/cli/src` answers nothing,
  and `prune --toolchain` deletes every version its locks do not name in one loop with no bound,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo/the_prune_itself.rs:444`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo/the_prune_itself.rs:444
      for (_crate_name, _version, directory) in planned {
  ```
  The doc sentence that states this state,
  `package/mpm-shadow/cli/README.md:2872`:
  ```text
  # package/mpm-shadow/cli/README.md:2872
  It runs only when asked;
  ```
- Control on `main`:
  none,
  because there is no bound to assert.
- **State:**
  `ABSENT`.

## Rule 3: the newest two version names plus every pin

- Record,
  `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:25` to `:29`:
  ```text
  # doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:25
  - llama.cpp builds:
    **"Limits:
    Only keep the newest 2 of any tool."**,
    and asked whether a pinned version goes too:
    **"Newest two plus pinned (Recommended)"**.
  ```
- For a crate this repository publishes,
  `main` keeps exactly one version and deletes every older one:
  `package/mpm-shadow/cli/src/toolchain/prune_cargo/the_rule_that_decides_what_goes.rs:46`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo/the_rule_that_decides_what_goes.rs:46
  /// A crate this repository publishes keeps its newest finished version when any lock names the crate,
  ```
  `package/mpm-shadow/cli/src/toolchain/prune_cargo.rs:5`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo.rs:5
  //! and for a crate this repository publishes keeps only the newest installed version;
  ```
  The same holds for an own release archive,
  `package/mpm-shadow/cli/src/toolchain/published_archive.rs:338` (`remove_older_archives`),
  and `install` itself deletes every older one without reading a lock,
  `package/mpm-shadow/cli/src/toolchain/cargo_installs.rs:301` (`remove_older_than_newest`),
  called from `package/mpm-shadow/cli/src/toolchain/install_cargo.rs:178`.
  The two README sentences that state it,
  `package/mpm-shadow/cli/README.md:1915`:
  ```text
  # package/mpm-shadow/cli/README.md:1915
  Older repository-published tools are never kept once a newer one is installed,
  ```
  `package/mpm-shadow/cli/README.md:1920`:
  ```text
  # package/mpm-shadow/cli/README.md:1920
    and after installing a version it deletes every older one
  ```
- For any other tool,
  `main` has no retention by recency:
  `prune --toolchain` keeps exactly the versions some lock names,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo/the_rule_that_decides_what_goes.rs:90`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo/the_rule_that_decides_what_goes.rs:90
          for candidate in versions {
  ```
  and deletes the rest (`:95` to `:97`),
  so an unpinned older version goes as soon as the last lock stops naming it,
  and a pinned one stays however many newer ones stand beside it.
  Nothing else removes a version of another tool.
- Control on `main`,
  and it asserts the opposite of a pin:
  `a_repository_published_crate_keeps_only_its_newest_finished_version_even_when_locks_name_older_ones`,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo_tests.rs:76`.
  Its locks name `0.4.0` and `0.3.0`,
  and the assertion is `package/mpm-shadow/cli/src/toolchain/prune_cargo_tests.rs:86`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo_tests.rs:86
              ("monochromatic-lint".to_string(), "0.3.0".to_string()),
              ("monochromatic-lint".to_string(), "0.4.0".to_string())
  ```
- Control for the other tools:
  none,
  because there is no retention to assert;
  the nearest is `a_third_party_version_survives_only_when_some_lock_names_it`,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo_tests.rs:66`.
- **State:**
  `DIFFERS`.
- What differs,
  in one sentence:
  `main` keeps one version of its own tools and drops a pinned older one of them,
  and it keeps no recent version of any other tool that a lock does not name.

## Rule 4: a damaged row in a lock file

- Record,
  `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:30` to `:32`:
  ```text
  # doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:30
  - A damaged row in a lock file:
    **"Whole file,
    and name it (Recommended)"**.
  ```
- The question it answers,
  `doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md:5779` at `c84e2f1dbf`:
  ```text
  # doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md:5779 at c84e2f1dbf
    whether one bad row makes a whole lock unreadable;
  ```
  So one bad row makes the whole file unreadable,
  and the file is named.
- What `main` does:
  `prune --toolchain` refuses the whole command and names the file and the row,
  for a `cargo-binstall` row with no version,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo/what_the_known_locks_name.rs:142`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo/what_the_known_locks_name.rs:142
                  "{origin} names a cargo-binstall tool without a version, so nothing was deleted; tools.{id} has no `version` text"
  ```
  and for such a row of any route that makes a version directory,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo/what_the_known_locks_name.rs:394`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo/what_the_known_locks_name.rs:394
                  "{origin} names a {} tool without a version, so nothing was deleted; tools.{id} has no `version` text",
  ```
  Both are reached from one read of every known lock,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo/what_the_known_locks_name.rs:428`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo/what_the_known_locks_name.rs:428
  pub(crate) fn named_by_all(
  ```
  and a strike stops the command before any deletion.
  The doc sentence that states this state,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo.rs:17`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo.rs:17
  //! the command refuses to delete anything when a listed worktree's lock cannot be read,
  ```
- Control on `main`:
  the unreadable-path state has one,
  `a_lock_that_is_a_link_whose_target_is_missing_refuses_the_prune_and_deletes_nothing`,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo_tests.rs:321`,
  asserting `package/mpm-shadow/cli/src/toolchain/prune_cargo_tests.rs:358`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo_tests.rs:358
          error.message.contains("so nothing was deleted;"),
  ```
  and the not-JSON state has one,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo_tests.rs:558`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo_tests.rs:558
      assert!(error.message.contains("not JSON"), "{error}");
  ```
  No control on `main` drives a bad row:
  the two above are about a lock that cannot be read through and a file that is not JSON.
- **State:**
  `APPLIED` for a bad row (the code refuses and names the file and the row),
  with the gap that the rule's own case has no control.
  One shape is not read as damage:
  a `route` that is present and not text is read as a route this build does not know,
  and its directory is kept (`.../what_the_known_locks_name.rs:378` to `:386`).
  Keeping the install rather than deleting it does not break the decision.

## Rule 5: a control group around a launched program

- Record,
  `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:33` to `:39`:
  ```text
  # doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:33
  - A control group around a launched program:
    first **"I said to not hard depend on systemd,
    and graceful enhancement and graceful degration."**,
    then,
    asked for the reading:
    **"Where available,
    with a named exception list"**.
  ```
- The question it answers,
  `doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md:5780` at `c84e2f1dbf`:
  ```text
  # doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md:5780 at c84e2f1dbf
    whether a control group around each program is worth the helpers it would end.
  ```
  So:
  a group where a service manager is there,
  with a named list of the cases that have none.
- What `main` does:
  no control group and no exception list.
  `rg -n -i 'systemd-run|cgroup|systemctl' package/mpm-shadow/cli/src` finds no call,
  and the runner ends only the program it started,
  `package/mpm-shadow/cli/src/toolchain/runner/ending_a_program_at_its_deadline.rs:103`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/runner/ending_a_program_at_its_deadline.rs:103
  /// and the deadline ends the one program this command started and nothing else.
  ```
- Control on `main`:
  none.
- **State:**
  `ABSENT`.
- Note:
  this rule has no consumer on `main` yet,
  because rule 1's process check is absent too.
  The branch does not build it either (step 3).

## Rule 6: a `current` link that names an unfinished version

- Record,
  `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:42` to `:43`:
  ```text
  # doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:42
  - A `current` link that names an unfinished version:
    **"Launcher refuses with words (Recommended)"**.
  ```
- What `main` does:
  the launcher never asks whether the version `current` names is finished.
  It starts the recorded program when that file exists,
  otherwise the program of the same name under `current`,
  `package/mpm-shadow/cli/src/toolchain/launcher_current_link.rs:156`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/launcher_current_link.rs:156
  pub fn program_to_run(real: &Path) -> PathBuf {
      if real.exists() {
  ```
  No launcher file mentions an unfinished version:
  `rg -n -i 'unfinished' package/mpm-shadow/cli/src/toolchain/launcher*.rs` answers nothing.
  The doc sentence that states this state,
  `package/mpm-shadow/cli/README.md:2748`:
  ```text
  # package/mpm-shadow/cli/README.md:2748
    An unreadable lock or record never blocks a run.
  ```
  `main`'s own installs never point `current` at an unfinished version
  (`package/mpm-shadow/cli/src/toolchain/published_archive.rs:275`,
  `point_current_at_newest_archive`,
  and `.../prune_cargo/the_prune_itself.rs:435`),
  so no write of `main` produces the state;
  it would come from a person's edit,
  or from a release older than that rule that pointed `current` at a copy carrying no completion marker.
  Whether such a state stands on this machine is not settled by reading.
- Control on `main`:
  none.
  The nearest is `an_unfinished_managed_install_behind_current_is_not_a_managed_copy`,
  `package/mpm-shadow/cli/src/toolchain/old_copies_tests.rs:404`,
  which asks a different question.
- **State:**
  `ABSENT`.
- What happens instead:
  a start runs whatever file stands under `current`,
  finished or not.

## Rule 7: lock files read again before each deletion

- Record,
  `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:44` to `:45`:
  ```text
  # doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:44
  - Lock files read again before each deletion:
    **"Read again before each deletion (Recommended)"**.
  ```
- What `main` does:
  `prune --toolchain` reads every lock once,
  before it plans,
  and never again.
  The read is at `package/mpm-shadow/cli/src/toolchain/prune_cargo/the_prune_itself.rs:270`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo/the_prune_itself.rs:270
      let locks: KnownLocks = known_locks(
  ```
  and the deletions run far below it,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo/the_prune_itself.rs:453`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/prune_cargo/the_prune_itself.rs:453
          if !dry_run && !remove_a_version_directory(&directory, &removed)? {
  ```
  `install`'s own removal of older own-tool versions reads no lock at all;
  it takes a root and a crate name,
  `package/mpm-shadow/cli/src/toolchain/install_cargo.rs:178`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/install_cargo.rs:178
          remove_older_than_newest(&ctx.scope.toolchain_root, &crate_name)?;
  ```
  The doc sentence that states this state,
  `package/mpm-shadow/cli/README.md:924`:
  ```text
  # package/mpm-shadow/cli/README.md:924
    deletes the cargo tool versions no known lock names,
  ```
- Control on `main`:
  none for a lock written after the read.
  The controls hold the other order,
  that the versions are listed before any lock is read:
  `an_installation_that_lands_while_the_prune_runs_is_never_deleted`,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo_tests.rs:811`,
  and `a_copy_that_finishes_while_the_locks_are_read_is_not_in_the_plan`,
  `package/mpm-shadow/cli/src/toolchain/the_version_directories_under_the_toolchain_root_tests.rs:909`.
  A comment at `.../the_prune_itself.rs:244` to `:249` states the order they hold.
- **State:**
  `ABSENT`.
- What happens instead:
  a lock written after the read,
  or one that comes to name a version,
  is not seen,
  and the version it names is deleted.

## Rule 8: an install that meets a removal of its archives

- Record,
  `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:46` to `:48`:
  ```text
  # doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:46
  - An install that meets a removal of its archives:
    **"Wait up to ten seconds,
    then refuse (Recommended)"**.
  ```
- What `main` does:
  nothing waits and nothing refuses,
  because no lock or claim covers the archives.
  The download writes its bytes beside the target and renames them into place,
  `package/mpm-shadow/cli/src/toolchain/install_support/the_download_a_lock_checks.rs:74`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/install_support/the_download_a_lock_checks.rs:74
          Err(error) => {
  ```
  and the rename is at `:86` to `:91`.
  `rg -n 'claim|try_lock|flock' package/mpm-shadow/cli/src/toolchain/install_support` answers nothing.
  The only remover of those archives is the deletion of their version,
  `package/mpm-shadow/cli/README.md:2498`:
  ```text
  # package/mpm-shadow/cli/README.md:2498
    is removed (a release archive's downloads with it).
  ```
- Control on `main`:
  none.
- **State:**
  `ABSENT`.
- What happens instead,
  as the source reads (`.../the_download_a_lock_checks.rs:66` to `:68` builds the temporary
  name as the target's own name plus `.download`):
  two installs of one version share that one temporary name,
  so the second rename replaces the first's bytes,
  and a reader may hash a file the other is still writing.
  That is an inference from the code;
  no probe was run,
  and whether the state has been met is not settled.

## Rule 9: flat downloads

- Record,
  `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:49` to `:50`:
  ```text
  # doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:49
  - Flat downloads:
    **"Delete flat downloads (Recommended)"**.
  ```
- What `main` does:
  it deletes the downloads kept per version and keeps the older flat-named ones for a person,
  `package/mpm-shadow/cli/src/toolchain/published_archive.rs:296`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/published_archive.rs:296
  /// Archives an earlier release downloaded under the flat names stay where they are;
  /// nothing reads them and they can be deleted by hand.
  ```
  `package/mpm-shadow/cli/README.md:1981`:
  ```text
  # package/mpm-shadow/cli/README.md:1981
  - Downloaded archives are kept in `<toolchain root>/downloads/<tool>/<version>/`
  ```
- Control on `main`:
  none.
  `rg -n 'flat' package/mpm-shadow/cli/src package/mpm-shadow/cli/tests` finds no download.
- **State:**
  `DIFFERS`.
- What differs,
  in one sentence:
  `main` deletes a version's downloads with the version and leaves every flat one
  where it is,
  where the decision deletes the flat ones.

## Rule 10: a good copy held aside while an install never finishes

- Record,
  `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:51` to `:52`:
  ```text
  # doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:51
  - A good copy held aside while an install never finishes:
    **"Put it back when the install is proven dead (Recommended)"**.
  ```
- What `main` does:
  the copy a killed install moved to a `.replaced` sibling goes back at the version's name once no
  installer that may still run holds a claim or a staging name for that version,
  `package/mpm-shadow/cli/README.md:2218`:
  ```text
  # package/mpm-shadow/cli/README.md:2218
  The copy a killed install moved aside is put back only when no installer that may still run holds a claim or
  ```
  The code is `package/mpm-shadow/cli/src/toolchain/archive_staging/leftovers_of_a_killed_install.rs:1` to `:80`,
  and the put-back is one of its two answers for a `.replaced` sibling.
- Control on `main`:
  `the_copy_a_kill_moved_aside_comes_back_when_the_finished_one_is_gone`,
  `package/mpm-shadow/cli/src/toolchain/archive_staging_tests.rs:666`,
  asserting at `package/mpm-shadow/cli/src/toolchain/archive_staging_tests.rs:685`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/archive_staging_tests.rs:685
          "the copy that was there is back at the version's name: {report:?}"
  ```
  with its two negative controls,
  `the_copy_a_kill_moved_aside_is_not_put_back_while_a_live_installer_holds_a_claim`
  (`:1406`) and `..._holds_a_staging_name` (`:1438`).
- **State:**
  `APPLIED`.
- The rule's own edge is stated rather than closed:
  an installer in another process namespace cannot be judged,
  so the copy waits until a person ends it (`package/mpm-shadow/cli/README.md:2220` to `:2246`).

## The eleventh decided bullet, noted apart: ten seconds on the launcher lock

- Record,
  `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:70` to `:73`:
  ```text
  # doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:70
  - mpm-shadow,
    an install that finds another command holding the lock of the launchers and links it is about to change:
    **"Ten seconds,
    then refuse (Recommended)"**.
  ```
- What `main` does:
  each scope has one guard file,
  and the command that publishes a plan or a lock waits for it with no bound,
  `package/mpm-shadow/cli/src/toolchain/publish.rs:160`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/publish.rs:160
  pub fn acquire_guard(scope: &Scope) -> Result<Guard, ToolchainError> {
  ```
  with the wait two lines below,
  `package/mpm-shadow/cli/src/toolchain/publish.rs:162`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/publish.rs:162
      if let Err(error) = file.lock() {
  ```
  and its own doc,
  `package/mpm-shadow/cli/src/toolchain/publish.rs:158`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/publish.rs:158
  /// Takes the scope's exclusive lock,
  ```
  `package/mpm-shadow/cli/src/toolchain/publish.rs:159`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/publish.rs:159
  /// waiting until another mpm-shadow run releases it.
  ```
  The guard covers the plan and the lock files,
  not the launcher links the bullet names,
  and no bound or refusal stands anywhere on it.
- Control on `main`:
  none.
- **State:**
  `ABSENT` for the ten seconds and the refusal.
- Why it is noted rather than counted:
  it sits outside the list the task named,
  so counting it would move the count.

## Step 2: where a removal runs on `main`, who calls it, and what waits

Every command below was typed by a person,
and each waits for its own removals:
`install` and `prune` print their report after the deletions,
and the shim returns the child's status after its prune.
Nothing here runs on a timer.

- `prune --toolchain` (person-typed),
  `prune_toolchain`,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo/the_prune_itself.rs:241`,
  deletes after one read of every lock:
  the own release-archive versions older than the newest finished one,
  with their downloads (`prune_archives`,
  `:194`);
  the crate versions no known lock names,
  and the own-crate versions older than the newest finished one
  (`plan_prune` at `the_rule_that_decides_what_goes.rs:57`,
  deletions at `the_prune_itself.rs:444`);
  the version directories of the `archive`,
  `cargo-git`,
  `go-install` and `android-sdk` routes that no known lock names (`prune_version_directories`,
  `.../the_version_directories_under_the_toolchain_root.rs:619`);
  the `.staging`,
  `.replaced` and `.recovered` siblings whose installer is provably ended
  (`prune_hidden_siblings`,
  `.../prune_cargo/the_prune_itself/the_hidden_installs_it_names.rs:289`);
  an empty crate directory and a `current` link that would name a deleted version
  (`the_prune_itself.rs:506`,
  `:550`).
- `prune --managers` (person-typed):
  removes what `pnpm`,
  `uv`,
  `rustup` or the `bin` downloader installed for a row
  no known lock names (`package/mpm-shadow/cli/src/toolchain/manager_installs/the_removal.rs:1` to `:22`).
- `prune` with no flag (person-typed):
  deletes the superseded cached copies of this repository's own crates from
  cargo's registry (`package/mpm-shadow/cli/src/prune.rs:1`,
  deletion at `:293`).
- `install` and `install --global` (person-typed),
  all inside the command before its report:
  after installing an own cargo tool,
  every older version of it
  (`package/mpm-shadow/cli/src/toolchain/install_cargo.rs:178`);
  after installing an own release archive,
  every older version and its downloads
  (`.../toolchain/install_archive.rs:283`),
  and the same through a recovery
  (`.../toolchain/sync/the_sync_itself.rs:275`);
  then `retire_after_install` (`.../toolchain/sync/the_install_entry_points.rs:131`),
  which removes old copies of this repository's own tools in `$CARGO_HOME/bin`,
  with `cargo uninstall` or as a file
  (`.../toolchain/old_copy_remove.rs:135`),
  after their links moved (`.../toolchain/old_copy_apply.rs:300`),
  and older managed copies of them in the other toolchain root
  (`plan_losers`,
  `.../toolchain/managed_losers.rs:99`;
  `remove_version`,
  `.../toolchain/old_copy_remove.rs:178`);
  the manager installs the lock no longer asks for,
  on a full sync only
  (`.../toolchain/sync/the_manager_installs_it_retires.rs:45`,
  called at `.../sync/the_sync_itself.rs:512`);
  the exposure links no row of the lock declares (`.../toolchain/exposure/the_links_no_row_declares.rs:379`)
  and the postinstall links it owns (`.../toolchain/postinstall_links.rs:291`);
  its own staging directory when an unpack or build fails
  (`.../toolchain/install_support/the_archive_an_installer_unpacks.rs:129`),
  and a second finished copy or a dead `.replaced` sibling it finds (`.../toolchain/archive_staging.rs:326`).
- `update`:
  installs its lookups' prerequisites through the same `install_tool`
  (`.../toolchain/update/the_update_itself.rs:295`,
  and `install_tool` is called at `.../toolchain/sync/the_sync_itself.rs:441`),
  so an update that installs an own tool deletes that tool's older versions.
  It never runs the old-copy step or the manager retirement:
  the first belongs to the install entry point,
  and the second is inside `if only.is_none()` (`.../sync/the_sync_itself.rs:512`),
  which is what `package/mpm-shadow/cli/README.md:4000` says:
  ```text
  # package/mpm-shadow/cli/README.md:4000
  - `update` and `outdated` never do it,
  ```
- A run through the shim,
  `mpm <anything>` (person-typed,
  and the command waits):
  after the real `mpm` ends,
  the shim deletes the superseded cached copies of this repository's own crates from cargo's registry,
  `package/mpm-shadow/cli/src/shim.rs:167` (`prune_after_run`),
  called at `:327`.
  A start through the shim also removes its own start-name folder
  (`.../shadow_identity/start_name_directory.rs:244`) and sweeps up to four abandoned ones older than sixty seconds
  (`:579`,
  with `ABANDONED_AFTER` 60 s at `:100` and the limit 4 at `:107`);
  that removes folders a start made,
  never an installed version.
- No task and no timer runs `prune`,
  `package/mpm-shadow/cli/README.md:1874`:
  ```text
  # package/mpm-shadow/cli/README.md:1874
    No task or timer runs `prune`,
  ```

Does anything remove what a person did not ask for?
- Nothing runs on a timer or a task,
  as the sentence above says.
- The removals that run by themselves on `main` run inside a command the person did ask for:
  the shim's registry prune after any `mpm` run,
  and `install`'s own-tool removals,
  link retirement and exposure rebuild.
  So a person who asked for `install` waits on removals they did not ask for,
  which is the waiting path issue 6381 is about.

## Step 3: what the branch did for each `DIFFERS` and `ABSENT` rule

The branch is `origin/feat/mpm-shadow-cli-removal-of-old-versions-with-a-control-for-each-state-and-main-merged`,
tip `23047b7e4016058af9b557809bbc379a60c44789` (2026-11-18T22:33:49-05:00).
`git diff origin/main...<branch> --stat -- package/mpm-shadow/cli` gives 24 files,
8,087 insertions and 42 deletions:
one new document (`doc/toolchain-version-cleanup.md`,
378 lines);
three new source modules with their tests (`store_trim.rs` 2,429 and `store_trim_tests.rs` 2,673,
`store_versions.rs` 1,122 and `store_versions_tests.rs` 379,
`store_path_holders.rs` 421 and `store_path_holders_tests.rs` 143);
and 17 changed files,
among them a README section and `sync.rs`.

Where the pass runs on the branch:
`trim_after_install` is the last call of `sync_tools`,
so it runs inside `install` and inside `update`'s partial sync,
and the person's command waits for it.
It returns at once unless this run installed something,
a store-root marker stands,
or a removal name stands
(`store_trim.rs:2341`).
Every citation below is read with `git show <branch>:<path>`.

- Rule 1 (hidden processes),
  built:
  `store_trim.rs` looks at the process table once per pass through `exe`,
  `cwd`,
  `fd` and `maps`,
  and a hidden process keeps a tree unless its start is strictly before the tree's birth;
  `store_versions.rs` records birth and write facts so that comparison has them.
  Controls:
  `recovery_compares_hidden_process_start_to_the_actual_tree_age`
  (`store_trim_tests.rs:2646`),
  which drives four cases of evidence through
  `finish_removals` and asserts `payload.exists()` against the expected answer,
  and `removes_nothing_when_a_process_cannot_be_described` (`:1979`).
  The accepted gap is written in the branch's doc,
  "The rule".
- Rule 2 (three limits),
  built:
  `MPM_SHADOW_STORE_SIZE_BOUND`,
  `MPM_SHADOW_STORE_AGE_FLOOR` and `MPM_SHADOW_STORE_WORK_LIMIT`,
  the last with `pub const DEFAULT_WORK_LIMIT_MILLIS: u64 = 2_000;` (`store_trim.rs:317`).
  Controls:
  `reads_a_size_bound` (`store_trim_tests.rs:194`),
  `reads_a_span` (`:206`),
  `reads_a_span_as_words` (`:219`),
  `keeps_a_version_written_inside_the_age_floor` (`:166`),
  `a_deletion_that_runs_out_of_time_leaves_its_tree_under_the_deletion_name` (`:1373`).
- Rule 3 (newest two plus pinned),
  built.
  Its doc's rule,
  `package/mpm-shadow/cli/doc/toolchain-version-cleanup.md:141` at `23047b7e4016058af9b557809bbc379a60c44789`:
  ```text
  # package/mpm-shadow/cli/doc/toolchain-version-cleanup.md:141 at 23047b7e4016058af9b557809bbc379a60c44789
  - **it is one of the newest two distinct version names for the tool**:
  ```
  and `package/mpm-shadow/cli/doc/toolchain-version-cleanup.md:144` at `23047b7e4016058af9b557809bbc379a60c44789`:
  ```text
  # package/mpm-shadow/cli/doc/toolchain-version-cleanup.md:144 at 23047b7e4016058af9b557809bbc379a60c44789
    A pin is independent and keeps an older version even outside the newest two.
  ```
  Control:
  `retains_the_two_newest_distinct_versions_plus_an_old_pin` (`store_trim_tests.rs:2558`),
  which puts the name order against the write order and asserts that the third name goes and the oldest pin stays.
- Rule 4 (damaged row),
  carried into the new pass:
  the pass reads every lock before it recovers anything (`store_trim.rs:2352`),
  and a lock whose row this release cannot read keeps every version and is named.
  Controls:
  `refuses_to_judge_a_lock_whose_row_has_no_version` (`store_trim_tests.rs:263`),
  `keeps_a_deletion_tree_when_a_lock_cannot_be_read` (`:2358`),
  `keeps_a_version_a_lock_with_a_route_this_release_cannot_read_names` (`:1841`),
  `retains_recovery_archives_and_names_the_damaged_lock` (`:2592`).
  Main's own code for this rule is not changed by the branch.
- Rule 5 (control group),
  not built:
  the branch starts no program in a control group;
  `git grep -i -E 'cgroup|systemd-run|systemctl'` on its tree finds the startup-failure text only.
  So a merge of the branch leaves this rule `ABSENT`,
  and no exception list is written anywhere.
- Rule 6 (a `current` link that names an unfinished version),
  not built,
  and the branch asks the question again:
  no launcher file is in its diff,
  and the pass's own doc says so,
  `package/mpm-shadow/cli/src/toolchain/store_trim.rs:177` at `23047b7e4016058af9b557809bbc379a60c44789`:
  ```text
  # package/mpm-shadow/cli/src/toolchain/store_trim.rs:177 at 23047b7e4016058af9b557809bbc379a60c44789
  //! again. Whether the launcher itself should refuse a version that did not finish, so the link could stay, is a
  //! question for the owner.
  ```
  What it does instead,
  for a copy it puts back unfinished,
  is take the `current` link away
  (`takes_away_the_current_link_that_names_a_copy_no_record_proved_whole`,
  `store_trim_tests.rs:1465`),
  so the launcher's existing missing-program sentence is what a person reads.
- Rule 7 (read again before each deletion),
  built:
  the pass reads a lock again at the moment a condemned tree would go.
  Controls:
  `recovery_rereads_a_lock_before_deleting` (`store_trim_tests.rs:2507`),
  which asserts the payload stays
  and the line says `names it now`;
  `recovery_rechecks_current_before_deleting` (`:2537`);
  and `keeps_a_fresh_install_that_lands_between_the_look_and_the_move` (`:1049`).
- Rule 8 (an install that meets a removal of its archives),
  not built:
  no claim,
  `try_lock` or flock stands over `downloads/<tool>/<version>` on the branch,
  and nothing waits ten seconds
  (`rg -n 'claim|try_lock|flock|ten seconds'` over `store_trim.rs` and `store_versions.rs` answers nothing).
  So a merge of the branch leaves this rule `ABSENT`.
- Rule 9 (flat downloads),
  built:
  a finished flat download from the old layout goes even under the size bound,
  after the age,
  work and holder checks (the branch's doc,
  "The rule";
  `store_trim.rs:803` to `:830`).
  Controls:
  `deletes_an_obsolete_flat_download_under_the_byte_bound` (`store_trim_tests.rs:2621`),
  which asserts that the flat archive goes,
  a `.download` in flight stays and the pinned install stays,
  and `keeps_an_open_flat_leftover_download` (`:2134`).
- Rule 10 (put back a held good copy),
  kept:
  the branch keeps `main`'s `.replaced` put-back and judges a leftover
  under its own removal names by the same rule (`store_trim.rs:142` to `:177`).

Would that code still apply to `main`'s layout,
or would it be built again?
Measured:
the branch's merge base is `c58780bd26` (2026-11-18T22:03:55-05:00),
and `git rev-list --count c58780bd26..origin/main -- package/mpm-shadow` gives 652 commits since,
touching `git diff --name-only c58780bd26 origin/main -- package/mpm-shadow/cli | wc -l` files,
which is 414.
Of the 24 files the branch changes,
17 are among them;
only the seven new files (the three modules,
their tests and the doc) were untouched by `main`
(`comm -12` and `comm -23` over the two name lists).
So the three new modules and their tests are carried over as they stand,
and each seam into existing code would be written again against today's layout:
`sync.rs` (now split into `sync/`),
`install_cargo.rs`,
`install_archive.rs`,
`prune_cargo.rs`,
`runner.rs`,
`worktrees.rs` and the README.
Nothing of the branch was built or run by this survey.

## Step 4: the cost, and where the 34 times came from

- The record of the cost is `e3457b4240` (2026-11-18T22:49:08-05:00),
  a commit to `doc/handover/cli-git-rust-implementation.md`.
  That file has since been cut down,
  so the quotes are read at that commit with `git show e3457b4240:doc/handover/cli-git-rust-implementation.md`:
  `doc/handover/cli-git-rust-implementation.md:40004` at `e3457b4240`:
  ```text
  # doc/handover/cli-git-rust-implementation.md:40004 at e3457b4240
  interleaved round of `install --frozen-lockfile` on a fixture with a pending-cleanup hint: 33.918 to 34.782 times
  ```
  `doc/handover/cli-git-rust-implementation.md:40005` at `e3457b4240`:
  ```text
  # doc/handover/cli-git-rust-implementation.md:40005 at e3457b4240
  `main` when nothing is removed, 50.183 to 53.927 times with one removal, 1.702 to 2.069 times the sixth-review tip;
  ```
  `doc/handover/cli-git-rust-implementation.md:40006` at `e3457b4240`:
  ```text
  # doc/handover/cli-git-rust-implementation.md:40006 at e3457b4240
  the same-binary control spread 0.187 to 1.344.** By rule `SLW` that cost is ours to remove: its next run splits the
  ```
  The rest of that line says the next run splits the total by logged steps;
  that run had not happened when the note was written,
  and no later record replaces it.
- What the records do split is what one pass costs on this machine,
  in that branch's `package/mpm-shadow/cli/doc/toolchain-version-cleanup.md`,
  under "What a pass costs an install",
  `package/mpm-shadow/cli/doc/toolchain-version-cleanup.md:81` at `23047b7e4016058af9b557809bbc379a60c44789`:
  ```text
  # package/mpm-shadow/cli/doc/toolchain-version-cleanup.md:81 at 23047b7e4016058af9b557809bbc379a60c44789
  - A pass on a store it has never measured:
    9.3 s,
    for one `stat` and a size walk of every version directory.
  ```
  and the lines after it,
  `package/mpm-shadow/cli/doc/toolchain-version-cleanup.md:85` to `:90` at `23047b7e4016058af9b557809bbc379a60c44789`:
  `1 ms` for the versions from the recorded sizes,
  `30 ms` for `git worktree list`,
  `0.27 to 0.7 s` to read and parse 164 lock files,
  and `0.15 s` for the process table.
  None of those is measured on the cost fixture.
- So:
  nobody has split the 34 times by a step.
  The record names the added step,
  a pass that ran because the fixture held a pending-cleanup hint rather than because anything was installed,
  and the branch's doc measures that pass's steps in other settings,
  but no record gives the fixture's `main` time beside them.
- What one measurement would settle it,
  by rule `SLW`:
  one counter per step of the pass and of the sync around it,
  printed on that same fixture,
  with the two binaries run interleaved and a same-binary control arm,
  over more rounds than one,
  and `main`'s time printed beside each step's.
  The steps to count are the ones the doc names:
  the store scan,
  the marker check,
  `git worktree list`,
  the lock reads,
  the process table,
  the size walk and the deletions.
  The doc's own figures point at the first pass's size walk on a store nothing has measured;
  nothing in the records measures it on that fixture,
  so that is a hypothesis and not a finding.

## Step 5: the smallest build that makes `main` apply every decided rule, with no command waiting on a removal

The order follows the dependency:
nothing that judges a version can run before the pass exists,
and no rule about a deletion can be controlled before the deletions stand in one place.

1. Move the removal off the waiting path first,
   because every later rule is measured through it.
   Build one pass in a module of its own,
   which `prune --toolchain` runs in the foreground for a person,
   and which `install` starts without waiting for it.
   The smallest shape that keeps the 2026-11-13 answer (each tool cleans up after what it made) and the issue's bar:
   a detached child of `install`,
   started after the report is printed,
   bounded by the work limit,
   with the store-root marker as the hint a later run reads to finish what a killed pass left.
2. Rule 2's three limits and rule 3's retention together,
   because the retention is what the size bound spends.
   Retention:
   the two newest distinct version names of a tool by last write across both roots,
   plus every pinned version,
   plus this run's install,
   the tool's `current`,
   a holder,
   and anything inside the age floor.
   Controls:
   the five ported from the branch,
   named in step 3.
3. Rule 1's holder scan and rule 5's control group.
   The scan (`exe`,
   `cwd`,
   `fd`,
   `maps`) with the accepted gap,
   and a started program in a control group where one is available,
   with a named exception list where it is not.
   Rule 5 comes after rule 1 because it sharpens rule 1's answer for helpers that leave their parent's group.
4. Rule 7's re-read,
   rule 4's whole-file read and rule 9's flat downloads,
   all inside the same pass,
   so one read of the locks and one rule decide everything:
   a lock read again at each deletion,
   a lock with a row this build cannot read keeping everything and naming the file,
   and a finished flat download going under the bound.
5. Rule 6's launcher refusal and rule 8's archive claim last,
   because each needs a state only the pass can create:
   a `current` link or an archive under a removal name.
   The launcher refuses words when `current` names an unfinished version,
   naming the version and the command that repairs the link;
   the archive removal takes a claim,
   and an install waits up to ten seconds for it and then refuses naming the holder.

Two controls the plan needs and the branch does not have:
one that `install` does not wait on the pass (its report is printed while the pass still runs,
and its time stays inside `main`'s spread on the same fixture),
and one that `prune --toolchain` and the pass decide a version the same way.

What is the owner's to decide,
and is not decided by any record I read:

- How the pass runs when nobody asks and nothing waits:
  a detached child of `install`,
  a transient user scope where a service manager is there,
  or the daily update's timer.
  The 2026-11-13 answer says the tool cleans up after itself and the issue's bar says no command may wait,
  and neither says which carrier.
  The choice changes what a kill leaves behind.
- Rule 5:
  whether the control group is built at all,
  or the rule is met by the named exception list alone
  (the platforms and containers where no group can be had).
  "Where available" leaves that open.
- Rule 6:
  the branch asks it and the record does not answer it.
  Either the launcher refuses an unfinished `current` with words,
  or the pass keeps taking the link away so the launcher's existing missing-program sentence is what a person reads.
- Whether `install`'s own removals (the newest-only rule today,
  the two-newest rule after this build) stay on the install's waiting path or move into the same pass.
  They are removals nobody asked for and they count against the issue's bar,
  so moving them may be needed to meet it.

## What I could not settle by reading, and what would settle each

- Which step of the cost fixture the 33.918 to 34.782 times came from:
  no record splits it.
  One instrumented run of that fixture,
  as step 4 describes,
  settles it.
- Whether rule 6's state arises on `main` without a person's edit:
  `main`'s code points `current` at the newest finished version,
  but a release older than that rule,
  or a hand edit,
  can leave another.
  A probe on a throwaway home with `current` pointing at a directory that carries no completion marker,
  and a start through the launcher,
  would settle what a person meets.
  I ran none.
- Whether two installs of one archive version collide on one `<file>.download` name:
  the temporary name is the target's own name plus `.download` (`.../the_download_a_lock_checks.rs:66` to `:68`),
  so it is shared,
  and whether two runs meet there is what a probe would show.
  A probe with two installs of one version in a throwaway store would settle it.
  I ran none.
- Whether `prune --toolchain` on `main` can meet a version another run is still installing,
  and what it does then:
  the archive walk lists the copies before any lock is read
  (`.../the_version_directories_under_the_toolchain_root.rs:619`),
  and its doc says a copy whose finish shows only later is kept.
  A probe would settle the states that listing cannot see.
  I ran none.
- What the 2026-12-02 routing verdict rested on,
  the one that judged issue 6381 done because `mpm-shadow prune --toolchain` exists:
  the verdict itself is in no record I read.
  The issue's two comments and this file's count stand against it,
  and the coordinating session holds the verdict.
- What words a refusing launcher should print for an unfinished `current` (rule 6):
  the record says "with words" and names none.
  The build chooses them,
  and a control holds them.
