# The briefs for the rest of round 5, and the parts of the list no brief takes

## What the coordinating session did with this report

Unapproved and non-final.
A read-only round wrote this report on the night of 2026-12-07;
the coordinating session copied it here at the clock reading 2026-12-07T23:27:44-05:00,
without its section on the state of the machine,
with home paths shortened.

- The round's five questions are decided in `doc/planning/cli-git-source-layout-target-tree.md`,
  section "Round 5's rest:
  five questions of the round that wrote its briefs,
  decided,
  and the rows measured" (commit `b8bb7d1324`).
- Of its five briefs,
  the one on the standard library and `serde_json` is queued,
  and the other four are written and wait for the rounds they name.
- Where this report names a file under `keep/`,
  the round's measurements and its five searches stand beside this page,
  under this page's name with a suffix;
  its briefs were left to expire with the round's scratch folder.

Unapproved and non-final:
the owner declares completion.
Written by a read-only round on 2026-12-07,
from `main` as its worktree holds it:
worktree
`.claude/worktrees/pi-survey-briefs-for-close-the-uses-that-keep-the-wrapper-s-libraries-from-standing-alone-split-round-of-2026-12-07-night`,
branch `docs/survey-briefs-for-close-the-uses-that-keep-the-wrapper-s-libraries-from-standing-alone-split-round-of-2026-12-07-night`,
`HEAD` `c6f34e4d0d`.
This round changed no file of the repository,
committed nothing,
built nothing,
ran no `cargo`,
no `mise run`,
no container and no guest,
and started no process.
Its scratch folder holds `keep/briefs.json`,
this report,
`keep/measurements.txt` (the commands behind every count below),
`make_briefs.py`,
`byfile.py` and `check_quotes.py`.

## The briefs, each in two lines

Each is `kind` `wrapper-rented`,
`branch_type` `refactor`,
and sized `fix with a control`:
a real run met each state (the split's command counts it on `main`,
and a round measured it),
and what is lost is the lift of round 11 and the session's hold.

- `git-policy-cli-a-lifted-library-logs-through-tracing-and-the-program-installs-the-output-layer-keeping-todays-line-and-masking`
  Its one thing:
  no release file placed in a lifted library names `diagnostic_log` or the program's `service_error!`,
  every such file says its lines through `tracing`,
  and the program installs one output layer that keeps today's line,
  today's URL masking and today's write off the calling thread.
  It takes 26 paths off the list,
  plus the 2 unplaceable `service_error!` ones.
  It waits for the watcher round,
  the ceilings round and the re-export round.
- `git-policy-cli-a-lifted-library-trims-parses-and-writes-json-with-the-standard-library-and-serde-json`
  Its one thing:
  the four process readers take `str::trim`,
  `str::parse` and `serde_json`,
  and name neither `js_text` nor `json_record`.
  It takes 10 paths off the list and waits for nothing.
- `git-policy-cli-a-lifted-library-saves-files-through-the-published-calls-and-keeps-no-file-saving-glue-of-the-program`
  Its one thing:
  the seven release files of a lifted library that save,
  read or replace a file do it through the published calls the verdict names,
  and name none of `plain_file`,
  `rename_that_never_replaces` or `private_storage`.
  It takes 11 paths off the list and waits for the tracing round and the re-export round.
- `git-policy-cli-the-repair-takes-its-start-directory-and-three-ceilings-from-the-program-on-its-request`
  Its one thing:
  `RepairEnvironment` carries the start directory as a plain path and the three ceilings as values the
  program fills once,
  and the repair reads no directory itself.
  It takes 7 paths off the list and waits for the re-export round.
- `git-policy-cli-the-wait-in-a-lifted-library-takes-two-durations-and-stops-an-owned-child-with-the-lock-sweep`
  Its one thing:
  the child wait of `starting-and-watching-programs` takes the library's own stop with the caller's after-stop value,
  and takes the two durations of its stall bound.
  It takes 5 paths off the list,
  with a sixth (`STOP_GRACE`) going with the re-export round,
  and it waits for the watcher round,
  the tracing round (which changes the same log lines of
  `push/child_watch_clock_marks_and_stopping.rs`) and the re-export round.

### Why two decisions travel in one brief, twice

The session's list of what is owed names seven parts outside test files.
Five of them became briefs,
and two of the five carry a pair:

- the repair's start directory and its three ceilings are the fields of one value,
  `RepairEnvironment`
  (`src/native/repair/package_repair_request.rs:243` to `:260`),
  filled at one place (`:272` to `:286`),
  and the same six files change for both.
  Splitting them makes two rounds that both write `package_repair_request.rs` and `package_repair_command.rs`,
  so the second would wait for the first and both would change one interface twice;
- the stop of an owned child's tree and the two durations of the stall bound are the two halves of the same wait,
  in `process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs` and its neighbour,
  and the same four files change
  for both.
  Split,
  the second would wait for the first.

So each pair is one thing about one interface,
and each brief says so in its own one-thing sentence rather than leaving a reader to find two tasks.
A reader who wants them apart can split either brief at the seam this section names,
at the cost of one round's serialization on the same files.

## The list, and what every part of it closes

`mise run //package/git-policy/cli:split:left` reads round 5 as not done on `main`:
322 `crate::` paths in 262 files the plan places in a lifted library name a file of the program,
and 3 paths cannot be placed.
218 of the 322 stand in a test,
a fixture or a test-support file,
which round 10 (task 986) closes and this round gives no brief.
The other 104,
and what closes each:

- 10 by the round already running,
  `git-policy-cli-the-watcher-takes-its-step-records-...`:
  the 9 `scratch_step_*` paths and the `transaction_git_request_and_reply_types` one.
- 4 by the round already written,
  `git-policy-cli-the-program-s-ceilings-and-its-name-...`:
  `push_deadline`,
  `push_limit_held_for_an_ordering`,
  `wait_ceilings::CONNECTED_PUSH_QUIET_WINDOW` and `test_only_switches::value_in`.
- 5 by the round now running that removes the re-exports outside index files.
  Two of the named items are not the program's at all:
  `while_panics_are_expected` is defined in `foundation/call_catching_panics.rs:62`,
  a library file,
  and re-exported by `invocation/panic_notice.rs:32`,
  which the four library files name;
  and `bounded_push::STOP_GRACE` is a re-export of `push/child_watch_clock_marks_and_stopping::STOP_GRACE`,
  the library's own constant.
  Re-pointing each use at its defining module takes all 5 off the list with no further work.
- 8 kept by a recorded decision:
  `forwarding`'s `ChildOutcome` and `outcome_of` (6) and `positive_seconds` (1),
  which the session decided stay where they are until the lift and until the mover's sweep of `push/`,
  and `worktree_copy_stage::copy_file_exclusive` (1),
  which stays in `worktree_copying/` until its library is lifted.
- 59 by this round's five briefs,
  26 + 10 + 11 + 7 + 5.
- 18 no brief of mine closes yet:
  2 the data already places but the reading mis-places,
  1 a row the written round's file list omits,
  and 15 that wait on a question.
  Each has its reason below.

The 104 add up.
`child_class` and `hexadecimal_of_bytes`,
both of them modules on the session's list of modules named outside a test,
name no path outside a test file at all.

## Every piece of work that got no brief, and why

`main` meets it,
so one line and no brief:

- `child_class` and `hexadecimal_of_bytes`:
  no release file placed in a lifted library names either of them outside a test file,
  so nothing is owed outside round 10.
- The 4 `panic_notice` paths and the `STOP_GRACE` path:
  each names a library item through a program file's `pub use`,
  and the re-export round that is running now deletes that line and re-points the use.
  No change is owed beyond it.
- Two decisions the plan already carries are already true in the tree,
  in another shape:
  the round-5 decision says `while_panics_are_expected` "moves into `parallel-work-within-a-budget`,
  where the panics are caught" (`doc/planning/cli-git-source-layout-target-tree.md:7233` to `:7237`),
  and it is already defined there;
  only the program's re-export makes the library's path go through the program.
  The other,
  `STOP_GRACE`,
  is already in the library.

Kept by a recorded decision,
so no brief:

- `forwarding`'s `ChildOutcome` and `outcome_of` (6 paths):
  the session decided on 2026-12-07 that the items stay in `invocation/forwarding.rs` until the lift
  (`package/git-policy/cli/doc/where-each-step-of-the-crate-split-and-source-layout-stands-measured-2026-12-07.md`,
  step 5's change 2,
  and the plan's section "How round 7 runs").
- `positive_seconds` (1 path):
  it stays in `push/push_deadline_and_patience_settings.rs` until the mover's sweep
  rewrites `push/`'s file list (the same record).
- `worktree_copy_stage::copy_file_exclusive` (1 path):
  it stays in `worktree_copying/` until its library is lifted
  (`doc/planning/cli-git-source-layout-target-tree.md:7114` to `:7115`).

The data places it and the reading cannot reach the row,
so no brief:
the answer is data,
not a round of Rust.

- `holder_scan_evidence` (2 paths).
  The session's row already exists and puts the file in the library:
  `package/git-policy/cli/layout-placement/decided/native__lock.json` says `starting-and-watching-programs`,
  folder `which_programs_are_running_and_since_when`.
  The split's command does not reach it.
  Its split rule takes the longest module name the plan places that is a start
  of this file's name on an underscore boundary,
  over every module the plan knows rather than over the file's own source folder,
  and the plan places a ZFS module called `holder_scan`
  (`doc/planning/cli-git-source-layout-groups.json`,
  `after_the_reformat.placements.holder_scan`,
  crate `cli`).
  So `holder_scan_evidence` is placed from that name at the second source of the reading,
  and the decided row,
  which is the fourth and last,
  is never read.
  The reading's own file says the limitation in its words:
  "The planning data keys its rows by module name and says nothing about the source folder,
  so this is the rule as the names answer it,
  over every module the plan knows" (`package/git-policy/cli/bin/the-crate-split-rounds-left-placement-rules.ts`,
  the `splitFrom` doc comment).
  A real run met this state:
  the command printed `cli` for a file the session's row places in the library.
  What is lost when it stands:
  a mover that follows the reading would put the file in
  `finding_who_holds_a_zfs_clone_folder` and the session's row would be dead data.
  The cheapest safe change is one restriction in `splitFrom` (the placed module must stand in the file's own source
  folder) and one case in
  `package/git-policy/cli/bin/the-crate-split-rounds-left-read-from-the-tree.unit.test.ts` that is red on today's
  reading.
  That is a round of its own,
  or a step of the mover round now running;
  this round briefs neither,
  because the
  session's own instruction is that a placement question is named to the session rather than sent to a wrapper round.

A decision is owed,
so no brief,
each with its options and how each works:

- `lock_holder_records::note_child_started` (2 paths:
  `push/child_watch_one_shot_run.rs:225` and `push/child_watch_output_watched_on_the_runtime.rs:252`,
  both files the ceilings round changes).
  The watcher starts the child,
  and the note must be written before the child's id can reach a client that ends it
  (the reason is written beside the call,
  and issue 6535 is the failure it prevents).
  How the watcher stops naming the program's lock folder is open.
  Option A,
  the watcher hands the start back:
  its start returns the child it started and the caller notes it before the watcher publishes the id or waits.
  This is the decided rule's own shape ("hands back what happened"),
  and it costs a split of the start into two calls at four sites.
  Option B,
  the caller hands a note-taking value in,
  an `Arc<dyn NoteTheChild>` beside the `Arc<dyn AfterTheStop>` the library already takes:
  the note stays where it is today and the order issue 6535 records is kept,
  at the price of one more trait object on every started step.
  Option C,
  the record names a child only once the stop or the end has happened:
  no interface change,
  and it loses what the note is for,
  since a lock a running child holds stops being explainable.
  Ranking:
  B > A > C,
  because B keeps the one order a real defect fixed and adds nothing to a path that already takes one trait object,
  while A moves the start of every watched step and C loses the note's purpose.
- `proc_fd_holder_scan` (1 path,
  and two calls behind it:
  `lock/index_lock_holders.rs:102` and `:133` call
  `scan_proc_fd_holders_until` and `scan_proc_fd_holders` through the `pub use` at `:51`).
  The library's "programs holding a file open" folder drives the program's scan of every process.
  Option A,
  the file's row moves into `starting-and-watching-programs`,
  folder `which_programs_are_running_and_since_when`,
  beside `holder_scan_evidence`,
  whose row is already there:
  the scan is a process fact like the evidence it produces,
  the program uses it from the library,
  and the cost is a `/proc` walk in a lifted library.
  Option B,
  the scan stays in the program and the library takes the evidence its caller gathered:
  the library's own folder stops being the thing that walks `/proc`,
  and every caller must walk it.
  Option C,
  the library takes the scan as a plain function value:
  no row changes,
  and every caller must name a scanner.
  Ranking:
  A > C > B,
  because A keeps the job in the folder named for it and costs only a row,
  while B moves the job out of the folder that is named for it.
- `path_bytes_in_records::hex_of_path` (`repair/package_repair_cargo_lock_names.rs:23`,
  used at `:64`).
  A decision does reach this one and its remedy does not fit the tree.
  The section "Round 5's rest:
  what the split's command counts,
  and what closes each part" names `path_bytes_in_records` among the 12 and says
  "The published calls the verdict for `safe-file-saving` names close them"
  (`doc/planning/cli-git-source-layout-target-tree.md:7364` to `:7372`),
  and no published call gives the hex of a path's bytes:
  the encoding is the program's record format (`path_bytes_in_records.rs:70`,
  `hex_of_bytes`).
  So the question is not who owns the path but what closes the use.
  Option A,
  the row moves to `fix-packages-after-copying-a-folder`,
  as the session did for `shell_quote`
  (`:7373` to `:7382`):
  no Rust changes,
  the program uses the helper from the library,
  and the cost is a record format living in a library whose name says file saving.
  Option B,
  the library takes the encoded name its caller builds:
  honest names,
  one interface change at two call sites.
  Option C,
  the library keeps its own copy:
  no interface change,
  and two implementations of one encoding.
  Ranking:
  A > B > C,
  because A is data only,
  and the session has already accepted that answer once for `shell_quote`.
- Two helpers of a folding crate that no decision names,
  and one lifted library reads:
  `standard_error_descriptor::StandardErrorDescriptor`
  (`package_repair_command_words.rs:25`,
  used at `:211`) and
  `shown_so_it_cannot_rewrite_the_line` (`process/step_output_held_open_by_a_program_the_step_started.rs:20`,
  used at `:119`).
  Both are used by the program as well,
  neither is a log line,
  a text operation or a file-saving call,
  so neither the tracing decision nor the `js_text`/`json_record` decision reaches them,
  and the fixture round's decisions do not name them either.
  Option A,
  each row moves to the one lifted library that reads it,
  as `shell_quote` did:
  no Rust changes,
  and the cost is a row whose crate name no longer says the job.
  Option B,
  each library takes the value its caller builds,
  the descriptor and the shown process text:
  honest names,
  at the price of two interface changes.
  Option C,
  each library keeps its own copy:
  no interface change,
  and two implementations of one rule.
  Ranking:
  A > B > C,
  because A is data only.
- The repair's program folder (9 paths):
  `package_repair_prewarm` (2),
  `package_repair_prewarm_job` (4),
  `package_repair_relink_notice` (2) and `package_repair_relink_hand_over` (1).
  The round-6 page says the plan keeps `repairs_the_service_runs_for_a_new_worktree` a program folder and that the
  choice of libraries decides which crate owns it,
  so no change of that section closes these
  (`doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md:292` to `:301`).
  Option A,
  split and move:
  the pure parts (`PrewarmEntry`,
  `encode`,
  `decode`,
  `object_name_of`,
  `item_of`,
  the staging job and the relink notice) get rows in `fix-packages-after-copying-a-folder`,
  and the service-facing parts
  (`hand_over_to_the_service`,
  `package_repair_relink_hand_over`) stay in the program.
  That needs the new files' rows from a round that changes no Rust,
  then a round of Rust.
  Option B,
  the library takes the values its caller builds,
  the entries,
  the staging folder and the notice folder:
  a bigger request,
  no move.
  Option C,
  leave the folder as it is until the lift:
  nothing now,
  and the library cannot stand alone until then.
  Ranking:
  A > C > B,
  because A puts the repair's own work in the repair's library,
  C is what the record says today,
  and B grows the request that the four-decision brief above is already changing.

One stated sentence,
for the project's record rather than for a round,
and it belongs in the plan's section "Round 5's rest:
what the split's command counts,
and what closes each part",
beside the bullet that says
"for what those leave,
by briefs a brief-writing round writes from the list":

> Of the 104 paths of round 5's list that stand outside a test file,
> 10 belong to the round running the watcher's
> records,
> 4 to the round already written for the ceilings and the program's name,
> 5 to the re-export round,
> 8 to a
> recorded decision,
> 59 to five briefs written on 2026-12-07,
> 2 to a placement the reading mis-places,
> 1 to a row a
> written brief's file list omits,
> and 15 to a question that is open.

Nothing is lost by leaving it unwritten,
since every count above is in `keep/measurements.txt` and in this report;
the sentence is what the next round would otherwise have to recompute.

One row is brief 2's,
and its file list does not say so:

- `test_only_switches::text` in `foundation/the_build_of_the_process_runtime.rs:107` (1 path).
  The written round's task says no release file of `parallel-work-within-a-budget` names a program file,
  and its step 3 closes `test_only_switches::value_in`;
  its `files` list holds 13 files and not this one.
  The cheapest repair is one line in that brief,
  before it starts:
  add `src/native/foundation/the_build_of_the_process_runtime.rs` to its `files` and name the read in its step 3.
  No new round is worth one line,
  and this round writes none.

## Every recorded decision this report and the briefs quote

- `doc/planning/cli-git-source-layout-target-tree.md`
  - The owner's answer of 2026-11-07T11:05:21-05:00 on how a library writes log lines (`:172` to `:175`).
  - The owner's answer of the same dialog on text identical to JavaScript output (`:200` to `:204`).
  - The crate split's method and its check,
    "with no use of a program file by a library file and no loop" (`:1242` to `:1245`).
  - The after-stop action of "The call changes,
    as signatures" (`:6473` to `:6483`).
  - The rule the decisions of 2026-12-07 follow,
    "a library takes what it needs from the program as a value its caller hands it,
    and hands back what happened,
    and it takes no closure" (`:7229` to `:7231`).
  - The five decisions of the section "Round 5's rest:
    the uses no change of the plan names,
    decided":
    the expectation of a panic (`:7233` to `:7237`),
    the start directory (`:7238` to `:7239`),
    the three ceilings
    (`:7240` to `:7242`),
    the stop of an owned child's tree (`:7243` to `:7244`) and the stall ceiling's two durations
    (`:7245` to `:7246`).
  - The placement of `copy_file_exclusive` until the lift (`:7114` to `:7115`).
  - The section "Round 5's rest:
    what the split's command counts,
    and what closes each part" (`:7330` to `:7394`),
    its count of 322 paths in 262 files,
    its 27 `diagnostic_log` paths,
    its 10,
    its 12,
    its `shell_quote` bullet,
    and its closing sentence that a brief-writing round writes the briefs from the list.
  - The section "Which libraries are lifted" (`:7316` to `:7325`),
    which names the four lifted libraries,
    the four that fold,
    and the tracing answer.
  - The sentence that closes the section on what closes each part,
    "A brief-writing round takes the list and writes one
    brief for each part that shares no file with another" (`:7394`),
    and the bullet before it that leaves the paths outside a test to the two written briefs,
    the five decisions and "for what those leave,
    by briefs a brief-writing round writes from the list" (`:7385` to `:7392`).
- `doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`
  - "What is left,
    and what closing each use needs":
    the stop of an owned child's tree,
    2 uses,
    with "`child_watch_clock_marks_and_stopping::stop_process` is that shape" (`:285` to `:291`);
    the repair's program folder,
    9 uses (`:292` to `:301`);
    and the 12 uses no change closes (`:302` to `:317`).
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`
  - "The size budget,
    and cutting as you go" (`:2963` onward),
    the owner's budget of about 500,000 lines of Rust outside test files,
    and the report a change owes.
  - "One round's check,
    clippy and tests run on a rented machine" (`:1781` onward),
    that one build holds 2.6 to 4.8 GiB
    and a round keeps one machine at a time.
- `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Demanding work goes to rented machines,
  the firewall is opened beforehand,
  and paused rounds resume by search":
  why every brief here is `wrapper-rented`.
- `doc/decision/rust-dependency-catalog.md`,
  "Crate manifests":
  "`file-enforcer` renders a generated `[workspace.dependencies]` table in each crate holding the catalog entries it
  uses",
  which is how the tracing brief adds its dependency.
- `package/git-policy/cli/src/native/foundation/diagnostic_lines_off_the_calling_thread.rs:1` to `:33`,
  the record of why a diagnostic line is written off the calling thread,
  and issue 6476 that a commit at its process limit failed saying nothing.
- `package/git-policy/cli/src/native/foundation/start_directory.rs:1` to `:20`,
  why a library must not read the process's directory.

## Where a decision is older than the code it speaks of

- The plan's `:7338` counts "322 `crate::` paths in 262 files",
  which is today's reading and not older.
  Its `:7354` says "27 paths name `diagnostic_log`";
  the list holds 27 `diagnostic_log` paths of which 26 stand outside
  a test file and one in `process/step_output_read_whole_through_pipes_tests.rs`.
  Both numbers are right about their own question,
  and a round that quotes one must say which.
- `:7364` counts "12 paths name `plain_file`,
  `rename_that_never_replaces`,
  `private_storage` or `path_bytes_in_records`" and one decision closes all four.
  The tree says three of them are file saving and the fourth,
  `path_bytes_in_records::hex_of_path`,
  is a record format the published calls have no form of.
  The brief for the eleven takes the three,
  and the twelfth is named in the question above.
- The verdict's "48 lines" for `rename_that_never_replaces` is older than the file:
  `src/native/foundation/rename_that_never_replaces.rs` is 183 lines,
  and `rename_noreplace` already stands in `foundation/private_storage.rs:277`.
- `:7246` says the wait "takes two durations";
  `stall_ceiling_of` is the rule that picks one,
  and the program still calls it at `commit/native_commit_waiting_notice_watch.rs:267`.
  The rule stays;
  only the wait changes.
- The round-6 page's 12 uses "no change closes" (`:302` to `:317`) are older than the running rounds in two ways:
  3 of its `panic_notice` uses leave with the re-export round,
  and its `wait_ceilings` count of 3 in the repair is now the three a decision of 2026-12-07 closes.
- The owner's answer of 2026-11-07 says the program "keeps today's line format and the URL credential masking in that
  output layer" (`:174`),
  and the code that does it is newer and elsewhere:
  `crate::lfs::lfs_output_mask::mask_url_secrets_text`,
  through `foundation/the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote.rs:110`.

## What I could not judge by reading

- Whether routing the two `service_error!` lines through the tracing output layer keeps them where a person meets them
  today.
  They are error-priority entries of the service's journal
  (`src/native/service/service_timing_log_entry.rs:217`,
  `crate::service::service_timing::log_entry`),
  not lines of standard error,
  and whether the output layer can hold two destinations is a design the records do not settle.
  The brief tells the round to keep the route and to say what it did;
  a reader who wants it settled should read
  `src/native/service/journald_native_the_sink.rs` and `foundation/lines_written_by_a_thread.rs` beside each other,
  which I did not do.
- Whether `str::trim` preserves every reading the four text call sites make.
  The two sets differ on `U+FEFF` and `U+0085`,
  and whether an index lock's text or a process's start time can carry either depends on what Git writes
  into those files,
  which I did not measure.
  The brief makes the round list its readers before changing them.
- Whether `plain_file`'s readers can be replaced by `tokio::fs` one for one.
  Two of the eleven run on the blocking pool today and the crate's tokio plan moves waits onto the runtime step by step
  (`doc/planning/git-policy-cli-full-tokio.md`).
  A reader that moves onto `tokio::fs` inside a blocking job may need the runtime where it had none;
  the brief lets the round choose per site and asks it to say what it took,
  and a real answer needs a build.
- Whether the three placement questions have one answer between them.
  I read each file's users but did not measure what a move would do to the two allow lists,
  which is what makes a move admissible under `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`.
  That measurement belongs to the round that makes the move.
- Whether the repair's prewarm and relink modules can move down without a loop between
  `fix-packages-after-copying-a-folder` and the program.
  `package_repair_prewarm.rs` reads three `landing::service_*` modules,
  so it cannot move whole;
  `package_repair_prewarm_job*` reads only foundation and repair files,
  so it might.
  I did not read the whole of `package_repair_relink_hand_over.rs` (392 lines) and will not guess its answer.
- The counts of the split's command are the command's own,
  read from its kept list;
  I did not run `mise run //package/git-policy/cli:split:left`,
  which the round's rules forbid here.
  A number that differs on the day a brief starts is the tree's to win,
  and every brief says so.

## Seen on the way

- `docs/how-to-write-this-packages-code-and-tests.md` does not exist;
  the guide is `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`.
  One of this round's own drafts said `docs/`,
  which a reader would have followed into nothing.
- `layout-placement/README.md` says "A file neither the rows nor these rules place has a row in `decided/`",
  and `native/lock/holder_scan_evidence.rs` has a row there while a rule also places it,
  which is the same defect as the one above seen from the data's side.
