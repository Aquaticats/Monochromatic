# The reach of a `pub(crate)` name that only a test under `toolchain` reads

What:
`mpm-shadow` is one library,
so `pub(crate)` reached every module of it,
while `pub(in crate::toolchain)` reaches `toolchain` and the modules inside it and nothing else.
This file records which names of `src/toolchain/` were narrowed to that smaller reach,
why each one was,
which ones stay `pub(crate)` and what reads them,
and the measurements the two lists rest on.
Why:
The pick of 2026-11-27 takes the smaller reach with no behaviour change,
and its record is:
`doc/handover/questions-for-the-owner.md`,
in the section "How far `mpm-shadow`'s five test-only names reach".
The tests that read the names still compile,
because nothing outside `toolchain` can read them.
The counts in that entry do not match what the code holds,
so the rule,
the names and the arithmetic are written down here rather than in a scratch folder.

Status:
**unapproved and non-final**.
Written by the round that made the change,
from its own runs and searches.
The owner declares completion,
and the pick's veto stays open.

## The set, and the rule that decides it

A name belongs in the set when all of these hold:

- it exists in every build,
  so the declaration itself carries no `#[cfg(test)]`;
- it is declared `pub(crate)` in a module under `src/toolchain/`;
- it has at least one reader outside its own file,
  and every one of those readers is compiled only for tests,
  so its `pub(crate)` exists for a test module and for nothing else.

The third clause is where the entry and the code disagree,
and the clause is what makes the set computable:
`rustc` refuses a reader of a private name,
so a name whose only cross-file readers are tests can be narrowed and a name with any production reader cross-file cannot.
A production reader in the declaring file does not count either way,
because it reaches a private item.

The readers were found by searching every file under `src/` for the identifier,
then deciding,
for each hit,
whether the hit sits inside code that is compiled only for tests:
a `*_tests.rs` file,
a `#[cfg(test)] mod`,
a `#[cfg(test)]` item,
or a `#[cfg(all(test, ...))]` item.
The counts and the file-and-line lists below are what that search answered.

## The names that were narrowed

None of them moved,
and none of their doc comments changed:
the keyword on the declaration changed and nothing else.
The file and line are the declaration's on `main` before the change.

- `src/toolchain/archive_staging/leftovers_of_a_killed_install/what_a_recovery_answers.rs:79`,
  `WhatTheFailureNamed`.
  Its readers outside the file are these test-only lines:
  `src/toolchain/archive_staging_tests/the_words_a_failed_publish_prints_tests.rs:45`,
  `:410` and `:470`.
- `src/toolchain/archive_staging/leftovers_of_a_killed_install/what_a_recovery_answers.rs:112`,
  the field `ARecoveryThatFailed::named`,
  which the compiler requires to move with the enum:
  a `pub(crate)` field whose type is narrower is refused as `private_interfaces`,
  and its readers outside the file are the same test module at `:409` and `:469`.
- `src/toolchain/archive_staging/the_owner_of_a_hidden_sibling.rs:219`,
  `moment_in`.
  Its readers outside the file are these test-only lines:
  `src/toolchain/archive_staging_tests.rs:49`,
  `:747`,
  `:760`,
  `:761`,
  `:775` and `:786` alone.
- `src/toolchain/runner.rs:434`,
  `wait_for_the_program`.
  Its readers outside the file are these test-only lines:
  `src/toolchain/runner_tests.rs:171`,
  `:668`,
  `:734`,
  `:773` and `:820` alone.
  The file and the lines are those of the read of 2026-11-27:
  the split of 2026-11-30 (commit `48aa903362`) moved `wait_for_the_program` to
  `src/toolchain/runner/waiting_for_a_program.rs`,
  and its test readers to `src/toolchain/runner/waiting_for_a_program_tests.rs`
  and `src/toolchain/runner/the_stand_ins_the_controls_of_a_wait_share_tests.rs`,
  and `runner_tests.rs` no longer exists.
  The name keeps its size,
  `pub(in crate::toolchain)`,
  so what this file decides is unchanged.
- `src/toolchain/the_bin_names_the_exposure_folder_can_hold.rs:92`,
  `the_bytes_a_temporary_name_adds`.
  Its readers outside the file are these test-only lines:
  `src/toolchain/the_bin_names_the_exposure_folder_can_hold_tests.rs:48`,
  `:151`,
  `:275`,
  `:424` and `:455` alone.
- `src/toolchain/update_github/tag_names.rs:43`,
  `RELEASES_PER_PAGE`.
  Its readers outside the file are these test-only lines:
  `src/toolchain/update_github_prefix_tests.rs:12`,
  `:145`,
  `:251`,
  `:257`,
  `:298`,
  `:374` and `:393` alone.
- `src/toolchain/update_github/tag_names.rs:46`,
  `PREFIX_SEARCH_PAGES`.
  Its readers outside the file are these test-only lines of the same module:
  `:11`,
  `:366`,
  `:373`,
  `:374`,
  `:380`,
  `:387` and `:397` alone.
- `src/toolchain/util.rs:390`,
  `write_atomically_at`.
  Its readers outside the file are these test-only lines:
  `src/toolchain/util_tests.rs:176` and `:236` alone.

Four `#[cfg(test)]` re-exports carry those names across a module boundary,
and each had to take the same keyword:
`rustc` refuses a `pub(crate) use` of a name narrower than the re-export,
with `E0364` or `E0365`,
and the message says the name is private and cannot be re-exported.
They are these four re-export declarations:
`src/toolchain/archive_staging.rs:143`,
`src/toolchain/archive_staging/leftovers_of_a_killed_install.rs:156`,
both for `WhatTheFailureNamed`,
the block at `src/toolchain/archive_staging.rs:163` for `moment_in`,
and the block at `src/toolchain/update_github.rs:66` for the two page bounds.
The re-export at `archive_staging.rs:163` also carries five names that carry `#[cfg(test)]` themselves:
`ForcedStart`,
`ReaderView`,
`read_as`,
`read_as_a_proc_that_hides_records`,
and `start_time_of_a_process`.
No file outside `src/toolchain/` reads any of those eleven names.

## The names that stay `pub(crate)`

Nothing else was narrowed.
After the change this round's own search counts `211` `pub(crate)` declarations under `src/toolchain/`,
of which `99` carry `#[cfg(test)]` and `112` exist in every build.
Of those `112`,
`79` declare an item or a field and `33` are `pub(crate) use` re-exports.
The `79` split by what reads them.

`6` of the `79` have no reader outside their own file at all,
and the reader that decides each is production code in that file:

- `CompleteMarker`,
  `src/toolchain/archive_staging/the_completion_marker.rs:93`,
  read by `pub(crate) fn read_complete_marker` at `:197`;
- `read_complete_marker`,
  the same file at `:197`,
  read at `:235` (`matches!(read_complete_marker(dir), ...)`);
- `WHAT_A_LATER_INSTALL_DOES_WITH_A_FINISHED_BUILD`,
  `src/toolchain/cargo_git.rs:68`,
  read into a message at `:231`;
- `postinstall_path`,
  `src/toolchain/exposure/the_postinstall_steps.rs:204`,
  called at `:240`;
- `TheProgramsAnswer`,
  `src/toolchain/runner.rs:391`,
  the return type at `:440`.
  The type moved in the split of 2026-11-30,
  to `src/toolchain/runner/the_request_and_what_a_program_answers.rs`,
  commit `48aa903362`;
- `BeforeRename`,
  `src/toolchain/util.rs:143`,
  the parameter type at `:394`.

The other `73` are read by production code in another file of `toolchain`,
which is why their `pub(crate)` is not a test's:
`recover_leftovers` is called from `src/toolchain/archive_staging.rs:157`,
`refuse_bin_names_the_exposure_folder_cannot_hold` from `src/toolchain/load.rs:46`,
`every_archive_named` from `src/toolchain/prune_cargo/what_the_known_locks_name.rs:44`,
and so on.
That split has one limit worth stating:
a field whose name is an ordinary word (`path`,
`version`,
`error`) is found by a text search that cannot tell `Leftover::path` from a local called `path`,
so a search alone does not settle a field.
The next section's run settles them.

The `33` re-exports keep `pub(crate)` because the name each one re-exports is itself held at `pub(crate)`:
by this round's rule it would have been narrowed,
and it was not,
so one of the two reasons above holds for it,
and `rustc` refuses a re-export narrower than its item.

## What the whole population would do under the same keyword

For one build,
every one of those `79` always-compiled declarations that is an item or a field,
and none of the re-exports,
was narrowed to `pub(in crate::toolchain)`,
built with `cargo check --all-targets`,
and put back exactly as it was,
with `git status --short` empty afterwards.
The compiler named one reader outside `toolchain`:

- `Verb::command`,
  `src/toolchain/verb_grammar.rs:115`,
  called from `src/cli.rs:85`.

Every other error in that build was `E0364` or `E0365` on a re-export that had stayed `pub(crate)`
while its item was narrowed,
which is the same coupling this round met on its own four re-exports.
So every remaining name is read only inside `toolchain`,
and the difference between these and the names narrowed above is what reads them:
production code in another `toolchain` module rather than a test.
The same run settles the field rows the text search cannot:
a field among the `73` compiled at the narrow visibility with every reader it has,
so its readers are inside `toolchain` whatever the search reported.

That is a second change,
not this one:
the pick names the names only a test reads,
and narrowing the other `78` would answer a question the owner has not been asked yet.
It would compile,
and it costs a diff of about eighty declarations plus the re-exports that carry them.

## How this compares with the entry's five

The entry says five names are `pub(crate)` only so tests under `src/toolchain/` can read them.
This round found `8` declarations of that kind:
the seven functions and constants above,
and the field the compiler couples to the enum.
Those eight are carried by `4` re-exports,
and the change touched `18` declarations in all.
Three of the entry's own five are reproducible by name:
`wait_for_the_program`,
`write_atomically_at`,
and `the_bytes_a_temporary_name_adds`.
The entry names no files,
so which two it counted besides those cannot be recovered from it;
if they are among the other five the rule yields,
the rule finds three declarations more than the entry counted.
The five beyond the brief's three are these:
`WhatTheFailureNamed`,
the field `named`,
`moment_in`,
`RELEASES_PER_PAGE`,
and `PREFIX_SEARCH_PAGES`,
and each was checked the same way:
every reader outside its own file is a test module.
Where the brief for this round and the code disagree,
the code decides:
the brief's step one asks for names whose every reference outside the declaration is a test's,
which no name in this crate satisfies,
because each of the seven also has a production reader in its own file;
the entry's own wording,
and the search that produced its five,
count readers outside the declaring file.

## The declarations left alone because they carry `#[cfg(test)]`

`109` declarations under `src/toolchain/` carry `#[cfg(test)]` before the change and `99` after.
The `10` that left the list are the four re-exports above:
their own keyword and the names they carry.
A declaration that itself carries `#[cfg(test)]` does not exist in a shipped build,
so the keyword on it decides nothing outside a test build and none of them was touched.
The control-planting guards the brief names are all in that group:

- `NameLimitPlantGuard`,
  `src/toolchain/a_control_plants_a_name_limit.rs:69`;
- `LinkMoveRefusalGuard`,
  `src/toolchain/install_support/a_control_refuses_the_link_move.rs:111`;
- `FolderOrderPlantGuard`,
  `src/toolchain/exposure/a_control_plants_the_order_the_folder_is_read_in.rs:117`;
- the fields of `Plant`,
  `src/toolchain/archive_staging/a_control_plants_these_steps.rs:97` to `:120`;
- the fields of `Hold`,
  `src/toolchain/sync/a_control_holds_the_instant_between_the_two_steps.rs:57` to `:63`.

## What was not verified

- No build of this crate ran on another platform.
- No test outside this package reads any narrowed name,
  which the crate's own build shows,
  because a test in `tests/` that read one would not compile.
- The search decides "compiled only for tests" from the attributes on the file,
  module or item.
  A reference from inside a macro invocation that expands to production code would be classified by the text around it,
  and no such reference to a narrowed name exists.
