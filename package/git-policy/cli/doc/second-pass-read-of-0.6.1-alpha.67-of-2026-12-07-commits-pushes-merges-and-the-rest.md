# The second-pass read of the Git wrapper's 0.6.1-alpha.67: commits, pushes, merges and the rest

Second pass (same vendor),
not an independent review;
unapproved and non-final

FINDINGS:
0 High,
1 Medium,
8 Low

Reader:
a Claude Sonnet agent of the coordinating session's own vendor,
read-only,
2026-12-07.
Paths are relative to `package/git-policy/cli`,
except `doc/planning/...` and `doc/troubleshooting/...`,
which are the repository's own folders.
Line numbers are lines of the file as the alpha.67 tag holds it,
read from a `git archive` export.
"Read" means I opened the lines cited;
"reasoned" means I derived it from lines I read and did not run it.
I built nothing,
ran no test,
and ran no binary of this repository,
not even with `--version`.
I called Git only as `/usr/bin/git`,
and I wrote only in my scratch folder.

## Tags and merges read, and how I know each thing

- Tags,
  by `rev-parse <tag>^{commit}`:
  alpha.65 is `0b2d264621`,
  alpha.66 is `c4184092c7`,
  alpha.67 is `287ba7dd4d`.
- Size,
  by `git diff --shortstat` from the alpha.65 tag to the alpha.67 tag over the package folder:
  60 files,
  4688 insertions,
  268 deletions.
- `git log --merges --first-parent <alpha.65>..<alpha.67> -- package/git-policy/cli` lists five merges:
  - `adc0c8d16a` (2026-12-07T01:44:23-05:00),
    the stops-table control (in alpha.66).
  - `b2563ed7f3` (2026-12-07T03:57:09-05:00),
    a resumed removal's publish stop and quoted slots (in alpha.66).
  - `251df3f209` (2026-12-07T04:47:52-05:00),
    the stuck-write notice (in alpha.66).
  - `05aea27e36` (2026-12-07T06:35:56-05:00),
    the repair reports its step times (in alpha.67).
  - `96625da5c5` (2026-12-07T07:26:01-05:00),
    `doctor` prints the checkout record (in alpha.67).
  The list is in `keep/merges-first-parent-list.txt`,
    and every message is in `keep/merge-messages/<hash>.txt`.
- I read all five messages whole.
  `b2563ed7f3` and `adc0c8d16a` change the removal's sentences and a process test,
  which are the other reader's,
  so I read their messages and not their code
  (one exception:
  the ledger hunk of `src/native/source_guard/every_printed_command_ends_its_options_first_tests.rs`).
- The two exports are in `alpha65/` and `alpha67/` of the scratch folder.
- `git diff --name-only` over the range touches only these source folders:
  `service` (3 files),
  `repair` (11),
  `health` (10),
  `machine_route_facts` (8),
  `worktree_clone_removal_proof_and_plan` (7),
  `worktree_clone_forced_removal` (2),
  `worktree_clone_mount_handler` (2),
  `source_guard` (2),
  `worktree_copying` (1),
  `worktree_clone_add_route` (1),
  `binary` (1),
  and one TypeScript line under `e2e/step-19-guest-arms`.
  `git diff --stat` over `landing`,
  `push`,
  `commit`,
  `command` and `merge` prints nothing.
  So this range changes nothing of commits,
  pushes,
  merges,
  the guard,
  the name policy,
  the mistyped words
  or the reflog's names,
  and I did not read those areas (see "Not checked").
- No removed line of `git diff -U0 <alpha.65> <alpha.67> -- src` holds `assert`,
  `#[test]` or `#[ignore]`.
- I read the alpha.65 read of this part whole
  (`doc/second-pass-read-of-0.6.1-alpha.65-of-2026-12-07-commits-pushes-merges-and-the-rest.md`)
  and use its severity scale.
- I read the gate page of alpha.66 as the alpha.67 tag holds it,
  and the gate page of alpha.67 from the working tree,
  because it was committed after the tag.
  Both say every suite test passed,
  and that the two releases' reads fold into this range.

## Findings of the alpha.65 read of this part

- Its L1 (the doc said the stuck-write note's words are written as soon as the read answers;
  the code wrote them at the next beat) is answered.
  - The doc now says "The words are written when the read answers,
    and never held for the beat behind it" (`src/native/service/service_reply.rs:258`).
  - The code does it:
    from the second interval on,
    the `Note(words)` arm writes at once (`:448` to `:473`),
    and the next interval asks again at the beat (`:476` to `:499`).
  - The first interval holds the words to its own beat (`:460`),
    at most one `every`,
    and the same doc block says so (`:265` to `:272`,
    and `write_the_interval` at `:348` to `:361`).
  - `SPEC.md:15585` to `:15606` says the same.
- Its L2 stands,
  unchanged:
  the printed log command and the README still do not name the journal groups or the storage condition.
  `src/native/landing/service_messages_what_a_failure_gives_a_person.rs` is not in the diff,
  and the README sentences it names are now at `README.md:12237` to `:12242`.
  It is finding L8 of this page.
- The alpha.63 carry-overs K5,
  K6,
  N1,
  N4,
  N5 and the unread part of N3 stand as the alpha.65 page left them.
  None of `commit/prepare_work_spans.rs`,
  `command/command_discard_written_paths_refusals.rs`,
  `landing/service_messages_of_a_platform.rs`,
  `push/push_deadline_advice.rs`,
  `push/push_failure_notice_words.rs`,
  `service/service_scratch_release_removal.rs`
  or `landing/service_messages_of_a_service_that_stopped.rs` is in this range's diff.
  I read none of them,
  so their status is not determined by me either.

## The three cases

### Case 1: `251df3f209`, the stuck-write notice

Is the doc sentence of `write_until_answered_noting` now true?
Yes,
with the exception its own block states (reasoned from the lines).

- Each interval asks as it opens.
  `write_the_interval` binds `let reading = note.note();` first (`service_reply.rs:380`).
  `note()` is an `async fn`,
  so its first poll is the first pass of the interval's `select!` (`:433` to `:438`).
  That `select!` is `biased;` with `messages.recv()` first,
  so a message the landing has queued at that instant is written before the read starts.
  "As it opens" holds when no message is queued,
  and a few writes later when one is.
- The words go out when the read answers from the second interval on (`:448` to `:473`).
  In the first interval they wait for that interval's beat (`:460`),
  at most 1 s (`HEARTBEAT_EVERY`).
- The beat keeps its instant.
  `ends_at` is fixed when the interval opens (`:421`),
  its arm comes before the note's arm,
  and it moves only by `ends_at += every` (`:498`).
  After a stall longer than one `every`,
  beats are written back to back until `ends_at` catches up.
  That is reasoned and harmless:
  each beat is a line the client counts as life.
- Every commit connection,
  and every withdrawal that reaches the landing,
  now starts one blocking-pool job as it opens
  (`StuckNotice::note`,
  `service_server_connection_handling_the_note_of_a_stuck_landing.rs:251` to `:277`).
  At alpha.65 the first ask came at the first beat,
  so only a wait that lasted a second paid for it.
  The job reads one file (`service_busy_words_of_a_stuck_write.rs:52`).
  I did not measure it on a pool one thread wide,
  and I found no wrong sentence about it.

Can a client still read two inside-the-write sentences for one write?

- On one connection,
  `InsideWrite` words go out only when their key differs from `last`
  (`...note_of_a_stuck_landing.rs:165` to `:168`,
  `:282` to `:283`).
  The key is `{began}:start` before the board's threshold and `{began}:{minutes}` after it
  (`service_busy_words_of_a_stuck_write.rs:89` to `:113`),
  so a write that runs past the threshold gets new `InsideWrite` words by design.
  `a_client_is_told_it_is_inside_the_write_when_the_write_starts` sets the threshold to an hour and asserts one
  (`landing/service_land_hung_write_tests.rs:984` to `:1033`,
  unchanged in the range).
- New in the mend:
  the first ask passes `only_a_write_that_does_not_end` (`...note_of_a_stuck_landing.rs:162`,
  `:251` to `:252`).
  It can answer `Waiting` words from `describe()`,
  and the second ask can answer `InsideWrite` with the same words,
  because `last` holds the words' text and the key is another string.
  That needs a write already past the threshold at the first ask,
  and a request in the group being landed.
  - A commit's first connection does not reach it (reasoned):
    its first ask is at its open,
    and no request joins a group while the landing thread is stuck in a write.
  - A withdrawing client's connection reaches it.
    `withdraw_early` answers `Queued` when `describe()` has words and the request is open
    (`service_busy_withdrawals_beside_a_stuck_write.rs:98`,
    `:103`),
    and the fresh `StuckNotice` is made at `service_server_connection_handling_the_wait_of_a_commit.rs:186` to `:198`.
    The client takes both messages as blocker words and prints neither,
    so no person reads two sentences from it (`service_client_withdraw_a_request.rs:138` to `:150`).
  - A commit sent again by its client after silence or a broken connection reaches it,
    and a person can read two.
    That is finding L2.
- A line after the place:
  the client says the place and then the write's words in one pass,
  and prints `Waiting` words at receipt
  (`service_client_wait_for_the_answer.rs:228` to `:243`,
  and `:415`).
  So a stuck-write sentence after a place is possible in both releases,
  and it is news and not a repeat.
  No `service_client_*` file is in the diff.
  `a_commit_the_service_takes_is_told_its_place_on_the_wire` (`landing/service_land_hung_write_tests.rs:754` to `:823`)
  asserts the place is last only where no write is stuck:
  its hold sits at `on_objects_written`,
  before the branch write.
- A real run met it:
  the owner's counts are 0 red in 22 capped threaded runs after the mend,
  against 1 of 13 in main's arm.
  I know of no real account that met the old late notice or the states I found.

### Case 2: `05aea27e36`, the step names in the add's timing record

Can a step's name be lost because the step ends after the repair returns?
No,
for the nine names (reasoned from lines I read).
It can be lost in three narrower ways,
none of them a step that ends late.

- The nine names each have one `note` site,
  and they are the names alpha.65's `end_work` calls used:
  - `repairCargo` (`src/native/repair/package_repair.rs:205`).
  - `cargoPrewarmHandOver` (`package_repair_cargo_hand_over.rs:97`).
  - `cargoRepairWorkspace` (`package_repair_cargo_jobs.rs:125`).
  - `cargoMetadataWorktree` and `cargoMetadataSource` (one `note` at `package_repair_cargo_one_workspace.rs:349`;
    the names are passed at `package_repair_cargo_jobs.rs:70` and `package_repair_cargo_one_workspace.rs:176`).
  - `cargoClean` (`package_repair_cargo_one_workspace.rs:372`).
  - `relinkHandOver` (`package_repair_relink_hand_over.rs:228`).
  - `repairPnpm` (`:272`) and `repairToolchain` (`:279`) of the same file.
- Each `note` follows an awaited call inside a lane.
  The two lanes are driven by `tokio::join!` (`package_repair.rs:300`),
  and `map_concurrent_awaiting` joins every task it spawned before it returns
  (`package_repair_cargo_concurrent.rs:288`).
  `steps.taken()` is read after both (`package_repair.rs:320`).
  The hand-over to the service outlives the repair,
  and it is the service's work and not an add step.
- The program notes the steps after the repair returns (`worktree_copying/worktree_copy_after_lock.rs:161`,
  `:180`),
  and the recording ends later,
  after `finish_trash_and_repair` returns
  (`worktree_copying/worktree_copy_settles_one_invocation.rs:153`).
- The three narrower ways:
  a step whose awaited call panics never notes its name,
  which is as it was;
  a poisoned list answers no step (finding L6);
  and on the ZFS clone route no recording stands,
  so every name is dropped (finding L3).
- `the_add_s_record_carries_every_step_the_repair_measured` takes its names from the repair's own report,
  so it cannot see a step the repair never put there.
  That does not touch the nine names.

### Case 3: `96625da5c5`, `doctor`'s `checkout-record` line

The line sits between `service-unit` and `backup-coverage`
(`src/native/health/doctor_zfs_route/later_checks_report_lines.rs:100` to `:105`).
It reads the file through the gate's own `read_record`
(`src/native/machine_route_facts/the_checkout_record_read.rs:63` to `:76`).
Its three states,
from `src/native/health/doctor_zfs_route/checkout_record_checks.rs:137` to `:166`:

- pass:
  the record's path "is there and names the checkout" X,
  then its dataset,
  GUID,
  pool and container,
  then "the boot's nested-dataset unit reads it before it mounts that dataset under this checkout".
- finding:
  the path,
  then "no record stands there",
  the gate's refusal name `no-recorded-checkout`
  (`mount_path_descendant_mode_refusals.rs:174`),
  and the command that records the route's checkout as root.
- unknown:
  the path,
  then "could not be read as the record this route writes",
  the reader's own reason,
  and "the checkout the boot gate serves is unproved".
  Every refusal of `read_record` goes here (`the_checkout_record_read.rs:91` to `:107`).

A record that names another checkout than the route's configured one:

- The pass text prints the record's checkout and never the route's.
  `facts.checkout` is read only by the finding's command (`checkout_record_checks.rs:185` to `:190`).
- The gate does not compare the record with the configuration.
  It compares the record with the kernel:
  the GUID,
  the dataset's mountpoint against the record's checkout,
  the container,
  and the mount table
  (`mount_path_descendant_mode_plan.rs:176` to `:228`).
- Two sub-states follow,
  reasoned from those lines.
  - The record disagrees with the kernel,
    and the configuration agrees with the kernel.
    The section's own checkout lines pass,
    `doctor` prints `pass`,
    and the boot refuses with `checkout-record-no-longer-matches` (field `mountpoint`)
    and mounts no nested dataset (`mount_path_descendant_mode_refusals.rs:179` to `:184`).
  - The record is consistent with the kernel and belongs to another checkout and dataset.
    The record checks pass,
    and a nested dataset of the configured checkout then fails
    `is_strictly_under` against the record's checkout (`mount_path_descendant_mode_plan.rs:262`),
    or,
    in another pool,
    fails the pool test (`:237` to `:243`).
    The boot refuses with `dataset-outside-the-checkout` or `dataset-in-another-pool`
    (`mount_path_descendant_mode_refusals.rs:201` to `:215`),
    and `doctor` prints `pass`.
    The section's lines about the configured checkout pass too,
    so no line says it.
- The recording command will not overwrite a record of another path:
  `write_or_agree` returns `RecordDiffers` for it (`record_checkout_mode_record_comparison.rs:78`,
  `:119` to `:126`),
  and the gate's own way forward,
  `--replace <GUID>`,
  fits a moved GUID and not a moved path.
- No real run has met it (the merge owner says so).
  This is finding M1.
- As a non-root account a person never reaches the line.
  `read_configuration` and `read_record` both go through `read_file_only_root_may_write`,
  which compares the file's owner with `geteuid()` (`foundation/file_only_root_may_write.rs:174`,
  `:209`),
  so a root-owned configuration refuses the layout first.
  That confirms the merge owner's look-up.
  I did not check on which account `doctor`'s route section runs on a real machine.

## High

None found.

## Medium

### M1. The `pass` of the checkout-record line compares nothing the boot gate compares

- What is wrong:
  `check_checkout_record` answers `pass` for any record the reader returns (`checkout_record_checks.rs:137` to `:148`),
  and `CheckoutRecordFacts` holds no kernel fact (`:73` to `:82`;
  `the_machines_route_facts.rs:322` to `:323`).
  The gate refuses a record for a GUID that no longer matches,
  a mountpoint that is not the record's checkout,
  a container that is not beside it,
  a checkout that is not mounted,
  and a nested dataset that is not under the record's checkout (Case 3).
  A restore of the checkout dataset moves its GUID,
  and the recording mode is written for that event
  (`record_checkout_mode_record_comparison.rs`,
  top doc:
  "the only admitted change is the GUID a restore moved").
  The code comment says "A person compares the record with the kernel and with the configuration" (`:139`),
  so the design leaves the comparison to the person,
  and neither the pass text nor any other line tells the person to make it.
- State:
  a record that stands and disagrees with the kernel or with the configuration.
  It needs something unusual (a restore,
  or a checkout that moved while its record stayed),
  and this account can reach it.
- A real run met it:
  no record.
  The merge owner names only the other-checkout case,
  as unmet.
- What a person loses:
  nothing is lost.
  A person who reads `pass`,
  with "reads it before it mounts that dataset under this checkout",
  leaves the record as it is,
  and the next boot refuses with a named reason,
  so the nested datasets stay unmounted until they act.
- Grade,
  by the scale's clause "a sentence that would make a person act wrongly":
  Medium.
- Smallest mend:
  compare the record with the facts the gather already holds,
  the checkout dataset's GUID and mountpoint and the layout's checkout,
  and answer a finding,
  or word the pass as what it proves.

## Low

### L1. The recording command `doctor` prints carries the checkout path unquoted

- `the_words_to_record` interpolates `facts.checkout.display()` into its command with `format!`
  (`checkout_record_checks.rs:185` to `:190`).
  The path is not spelled by `crate::shell_quote`,
  which `SPEC.md:3790` to `:3806` and `SPEC.md:12677`
  name as the one owner of a path inside a printed command (for the add report and the merge notice;
  the doctor line is not named there).
  `display()` also turns a byte that is not UTF-8 into U+FFFD.
- The configuration admits any absolute path text for the checkout
  (`worktree_clone_mount_handler/sweep_configuration.rs:285` to `:296`),
  and the path comes from a file only root may write,
  or from the mount table.
- The guard did not see it.
  `source_guard/every_printed_command_ends_its_options_first_tests.rs`,
  by its top doc's "What it reads" and "Gotcha",
  reads a backticked segment that opens with a program and interpolates a value,
  and says a segment that is a placeholder alone is a value and is not read.
  The finding's text puts the command in a backticked `{}` (`checkout_record_checks.rs:155`),
  and `the_words_to_record` has no backticks (reasoned from the guard's doc;
  I did not run the guard).
  The control `the_command_prints_a_mode_word_the_grammar_accepts` checks only that the mode word is in `MODE_WORDS`.
- State:
  a checkout path with a space,
  a quote,
  a `$`,
  a `;`,
  a backquote or a byte that is not UTF-8.
  This account's path is plain,
  so it prints a command that works
  (`root_mode_start` takes the group words at the installed name,
  `worktree_clone_mount_handler/root_mode_names.rs:88` to `:97`).
- What a person meets,
  by the reads:
  with a space,
  the shell splits the path,
  and `parse_record_checkout` refuses the stray word as `UnexpectedArgument`
  before anything is written (`worktree_clone_mount_handler/handler_mode_arguments_option_reads.rs:236` to `:251`).
  With `;`,
  `$(` or a backquote,
  the root shell would run the rest of the line,
  which needs root to have written such a path.
- A real run met it:
  no record.
- Grade,
  by the scale's clause "a wrong act at one fault in a state this account cannot reach":
  Low.
  It breaks the project's own recorded rule for printed paths,
  and the guard that requires a printed operand to come through the crate's operand builders does not read it.
- Smallest mend:
  build the checkout operand through `crate::shell_quote::shell_quote`,
  with a control for a path holding a space and a `$`.

### L2. A commit sent again can print the same stuck-write words twice

- The client keeps `inside_told` for the whole wait (`service_client_send_and_wait.rs:176`)
  and sends the same request again with the same identity after silence or a broken connection (`:345` to `:375`).
  Every commit message reaches `queue_a_commit` (`service_server_connection_handling_one_message.rs:124`),
  which makes a fresh `StuckNotice` for that identity (`...wait_of_a_commit.rs:81`).
- With the request in the group being landed and the write past the threshold,
  the first ask answers `Waiting` with the words,
  and the client prints them at receipt (`service_client_wait_for_the_answer.rs:408` to `:415`).
  The second ask answers `InsideWrite` with the same text,
  because `inside_notice` returns `describe()`'s words (`service_busy_words_of_a_stuck_write.rs:93` to `:98`).
  The client prints those again unless `inside_told` already equals them
  (`service_client_waiting_words.rs:142` to `:144`),
  and it equals them only when the connection made before told the same minute's words.
- At alpha.65 the first ask came at the first beat with the whole question,
  so the same state sent `InsideWrite` once.
- Reasoned,
  not run;
  I did not trace what the landing does with the duplicate request itself.
  A real run met it:
  no record.
  The service beats through a stuck write,
  so a silence or a break during one is rare.
- What a person loses:
  one sentence read twice.

### L3. The clone route's note of the repair's steps reaches no recording, and its comment says it does

- `src/native/worktree_clone_add_route/add_route_run_end.rs:123` to `:128` says "this add keeps the record,
  so each duration is noted here".
- `note_work` keeps a note only while a recording is begun (`worktree/add_timing.rs:134` to `:143`;
  `WORK` is `None` outside one,
  `worktree/add_timing_steps.rs:42` to `:45`).
  The only caller that begins a recording is `settle_invocation`
  (`worktree_copying/worktree_copy_settles_one_invocation.rs:148`),
  reached only through `run_settled`,
  the last statement of `run_served` (`worktree_copying/worktree_copy_forward.rs:420`),
  which runs only when `run_a_zfs_add` answered nothing (`:345` to `:349`).
  So an add the clone route serves begins no recording,
  and the call at `add_route_run_end.rs:126` writes into nothing.
- Not new:
  alpha.65's `end_work` in the repair had the same fate there.
  The merge owner names that the control does not read the add route's call.
- A real run met it:
  reasoned for every add the clone route serves;
  no record names it.
  What a person loses:
  nothing,
  since the clone route has no add timing record and the sentence says it has.

### L4. The pass sentence says the unit mounts "that dataset", which the gate refuses to mount

- `checkout_record_checks.rs:140` to `:148`:
  "whose dataset is `D` ...;
  the boot's nested-dataset unit reads it before it mounts that dataset under this checkout".
  The nearest antecedent of "that dataset" is `D`,
  the checkout's own dataset.
  The gate refuses it (`DatasetOutsideTheCheckout` when the request's dataset equals the record's,
  `mount_path_descendant_mode_plan.rs:230`),
  because the kernel mounts `D` and the unit mounts datasets nested under it.
  `README.md:3675` to `:3679` words it correctly ("before it mounts under the checkout").
- A real run met it:
  no real run has read the line (the merge owner says so).
  The sentence is on every pass line by the code.
  What a person loses:
  a misreading of which dataset the unit mounts.

### L5. The README keeps the old order of the beat and its note

- `README.md:6922` to `:6923`:
  "a beat is written before the note that may follow it,
  that note is given at most one interval to answer".
  That was the order of alpha.65.
  Now a later interval's words are written when the read answers,
  before that interval's own beat (`service_reply.rs:448` to `:473`),
  and the read is held across any number of intervals (`:494` to `:498`).
  The merge rewrote the counterpart in `SPEC.md:15585` to `:15606` and left the README,
  whose only hunk in this range is the doctor lines.
- A real run met it:
  no,
  it is a sentence.
  What a person loses:
  a wrong picture of when the notice is written.

### L6. Small wordings around the stuck-write notice and the step list say more than the code

- `service_reply_tests.rs:233` to `:271`:
  the doc and the assertion message of `a_note_that_takes_a_while_is_written_after_the_beat`
  say "the beat is written before its note is asked".
  `write_the_interval` asks the note first (`service_reply.rs:380`).
  The assertions hold;
  the message would mislead a person reading a failure.
  The merge owner names it (`251df3f209`,
  item (e)).
- The TypeScript pseudocode of `write_the_interval` (`service_reply.rs:363`)
  drops `InsideWrite` words in the first interval.
  The Rust has no such drop:
  the first ask never asks for them (`...note_of_a_stuck_landing.rs:162`).
  They agree in effect today and would not if the first ask changed.
- `...note_of_a_stuck_landing.rs:84` to `:88` cites `write_a_beat_and_its_note`.
  `git log -S` over `src` finds one commit that ever held that name (`1d907922b2`),
  and no function of that name is in either tag.
- `SPEC.md:15614` to `:15615` names `service_server_connection_handling.rs` for `StuckNotice`.
  That file only imports it (`service_server_connection_handling.rs:49`);
  the type is in `service_server_connection_handling_the_note_of_a_stuck_landing.rs`.
- `package_repair_step_times.rs:73` says "A lock another thread poisoned holds the steps taken before it",
  and `note` then skips the push (`:74`),
  while `taken` answers an empty list for a poisoned lock (`:117`),
  so every step noted before it is dropped.
  No code path panics while the guard is held (it covers `push` and `clone`),
  so I know of no way to reach it.
- A real run met them:
  no,
  they are words.
  What a person loses:
  a pointer that leads nowhere,
  or a failure message that names the wrong order.

### L7. The doctor's new read of the record can wait on a named pipe

- `read_record` opens with `O_RDONLY | O_NOFOLLOW | O_CLOEXEC` and no `O_NONBLOCK`,
  and judges the owner only after the open
  (`foundation/file_only_root_may_write.rs:259`,
  `:209`).
  A named pipe at the record's path would hold `doctor` at this line until a writer opens it.
  The configuration read,
  which the same gather makes first,
  has the same property,
  so the new line adds one place to the class.
- State:
  root planting a pipe at a root-owned path,
  which this account cannot reach.
  A real run met it:
  no.
  What a person loses:
  a `doctor` that does not return.

### L8. The log command and the README omit that a person in no journal group on a volatile journal sees nothing

- Carried from the alpha.65 read's L2 and unchanged by this range.
  Evidence is that page's:
  the doc at `src/native/landing/service_messages_what_a_failure_gives_a_person.rs:31` to `:33`
  and `README.md:12237` to `:12242`.
- State:
  an account in none of `adm`,
  `wheel` and `systemd-journal`,
  on a machine whose journal is volatile
  (reasoned there from the man pages).
  No real run met it.
  What a person loses:
  a command the failure sentence tells them to run prints nothing,
  with no reason from the wrapper.

## What holds

- `251df3f209`:
  - The landing test file is unchanged by the range,
    so the two controls the merge names still ask for what they asked.
  - `service/service_reply_tests.rs` has one removed line,
    a doc sentence,
    and one new control,
    `a_notice_whose_read_gets_its_turn_a_beat_late_reaches_the_client_before_its_ceiling`.
  - No bound changed:
    no protocol or ceilings file is in the diff.
  - Each interval asks as it opens,
    the beat is written at its own instant,
    the words go out when the read answers,
    the first interval writes its beat before the words,
    and the first ask reads the board's step file alone
    (`describe()` makes one `running()` read).
  - `a_note_read_that_outlives_its_beat_is_not_started_again` still describes the code (reasoned):
    the held read is one future kept in `write_the_interval`,
    and a second `note()` comes only after it answered
    (`service_server_connection_handling_tests.rs:645` to `:773`,
    unchanged).
- `05aea27e36`:
  - No file of the repair names the recorder:
    the only `add_timing` text in `src/native/repair/` is three lines of the control
    (`package_repair_tests.rs:659`,
    `:677`,
    `:684`).
  - Both callers call the one function `note_the_steps_the_repair_measured`.
  - The nine names are the set alpha.65 noted,
    and `StepTimesMeasured` is shared by the lanes and read once.
  - The planning page it cites exists at the tag,
    with the heading "The repair reports its step times" (`doc/planning/cli-git-source-layout-target-tree.md`).
- `96625da5c5`:
  - The line sits between `service-unit` and `backup-coverage`.
  - No second parser:
    `the_checkout_record` calls `read_record` and nothing else reads or parses the file.
  - A file the reader refuses becomes `unknown` with the reader's reason,
    never the missing state.
  - The finding's refusal name `no-recorded-checkout` is the gate's own,
    and the command's mode word is the constant the parser matches (`RECORD_CHECKOUT_WORD`,
    `handler_mode_arguments.rs:141`).
  - For a plain path the printed command is accepted:
    `root_mode_start` takes the group words at the installed name
    and hands the rest to the grammar.
  - `README.md:3665` and `SPEC.md:1026` say five answering lines and one that cannot,
    and the lists name five and the backup coverage.
  - The published-surface list gains nine names for the doctor change,
    as its comment says,
    and three for the repair.
  - The owner rule (the same function as the configuration read) is true,
    as Case 3 says.

## Not checked

- Pushes,
  the guard,
  the name policy,
  the mistyped words,
  the reflog's names,
  and the commit shapes with the staging index
  and issue 6358:
  this range changes none of them and I did not read them,
  so alpha.65's unread state of them stands.
- The code of `b2563ed7f3` and `adc0c8d16a` (the other reader's),
  the three new documents `doc/a-tables-two-reads-hold-two-facts-a-suite-beside-them-can-move-2026-12-06.md`,
  `doc/the-removal-stop-sentences-name-the-unmount-and-quote-the-slot-2026-12-07.md` and the edit to
  `doc/how-to-write-this-packages-code-and-tests.md`,
  and the TypeScript guest-arm line.
- All control bodies beyond the ones I cite,
  and every test result:
  nothing was run,
  so nothing was shown red or green.
- What the landing does with a request sent again whose first send is in the group being landed (finding L2).
- Whether the extra blocking-pool job at a commit connection's open costs anything on a pool one thread wide.
- On which account `doctor`'s route section runs on a real machine;
  the guest arms did not run for this release.
- The tracker:
  I ran no `gh issue` queries,
  so "no record" in this page means the merge owners' sentences and the pages I read.
- The three CI runs of the release,
  and `README.md` and `SPEC.md` beyond the lines cited.
