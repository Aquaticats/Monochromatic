# The uses that keep the wrapper's libraries from standing alone: what `main` holds, what closes each, and the briefs for the two pieces decided and open

Unapproved and non-final:
the owner declares completion.
A read-only survey round of 2026-12-07,
written from `main` as this worktree holds it.
It changes no file of the repository,
commits nothing,
builds nothing and runs no test.
Its scratch folder holds this report,
`briefs.json`,
and the three scripts every count below rests on,
named by their paths relative to that scratch folder.


## What changed after this report was written

Added by the coordinating session at 2026-12-07T21:47:22-05:00,
when the report was copied from the round's scratch folder into the repository.
The round's own words follow unchanged,
except that its worktree is named by its path inside the checkout,
its scripts and its measurement are named by the files beside this page,
and its section on what ran on the machine at the time is left out.

- The project decided which libraries are lifted
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  section "Which libraries are lifted"):
  four libraries and the test-folders library.
  `safe-file-saving`,
  `linux-file-and-disk-calls`,
  `text-time-and-log-line-formats` and `talking-to-the-systemd-user-manager` fold into the program,
  so a use this report counts from one of those four names is a use inside the program and no debt.
- A lifted library writes its log lines through `tracing`,
  which closes its uses of `diagnostic_log`.
- The questions of the section "The sixteen uses a decision is owed for,
  and the question each needs" are decided in the same page,
  section "Round 5's rest:
  the uses no change of the plan names,
  decided".
- The first of the two briefs is queued,
  and the second waits for it.

## The round's report

- Worktree:
  `.claude/worktrees/pi-survey-briefs-for-close-the-uses-that-keep-the-wrapper-s-libraries-from-standing-alone-split-round-of-2026-12-07-late`,
  branch `docs/survey-briefs-for-close-the-uses-that-keep-the-wrapper-s-libraries-from-standing-alone-split-round-of-2026-12-07-late`,
  made from `main`.
- `HEAD` is `d600dd5225`,
  whose commit time is 2026-12-07T20:48:17-05:00.
  `origin/main` moved to `f8a5d17b7b` while this round read (2026-12-07T21:16:06-05:00),
  and the seven files it changed under `package/git-policy/cli/src` are
  `native/binary/binary_worktree_removal_held_commit_tests.rs`,
  `native/service/service_fault.rs`,
  `native/source_guard/blocking_code_off_the_runtime_rules_tests.rs`,
  `native/source_guard/items_nameable_from_outside_release.txt`,
  `native/worktree/worktree_remove_hand_over_service_removal.rs`,
  `native/worktree_clone_forced_removal/the_forced_act_guest_arms_tests.rs` and
  `native/worktree_clone_forced_removal/the_sentences_of_the_stops.rs`
  (`git diff --name-only d600dd5225..origin/main -- package/git-policy/cli/src`).
  None of them is a source file or a target file of any use counted here,
  so every count below stands on the newer `main` as well;
  both briefs tell their round to read the tree again and say where it answers otherwise.
- Every count below is read from that tree by `scan.py` (in `the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-the-scripts-behind-every-count.txt`)
  (`python3 -I scan.py <worktree> <output.json>`),
  which walks the 4,549 `.rs` files under `package/git-policy/cli/src/`,
  reads each file's module path,
  its placement,
  and every `crate::`,
  `super::`,
  `self::` and `git_policy_cli::` path it names,
  including the entries of a `::{ ... }` brace list,
  and resolves each path to the file it reaches.
  It placed 3,874 of the 4,549 files and read 43,337 path references.
- `classify.py` (in `the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-the-scripts-behind-every-count.txt`) sorts every measured use by the change that closes it and by whether it can close now;
  `the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-the-measured-uses.json` is its output.
- `check_quotes.py` (in `the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-the-scripts-behind-every-count.txt`) checks every quotation and every file-and-line claim a brief makes against its file,
  and printed `ALL OK` at the base this report describes.

## The briefs, each in two lines

- `git-policy-cli-the-watcher-takes-its-step-records-and-abandoned-marker-from-its-caller-so-no-library-file-names-a-program-file`
  (`kind` `wrapper-rented`,
  `branch_type` `refactor`,
  sized `fix with a control`,
  waits for nothing).
  Its one thing:
  no release file placed in `starting-and-watching-programs` names a file placed in the program for the step records
  the watcher reads or the marker word a step is abandoned with,
  and those values arrive from the caller.
  It closes the six uses of the plan's change 1's rest,
  and its control is that count,
  7 code lines before and none
  after.
- `git-policy-cli-the-program-s-ceilings-and-its-name-arrive-as-the-caller-s-arguments-and-no-library-file-writes-the-program-s-name`
  (`kind` `wrapper-rented`,
  `branch_type` `refactor`,
  sized `fix with a control`,
  waits for the brief above,
  because both change `src/native/push/child_watch_one_shot_run.rs`).
  Its one thing:
  the values and the names a release file of a library takes from the program arrive as arguments from the caller.
  It closes the seven uses and the twenty name lines of the plan's change 3's rest,
  and its control is those two counts,
  7 and 20 before and none after.

The five libraries change 3 covers here are `safe-file-saving`,
`parallel-work-within-a-budget`,
`text-time-and-log-line-formats`,
`linux-file-and-disk-calls` and `starting-and-watching-programs`.
The repair library's own five name lines are not in that brief:
the session decided on 2026-12-07 that which libraries are lifted is decided when round 10 is next
(`doc/planning/cli-git-source-layout-target-tree.md:7124`),
so a library that may never be lifted owes that work nothing yet.

## The measurement: what stands, and by which change each use closes

The rule measured is the task's own and the plan's:
a use is a release file placed in a library that names a release file placed in the program or in a library that
stands above it,
where "above" is the plan's dependency order
(`doc/planning/cli-git-source-layout-target-tree.md:2042` to `:2070`,
listed from the bottom).
On `main` that is **41 uses in 29 library files**:
39 into the program and 2 into a library above the user.
By library:
`starting-and-watching-programs` 19,
`fix-packages-after-copying-a-folder` 12,
`parallel-work-within-a-budget` 4,
`text-time-and-log-line-formats` 3,
`safe-file-saving` 2,
`linux-file-and-disk-calls` 1,
and `dependent-version-bump-check` and `talking-to-the-systemd-user-manager` none.
No library's own count can reach zero today:
every library except `dependent-version-bump-check` and `talking-to-the-systemd-user-manager` holds at least one use
that waits for the lift,
for the mover,
for round 10's choice,
or for a decision nobody recorded.
That is why each brief's control is the count of the uses that brief closes,
read from the tree,
and not its library's whole count.

### The twelve uses the two briefs close now

Six of the plan's change 1's rest,
in `starting-and-watching-programs`:

- `process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs:38` and `:45` name
  `commit/scratch_step_look_below.rs` and `commit/scratch_step_stall_decided_once.rs`.
- `process/wait_after_the_stop_saying_the_kernel_holds_it.rs:32`,
  `:121` and `:122` name `commit/scratch_step_look_below.rs` and `commit/scratch_step_held_by_the_kernel.rs`.
- `process/signal_relay_child_published_to_the_handler.rs:169` names `commit/scratch_step_stall_decided_once.rs`.
- `push/child_watch_one_shot_run.rs:242` names `transaction/transaction_git_request_and_reply_types.rs`
  for `ABANDONED_CHILD`.

Seven of the plan's change 3's rest,
over five libraries:

- `safe-file-saving`:
  `foundation/scratch_location.rs:64` names `foundation/wrapper_names_old_and_new.rs`.
- `parallel-work-within-a-budget`:
  `foundation/runtime_probe.rs:54` names `foundation/test_only_switches.rs`.
- `text-time-and-log-line-formats`:
  `foundation/diagnostic_lines_off_the_calling_thread.rs:108` and
  `foundation/notice_stream_that_does_not_hold_its_writer.rs:20` name `service/wait_ceilings.rs` for
  `WARNING_WRITE_CEILING`.
- `starting-and-watching-programs`:
  `push/push_progress.rs:128`,
  `:130` and `:153` name `push/push_deadline_and_patience_settings.rs`,
  `push/push_limit_held_for_an_ordering.rs` and `service/wait_ceilings.rs`.

And the twenty code lines of change 3's rest that write the program's name,
one of its `CLI_GIT_` variable names or one of its message prefixes,
in five libraries:
`safe-file-saving` 5 lines in `foundation/scratch_location.rs`,
`parallel-work-within-a-budget` 1 in `foundation/blocking_job.rs`,
`text-time-and-log-line-formats` 1 in `foundation/diagnostic_lines_off_the_calling_thread.rs`,
`linux-file-and-disk-calls` 2 in `subvolume/fs_btrfs_test_support.rs`,
`starting-and-watching-programs` 11 in `lock/index_lock_holders.rs`,
`push/child_watch_one_shot_run.rs`,
`push/child_watch_output_watched_on_the_runtime.rs`,
`push/child_watch_step_bounds_and_errors.rs`,
`push/stop_cause_and_words.rs` and `push/wait_progress.rs`.
The search behind that count:
`rg --line-number --no-heading 'monochromatic-git-policy-cli|cli-git|CLI_GIT_'` over the library release files,
which prints 25 lines in the crate,
five of them the repair's.

### The uses that wait, and on what

- The lift (step 10),
  decided:
  `ChildOutcome` and `outcome_of`,
  read through `invocation/forwarding.rs` by `process/signal_relay.rs`,
  `process/signal_relay_without_relay.rs`,
  `process/signal_relay_child_published_to_the_handler.rs` and
  `process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs`,
  which the session decided stay there until the lift
  (`package/git-policy/cli/doc/where-each-step-of-the-crate-split-and-source-layout-stands-measured-2026-12-07.md:174`);
  and `copy_file_exclusive`,
  read by `repair/package_repair_tree_clone_placing.rs`,
  which the session decided stays in `worktree_copying/` until its library is lifted
  (`doc/planning/cli-git-source-layout-target-tree.md:7114` to `:7115`).
- The mover's sweep,
  decided:
  `positive_seconds` read by `push/wait_progress.rs`
  (round 6's page:
  closing it needs the folder's file list rewritten in dependency order,
  which step 7 does),
  and `environment_value` read by `foundation/scratch_location.rs`,
  which the session decided moves with the change of that function's signature as a round of its own after the mover
  has run (`:7120` to `:7121`).
- Round 10's choice of libraries,
  decided:
  the repair's program folder,
  `repair/package_repair_relink_hand_over.rs` read by `repair/package_repair.rs`,
  `repair/package_repair_prewarm.rs` and `repair/package_repair_prewarm_job.rs` read by
  `repair/package_repair_cargo.rs` and `repair/package_repair_cargo_one_workspace.rs`,
  `repair/package_repair_relink_notice.rs` read by `repair/package_repair_toolchain_copy_removal.rs`:
  five uses,
  and the plan keeps `repairs_the_service_runs_for_a_new_worktree` a program folder whose crate the owner's reading
  D or E decides.
- The test-folders library (step 9):
  the 98 references a library's sidecar makes of a program file
  (by library:
  `starting-and-watching-programs` 55,
  `fix-packages-after-copying-a-folder` 18,
  `safe-file-saving` 9,
  `text-time-and-log-line-formats` 8,
  `parallel-work-within-a-budget` 8).
  The plan counts these as "Tests that name a higher crate"
  (`doc/planning/cli-git-source-layout-target-tree.md:6861` to `:6880`) and sends them to the test-folders library or
  to the program,
  which is step 9's work;
  no brief here touches them.

### The sixteen uses a decision is owed for, and the question each needs

- `invocation/panic_notice.rs` read by `foundation/blocking_job.rs` and
  `foundation/call_catching_panics_awaiting.rs` (`parallel-work-within-a-budget`) and by
  `repair/package_repair_cargo_concurrent.rs` (the repair).
  One sentence:
  does the expectation of a panic move into `parallel-work-within-a-budget`,
  where the panics are caught,
  does the caller pass a message builder,
  or does the use stay and the plan record it?
  How each works:
  moving `while_panics_are_expected` down makes the library that catches panics own the words of an expected one,
  at the price of the program's panic hook calling it through that library;
  a builder passed in keeps the words in the program but contradicts the plan's "None hands a closure" (`:6514`);
  leaving it keeps the stand-alone test failing.
- `foundation/start_directory.rs` read by `repair/package_repair_cargo_jobs.rs`,
  `repair/package_repair_command_finding_the_program.rs` and `repair/package_repair_request.rs`.
  One sentence:
  does `RepairRequest` carry the start directory the program reads once,
  does the reader move into the repair library,
  or does it move into `safe-file-saving`,
  whose job a directory read is?
  How each works:
  a carried `PathBuf` keeps one reader in the program,
  where the entry already builds `StartDirectory`;
  moving the reader into the repair gives that library a `std::env` read and takes it out of the program's entry;
  moving it to `safe-file-saving` makes the repair use a library the plan already lets it use.
- The repair's own ceilings,
  `REPAIR_TOOL_NOTICE_AFTER`,
  `REPAIR_TOOL_START_CEILING` and `REPAIR_NOTICE_WRITE_CEILING`,
  read by `repair/package_repair_command.rs` and `repair/package_repair_command_words.rs`.
  One sentence:
  do the repair's ceilings travel in on its request,
  or does the repair library hold its own and take the program's numbers as arguments?
  How each works:
  the first leaves one owner of a ceiling in the program and the library naming no program file;
  the second lets the library's own doc measure its ceiling,
  at the price of two places that hold a number.
- The stop of an owned child's tree:
  `push/bounded_push.rs` (`stop_push`,
  `STOP_GRACE`) and `lock/stopped_git_locks.rs` (`LockLedger`) read by
  `process/child_awaited_until_it_exits_or_the_service_is_stopped.rs` and
  `process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs`.
  One sentence:
  does the library stop the child from its own pieces and take the lock sweep as the after-stop value round 4 built,
  as round 6's page suggests,
  or does the caller pass the stop and the ledger?
  How each works:
  the first gives the watcher a stop of its own (`child_watch_clock_marks_and_stopping::stop_process` is that shape)
  and leaves the sweep to the program;
  the second keeps both in the program and threads two more values through every waiter.
  Round 6 names this class and says no change of the plan closes it,
  so a brief here would decide what no record has.
- `service/wait_ceilings.rs`'s `stall_ceiling_of`,
  read by `process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs`.
  One sentence:
  does `Ceilings::of` move to the caller and the wait take two `Duration`s,
  or does the library hold the rule and take both numbers?
  How each works:
  the first keeps one place that decides a ceiling and shortens the library;
  the second lets the library keep its doc of why the held bound is longer.
- `worktree/worktree_path_failure_message.rs`'s `path_failure`,
  read by `worktree/worktree_trash_remove.rs` (`linux-file-and-disk-calls`).
  One sentence:
  does the message move into the library that removes the folder,
  does the caller pass the words,
  or does that file go to the program's folder?
  How each works:
  moving it gives `linux-file-and-disk-calls` a sentence about a failure of its own subject;
  passing the words keeps one message builder in the program;
  moving the file to the program takes a folder-tree removal out of the library the plan gives it to.
- The two uses between libraries,
  which no change of the plan names:
  `foundation/log_lines_appended_without_a_lock.rs` (`text-time-and-log-line-formats`) reads
  `foundation/private_storage.rs` (`safe-file-saving`),
  and `safe-file-saving` reads `text-time-and-log-line-formats` in six files
  (`foundation/private_storage.rs`,
  `scratch_location.rs`,
  `scratch_entry_removal.rs`,
  `path_bytes_in_records.rs`,
  `random_id.rs` and their neighbours),
  so the two libraries name each other and a two-crate loop stands where the plan's graph has none;
  `foundation/work_awaited_within_a_ceiling.rs` (`parallel-work-within-a-budget`) reads
  `foundation/diagnostic_log.rs` (`text-time-and-log-line-formats`),
  a library above it in the plan's order.
  One sentence:
  does a log sink arrive as a value so `safe-file-saving` stops naming `text-time-and-log-line-formats`,
  does the private-file write leave `safe-file-saving` so the loop's other edge goes,
  or do the two become one library,
  which the owner's reading of how many libraries are lifted would have to say?
  How each works:
  a sink passed in breaks the loop at one edge and leaves the other library's names untouched;
  moving `private_storage` up to the program takes the wrapper's own file policy out of the library whose first
  paragraph names saving a file;
  one library for both text and saving makes the loop a folder's and changes which libraries round 10 may lift.
  The same sink answer also settles `parallel`'s use of `diagnostic_log`;
  the alternative there is to record the dependency and put `text-time-and-log-line-formats` below
  `parallel-work-within-a-budget` in the plan's order.

## Every piece of work that got no brief, and why

- `main` meets it,
  so no brief:
  the plan's change 4 (the repair is given the manifest folders,
  `5e5ac9f2ce`) and change 5 (the repair reports its step times,
  `b715178d94`);
  a scan of `main` finds no release file of the repair naming `transaction_git`,
  `transaction_git_awaiting` or `add_timing`:
  `rg --line-number 'transaction_git|add_timing' package/git-policy/cli/src/native/repair/` answers four lines,
  all of them in `repair/package_repair_tests.rs` (`:230`,
  `:660`,
  `:680`,
  `:687`).
- One stated sentence,
  for the project's records rather than for a round:
  "Round 6's page counts six uses in change 1's rest and the tree holds six,
  but they are not the same six:
  `waiting_for_a_step_the_kernel_holds` is a file of the library and not a use of the program,
  and `process/signal_relay_child_published_to_the_handler.rs` names a step record and no line of that page names it."
  It belongs beside the count in `doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`,
  section "What is left,
  and what closing each use needs".
- One stated sentence,
  the same kind,
  for the plan's names checklist:
  "The plan's change 3 checklist counts 45 lines in 18 files at `f44d921e24` and the round-6 page counts 79 in 36;
  the narrower search this report used for the program's name,
  its `CLI_GIT_` variables and its message prefixes finds 25 lines in 14 files on `main`,
  and the broader search that also matches Git,
  LFS and worktree finds 78 in 31."
  It belongs beside the checklist in `doc/planning/cli-git-source-layout-target-tree.md` (`:6545` to `:6546`).
- A decision is owed,
  so no brief:
  the seven questions above,
  each with its options and how each works.
- Work that waits on a running round or a later round rather than on a decision,
  so no brief:
  the lift's items (`ChildOutcome`,
  `outcome_of`,
  `copy_file_exclusive`),
  the mover's items (`positive_seconds`,
  `environment_value`),
  round 10's item (the repair's program folder),
  and the test-folders work (98 sidecar references).
- The repair's five name lines (`repair/package_repair_cargo_lock_names.rs:35`,
  `package_repair_command_words.rs:236`,
  `package_repair_report.rs:296` and `:304`,
  `package_repair_toolchain_copy_removal.rs:420`) stand with the repair's program folder and wait for round 10's
  choice;
  no brief takes them.

## Every recorded decision this report and the briefs quote

- `doc/planning/cli-git-source-layout-target-tree.md`
  - "Plain terms for the watcher.
    `WatchTerms::for_class(ChildClass)` and `grace_for(class, ...)` leave `child_watch_clock_marks_and_stopping`;
    the watcher takes a quiet window,
    a notice grace,
    the quiet window of a connected transfer and the name of the variable that changes the window,
    and the program's `child_class` builds them from its step classes.
    `child_watch` stops naming `ChildClass`,
    `CHILD_WAIT_VARIABLE` and `OBJECT_STEP_CEILING`;
    its callers pass the ceiling and the subject text."
    (`:6520` to `:6529`)
  - "Items that move down into the libraries" and its seven bullets (`:6530` to `:6536`).
  - "Names of the program,
    its variables and its Git commands passed in.
    Every literal in a library file that names the program (`cli-git`),
    a `CLI_GIT_` variable,
    Git,
    LFS or a worktree becomes a value the caller passes in,
    or is reworded so it names the job;
    the constants move to the program."
    (`:6537` to `:6545`)
  - "The program name,
    the scratch folder name and the state folder name become values the caller passes in;
    the constants move to the program."
    (`:1598` to `:1600`)
  - "for every file of a surviving library,
    every use of a file that goes into the program is printed with the item names,
    and the run reports how many there are.
    A surviving library must show none."
    (`:1242` to `:1245`)
  - "It may depend on lower libraries of this split that also pass (crates list their dependencies in `Cargo.toml`,
    never in `uses/`),
    never on anything that goes into the program."
    (`:1305` to `:1308`)
  - "Its job,
    README,
    name and public API mention nothing related to Git" (`:1285` to `:1287`).
  - "The seven changes of "Changes so that a library stands alone",
    one commit each."
    (`:6975` to `:6976`)
  - The session's decisions of 2026-12-07:
    "`copy_file_exclusive` stays in `worktree_copying/` until its library is lifted,
    because moving it now adds two allow-list lines."
    (`:7114` to `:7115`);
    "`environment_value` moves to `foundation/scratch_location.rs` with the change of that function's signature,
    as a round of its own after the mover has run."
    (`:7120` to `:7121`);
    "Which libraries are lifted is decided when round 10 is next."
    (`:7124`)
  - "Tests that name a higher crate" (`:6861` to `:6880`).
  - The dependency graph,
    listed from the bottom (`:2042` to `:2070`).
- `doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`
  - The change 3 bullet (`:253` to `:268`),
    ending "Each is a constant or a variable name that belongs to the program,
    so closing it means the value travels in from the caller".
  - The watcher's step names bullet (`:272` to `:284`),
    ending "These are the program's step records and its one marker word;
    closing them means the value the library watches for arrives as a term or as a value,
    which is the same shape as the after-stop action of round 4."
  - "The stop of an owned child's tree" bullet (`:285` to `:291`).
  - "The repair's program folder" bullet (`:292` to `:301`).
  - "Uses no change of this section names,
    12" bullet (`:302` to `:315`).
  - "Closing them is change 3's remaining work:
    each prefix,
    thread name and variable name becomes a value its caller passes in,
    and the caller is the program."
    (`:377` to `:380`)
  - "The named moves that no longer fitted today's tree" (`:158` onward),
    for the builder in `transaction/transaction_git.rs`.
- `doc/planning/a-hold-placed-for-a-goal-lifts-only-when-a-command-reads-the-goal-as-reached.md`
  - "Round 6 is not finished by the tree either."
    (`:71`)
  - "Each line comes from a predicate read from the tree,
    never from a merge,
    a branch name or a document."
    (`:127` to `:129`)
  - "It fails closed.
    Each predicate prints how many files it read,
    and a predicate that read none,
    or whose tool failed,
    is red."
    (`:135` to `:141`)
  - "Corrections after the measuring round ended (2026-12-07T19:51:43-05:00)" (`:224`),
    where the 74 code lines in 27 files is recorded.
  - "The hold is tied to that command" (its own section),
    for the hold this work is on the path of.
- `package/git-policy/cli/doc/where-each-step-of-the-crate-split-and-source-layout-stands-measured-2026-12-07.md`
  - "`ChildOutcome` and `outcome_of` stay in `invocation/forwarding.rs:66` and `:179` until the lift;"
    (`:174`)
- `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`
  - "The loops and mutual uses that exist today go on an allow-list that may only shrink,"
    (`:20`)
- `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
  - Section "Demanding work goes to rented machines,
    the firewall is opened beforehand,
    and paused rounds resume by search",
    which both briefs quote.
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`
  - Section "The size budget,
    and cutting as you go" (`:2963`).
  - Section "One round's check,
    clippy and tests run on a rented machine" (`:1781`).
  - Section "A guard over part of the tree states its scope,
    its excuses and its anchor".
- `doc/planning/cli-git-source-layout-groups.json`,
  `after_the_reformat.placement_rules.split_from`:
  "A module added since then joins the target of the placed module in its own folder whose name is its longest prefix
  on an underscore boundary."

## Where a decision is older than the code it speaks of

- `doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`'s counts are older than `main`:
  "56 uses in 28 files" and "51 uses in 23 files" (`:206`,
  `:250`) against this round's 41 in 29,
  and its per-class lists name files that were split or renamed since
  (`push_deadline_advice`,
  `push_minimum_rate`,
  `stop_cause_and_words.rs` with `push_progress.rs`'s uses).
  Its classes stand as classes;
  their numbers do not.
- The same page's change 1 bullet counts six uses;
  `main` holds six too,
  but one of them
  (`waiting_for_a_step_the_kernel_holds`) is a library file and not a use,
  and one file
  (`process/signal_relay_child_published_to_the_handler.rs`) holds a use the page does not name.
- The plan's change 3 checklist counts "45 lines in 18 files" (`:6545` to `:6546`) at `f44d921e24`;
  the tree holds 25 lines of the program's name by the narrower search and 78 by the broader one.
- The plan's change 3 says the program's `child_class` builds the watcher's terms (`:6525`);
  round 6's page records that the builder stands in `transaction/transaction_git.rs` because of the
  `rust/file-order-in-folder` rule (`:158` onward).
  The code is newer and no brief moves the builder back.
- The plan's change 2 names moves of `ChildOutcome`,
  `outcome_of`,
  `positive_seconds` and `environment_value`
  (`:6530` to `:6536`);
  all four were built and refused,
  and the session's decisions of 2026-12-07
  (`:7114` to `:7124`,
  and the measuring page `:174`) keep the items where they are.
  No brief undoes one.
- The plan's dependency graph (`:2042` to `:2070`) has no cycle and no use of a program file from a library;
  the tree holds a two-library loop (`text-time-and-log-line-formats` and `safe-file-saving`) and one use of a higher
  library (`parallel-work-within-a-budget` reading `text-time-and-log-line-formats`).
  That graph was printed on 2026-11-07 and the code has grown since.
- The plan's method check ("A surviving library must show none",
  `:1245`) is older than the ZFS route and the repair's splits,
  which have added uses since it ran;
  the numbers of that section are older,
  the requirement is not.

## What I could not judge by reading

- Whether my path resolution sees every use the compiler sees.
  It resolves `crate::`,
  `super::`,
  `self::` and `git_policy_cli::` paths through the module tree and the inline `mod x { }` stack,
  and it reads the entries of a `::{ ... }` list,
  but a path built by a macro,
  a `#[path]` module
  whose declared name differs from the file's name,
  or a `use` re-exported through a facade is resolved by the longest file-backed prefix only.
  940 references (40 distinct paths) resolved to no module and were dropped.
  A round that needs the compiler's own answer has to read it from `cargo check`,
  which this round may not run.
- Whether `signal_relay_child_published_to_the_handler.rs`'s placement by the split rule is what the session will keep:
  the plan's file table has no row for it,
  and the rule places it with `signal_relay.rs`.
  The brief says so and tells the round to confirm it.
- Whether the two library uses above (the loop and the use of a higher library) are defects to fix or a dependency the
  plan's graph is to record:
  no record says which,
  which is why they are a question and not a brief.
- Whether the repair library will be lifted,
  which decides whether its five name lines and its 12 uses owe anything:
  the session decided to decide that at round 10 (`:7124`).
- Whether the re-export round's rewrite and these two rounds will meet on the same lines of
  `foundation/scratch_location.rs`,
  `push/push_progress.rs` and `lock/index_lock_holders.rs`:
  those three hold `pub use` statements today and that round is removing them.
  Both briefs name the three files and tell the round to merge and keep both intents.
- The linter's own view of any of it:
  I ran no linter (I changed no file of the tree) and the layout allow lists are read only by it.
- Whether these two briefs are the right cut of the work:
  no other model vendor reviewed this report,
  so the reading
  that it rests on (the twelve uses of change 1's rest and change 3's rest decided,
  the rest waiting or owed a decision) is mine alone,
  checked only by the scripts in this folder.

## Seen on the way

- `push/push_progress.rs` holds a `pub use` and is therefore one of the 235 files under `src/native/` outside an index
  that re-export a name (`rg -l '^pub use ' --glob '*.rs' package/git-policy/cli/src/native | grep -v '/mod\.rs$' |
  grep -v 'native/lib\.rs$' | wc -l`),
  which the running re-export round rewrites;
  the second brief changes that file
  and says so.
- `lock/index_lock_holders.rs` holds three `pub use` statements and the second brief changes it;
  the same note applies.
- The plan's file table has no row for `process/signal_relay_child_published_to_the_handler.rs`;
  the split rule places it,
  and the first brief says so rather than citing a row that does not exist.
- One unmerged branch walk over the eight paths of the two briefs
  (`git log --remotes --not origin/main --format='%h %D %s' -- <paths>`) lists the re-export round's own two commits
  (`ecbcaf9784`,
  `2f74e17c9d`) and some thirty older wrapper branches,
  most of them merges of `main` into a branch
  that never merged;
  none of them is a round named in the running list above.

## What the split's command counts on `main`

Added by the coordinating session at 2026-12-07T21:53:33-05:00.
The command that says whether the split is finished reached `main` in `9ffd1b1a2e`
(`mise run //package/git-policy/cli:split:left`).
Its line for the round this page is about reads not done,
and counts more than this report's 41 uses.
The whole list behind the line was printed by calling the command's own functions
(`print-the-whole-list.ts`,
in `the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-the-scripts-behind-every-count.txt`)
and is kept in `the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-every-path-the-split-command-counts-for-round-5.json`.
It was taken after the row of `shell_quote` moved to `fix-packages-after-copying-a-folder`.

- The command read 262 files the plan places in a lifted library.
  322 `crate::` paths in them name a file of the program,
  and 3 paths cannot be placed.
- By library:
`starting-and-watching-programs` 199,
`fix-packages-after-copying-a-folder` 98,
`parallel-work-within-a-budget` 21,
`dependent-version-bump-check` 4.
- 218 of the 322 stand in a test,
  a fixture or a test-support file
  (a path that matches `_tests?\.rs$`,
  `_test_support` or `fixture`),
  and 104 in other files.
- 266 name a file the plan places in the program,
  and 56 name a file placed under a crate name that folds into the program.
- The files named most:
  `test_support` 131,
  `diagnostic_log` 27,
  `wait_ceilings` 22,
  `scratch_step_look_below` 12,
  `start_directory` 12,
  `js_text` 8,
  `bounded_push` 8,
  `transaction_git` 7,
  `forwarding` 7,
  `plain_file` 7,
  `child_class` 5,
  `push_deadline_and_patience_settings` 5.

Why the count is larger than 41:
the report counted uses in files outside tests under the eight library names of the planning data,
and counted a library's sidecar references apart;
the command counts every path in every file placed in one of the five lifted libraries,
test files included,
and counts a file of a folded name as the program.

What the count leaves out,
stated by the round that wrote the briefs of the test-folders library
(`the-test-folders-library-of-split-round-10-what-the-tree-holds-and-its-five-briefs-measured-2026-12-07.md`)
and recorded here at 2026-12-07T22:32:50-05:00:
the reading counts `crate::` paths only.
Six of the ten lines in that library's 40 files that name the program are `super::` paths,
so the line for round 5 could read done while those six stand.
The same holds for a sidecar it cannot place.
A round on the command's own reading is owed for both;
until it merges,
the line for round 5 is read with this sentence beside it.

What closes each part is in `doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 5's rest:
what the split's command counts,
and what closes each part".
