# The second-pass read of the Git wrapper's 0.6.1-alpha.65: the removal and what ends processes

Second pass (same vendor),
not an independent review;
unapproved and non-final

FINDINGS:
0 High,
0 Medium,
9 Low

## Tags and merges read, and how I know each thing

- Tags `monochromatic-git-policy-cli-v0.6.1-alpha.63` (`375fdc56e3`),
  `monochromatic-git-policy-cli-v0.6.1-alpha.64` (`acc14c01ab`)
  and `monochromatic-git-policy-cli-v0.6.1-alpha.65` (`0b2d264621`) all exist locally,
  resolved with `git rev-parse <tag>^{commit}`.
  I exported `package/git-policy/cli` of alpha.63 and alpha.65 with `git archive`
  into `keep/alpha63` and `keep/alpha65` of my scratch folder.
  The exports are whole:
  the alpha.63 tree lists 5698 entries (`git ls-tree -r`) and the export holds 5532 files and 166 symbolic links
  (the `uses/` folders),
  and alpha.65 lists 5721 against 5555 files and 166 links.
- `N/` stands for `package/git-policy/cli/src/native/`.
  Every line number is a line of the file as the alpha.65 tag holds it,
  except where the text says it is alpha.63's,
  or main's.
  "Read" means I read the lines cited.
  "Reasoned" means I derived it from lines I read and did not run it.
  I built nothing,
  ran no test and no binary of the repository (not even `--version`),
  mounted nothing,
  and called Git as `/usr/bin/git` for reads only.
- I read first the alpha.63 read of this part,
  `package/git-policy/cli/doc/second-pass-read-of-0.6.1-alpha.63-of-2026-12-06-the-removal-and-what-ends-processes.md`,
  and used its severity scale.
  Its ten findings are L1 to L10 there and are written A63-L1 to A63-L10 here.
- `git log --merges --first-parent <alpha.63 tag>..<alpha.65 tag> -- package/git-policy/cli` lists ten merges on main.
  Three are of this part by subject and by a search of the message for this part's words,
  and I read their full messages (saved in `keep/merges/`):
  `936d42cf95` (an ending that proves nothing carries its cause,
  and the stale stands-mounted comments),
  `49a4604549` (a forced removal's stop at a plan it could not write,
  after a verified unmount)
  and `94ac1a3d58` (the service failure sentences name the log and the stop this release has).
  I also read the messages of `1b44f1dc32` (the service's busy folder) and `bf03b05834` (a client's interrupted read);
  both are of the other part's ground,
  and I read from their code only the client's reader of the greeting.
  `158bd616a1`,
  `3c0d391087`,
  `33268f27f8`,
  `42ed65b594` and `c5af055fa7` I classified by subject:
  a search of each message for `lock holder`,
  `service stop`,
  `shutdown`,
  `doctor`,
  `screen locker`,
  `frozen` and `forced` finds only the ordinary word "removed" and "removal".
- The range under `src` changes 91 files (`git diff --numstat`,
  saved in `keep/diffs/`).
  Of my part's folders the ones with a changed file (counts include test files) are
  `worktree_clone_removal_proof_and_plan` (11 files),
  `worktree_clone_forced_removal` (11),
  `foundation` (1),
  `command` (3),
  `invocation` (2),
  `landing` (9),
  `service` (25) and `worktree_copying` (1;
  an add's path,
  not a removal's).
  These have no changed file between the tags,
  so they are byte-equal to what alpha.63 held
  (`keep/diffs/folders-with-no-change-between-the-tags.txt`):
  `worktree`,
  `subvolume`,
  `lock`,
  `process`,
  `shadow`,
  `health` (the doctor report),
  `worktree_clone_shutdown_unmount_pass`,
  `checkout_boot_units`,
  `machine_route_facts`,
  `worktree_clone_mount_handler`,
  `worktree_clone_binding_record`,
  `worktree_clone_slot_state`,
  `worktree_removal_deferred_origin_check`,
  `worktree_clone_removal_cancel`,
  `worktree_clone_removal_finish_pass` and `worktree_clone_unmount`.
  I did not re-read them;
  the evidence the alpha.62 and alpha.63 reads gave for them is carried,
  and where a finding of this page cites a line in them I re-read that line in the alpha.65 export.
- The set of lines that signal a process (`libc::kill`,
  `pidfd_send_signal`,
  `signal_members`,
  `terminate_members`,
  `kill_members`,
  `.signal(`,
  `killpg`) outside `_tests.rs` files is the same in both tags,
  100 lines by file and text with line numbers dropped
  (`keep/diffs/signal-sites-alpha63.txt` and `keep/diffs/signal-sites-alpha65.txt`,
  compared with `diff`).
- `adc0c8d16a` (the stops-table control's two faces,
  case 3 of the session's list) is not in the range:
  `git merge-base --is-ancestor adc0c8d16a <alpha.65 tag>` answers no,
  and its committer time `2026-12-07T01:44:23-05:00` is after the tag's `2026-12-07T06:15:32Z`.
  I answer case 3 from the tag,
  and I read the diff from the tag to that merge only as an out-of-range comparison
  (`keep/diffs/OUT-OF-RANGE-alpha65-to-adc0c8d16a-process_session_record.diff`);
  no line of it is cited as a line of the tag.
- The gate page for alpha.65
  (`package/git-policy/cli/doc/the-gate-after-the-release-of-0.6.1-alpha.65-2026-12-07.md`)
  was committed to main after the tag (`f8316b61f2`,
  `2026-12-07T01:55:37-05:00`),
  so I read it from main.
  Its tree is the released crate:
  `git diff --name-only <alpha.65 tag> b8824196a0 -- package/git-policy/cli` prints no line (measured by me).
  It reports `14055 tests run: 14055 passed (6 slow), 65 skipped`,
  and that guest arms were not run.
  I use it for "a real run met it".
  It is a gate whose owner has not declared it final.

## High

None found.
Who a release ends is unchanged in this part:
`process/` and `lock/` have no changed file;
the code lines of `N/service/service_ended_through_a_pinned_handle.rs` changed only in the payload of `Unproven`
(`git diff` of the tags,
saved in `keep/diffs/service-stop-status-scratch-command.diff`;
I read its non-comment lines),
and its one signal is still `pinned.signal(libc::SIGKILL)` through a pidfd (`:421`);
the non-comment diff of `N/worktree_clone_forced_removal/` is a clause builder
(`the_refusal_sentences.rs:519-535`) and its callers,
with no change to a signal or to a holder's weighing.

## Medium

None found.
The Low that comes nearest is L1,
which I weigh there against the same finding of the alpha.63 read,
as that read weighed it.

## Low

### L1. A resumed removal's plan-publish stop still says a snapshot answer could not be held (A63-L1, residual)

- What is wrong.
  The resumed entry (`N/worktree_clone_removal_proof_and_plan/removal_entry_unmount_and_plan.rs:306-358`)
  sends its second unmount request (`:316`),
  proves the registration again (`:324`),
  opens the plan folder (`:333-351`,
  which now says `TheCloneIsUnmountedAndItsPlanStands`),
  and publishes (`:352-356`).
  A refused publish there still becomes `RemovalStop::ThePlanCouldNotHoldTheAnswer` (`:353`),
  whose sentence (`N/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs:170-177`)
  says the plan "could not hold an answer the kernel gave",
  that the plan "now says less about this clone's own snapshots than the pool does",
  and that "No further request was sent,
  the clone stands",
  and it offers only to read the plan's file and the clone's snapshots.
  This run sent no snapshot request.
  The answer the plan could not hold is the verified unmount's.
  The sentence never says the clone has left its slot or how to get it back,
  which the sibling stop at `:333-351` now says
  (`removal_force_refusal_sentences.rs:198-199` and `:222-224`).
  The merge `49a4604549` names this as its own item (d):
  no control for the resumed entry's state.
  (The `removal_resume.rs` start for a plan that cannot be read stands before any unmount and is not this state.)
  The one control it adds reaches the fresh entry's folder step only
  (`removal_entry_tests.rs:1354-1426`).
- Which faults meet it.
  A plan folder that takes no write after the second unmount request,
  such as a full disk or a read-only common Git directory (reasoned from `plan_publication.rs:100-125`,
  which refuses before it writes only for a foreign name,
  an encoding or a read-back that differs).
- A real run met it:
  not on record.
- What a person loses.
  They read "the clone stands" while the clone is out of its slot,
  and the next removal resumes the plan that stands and finishes it,
  so the loss is the alpha.63 L1 one:
  work done in the slot's underlay meanwhile is covered by the next mount.
  It stays Low for the reason that read gave:
  nothing is lost that the person did not ask to lose.

### L2. The older removal sentences print the slot unquoted in the commands they offer (new)

- `N/worktree_clone_removal_proof_and_plan/removal_force_refusal_sentences.rs:64` (the unreadable-plan arm,
  in the function whose new arm quotes the slot at `:175-188`) prints
  `settle-worktree-clone-record {slot} --confirm-removal-of {slot} ...` and `git worktree remove --force {slot}`;
  `:103` and `removal_stop_sentences.rs:269` print the settle command the same way.
  The same two commands are printed quoted,
  and after the end-of-options mark,
  at `N/worktree_copying/a_bound_slots_removal_sentences.rs:110`,
  and the new arm's own comment says why (`removal_force_refusal_sentences.rs:175-183`:
  a slot may hold a space,
  a quote,
  a `$` or a `;`,
  and one that begins with a dash reaches a program as an option).
- A real run met it:
  not on record.
  What a person loses:
  a slot spelled with a space prints as two words,
  so the command a person copies is refused or reads another path (reasoned);
  nothing is destroyed by the sentence itself.

### L3. The clause of a refusal with an older plan standing points at lines the message lacks (A63-L3, residual)

- `the_state_the_arm_is_told`
  (`N/worktree_clone_removal_proof_and_plan/the_holder_refusals_before_the_unmount.rs:310-320`)
  answers `TheCloneStandsAtItsSlot` whenever an older run's plan stands,
  even with no act of force,
  and `removal_resume.rs:330` asks it with `ForcedActs::nothing()`;
  `the_state_the_sentence_names` maps it one to one
  (`N/worktree_clone_forced_removal/the_holders_a_force_ends.rs:236-247`)
  and the sentences print it (`the_refusal_sentences.rs:670`,
  `:736`).
  `the_state_of_the_slot_and_the_records(slot, true)`
  (`N/worktree_clone_forced_removal/the_refusal_sentences.rs:482`,
  `:519-535`) then prints "the lines of the acts of force this message carries name what this removal changed",
  while `the_stop_carrying_the_lines` adds lines only when there are some
  (`N/worktree_clone_removal_proof_and_plan/a_stops_first_act.rs:62`).
  So a resumed removal refused by a holder before its unmount,
  with no force act made,
  prints a clause that points at lines the message does not hold.
  `README.md` and `SPEC.md` say the same words (the added lines of the range about a resumed removal).
- A real run met it:
  not on record.
  What a person loses:
  nothing;
  the clause says more than the code,
  and the rest of the sentence (nothing destroyed,
  nothing ended,
  the plan stands,
  no mount read) is true.

### L4. The record folder's window is swept only for gone holders (A63-L4, carried)

- `N/lock/lock_holder_record_reads.rs:142` takes the first `MOST_ENTRIES_READ` (512,
  `:67`) entries of the folder's own listing,
  and `sweep` (`:287-307`) removes only a record all of whose holders are gone and none in use.
  `README.md:6216-6217` and `SPEC.md:17380` say a folder "shrinks by one window per command that takes a lock".
  The file is byte-equal to alpha.63 (`cmp`).
  A window of records that read as unknown or alive is never swept,
  and the records behind it are never read (reasoned).
- A real run met the cost the bound answers
  (issue 6923:
  1,756,015 records,
  about 1.2 s of every Git command,
  in the page `the-record-folder-one-pass-lists-a-bounded-window-and-later-passes-walk-the-rest-2026-12-06.md`
  of `package/git-policy/cli/doc/`);
  a run that met the finding's own state is not on record.
  What a person loses:
  the clearing of an abandoned lock explained by a record outside the window,
  so the bounded wait they already meet.

### L5. A service removes its note by reading it and then unlinking it (A63-L5, carried)

- `N/service/service_server_pid_note_of_an_instance.rs:805-814`:
  `remove` reads the text (`:805`),
  compares (`:813`),
  then unlinks (`:814`).
  A second service of the instance that renames its own note in between loses its note (reasoned).
  The file is byte-equal to alpha.63.
- Never met.
  What a person loses:
  `service stop` finds no note and says to end the process by hand.

### L6. The note's proof compares the boot and the start tick, not the namespace or the machine (A63-L6, carried)

- `text` writes four parts (`N/service/service_server_pid_note_of_an_instance.rs:273-290`,
  `N/lock/lock_holder_records.rs:199-225`).
  `the_boot_a_note_names` (`service_server_pid_note_of_an_instance.rs:569-620`) and `end_the_service`
  (`N/service/service_ended_through_a_pinned_handle.rs:225-290`) prove the boot,
  and `member_of_a_note` (`:330-352`) with `prove` (`N/process/member_signalled_through_its_pidfd.rs:243-256`)
  take the start tick alone.
  A note of this boot written by a service in another PID namespace that shares the runtime folder names a number of
  that namespace (reasoned).
- Never met.
  What a person loses if met:
  a process of theirs with the same number and the same start tick,
  a coincidence this account cannot reach in one namespace.

### L7. The stop's refusal says "does not answer" after a greeting and a retire (new)

- `stop_at_the_address` (`N/invocation/management_service_stop.rs:694-756`) asks a greeting service to retire (`:718`),
  waits `STOP_BOUND` (`:727`),
  and then calls `end_one_that_did_not_leave` (`:728`).
  `end_it` answers `Ended::Unproven` and `Ended::AnotherBoot` through `nothing_was_sent` (`:520`,
  `:529-531`),
  with no reading of `asked`.
  Its sentence (`:353`) begins "the commit service of this worktree (instance ...) is there at ...
  and does not answer" and ends "so nothing was sent and nothing else was changed".
  In this state the service did answer,
  and a retire was written to it.
  (`Ended::NotOurs` cannot come from `end_it`,
  which asks with no number of its own,
  `:455`.)
- Which faults meet it.
  A service of an older release that greets and holds a landing past `STOP_BOUND`:
  its note reads as `Unproven` for lack of a boot part (`service_ended_through_a_pinned_handle.rs:254-256`).
  This release's own service meets it only when the kernel refuses a handle or a signal.
- A real run met it:
  not on record.
  What a person loses:
  they are told the service does not answer,
  and that nothing was changed,
  when it answered and was asked to leave after its batch;
  the remedy the sentence gives (end that process yourself) is the right one.

### L8. The frozen-service answer names three of six states in which `service stop` ends nothing (A63-L8, residual)

- `N/landing/service_route_what_the_status_answers.rs:237-243` says `service stop`
  "signals only a process a note beside the address proves,
  so it ends nothing where there is no note it can prove",
  and lists a note an older release wrote,
  a service at an abstract address (`service_server_pid_note_of_an_instance.rs:706`),
  and a host that cannot read its own boot identity (`lock_holder_records.rs:199-225`).
  The stop also ends nothing,
  and prints its own cause clause,
  when a note's start time is not spelled as the kernel writes it
  (`service_ended_through_a_pinned_handle.rs:382-385`),
  when the kernel refuses a descriptor or a record cannot be read (`:411`),
  and when the kernel refuses the signal (`:453`).
  A commit that meets a frozen service whose note is `Unproven` fails without a line naming the cause:
  `replace_the_stopped_service` logs only `AnotherBoot` (`N/service/service_commit_starts_the_server.rs:100-162`).
- A real run met the refused descriptor (the clause's own comment cites
  `doc/troubleshooting/a-gate-test-that-signalled-the-first-process-of-its-container.md`,
  which exists at the tag);
  a run that met the sentence's omission is not on record.
  What a person loses:
  one command,
  and a failed commit,
  until they read the stop's own sentence and end the process by hand.

### L9. The locked unit's name is read from the holder's number with no proof of its start tick (A63-L10, carried)

- The holder carries a number and a start tick (`N/worktree_clone_forced_removal/holder_preflight.rs:254-264`).
  `the_unit_the_stop_names` (`the_stop_of_one_locked_unit.rs:296-345`) reads `/proc/<number>/cgroup` (`:311`,
  `:322`),
  and the stop asks the manager to stop the unit that line names (`:177`,
  `N/process/a_service_unit_stopped_through_the_accounts_manager.rs:422`).
  Neither the tick nor the namespace is checked again between the weighing and the stop.
  The files are byte-equal to alpha.63.
  A holder that ended,
  whose number went to a process of another unit of the same manager in that span,
  has that unit stopped (reasoned).
- Never met.
  What a person loses if met:
  a service of their own account,
  which its manager can start again.
  It needs two forces,
  a locked-unit holder and a number reused within the span.

## The four cases the session asked

### Case 1: `Ended::Unproven` carries one of five causes (`936d42cf95`)

Each source against the clause it prints.
In this case `P/` is `N/service/service_ended_through_a_pinned_handle.rs`,
`C/` is `N/service/service_stop_clauses_of_a_note_it_could_not_prove.rs` (`the_clause_of` is `C/:170-181`),
`K/` is `N/process/member_signalled_through_its_pidfd.rs`
and `B/` is `N/service/service_server_pid_note_of_an_instance.rs`.

- `BootIsNotThisHosts`,
  from `the_boot_a_note_names` answering `Unreadable` (`P/:254-256`) for a note with no boot part (`B/:586`),
  a boot that is not the kernel's spelling (`B/:596`) and a host whose own boot is empty (`B/:607`).
  The clause (`C/:82`) says the note "carries no boot identity this host can match",
  and names the note an older release wrote and the note of a host that cannot read its own boot.
  True in all three states.
  Reached by any account with an older service's note (that release wrote `{pid} linux:{tick}`),
  and by a host without a readable boot identifier.
- `NoteSpellsNoStartTime`,
  from `member_of_a_note` (`P/:330-352`) finding no `linux:` birth or no number (`P/:382-385`).
  The clause (`C/:95`) says the start time "is not the number the kernel writes",
  and is reached only after the boot is proved this host's.
  This release's writer always spells `linux:{tick}` (`N/process/process_identity.rs:279`),
  so only a note written by hand or by a program that spells it another way reaches it (reasoned).
- `ProcessCouldNotBeHeld`,
  from `Pinned::Unproven` (`P/:411`),
  which `PinnedMember::open` answers for a record that cannot be read
  at either of its two reads and for a refused descriptor
  (`K/:282`,
  `K/:284-286`,
  `K/:295`).
  The clause (`C/:113`) says "the kernel refused a handle for it,
  or the record of it could not be read".
  True.
  One more state lands here:
  `pidfd_of` turns every `pidfd_open` error into nothing (`K/:218`),
  so a service that ends between the proof and the open reads as a refused handle and not as `Gone`.
  The clause is still literally true and no wrong act follows.
  A descriptor limit was met by a real gate test (the clause's comment cites
  `doc/troubleshooting/a-gate-test-that-signalled-the-first-process-of-its-container.md`).
- `KernelRefusedTheSignal`,
  from `Delivered::Unproven` (`P/:453`),
  which `a_refusal_means` answers for every errno but `ESRCH` (`K/:369-375`).
  The clause (`C/:126`) says the kernel "refused the signal sent through the handle for it".
  True;
  a sandbox that allows `pidfd_open` and refuses `pidfd_send_signal` is the state `K/:354-367` names.
- `PlatformGivesNoHandle` (`P/:473-484`,
  `C/:139`),
  compiled only where the target is not Linux,
  so no build the release ships on Linux holds it.
- No control I found names `NoteSpellsNoStartTime` or `KernelRefusedTheSignal` or their clauses
  (`rg` of `_tests.rs` files for both names and both clause phrases finds none);
  the handle clause has `a_note_of_this_boot_whose_handle_the_kernel_refused_names_the_handle`
  (`N/invocation/management_service_stop_tests.rs:1227`),
  and the abstract name has `a_service_at_an_abstract_name_is_told_that_no_note_names_it` (`:1158`).
- What a person meets:
  one stop sentence naming the note,
  the address and the cause,
  with "nothing was sent" (but see L7 for a service that greeted),
  and the two ways on.
- The other users of `Ended` read `Sent`,
  `Gone` and `AnotherBoot` only:
  `service_commit_starts_the_server.rs:100-162`,
  and `end_the_service_the_note_names`
  (`service_ended_through_a_pinned_handle.rs:311-313`,
  read by `service_units_of_removed_worktrees.rs:197` and `service_server_start_by_the_wrapper.rs:266`).

### Case 2: a forced removal's plan-write stop after a verified unmount (`49a4604549`)

- The state `NothingWasUnmountedAndItsPlanStands` is set by two producers and both give the kind `BeRead`:
  `N/worktree_clone_removal_proof_and_plan/removal_entry.rs:595-611` (the entry's read of a standing plan)
  and `removal_resume.rs:168-187` (the start with no force).
  Both stand before any unmount request,
  so the state is true there.
- No printed sentence reads it.
  The `BeRead` arm (`removal_force_refusal_sentences.rs:62-66`) binds the field with the pattern (`:60`)
  and does not use it,
  and its text is the unchanged settle-and-one-force paragraph.
  The arms that read it (`:207-209` and `:242-244`,
  inside `the_ways_forward_after_the_plan_could_not_be_written`)
  are called only for `HaveItsFolderMade` and `BePublished` (`:67-87`),
  and no producer pairs either kind with that state (`rg` of every `what_this_run_did_to_the_clone:` line:
  `removal_entry_unmount_and_plan.rs:233, 250, 348`,
  `removal_destruction.rs:219`,
  `removal_completion.rs:214`).
  So that builder arm is dead code in the release.
- Can the state be reached,
  and what does a person meet.
  Yes,
  when the plan file's `lstat` fails other than as not found (a plans folder the account cannot search,
  say).
  A person meets the `BeRead` paragraph,
  which makes no claim about an unmount,
  so it is true in this state.
  The other four states of the enum,
  by producer:
  the fresh entry's folder and publish steps give `TheCloneIsUnmountedAndNoPlanStands`
  (`removal_entry_unmount_and_plan.rs:218-253`);
  the resumed entry's folder step,
  the completion site with a head present and `destroy_the_removal`
  (which has no release caller) give `TheCloneIsUnmountedAndItsPlanStands`
  (`:333-351`,
  `removal_completion.rs:174-177`,
  `removal_destruction.rs:202-221`);
  the completion site over a clone an older run destroyed gives `TheCloneWasAlreadyGoneAndItsPlanStands`
  (`removal_completion.rs:178-180`).
  Both entries wrap their steps' stops with `the_stop_naming_what_force_did`
  (`removal_entry_unmount_and_plan.rs:160`,
  `:288`),
  and the completion site's folder stop is now wrapped the same way (`removal_completion.rs:199-215`),
  so two forces print the lines of what they did before the sentence.
  `at_the_unmount` (`removal_self_cancelling_step.rs:115`) wraps only the handler's rollback step,
  so it adds no clause here.
- Only the fresh entry's folder state has a control (`removal_entry_tests.rs:1354-1426`);
  no test names `TheCloneIsUnmountedAndItsPlanStands`,
  `TheCloneWasAlreadyGoneAndItsPlanStands` or the `BePublished` arm.
- One reading note,
  not a finding:
  the no-plan paragraph says "No force count passes this stop" (`removal_force_refusal_sentences.rs:247`) and,
  in its way on,
  that "one force passes this refusal" (`:226`);
  the first is about the plan write and the second about the later refusal of removing an unmounted clone,
  and the last sentence of the paragraph says a run before the write can stand meets the same stop
  with one force or two.

### Case 3: the stops-table control's two faces (`adc0c8d16a`)

- The merge is outside the range (see the tags section),
  so the alpha.65 tag holds the control as alpha.63 held it:
  `the_stops_the_act_makes_tests.rs` and `the_stops_the_act_makes.rs` have no changed line between the tags
  (`git diff --numstat`).
- Face one at the tag.
  `TheTableThisControlReads` keeps the first process as its start time and its state letter (`:663-681`,
  read at `:690`,
  `:745`),
  and `what_changed_between` compares it whole (`:793-798`),
  so the scheduler moving that live process from `R` to `S` between the control's two reads is reported as a change.
  `adc0c8d16a`'s own record page (read from main,
  `doc/a-tables-two-reads-hold-two-facts-a-suite-beside-them-can-move-2026-12-06.md`) quotes a red of this control,
  "Some((18,
  'R')) became Some((18,
  'S'))",
  in a rented machine's nextest run of the module;
  I did not open that log.
- Face two at the tag.
  The table lists this process and every process that descends from it (`:730`),
  and `what_changed_between` reports each as "process N of this control is gone" (`:790`),
  so in a threaded run of a module another test's child that ends between the two reads is reported.
  The same page says nextest's one process per test does not show it.
- The release code's `has_exited` rule is unchanged:
  `N/worktree_clone_forced_removal/process_session_record.rs:206-208` is `self.state == 'Z' || self.state == 'X'`
  at both tags (`cmp` of the two exports:
  equal;
  `git diff --numstat` of the file between the tags:
  no line).
  Its five release uses read one record and never compare two letters:
  `process_session_record.rs:378`,
  `the_tasks_the_act_weighs.rs:393`,
  `the_act_the_removal_asks_for.rs:370`,
  `the_path_holders_in_the_commands_namespace.rs:166` and `the_path_holders_the_command_ends.rs:515`.
  The comparison of tag to `adc0c8d16a` (out of range) changes that line to a call of
  `a_state_letter_has_exited(state)` with the same two letters.
- What a person meets:
  nothing;
  the control is test code,
  outside the severity scale
  (no removal,
  no commit,
  no process,
  no sentence),
  so it is not counted.
  A gate can show a false red of it,
  as the record page of `adc0c8d16a` says of a run of main in the range;
  the gate after alpha.65 passed whole,
  which includes this control.

### Case 4: a removed worktree's sweep sends no retire to an older release's service

Still so at the tag.
`stop_units` (`N/service/service_units_of_removed_worktrees.rs:184-207`)
only asks `end_the_service_the_note_names` (`:197`),
and an `ask_to_retire` is sent only by `management_service_stop.rs:718`,
by the commit's reach
(`N/service/service_client_reach_service.rs:225-228`) and by test support
(`rg` of non-test files;
`service_units_of_removed_worktrees.rs`,
`worktree/worktree_removal_stops_units.rs` and `service_server_pid_note_of_an_instance.rs` are byte-equal to alpha.63).
For an older service's note (no boot part) the answer is `Unproven`,
so `stop_units` returns "no note of this instance names a process this command could end,
so nothing was ended" (`:197-205`).
The removal itself succeeds and prints,
on standard error
(`warn` writes through `N/foundation/diagnostic_lines_off_the_calling_thread.rs`,
whose module doc at `:2` says "diagnostic lines on standard error"),
"the service of the removed worktree ... was not ended (...);
a later sweep tries again" (`N/worktree/worktree_removal_stops_units.rs:229-257`,
the warning at `:255`).
Every later sweep gets the same answer until the service leaves by itself.
`README.md:11691` says "a service an older release started keeps serving until it ends by itself
or a person ends its process",
which is exact for this.

## What became of the alpha.63 findings of this part

- A63-L1 (the plan-write stop says nothing was unmounted):
  answered for the two kinds of `PlanUnreadable` in both entries,
  for the completion site (now wrapped and stated) and for the head-gone state;
  stands for the resumed entry's publish refusal (L1 here).
- A63-L2 (the resumed entry says "stands mounted"):
  answered.
  `rg` for "stands mounted" finds only assertions of its absence
  (`the_refusal_sentences_tests.rs:686`,
  `the_sentences_of_a_stop_before_the_plan_tests.rs:126`);
  the clauses now say the removal "has unmounted nothing at {slot} and read no mount there"
  (`the_refusal_sentences.rs:519-535`).
- A63-L3 (a clause says the registration is as it was after a deleted lock):
  answered for that state
  (the `acts_may_stand` shape,
  `the_refusal_sentences.rs:538-545`);
  the reverse reading is L3 here.
- A63-L4,
  A63-L5,
  A63-L6:
  stand,
  unchanged (L4,
  L5,
  L6 here).
- A63-L7 (the absolute-word refusal says Real Git writes nothing there):
  answered.
  `N/command/command_discard_written_paths_refusals.rs:48-58` now says the reading compares the word as text,
  follows no symbolic link,
  and refuses every absolute word where the top is the filesystem root,
  and claims nothing of what Git does;
  the lexical reading itself is unchanged.
- A63-L8 (the frozen-service answer's one remedy):
  answered in part.
  The abstract-name clause (`NO_NOTE`,
  `service_stop_clauses_of_a_note_it_could_not_prove.rs:59`),
  the older-note clause and the status sentence now name the three states of that finding;
  three more states are named in L8 here,
  and L7 here is new.
- A63-L9 (the release removal's warning names a sweep that does not reach a drawn tree):
  answered.
  `the_line_of_a_removal_that_did_not_finish`
  (`N/service/service_scratch_release_removal.rs:164-181`,
  called at `:123`) names the sweep of the repository scratch directory for a commit's own tree
  and the sweep of the drawn folder for a drawn tree (`sweep_drawn`,
  `service_shadow_draw.rs:253`).
  The `start` path that has no multi-threaded runtime still says only "left to the sweep" (`:93-98`).
- A63-L10 (the locked unit's name without a tick proof):
  stands,
  unchanged (L9 here).
- A63's statement that a removed worktree's sweep sends no retire:
  still so (case 4).

## What holds

- Merge `936d42cf95`,
  "the clause is true in every `Unproven` state,
  read against each source":
  true by my read of each source and clause (case 1).
- The same merge,
  "the only code that prints the clause is `management_service_stop.rs`":
  the uses of this module's `Ended` and `end_the_service` outside it (`rg`;
  other enums named `Ended` live in
  `landing/maintenance_run.rs` and `worktree_copying/`) are `management_service_stop.rs:455-539`,
  `service_commit_starts_the_server.rs:100-162`,
  and `end_the_service_the_note_names` at
  `service_units_of_removed_worktrees.rs:197` and `service_server_start_by_the_wrapper.rs:266`;
  only the first prints a cause.
- The same merge,
  the stale "stands mounted" doc comments:
  the edits in `the_refusals_the_endings_make.rs` and `mod.rs` of the forced removal folder
  and in `the_holder_refusals_before_the_unmount.rs` are doc comments only (non-comment diff lines read).
- The same merge,
  "`NotOurs` cannot be reached from `end_it`":
  `end_the_service(directory, instance, None)` (`:455`)
  and `NotOurs` returned only for `Some(mine)` (`service_ended_through_a_pinned_handle.rs:268-271`).
- Merge `49a4604549`,
  "nothing printed changes for the read kind":
  the `BeRead` arm's text is not in the diff of `removal_force_refusal_sentences.rs`.
- The same merge,
  "the head-gone state carries no acts,
  so nothing of what force did is dropped":
  `TheStart::Gone` yields `ForcedActs::nothing()` (`removal_completion.rs:191-197`).
- The same merge,
  its published name has one ledger line:
  `N/source_guard/items_nameable_from_outside_release.txt:12053`.
- The same merge's named item (a),
  the doc blocks of `removal_stop.rs`,
  is mended by `babe33063e` in the range (`removal_stop.rs`:
  the stop's doc stands on `RemovalStop` and `WhatThePlanCouldNotDo` has its own).
- Merge `94ac1a3d58`,
  the failure for a client older than the service names `service stop`:
  `ask_to_retire` writes the retire in the version the greeting announced
  (`N/service/service_client_listen_and_ask_to_retire.rs:551-570`),
  which a newer service reads.
- The frozen-service detector still ends at its bound under interruption:
  `listen_within` reads against a fixed `until` (`service_client_listen_and_ask_to_retire.rs:259-263`),
  an `Interrupted` read continues the loop (`:308`) and the clock check ends it as `Silent`;
  `answered` (`N/service/service_server_start_greeting.rs:176-186`) and the status's `asking`
  (`N/landing/service_route_what_the_status_answers.rs:75-100`) both set a read timeout first.
- The gate after alpha.65 passed whole on a tree equal to the tag (see the tags section);
  it does not run the guest arms.
- Carried and re-read in the alpha.65 export:
  the screen locker's list is one entry,
  `kscreenlocker_g`
  (`N/worktree/worktree_process_inside.rs:353-357`),
  compared with the kernel's fifteen-character name (`:302-326`),
  and its doc names what it gives up (`:331-351`);
  `run_the_pass` of the shutdown unmount pass withdraws the boot's readiness first,
  unmounts only mounts the record verified,
  and calls no signal (`N/worktree_clone_shutdown_unmount_pass/shutdown_unmount_turn.rs`;
  `rg` for signal calls in that folder finds none).

## Not checked

- I ran nothing of the repository,
  not even `--version`.
  Every "reasoned" in this page stays unshown.
- The folders with no changed file are carried,
  not re-read:
  `worktree` (the plain removal and the Git work a removal keeps),
  `subvolume` (the Btrfs removal),
  `lock` beyond `abandoned_locks.rs:261-340` and `lock_holder_record_reads.rs`,
  `process`,
  `shadow`,
  `health` (the doctor report),
  the boot units,
  the machine route facts,
  the mount handler,
  the cancel and finish passes,
  and the shutdown pass beyond `shutdown_unmount_turn.rs`.
  The alpha.63 read already listed as unread in its pass the Btrfs removal files,
  the service's removal queue,
  `the_detached_child.rs`,
  `the_childs_act.rs`,
  the forced act's guest arms and `worktree_removal_a_notes_merge_that_stopped.rs`;
  I did not read them either.
- The relative-part runtime directory:
  no release file about it changed in the range
  (`service_instance.rs` and the binary control's target are unchanged;
  the control is `binary_long_runtime_directory_tests.rs`);
  I carried the alpha.63 page's statement and read nothing of it.
- The service's step ledger,
  the busy-folder repair and the client's write-within block (`1b44f1dc32`,
  `bf03b05834`) are the other part's ground,
  and I read from them only the client's greeting reader.
- The merge messages' red-by-name logs,
  the e2e page's refusal blocks and the red log of the stops-table control
  are their owners' statements and I did not open them.
- I did not read the other reader's page,
  so that the two reads stay apart.
- Not decided:
  whether a plans folder with a mode `check_the_folder` refuses is a state a real account reaches
  (L1 and case 2 need one,
  or a full disk,
  or a read-only common directory).
- Not decided:
  whether a forced removal of an already unmounted clone,
  which asks the unmount again,
  is answered as a scan,
  and so whether "this removal unmounted the clone from its slot" (`removal_force_refusal_sentences.rs:201-203`)
  is exact there;
  I read the sentence and did not read the handler's answer.
- Not decided:
  whether a number can be reused inside the span L9 describes on this machine's pid space.
