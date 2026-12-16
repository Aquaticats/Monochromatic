# Briefs for split round 10: the test-folders library, and the test half of the split command's round-5 count

## What the coordinating session did with this report

Added at 2026-12-07T22:32:50-05:00,
when the report was copied from the round's scratch folder into the repository.
The round's own words follow unchanged,
except that paths outside the checkout are shortened,
its measurements and its list are named by the files beside this page,
and its section on what ran on the machine at the time is left out.

- The five briefs are written and wait:
  the first for the folder move and for the folder lists and links,
  the other four for the first.
  The folder move's own round and the round of lists and links carry the plan's branch names,
  `git-policy-cli-split-group-into-folders` and `git-policy-cli-split-folder-lists-and-links`,
  so that these waits end when they merge.
- Its question,
  whether the owner's answer of 2026-11-15 on the test helpers governs this split,
  is answered yes by the session under the owner's "Make decisions yourself until after the split.",
  with the owner's veto open
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  section "Which libraries are lifted").
  Which libraries are lifted is the owner's own answer of 2026-11-07T11:05:21-05:00,
  not the session's decision,
  as that section says since its correction;
  where this report or a brief calls it the session's decision,
  the section holds.
- Its three stated sentences are recorded where it says each belongs:
  the sidecar rule in `package/git-policy/cli/layout-placement/README.md`,
  the `super::` paths beside the reading of round 5 in
  `the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07.md`,
  and the one file no rule places in the first brief.
- The four sentences of the plan it found older than the tree carry a note in place.

## The round's report

Unapproved and non-final.
The owner declares completion.
Written by the read-only survey round
`survey-briefs-for-lift-the-git-free-half-of-the-wrapper-s-test-folders-as-a-library-split-round-10-of-2026-12-07-night`,
from `main` as its worktree held it (`c6f34e4d0d`,
`origin/main` read at 2026-12-08T01:00Z and after).
No file of the repository was changed and nothing was committed;
nothing was built,
no `mise` task ran,
no test ran,
and no guest or container was started.
Every count below was taken with a command named beside it,
and the whole of the round's measurements is in `the-test-folders-library-of-split-round-10-what-the-tree-holds-and-its-five-briefs-measured-2026-12-07-the-measurements.md` beside this page,
with `the-test-folders-library-of-split-round-10-what-the-tree-holds-and-its-five-briefs-measured-2026-12-07-the-uses-in-the-library-files-that-name-the-program.txt` and `quote-check-2026-12-07.txt`.

Round 10 of the split is not done on `main`:
`mise run //package/git-policy/cli:split:left` printed
`round 10 split-test-folders-library: not done (read 1 entry; no manifest stands at package/disposable-test-folders/core-rust/Cargo.toml)`
at 2026-12-07T21:36:40-05:00
(`doc/planning/cli-git-source-layout-the-splits-rounds-read-from-the-tree.md`,
"What the command answered";
this round ran no `mise` task and reads that page).
So the round gets briefs,
and they are five:
one for the library itself,
and one for each lifted library whose test files name the program.

## The briefs, in two lines each

- `git-policy-cli-the-test-folders-library-stands-as-a-package-holding-the-git-free-test-helpers`
  (`wrapper-rented`,
  `refactor`).
  Its one thing:
  `package/disposable-test-folders/core-rust` stands as a package holding the 32 files the decided rows place there
  and their 8 sidecars,
  the program's tests reach those helpers from it,
  the 15 `#[path]` includes of them become `use` lines,
  the 6 library files that name a program file name none,
  and the split command's line for round 10 reads done.
  Sized `fix with a control`:
  a real reading of the tree meets the state today (the command's line,
  15 includes,
  6 files,
  and no crate runs the library's own tests today),
  and while it stands the split cannot lift any library,
  since "every lifted library uses it as a dev-dependency" (`doc/planning/cli-git-source-layout-target-tree.md:7000`);
  its controls are those four counts,
  each committed red.
  It waits for round 7's sweep (`refactor/git-policy-cli-split-group-into-folders`) and round 9
  (`refactor/git-policy-cli-split-folder-lists-and-links`).
- `git-policy-cli-the-starting-and-watching-test-files-name-no-program-file` (`wrapper-rented`,
  `refactor`).
  Its one thing:
  no file the placement data places in `starting-and-watching-programs` names a file of the program,
  so its 28 test files name the test-folders library for a Git-free helper and its program-needing controls live in
  the program's folder.
  Sized `fix with a control`:
  the state is 141 paths in 28 files,
  read from the repository's own list,
  and a library
  that stands alone cannot hold a test that names the program
  (the plan's "Next",
  item 11,
  and "How standing alone will be shown",
  `:1834` to `:1866`).
  It waits for the library's brief above,
  and for the two rounds already queued on these files
  (`refactor/git-policy-cli-the-watcher-takes-its-step-records-and-abandoned-marker-from-its-caller-so-no-library-file-names-a-program-file`,
  `git-policy-cli-the-program-s-ceilings-and-its-name-arrive-as-the-caller-s-arguments-and-no-library-file-writes-the-program-s-name`).
- `git-policy-cli-the-repair-test-files-name-no-program-file` (`wrapper-rented`,
  `refactor`).
  Its one thing:
  no file placed in `fix-packages-after-copying-a-folder` names a file of the program,
  so its 9 test files name the library for a helper and the controls that build the program's policy,
  Git and start-directory values move to the program.
  Sized `fix with a control`:
  the state is 59 paths in 9 files,
  and the library is the last of round 11's four lifts,
  so this is the last work between the split and its round 11.
  It waits for the library's brief above.
- `git-policy-cli-the-parallel-test-files-name-no-program-file` (`wrapper-rented`,
  `refactor`).
  Its one thing:
  no file placed in `parallel-work-within-a-budget` names a file of the program,
  so its helper comes from the test-folders library and its two program-needing controls stand in the program.
  Sized `fix with a control`:
  the state is 14 paths in 5 files,
  and this library is the first of round 11's lifts
  (`:7306` to `:7311`).
  It waits for the library's brief above.
- `git-policy-cli-the-version-bump-test-fixtures-move-to-the-program` (`wrapper-rented`,
  `refactor`).
  Its one thing:
  the three fixture files that build the program's policy types and read a folded name stand in the program's
  `checking_version_bumps_in_a_commit/`,
  so the library names no program file.
  Sized `fix with a control`:
  the state is 4 paths in 3 files,
  the smallest of the four and the one the plan's own
  section already sends to the program ("They go to the program folder `checking_version_bumps_in_a_commit`",
  `:1779` to `:1783`).
  It waits for the library's brief above.

Each brief names the paths it expects to change,
and no two of them share a file;
the four test-file briefs run one after another in any order once the library stands,
which is why only they wait on nothing but the library.

## Every piece of work that got no brief, and why

- `main` meets it:
  none of the round's parts is met today;
  the command reads both of its lines not done.
- One stated sentence,
  for the project's records rather than for a round:
  "`native/testing/fixture_root_taking_any_name_of_unit_tests.rs` is the one file of that folder no placement row and
  no rule places,
  so round 7's sweep leaves it where it stands;
  it belongs in `folders_child_processes_and_sinks_a_test_throws_away/` beside `fixture_root_taking_any_name.rs`,
  whose name it starts with."
  It belongs beside the rows in `package/git-policy/cli/layout-placement/decided/native__testing.json`,
  and the library's brief carries it as its one extra row.
- One stated sentence,
  the same kind:
  "Six of the ten lines in the library's 40 files that name the program are `super::` paths,
  which the split command does not count,
  so the round-5 line would read done while those six stand."
  It belongs beside the round-5 reading in
  `package/git-policy/cli/doc/the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07.md`,
  "What the split's command counts on `main`".
- One stated sentence,
  the same kind:
  "A sidecar whose subject is placed by a decided row and by no planning row is placed by nothing,
  so `run_progress_tests.rs` and `a_printed_command_and_its_words_tests.rs` stand at no placement after the sweep and
  the round-5 line counts none of their uses."
  It belongs beside the sentence "A sidecar,
  a file whose name ends in `_tests.rs`,
  has no row:
  it follows its subject" in `package/git-policy/cli/layout-placement/README.md` (`:53` to `:56`).
- No decision is owed for these five briefs to run,
  and one question stays open for the owner's veto.
  The briefs rest on the coordinating session's decision of 2026-12-07T21:26:45-05:00,
  made under the owner's "Make decisions yourself until after the split.":
  "Round 10 lifts the test-folders library,
  as the owner answered."
  (`doc/planning/cli-git-source-layout-target-tree.md:7304` to `:7305`),
  which quotes the owner's 2026-11-15 answer "A separate library (Recommended)" (`:8053` to `:8054`).
  The same page's older sentence says a briefing round needs the owner to say that those answers govern the split
  (`:8726` to `:8730`),
  and the question in one sentence is:
  does that answer govern this split?
  How each answer works:
  a yes leaves the five briefs as they stand,
  and the plan's paragraph is amended with the confirmation and a date;
  a no,
  or a restatement,
  holds the library and with it rounds 11 and 12,
  which is the state `main` is in today and loses nothing while it stands.
  The briefs say which record they rest on,
  so that the veto can be exercised before a round starts.
- The plan's sentences a round must not act on,
  and which a session corrects rather than a round:
  the "disposable-test-folders" helper list (`:1795` to `:1818`) names helpers of files the rows place in three
  different crates (see "Where a decision is older than the code it speaks of");
  "Tests:
  three sidecar references need a Git repository" (`:1686` to `:1690`) counts three where the list holds more;
  "one sidecar builds a Git context" (`:1765` to `:1767`) counts one where nine files name the program;
  and "the eleven others take no program type" (`:6580` to `:6582`) holds for eight of eleven.
- Not this round's at all:
  the byte tests of round 8,
  whose own survey round of 2026-12-07 wrote no brief and named three decisions it needs
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  section "Round 8,
  the byte tests");
  the release files of the four lifted libraries,
  which the two queued rounds and the plan's "Round 5's rest" own;
  and the `native/testing` helper files the rows place in the program or in the four folded names.

## Every recorded decision this report and the briefs quote

Each is checked against its file by `check-brief-quotes.py`,
which printed `ALL OK 40 quotations checked`
(`keep/quote-check-2026-12-07.txt`).

- `doc/planning/cli-git-source-layout-target-tree.md`
  - "The four libraries' shared test helpers:
    **\"A separate library (Recommended)\"** (`disposable-test-folders`)."
    "Where the libraries live:
    **\"package/<job>/core-rust (Recommended)\"**,
    crate `monochromatic-<job>`."
    "Their plural names:
    **\"Keep the names,
    exempt them (Recommended)\"**" (`:8053` to `:8060`).
  - "Round 10 lifts the test-folders library,
    as the owner answered."
    (`:7304` to `:7305`).
  - "Round 11 lifts the four libraries of the owner's own pick,
    in this order:
    `parallel-work-within-a-budget` and `dependent-version-bump-check`,
    which use no crate of ours,
    ..." (`:7306` to `:7311`).
  - "Extract `disposable-test-folders` (every lifted library uses it as a dev-dependency)."
    (`:7000`).
  - "new `Cargo.toml` with `path` dependencies pinned `=<version>`,
    a README whose first paragraph is the job line,
    a `mise.toml` like a sibling,
    the sidecars with it,
    the `pub(crate)` items that another package names widened."
    (`:7004` to `:7008`).
  - "Its own tests pass from its own folder with `CARGO_TARGET_DIR` unset,
    through its `mise.toml` tasks,
    in a throwaway copy that holds only that package and its listed dependencies."
    (`:1860` to `:1863`);
    "for every package except `disposable-test-folders` itself,
    that library as a dev-dependency" (`:1844` to `:1845`).
  - "The test helpers split.
    The Git-free half of `test_support` and its neighbours go to `disposable-test-folders`;
    the Git half stays with the program's tests."
    (`:6584` to `:6585`).
  - "The test-only ninth library.
    README,
    first paragraph:
    \"Makes disposable folders,
    helper child processes and output sinks for tests,
    and runs a child under a file-size limit.\"" (`:1793`,
    `:1796` to `:1798`);
    "Stays with the program's tests:
    `git`,
    `git_output`,
    `git_text`,
    `repository`,
    `isolated_overlay`,
    `git_context`,
    `REAL_GIT`,
    `dead_copy_owner`,
    `strip_hint_fields`,
    `recording_git` and `smart_http_support`."
    (`:1820` to `:1830`).
  - "218 paths stand in a test,
    a fixture or a test-support file,
    and 131 of all the paths name `test_support`.
    Round 10 closes them:
    the test-folders library takes the helpers that use no Git,
    and a test that needs the program stays with the program" (`:7347` to `:7353`).
  - "Inside the program crate a test may name any folder's files,
    because they are one crate."
    "The 42 references to test helpers go to `disposable-test-folders` (the generic helpers of `test_support`,
    the child-process helpers),
    or to a helper file that moves with its subject" (`:6885` to `:6886`,
    `:6875` to `:6880`).
  - "Tests:
    three sidecar references need a Git repository (`REAL_GIT`,
    `repository`,
    `isolated_overlay`);
    those tests move to the program."
    (`:1686` to `:1689`);
    "the program's `child_class` builds the terms" (`:1670` to `:1671`);
    "The default ceiling of `output_watched` (`OBJECT_STEP_CEILING`,
    line 35 and 361) and the subject text `git cat-file --batch` (line 303) are passed in."
    (`:1678` to `:1682`).
  - "a library takes what it needs from the program as a value its caller hands it,
    and hands back what happened,
    and it takes no closure" (`:7229` to `:7231`).
  - "one names `child_class` (a local stand-in)" (`:1603`).
  - "Tests:
    one sidecar builds a Git context (`git_context`) and moves to the program."
    (`:1765` to `:1767`).
  - "The repair is given the manifest folders.
    `RepairRequest` loses its Git context;
    it carries the list of folders
    that hold a `Cargo.toml`,
    which the program builds by running `git ls-files` before it calls" (`:6566` to `:6571`);
    "The repair reports its step times.
    `package_repair` and `package_repair_cargo` stop calling `add_timing::work`;
    the report carries the durations and the program records them" (`:6573` to `:6578`).
  - "`shell_quote` is placed in `fix-packages-after-copying-a-folder`,
    the lowest crate that uses it,
    ..."
    (`:7373` to `:7376`).
  - "Nothing leaves or joins,
    nothing changes in its API,
    no use of any other crate.
    Its sidecars use helper children from the test-folders crate."
    (`:1700` to `:1703`).
  - "Leaves:
    `dependent_version_lifecycle` (reads the commit candidates),
    `dependent_version_policy` (takes the policy `Trigger`),
    and `policy_dependent_version` (the policy adapter).
    They go to the program folder `checking_version_bumps_in_a_commit`."
    (`:1779` to `:1783`).
  - "Policy-bound version files stay out.
    `dependent_version_lifecycle`,
    `dependent_version_policy` and `policy_dependent_version` are program files;
    the eleven others take no program type."
    (`:6580` to `:6582`).
  - "`safe-file-saving`,
    `linux-file-and-disk-calls`,
    `text-time-and-log-line-formats` and `talking-to-the-systemd-user-manager` fold into the program."
    (`:7314` to `:7316`).
  - "Items that move down into the libraries" (`:6529` to `:6536`);
    "Sidecars follow their subject" (`:7309` to `:7310`);
    "every sidecar it edits is renamed by step 7 and every wait helper it uses moves in step 9" (`:8679` to `:8680`);
    "What the layout allow-list takes when a folder is split" (`:7128`).
- `package/git-policy/cli/layout-placement/decided/native__testing.json`:
  - the row of `native/testing/disposable_test_folders.rs`:
    "Makes a test's disposable folders,
    its watchdog and the stand-in process table three controls write:
    it names no Git command,
    no program module and no wrapper type,
    so it is the file the test-folders library is named for.";
  - the row of `native/testing/test_support.rs`:
    "The program's Git fixture hub builds the transaction's `GitContext` with the step record `CurrentStepRecord`,
    and turns the `Notice` of a failed backup push into the words a person reads,
    so it stays with the program.";
  - the row of `native/testing/parallel_test_support.rs`:
    "It is test-only support that uses this library's runtime
    and its budget of blocking jobs,
    and the test-folders library stands below every library and may use none of them."
- `package/git-policy/cli/layout-placement/README.md` (`:65`):
  "A file placed under a folded name moves to the folder its row names,
  and that name is then a folder of the program."
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`:
  "Reach:
  an item a sibling calls inside the crate takes `pub(crate)`,
  `pub(super)` or `pub(in path)`,
  never bare `pub`."
  (`:1154` to `:1157`);
  "The size budget,
  and cutting as you go" (`:2963`);
  "One fixture folder per test" (`:444`);
  "Every wait has a deadline" (`:880`).
- `doc/handover/cli-git-rust-implementation.md`,
  "Standing directions" (`:51` to `:52`):
  "Prioritize the split.
  Because we're losing tons of money and time on this."
- `AGENTS.md` rules `WC2` (a package manifest is file-enforcer's),
  `RNQ` (Rust tests through nextest),
  `AP2` (a new package's `mise.toml` mirrors a sibling),
  `XSG`,
  `LYD`,
  `LN1`,
  `TRV`.

## Where a decision is older than the code it speaks of

- The plan's "disposable-test-folders" section (`:1795` to `:1818`) lists the helpers it takes by names the rows
  place in three crates:
  `age`,
  `arm_watchdog` and `fixture_with_prefix` are defined in `src/native/testing/disposable_test_folders.rs`,
  which the rows put in the library (`:410`,
  `:189`,
  `:296`);
  `settle_fixture`,
  `forbid_core_dumps` and `this_test_binary` in `fixture_support_shared_by_both_test_targets.rs`,
  also the library (`:1093`,
  `:130`,
  `:312`);
  `own_group` in `test_process_owner.rs`,
  also the library (`:332`);
  but `SharedSink` and `ActionSink` are defined in `fixture_notice_sinks.rs`,
  which the rows put in `text-time-and-log-line-formats` (`:30`,
  `:72`),
  a name the session folds into the program (`:7314` to `:7316`).
  So a library's test naming `SharedSink` names the program,
  and the section's list cannot be read as one crate's.
  The library's brief reads the rows and hunts for no list entry.
- The plan's step 7 says it splits `test_support` (`:6992`),
  and `main` has held the Git-free half in a file of its own since `c5af761fb1`;
  what is left of that sentence is the hub's own split,
  which the library's brief does.
- The plan's "three sidecar references need a Git repository" (`:1686` to `:1690`),
  "one sidecar builds a Git
  context" (`:1765` to `:1767`) and "the eleven others take no program type" (`:6580` to `:6582`) are the rescan's
  readings of 2026-11-04;
  the repository's own list of 2026-12-07 measures 141,
  59,
  14 and 4 paths in 28,
  9,
  5 and 3 files instead.
  The four briefs take the list,
  not those counts.
- The plan's "What each passing library changes",
  `starting-and-watching-programs` (`:1666` to `:1683`),
  describes the watcher's plain terms as a change still owed;
  the two rounds queued on 2026-12-07 (`147768405d` on
  `refactor/git-policy-cli-the-watcher-takes-its-step-records-and-abandoned-marker-from-its-caller-so-no-library-file-names-a-program-file`)
  are that change,
  so the brief for that library's test files waits for them instead of asking for the change again.
- `layout-placement/README.md` (`:53` to `:56`) says a sidecar follows its subject,
  and the plan's rule says a test
  that needs the program stays with the program;
  the two cannot both hold for a sidecar whose subject moves into a library.
  Measured consequence:
  `run_progress_tests.rs` and `a_printed_command_and_its_words_tests.rs` have no placement at all.
  The stated sentence above names it;
  no brief rests on a reading of it.

## What I could not judge by reading

- Whether the five briefs' counts stand at the tip the rounds run on.
  I read `main` and the repository's list of 2026-12-07,
  not the tips of the unmerged wrapper branches one walk lists
  (`git log --remotes --not origin/main --format='%h %D %s' -- package/git-policy/cli/src/native/testing
  package/git-policy/cli/src/native/repair package/git-policy/cli/src/native/process`),
  which holds the rounds that are running today and older branches that never merged.
  Each brief opens by re-reading the state at its own base,
  and says where it differs;
  the numbers in this report are that reading's,
  and a round that finds others is right.
- Whether the library's `run_progress` can keep its own work without the three readers the rows place in
  `starting-and-watching-programs`.
  I read `run_progress.rs` and its sidecars' `#[path]` lines and the rows,
  and could not judge by reading whether the judge can be handed the reader tallies as arguments;
  the brief asks for exactly that shape from the plan's own rule
  (`:7229` to `:7231`) and leaves the mechanism to the round.
- Whether `helper_process_test_support.rs`,
  the one library file that reaches the Git half of the hub
  (`:47`,
  `use super::test_support::{...}`),
  can take a local stand-in or must move to the program.
  I found no record either way;
  the brief lists it among the six files and asks the round to choose and say why.
- Whether `tokio` is the only runtime the library needs,
  beyond `libc`:
  I read the 40 files' `use` lines,
  not their builds,
  and no build of this crate may run on this workstation (the crate's decision,
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Demanding work goes to rented machines").
- Whether the split command's line for round 5 falls as the session's plan says after the four test-file briefs.
  The line counts `crate::` paths in files the placement data puts in a lifted library,
  and my per-path count of the list agrees with the 218;
  what I could not check is the 104 paths outside tests and the 3 unplaceable ones,
  which are not this round's.

## Seen on the way

- `native/testing/fixture_root_taking_any_name_of_unit_tests.rs` has no placement row and no rule places it,
  so the sweep leaves it in `src/native/testing/` (stated above,
  and carried as the library brief's one extra row).
- `run_progress_tests.rs` (1,445 lines) and `a_printed_command_and_its_words_tests.rs` have no placement because
  their subjects are placed by decided rows only.
- Two test targets include the same library files by `#[path]` (`src/native/binary/binary_tests.rs` and
  `src/native/candidate/candidate_consumer_tests.rs` both include `test_process_owner.rs` and `child_test_process.rs`),
  so the library's names must be `pub`,
  not `pub(crate)`,
  for both.
- The one file of the 40 that names a program file and is not a test-support or fixture file,
  `helper_process_test_support.rs`,
  is itself test support placed in the library by its row while reaching the program's Git hub.
