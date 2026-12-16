# The second-pass read of the Git wrapper's 0.6.1-alpha.67: the removal and what ends processes

Second pass (same vendor),
not an independent review;
unapproved and non-final

FINDINGS:
0 High,
0 Medium,
13 Low

## Tags and merges read, and how I know each thing

- Tags,
  resolved with `git rev-parse <tag>`,
  committer times from `git log -1 --format=%cI`:
  `monochromatic-git-policy-cli-v0.6.1-alpha.65` is `0b2d264621` (2026-12-07T06:15:32Z),
  `monochromatic-git-policy-cli-v0.6.1-alpha.66` is `c4184092c7` (2026-12-07T09:53:28Z),
  `monochromatic-git-policy-cli-v0.6.1-alpha.67` is `287ba7dd4d` (2026-12-07T14:14:05Z).
  I exported `package/git-policy/cli` of alpha.65 and alpha.67 with `git archive` into `keep/alpha65`
  and `keep/alpha67` of my scratch folder.
  Both exports are whole:
  alpha.65 lists 5721 entries (`git ls-tree -r`) and the export holds 5555 files and 166 links (the `uses/` folders),
  alpha.67 lists 5732 and the export holds 5566 files and 166 links.
- `N/` stands for `package/git-policy/cli/src/native/`.
  Every line number is a line of the file as the alpha.67 tag holds it.
  "Read" means I read the lines cited;
  "reasoned" means I derived it from lines I read and did not run it.
  I built nothing,
  ran no test and no binary (not even `--version`),
  mounted nothing,
  changed no clock,
  wrote nothing in the repository,
  and called Git as `/usr/bin/git` for reads.
  Two facts of other tools come from their manual pages,
  read with `man --pager=cat`:
  `git-worktree(1)` and `git-check-ref-format(1)`,
  and from `zcat` of `zfs(8)`.
- I read first the alpha.65 read of this part,
  `package/git-policy/cli/doc/second-pass-read-of-0.6.1-alpha.65-of-2026-12-07-the-removal-and-what-ends-processes.md`,
  and used its scale.
  Its nine findings are A65-L1 to A65-L9 here.
- `git log --merges --first-parent <alpha.65 tag>..<alpha.67 tag> -- package/git-policy/cli` lists five merges.
  I read all five messages whole (`keep/merges/`):
  - `adc0c8d16a` (2026-12-07T01:44:23-05:00),
    the stops-table control:
    mine,
    case 3.
    The alpha.65 page put it out of range;
    it stands on main after the alpha.65 tag's commit time and is in this range.
  - `b2563ed7f3` (03:57:09-05:00),
    the resumed removal's publish stop and the quoted slot:
    mine,
    cases 1 and 2.
  - `96625da5c5` (07:26:01-05:00),
    the doctor's line for the checkout record:
    mine (the ZFS route's doctor report).
  - `251df3f209` (04:47:52-05:00),
    the stuck-write notice (`N/service/service_reply.rs`,
    `N/service/service_server_connection_handling_the_note_of_a_stuck_landing.rs`):
    the other reader's ground.
    I searched the non-comment lines of its diff for `stop`,
    `retire`,
    `frozen`,
    `shutdown`,
    `drain`,
    `kill`,
    `signal`,
    `terminate`,
    `exit`,
    `deadline`,
    `timeout` and `ceiling` and found two removed `tokio::time::timeout` lines.
    The heartbeat is still written once per interval (`service_reply.rs`,
    `write_the_interval`,
    arm `BeatDue`).
    I read nothing else of it.
  - `05aea27e36` (06:35:56-05:00),
    the repair's step times:
    the other reader's ground (`N/repair/`,
    `N/worktree_copying/worktree_copy_after_lock.rs`,
    `N/worktree_clone_add_route/add_route_run_end.rs`).
    I read none of it.
- The range.
  `git diff --numstat` of the two tags over `package/git-policy/cli` lists 60 paths,
  and `diff --recursive --brief --no-dereference` of the two exports lists the same 60 paths (49 differ,
  11 exist only in alpha.67);
  I compared the two path lists with `diff` (`keep/diffs/paths-from-numstat.txt`,
  `paths-from-brief-diff.txt`).
  A first `diff --recursive` followed the `uses/` links and looped;
  I discarded its output.
  Of my part's folders these hold a changed or added file:
  `worktree_clone_removal_proof_and_plan` (3 sources,
  4 test files),
  `worktree_clone_forced_removal` (`process_session_record.rs` and one test file),
  `worktree_clone_mount_handler` (`handler_mode_words.rs`,
  `handler_mode_arguments.rs`),
  `health/doctor_zfs_route`,
  `machine_route_facts`,
  `service` (the stuck-write files only) and `source_guard`.
  These hold none,
  so they are byte-equal to alpha.65 (a count of 0 for each in the brief diff;
  the positive control is that `health`,
  `machine_route_facts` and the removal's proof-and-plan folder count nonzero there):
  `worktree`,
  `subvolume`,
  `lock`,
  `process`,
  `shadow`,
  `landing`,
  `invocation`,
  `foundation`,
  `command`,
  `checkout_boot_units`,
  `worktree_clone_shutdown_unmount_pass`,
  `worktree_clone_binding_record`,
  `worktree_clone_slot_state`,
  `worktree_removal_deferred_origin_check`,
  `worktree_clone_removal_cancel`,
  `worktree_clone_removal_finish_pass`,
  `worktree_clone_unmount`,
  `worktree_clone_cancel_and_settle_commands`,
  `worktree_clone_record_settling`,
  `worktree_clone_origin_cleanup`,
  `worktree_clone_managed_lock`.
  A `cmp` of every file an alpha.65 finding cites says equal (`keep/diffs/cmp-of-files-cited-by-alpha65-findings.txt`).
- Who a release ends is unchanged.
  The lines of non-test `.rs` files that match `libc::kill`,
  `pidfd_send_signal`,
  `signal_members`,
  `terminate_members`,
  `kill_members`,
  `.signal(` or `killpg` are 103 in each export (line numbers dropped,
  sorted),
  and `diff` finds the two lists equal (`keep/diffs/signal-sites-alpha65.txt`,
  `signal-sites-alpha67.txt`).
  The alpha.65 page counts 100 for what it calls the same set;
  mine includes comment lines,
  and I did not reconcile the two numbers.
  A search of the non-comment diff of every changed non-test source file for `SIGKILL`,
  `SIGTERM`,
  `.kill(`,
  `systemctl`,
  `StopUnit` and `kill(` finds nothing (`keep/diffs/src-non-test-alpha65-to-alpha67.diff`).
- The gates,
  from their pages:
  alpha.66 `14060 tests run: 14060 passed (7 slow), 65 skipped`
  (`package/git-policy/cli/doc/the-gate-after-the-release-of-0.6.1-alpha.66-2026-12-07.md`;
  I read its count line only),
  alpha.67 `14069 tests run: 14069 passed (7 slow), 65 skipped` (the page of that name for alpha.67,
  read from main at `070476cf00`,
  whose tree differs from the tag only by that page,
  by my `git diff --name-only`).
  The alpha.67 page says the gate runs no guest arm and made the same two calls as the alpha.66 gate.
  Neither gate is declared final;
  I use them for "a real run met it".

## High

None found.
The changed non-comment lines that touch my part are few and I read them whole:
`removal_entry_unmount_and_plan.rs:352-371` (a stop's kind and state),
`removal_force_refusal_sentences.rs` and `removal_stop_sentences.rs` (the slot's spelling),
`process_session_record.rs:206-231` (a rule moved into one function,
with the same two letters),
`handler_mode_words.rs` (a constant for a word the parser already matched) and the doctor's new line.
None changes a removal,
a destroy,
a lock or a signal.
The one change of kind is that a resumed publish refusal is now `RemovalStop::PlanUnreadable`,
the kind one force goes past when a plan cannot be read.
No non-test code matches on that kind:
its hits are the constructors (`removal_entry_unmount_and_plan.rs:219`,
`:238`,
`:334`,
`:363`,
`removal_entry.rs:596`,
`removal_resume.rs:170`,
`removal_completion.rs:209`,
`removal_destruction.rs:204`),
the enum (`removal_stop.rs:336`) and the sentence arm (`removal_force_refusal_sentences.rs:56`),
and a forced removal's go-past is decided at the plan read,
before any stop is built (`N/worktree_clone_removal_proof_and_plan/removal_resume.rs:166-185`,
`request.force.is_given()`).

## Medium

None found.
The nearest are L4 (a slot printed bare in forced-removal commands:
it would be Medium if a state with shell syntax in a slot were shown,
and I could not show one) and sites 5 and 6 of L1 (a sentence
that says the clone stands after the pool proved it gone).

## Low

### L1. `ThePlanCouldNotHoldTheAnswer` says the clone stands where it is gone, unproved or out of its slot

- What is wrong.
  The sentence
  (`N/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs:170-176`)
  says the plan "could not hold an answer the kernel gave",
  that "the plan now says less about this clone's own snapshots than the pool does",
  and "No further request was sent,
  the clone stands,
  and the intent and the plan are kept".
  It names no unmount and no way back.
  `b2563ed7f3` mended the resumed entry's publish stop and named the other eight producers in its item (b),
  "did not read whether their states fit".
  I read them by call site,
  because most of the eight are helpers whose state is the caller's.
- What "the clone stands" claims.
  In this file it means the dataset is not destroyed (`removal_stop_sentences.rs:225`,
  `:239`,
  `:325`,
  `:334`,
  `:351`,
  `:356`),
  and a sentence that means the clone is out of its slot says so (`:168` "clone unmounted",
  `:232` "stands unmounted",
  `:319`).
  The merge read it the stricter way,
  at its slot,
  for the resumed publish stop.
  By the file's idiom the sentence is false at sites 5 (head `Gone`) and 6,
  and unproved at site 4;
  by the stricter reading it fits no site,
  because every site is after the clone left its slot
  (`removal_completion.rs:174-177` maps `TheStart::Present` to "the clone is unmounted").
- The sites a release reaches:
  1. `N/worktree_clone_removal_proof_and_plan/removal_completion_head_present.rs:315`
     (`publish_the_plan` in `send_the_remaining`,
     `:296`,
     before that pass sends anything):
     no answer was given,
     since the settlement before it is a pool read,
     so "an answer the kernel gave" is empty;
     the clone is not destroyed.
  2. `removal_completion_head_present.rs:349` (after a chunk's answer),
     `:152` and `:171` (after the batch):
     some of the clone's own snapshots are destroyed,
     the clone stands out of its slot,
     and the sentence is exact but silent on the unmount.
  3. `N/worktree_clone_removal_proof_and_plan/removal_head_destroy.rs:391` (head word `requested`,
     before the destroy is asked):
     nothing is destroyed,
     and "the plan now says less ... than the pool does" is false,
     since every snapshot line is settled before the head step (`removal_completion_head_present.rs:173-177`).
  4. `removal_head_destroy.rs:420`,
     `:445` and `:454` (head word `unknown`):
     the destroy was asked and its effect is not proved,
     so "the clone stands" is unproved;
     the `?` on each publish also returns the plan-write stop in place of the stop the arm was about to return
     (`TheCloneNameWasReused`,
     or the stop of the absence probe),
     so a second fault hides the first.
  5. `removal_head_destroy.rs:484` in `settle_the_head` (`:462-493`):
     with `HeadWord::Gone` (`:437`) the pool has just proved the clone absent and the sentence says it stands;
     with `HeadWord::Refused` (`:440`) the clone stands,
     and the stop replaces the caller's own `TheDestroyStillMetAHolder` or `TheHeadDestroyWasRefused`
     (`removal_completion_head_present.rs:203-240`).
  6. `N/worktree_clone_removal_proof_and_plan/removal_completion_head_gone.rs:154`:
     the path of `TheStart::Gone` (`removal_completion.rs:178-180`,
     "the clone was already gone"),
     and `:122` has just proved it gone,
     yet the sentence says it stands.
- The sites a release does not reach,
  or reaches only as a refusal that cannot happen (reasoned):
  `N/worktree_clone_removal_proof_and_plan/removal_destruction.rs:254` is in `destroy_the_removal` (`:191`),
  which the executable's release code never calls (`rg` of non-test files finds no caller);
  the library target publishes it (`mod.rs:418`,
  `N/source_guard/items_nameable_from_outside_release.txt:11839`),
  so a library caller could reach it.
  `removal_snapshot_settlement.rs:181` and `:230`,
  and `removal_destruction.rs:390`,
  `:405` and `:458`,
  refuse only a repeated attempt number or a line after a `destroyed` one (`plan_record.rs:261-285`),
  a name the plan does not hold,
  or an errno the doc of `attempt_line` says the kernel does not answer.
  The parser refuses a plan that holds either of the first two (`plan_attempt_parse.rs:217-258`,
  `plan_record_bytes.rs:205-240`),
  `push_a_line` takes the highest attempt plus one and skips a name whose last line is `destroyed`
  (`removal_snapshot_settlement.rs:62-72`,
  `plan_record.rs:224-238`),
  and the answer's names are the request's.
  Were one reached,
  the first two print an empty path (`path: std::path::PathBuf::new()`,
  `:181-184`,
  `:230-233`),
  so the sentence would begin "the destruction plan at  could not hold".
  The resumed entry's `settle_the_recorded_names`
  (`removal_entry_unmount_and_plan.rs:332`) cannot raise this stop for the same reason,
  so the mend of A65-L1 is complete for that entry.
- Which faults meet it.
  A plan write the filesystem refuses at that instant (a full disk,
  a read-only common Git directory,
  a permission change):
  one fault.
  Site 5 with `Gone` and site 6 stand after the destroy.
- A real run met it:
  not on record.
  No `_tests.rs` file names the stop kind or its phrase (`rg` of every test file finds none;
  the positive control is `RemovalStop::` in `N/worktree_clone_removal_finish_pass/pass_fixtures_tests.rs` and others),
  and no record page or issue I found names the state.
- What a person loses.
  A wrong belief:
  told the clone stands,
  and not that it left its slot or that the destroy went through,
  they may look for work in a clone that is gone or in an underlay the next mount covers.
  No act the sentence prompts loses anything.
  Its instruction is to read the plan and the snapshots,
  and the next removal resumes:
  with the clone there,
  `removal_resume.rs:226-228` adopts the plan;
  with it gone and the file's head word still `requested` or `unknown` (written before the ask,
  `removal_head_destroy.rs:390-391`),
  `:243-264` takes `TheStart::Gone` and finishes.
  Sites 5 and 6 are the nearest to Medium;
  I weigh them Low for that reason.

### L2. A refused plan write is worded as a failed read, with a clause about a newer grammar

- `N/worktree_clone_removal_proof_and_plan/plan_publication.rs:140-142`,
  for a write the filesystem refuses,
  answers `PlanRefusalCause::Unreadable`
  (the folder's creation does the same at `:84`);
  `plan_refusal.rs:152` says "could not be read",
  and `:239` ends "a later release that knows a newer grammar reads it without changing anything".
  Every plan-write stop prints that message:
  the two stops of `removal_force_refusal_sentences.rs:94-101` (including the resumed publish stop
  that `b2563ed7f3` mended) and the `said` of L1's sites.
  The round's record names it as open
  (`package/git-policy/cli/doc/the-removal-stop-sentences-name-the-unmount-and-quote-the-slot-2026-12-07.md`,
  "What is open").
- Same faults as L1.
  A real run met it:
  not on record.
  What a person loses:
  time spent looking for a newer release's grammar;
  the true cause is the operating system's error in the backticked words of the same message.

### L3. Other stops that follow the unmount say nothing of it

- `prove_the_adds_registration`
  (`N/worktree_clone_removal_proof_and_plan/removal_identities.rs:264-306`) runs after the unmount in both entries
  (`removal_entry_unmount_and_plan.rs:208`,
  `:324`) and can raise `DoesNotAnswer` and `IdentityDiffers`;
  `facts_of` (`removal_entry_facts.rs:137-150`,
  called at `:209` and `:325`) asks the clock,
  whose two refusals are `NoRunNonce` and `NoOwnerIdentity` (`removal_clock.rs:70-85`);
  the resumed `settle_the_recorded_names` (`:332`) and the completion
  (`removal_completion_head_present.rs:309`) can raise `ASnapshotIsNotTheRecordedOne`.
  Their sentences (`removal_stop_sentences.rs:100-113`,
  `:184-188`,
  `:194-201`;
  I did not read the `NoOwnerIdentity` sentence) say nothing was destroyed and the registration stands,
  which is true,
  and do not say the clone has left its slot or name the way back.
  `at_the_unmount` (`removal_self_cancelling_step.rs:115-160`),
  which wraps the start,
  returns every stop unchanged except an `UnmountFailed` at the handler's rollback step,
  so it adds nothing for these.
  `DoesNotAnswer` also says "the pool does not answer" of a registration folder that failed to open
  (`removal_identities.rs:279-290`).
- A real run met it:
  not on record;
  each state needs a registration or a clock that fails after the unmount.
  What a person loses:
  the same as L1,
  a person not told the slot is an empty folder.

### L4. Removal commands outside the removal stop files still print the slot bare (A65-L2, residual)

- What is wrong.
  The round of `b2563ed7f3` quoted the slot in the commands of the removal's two sentence files (case 1).
  These sentences print the same kind of command with the slot bare,
  each line read,
  the argument being the slot string with no quoter in its file:
  - `N/worktree_clone_slot_state/slot_state_next_actions.rs:151` (`git worktree remove {slot}`),
    `:234` (`settle-worktree-clone-record {} --confirm-removal-of {} ...` and `git worktree remove --force {}`),
    `:238` (`cancel-worktree-removal {}` and `git worktree remove --force {}`);
    `:234` and `:238` print where a person runs Git or an add in a slot whose plan cannot be read
    or whose clone stands at the staging folder (`:228-239`).
  - `N/worktree_clone_record_settling/settling_refusal_sentences.rs:176` (`git worktree remove --force {}`,
    `plan.slot`) and `settling_command.rs:281` (`git worktree remove {slot}`,
    from the caller's `slot` at `:268`).
  - `N/worktree_clone_binding_record/registration_removals.rs:152` (`git worktree remove --force {slot}`),
    `registration_resume.rs:204` and `:304`,
    and `add_state_commands.rs:376` and `:379` (their caller passes the slot string,
    `N/worktree_clone_add_route/add_plan_stop.rs:181`,
    in a sentence that quotes the cancel command's slot in its next clause).
  - `N/health/doctor_zfs_route/blocked_removal_checks.rs:213` (`cancel-worktree-removal {}`,
    `facts.slot`),
    `N/worktree_clone_managed_lock/lock_state_words.rs:99` (`git worktree unlock {slot}`).
    The search output is `keep/diffs/commands-printing-a-bare-slot-placeholder-alpha67.txt`;
    it also lists three `{}` sites of the add route and `worktree_removal_held_commits_words.rs:211`
    (which quotes through `operand_after_the_end_of_options`),
    and I claim none of those four.
    The source guard keeps these places on purpose:
    its list `KEPT_PLACES`
    (`N/source_guard/every_printed_command_ends_its_options_first_tests.rs:241`)
    holds 21 places of `slot_state_next_actions.rs` (`:553-557`),
    and one place each of `blocked_removal_checks.rs` and `settling_refusal_sentences.rs`,
    under the class `a-folder-the-layout-rule-closes` (`:208-215`).
- Which slots reach it.
  `slot_of` keys a slot by the destination's last component and refuses a name with `/`,
  a leading dot,
  whitespace or a control character (`N/worktree_clone_binding_record/registration_home.rs:105-119`,
  `N/worktree_clone_mount/slot_name.rs:24-44`),
  so a space cannot print,
  which is the state the alpha.65 page weighed.
  Shell syntax (`;`,
  `&`,
  `|`,
  `$`,
  quotes,
  a backtick) passes `slot_of` and Git's ref rule (`git-check-ref-format(1)` refuses control characters,
  space,
  `~ ^ : ? * [ \`,
  `..` and `@{` and no more).
  The commands of the removal,
  settle and cancel states need a clone,
  and the clone's dataset is `<container>/<slot>` (`N/worktree_clone_add_route/add_route_gate.rs:136-139`),
  whose name `zfs(8)` limits to the class `[A-Za-z_.:/ -]` (the printed class has no digits,
  which a name may hold;
  it has no `;`,
  `&`,
  `|`,
  `$`,
  quote or backtick;
  the add's own note at `add_preflight.rs:296-297` cites OpenZFS's `valid_char`).
  So in a state that has a clone only a leading dash is live,
  and it ends in a refusal:
  `git worktree remove --force -rf` answers "unknown switch" in the guard's measurement with the real program
  (`package/git-policy/cli/doc/printed-commands-end-their-options-2026-12-01.md:105-106`),
  `cancel-worktree-removal -x` refuses an option (`cancel_arguments.rs:202-207`),
  and the settling grammar takes `-x` as the slot (`settling_request.rs:143-153`).
  The round's own comments name `$`,
  `;` and a quote as slot characters (`removal_force_refusal_sentences.rs:66-67`,
  `:225-226`);
  for a slot with a clone they cannot occur.
  The sentences of unfinished-add states (`slot_state_next_actions.rs:151`,
  `add_state_commands.rs:376-379`,
  `registration_resume.rs`,
  `registration_removals.rs:152`) can meet a slot with no clone yet:
  the add's gate does no pool name check (`add_route_gate.rs:224-246`),
  and `name_the_add` reads nothing of the pool (`add_route_plan.rs:119-139`),
  so a `;` slot may get as far as the step that asks the pool for the clone.
  How far it gets,
  and what record it leaves,
  is the add's order and the other reader's ground;
  I did not trace it.
- A real run met it:
  not on record.
  The guard's list records the places and not an incident;
  the leading dash was measured in a fixture,
  with a worktree folder called `-rf` (that page,
  `:93-106`,
  `:212-214`),
  and no incident is named there.
- What a person loses.
  Nothing in a state I could show.
  If an add leaves a record for a slot named `a;b`,
  the pasted `git worktree remove --force a;b` runs `git worktree remove --force a` first,
  and Git names a worktree by the last path components of its path when they are unique (`git-worktree(1)`,
  "If the last path components in the worktree's path is unique among worktrees"),
  so a sibling worktree `a` would be the one removed.
  That is Medium by the scale,
  and it needs a slot name holding shell syntax,
  which is something unusual.

### L5. The doctor's `pass` for the checkout record compares the record with nothing (96625da5c5)

- What is wrong.
  `check_checkout_record` answers `pass` for any record the reader returns
  (`N/health/doctor_zfs_route/checkout_record_checks.rs:137-148`)
  and reads `facts.checkout` only for the finding's command.
  The gate the line stands for refuses on more:
  the kernel's GUID against the record's,
  the dataset's mountpoint against the recorded checkout,
  the container beside it,
  and the checkout not mounted (`N/worktree_clone_mount_handler/mount_path_descendant_mode_plan.rs:168-232`,
  refusals `RecordNoLongerMatches` and `CheckoutNotMounted`,
  sentences at `mount_path_descendant_mode_refusals.rs:171-199`).
  So a record whose GUID the kernel no longer shows prints `pass` while the boot's nested-dataset unit refuses
  and mounts nothing.
  The merge's own item names one such state,
  a record that names a checkout other than the route's configured one,
  which the gate does not compare either,
  since it acts on the record's checkout;
  the others are wider.
- Which faults meet it.
  A checkout dataset destroyed and made again,
  or moved,
  with the old record left;
  the design anticipates it (`--replace` and `replace-token-differs`,
  `N/worktree_clone_mount_handler/handler_mode_arguments_option_reads.rs:224-236`).
  The line prints the dataset,
  GUID,
  pool and container (`checkout_record_checks.rs:140-147`),
  so a person can compare;
  the line does not.
- A real run met it:
  not on record.
  The guest run of 2026-12-04 met the absent record only
  (`package/git-policy/cli/doc/doctor-s-route-report-on-the-checkout-the-pages-migration-made-2026-12-04.md`,
  the section `the-record-is-taken-away`),
  and the gates run no guest arm.
- What a person loses.
  A boot that mounts no nested dataset after a report that said pass.
  Nothing is destroyed,
  and the gate's own refusal names the cause and the command.
  A smaller gap on the same line:
  a refusal of the record's folder reaches the line as its reason alone
  (`N/machine_route_facts/the_checkout_record_read.rs:122-136`),
  printed after the record file's path,
  so "its owner is user 0 ..." names no folder.

### L6. The doctor's recording command prints the checkout bare, for a person to run as root

- `the_words_to_record`
  (`N/health/doctor_zfs_route/checkout_record_checks.rs:185-191`)
  builds `<install path> <words> record-checkout --checkout <checkout>`
  from `facts.checkout.display()` with no quoting,
  and the finding tells a person to run it as root (`:152-158`).
  The configuration only requires the checkout to be absolute
  (`N/worktree_clone_mount_handler/sweep_configuration.rs:289`),
  so a space,
  `;` or `$` can stand in it.
  The guard of printed commands does not see the line,
  reasoned from its module doc (`every_printed_command_ends_its_options_first_tests.rs:1-60`):
  the command is built in a `format!` outside a backticked segment.
- A path with a space is split into words,
  and the grammar refuses the extra word (`handler_mode_arguments_option_reads.rs:243-250`,
  `UnexpectedArgument`),
  so nothing is recorded.
  A path with `;` or `$(...)` runs shell syntax as root;
  the path comes from the route's root-owned configuration,
  which keeps it out of another account's hands (reasoned).
- A real run met it:
  not on record.
  What a person loses:
  a refusal in the usual case,
  a command of the path's own text run as root in the unusual one.

### L7. Standing: a refusal with an older plan standing points at lines the message lacks (A65-L3)

- The files are byte-equal and the lines are the alpha.65 page's,
  not re-read:
  `the_state_the_arm_is_told`
  (`N/worktree_clone_removal_proof_and_plan/the_holder_refusals_before_the_unmount.rs:310-320`)
  answers `TheCloneStandsAtItsSlot` whenever an older plan stands,
  and `removal_resume.rs:330` asks it with `ForcedActs::nothing()`;
  `the_state_the_sentence_names` maps it (`N/worktree_clone_forced_removal/the_holders_a_force_ends.rs:236-247`);
  the clause prints "the lines of the acts of force this message carries"
  (`N/worktree_clone_forced_removal/the_refusal_sentences.rs:519-535`),
  while `the_stop_carrying_the_lines` adds lines only when there are some
  (`N/worktree_clone_removal_proof_and_plan/a_stops_first_act.rs:62`).
  Not met;
  the clause says more than the code and the rest of the sentence is true.

### L8. Standing: the record folder's window is swept only for gone holders (A65-L4)

- `N/lock/lock_holder_record_reads.rs:67` bounds a pass at 512 entries
  and `:142` takes the first of the folder's own listing (both re-read);
  its `sweep` removes only a record all of whose holders are gone,
  as the alpha.65 page read it (`:287-307`).
  `README.md:6221` and `SPEC.md:17400` say a folder "shrinks by one window per command that takes a lock"
  (the lines moved with this range's edits;
  the sentence is unchanged).
  A window of records that read as alive or unknown never shrinks.
  Met:
  the cost the bound answers (issue 6923),
  not a run of this finding's own state.
  At 2026-12-13T02:30:02+00:00 Codex reproduced [retained records][held-window].
  The change at `16024d92ff` lets a cleanup reading advance past these records.
  Proof about a lock still sees only the first bounded group.
  A person loses the clearing of an abandoned lock that a record outside the window explains,
  so the bounded wait.

[held-window]: ../../../../doc/troubleshooting/git-lock-record-cleanup-stays-on-the-same-files.md

### L9. Standing: a service removes its note by reading it and then unlinking it (A65-L5)

- `N/service/service_server_pid_note_of_an_instance.rs:805-814` (re-read):
  read at `:805`,
  compare at `:813`,
  unlink at `:814`.
  A second service of the instance that renames its own note in between loses it (reasoned).
  Never met;
  `service stop` then finds no note and says to end the process by hand.

### L10. Standing: the note's proof compares the boot and the start tick only (A65-L6)

- The files are byte-equal and the lines are the alpha.65 page's,
  not re-read:
  the note's four parts (`N/service/service_server_pid_note_of_an_instance.rs:273-290`,
  `N/lock/lock_holder_records.rs:199-225`),
  the boot proof (`service_server_pid_note_of_an_instance.rs:569-620`,
  `N/service/service_ended_through_a_pinned_handle.rs:225-290`),
  and the start-tick proof (`service_ended_through_a_pinned_handle.rs:330-352`,
  `N/process/member_signalled_through_its_pidfd.rs:243-256`).
  A note of this boot written in another PID namespace that shares the runtime folder names a number of that namespace.
  Never met;
  a coincidence of number and start tick this account cannot reach in one namespace.
  `PinnedMember::open` (`member_signalled_through_its_pidfd.rs:277-300`,
  re-read) reads the start tick,
  opens the descriptor and reads the tick again before it returns a held pin.

### L11. Standing: the stop's refusal says "does not answer" after a greeting and a retire (A65-L7)

- Re-read:
  `N/invocation/management_service_stop.rs:694-756` asks a greeting service to retire (`:718`),
  waits,
  and calls `end_one_that_did_not_leave` (`:728`);
  `AnotherBoot` and `Unproven` print `nothing_was_sent` (`:520`,
  `:529-531`),
  whose sentence (`:353`) says the service "is there ... and does not answer" and "nothing was sent".
  Not met;
  the remedy it gives is the right one.

### L12. Standing: the frozen-service answer names three of six states where `service stop` ends nothing (A65-L8)

- The files are byte-equal and the lines are the alpha.65 page's,
  not re-read:
  `N/landing/service_route_what_the_status_answers.rs:237-243` names an older release's note,
  an abstract address (`service_server_pid_note_of_an_instance.rs:706`) and a host that cannot read its boot identity
  (`N/lock/lock_holder_records.rs:199-225`);
  the stop also ends nothing for a start time not spelled as the kernel writes it
  (`N/service/service_ended_through_a_pinned_handle.rs:382-385`),
  a refused descriptor or unreadable record (`:411`) and a refused signal (`:453`),
  and a commit that meets such a frozen service fails with no cause logged
  (`N/service/service_commit_starts_the_server.rs:100-162`).
  A refused descriptor was met by a real gate test
  (`doc/troubleshooting/a-gate-test-that-signalled-the-first-process-of-its-container.md`,
  which exists at the tag);
  the sentence's omission was not.
  A person loses one command and a failed commit until they read the stop's own sentence.

### L13. Standing: the locked unit's name is read from the holder's number alone (A65-L9)

- `N/worktree_clone_forced_removal/the_stop_of_one_locked_unit.rs:296-345`
  (re-read) reads the holder's `/proc/<number>/cgroup`,
  and the stop asks the manager to stop the unit that line names;
  neither the start tick nor the namespace is checked between the weighing and the stop.
  Never met;
  it needs two forces,
  a locked-unit holder and a number reused within the span,
  and what is stopped is a unit of the person's own manager,
  which can start it again.

## The cases the session asked

### Case 1: the resumed publish stop and the quoted slot (`b2563ed7f3`)

- The state can be reached,
  and the sentence is now true there.
  `the_steps_of_a_resumed_plan` (`removal_entry_unmount_and_plan.rs:306-373`) asks the unmount again (`:314-316`),
  proves the registration (`:324`),
  opens the plan folder (`:333-351`) and publishes (`:352-371`).
  A refused publish now builds `PlanUnreadable` with `BePublished` and `TheCloneIsUnmountedAndItsPlanStands`
  (`:363-370`),
  the state the folder step answers (`:348-349`).
  Its sentence (`removal_force_refusal_sentences.rs:94-101`,
  `:219-297`) says this removal unmounted the clone from its slot before it tried to write its plan,
  that nothing was destroyed,
  that the destruction plan stands,
  that no force count passes the stop,
  and names `cancel-worktree-removal -- <quoted slot>` or the removal again.
  `rg` finds no "clone stands" in `removal_force_refusal_sentences.rs` or `plan_refusal.rs` (positive control:
  the same search finds it in `removal_stop_sentences.rs`).
  What a person meets:
  the plan's own refusal message first (with L2's wording),
  then that paragraph.
- Why the state is exact.
  The read-back is in memory before the write (`plan_publication.rs:115-139`),
  and the write renames last (`N/foundation/private_storage_replacing_a_record.rs:100-116`),
  so a refused publish leaves the earlier plan,
  which is what the sentence says.
  The unmount answered before it:
  a clone that is not at its slot is refused by the handler,
  because `verify_the_slot` compares the slot's mount row with the clone's dataset name
  (`N/worktree_clone_unmount/unmount_checks.rs:214-223`,
  `compare_the_row` at `:266-276`),
  unless an unmount a stopped sweep left staged is finished by this same request
  (`N/worktree_clone_mount_handler/sweep_unmount_under_the_claim.rs`,
  `recover_a_staged_unmount`,
  answered as `UnmountOutcome::Unmounted`).
  So a plan-write stop is reached only after an unmount answer of done,
  and "this removal unmounted the clone from its slot" is true of the request (reasoned;
  I did not read `look_again_at_the_slot`).
  This narrows the alpha.65 page's "Not decided" for a removal without force:
  a clone that is fully out of its slot is refused,
  and one an earlier run left staged is answered as `Unmounted` by the recovery,
  where the sentence is true of the request and inexact in that an earlier run had begun the unmount.
  The forced route over a clone standing at the staging folder (`slot_state_next_actions.rs:238`,
  "unmounts it where it stands") I did not read;
  it stays not decided.
- A slot printed bare in a command,
  in the folder's sentences:
  none.
  I listed every backticked command
  with a slot placeholder in the non-test sources of `N/worktree_clone_removal_proof_and_plan/` and read each binding:
  `quoted_slot` and `cancel_slot` are `crate::stale_ref_lock_message::shell_quote` of the slot
  (`removal_force_refusal_sentences.rs:75-76`,
  `:136-137`,
  `:161-162`,
  `:235-236`;
  `removal_stop_sentences.rs:255-256`,
  `:280-281`;
  `removal_stop_sentences_for_the_holders.rs:81-82`,
  `:124-125`;
  `the_failed_acts_receipt_sentence.rs:225-226`,
  `:269-270`),
  and the quoter is `N/lock/stale_ref_lock_message.rs:56-59`.
  The mark `--` stands after the options for `git worktree remove`,
  `git worktree unlock` and `cancel-worktree-removal` (the cancel grammar takes it,
  `N/worktree_clone_removal_cancel/cancel_arguments.rs:189-200`);
  the settling command prints no mark because its grammar refuses one
  (`N/worktree_clone_record_settling/settling_request.rs:137-141`).
  Three words stay `<slot>` because their stops carry no slot:
  `removal_force_refusal_sentences.rs:147` and `:186`,
  and `removal_stop_sentences.rs:362`.
  The claim does not hold outside the folder:
  L4.
  The quoting is harmless and nearly idle:
  for a slot with a clone,
  only the leading dash is a live case (L4).
  One more gap in the grammar,
  not weighed:
  a slot that begins with `--` has no spelling the settling command takes (`--x` is read as an option,
  and `./--x` holds a `/` that `settling_request.rs:100-104` refuses).

### Case 2: the other producers of `ThePlanCouldNotHoldTheAnswer`

- The eight producers by line,
  and the answer for each from the call sites of L1:
  - `removal_snapshot_settlement.rs:181` and `:230`:
    not reached as a refusal;
    an empty path if reached.
  - `removal_destruction.rs:254`:
    no call from the executable's release code.
  - `removal_destruction.rs:390`,
    `:405` and `:458`:
    not reached.
  - `removal_head_destroy.rs:499` (`publish`,
    `:496-505`):
    reached at L1 sites 3,
    4 and 5;
    the sentence fits the dataset-stands idiom for head words `requested` and `Refused`,
    is unproved for `unknown`,
    and is false for `Gone`.
  - `removal_completion_head_present.rs:381` (`publish_the_plan`):
    reached at L1 sites 1 and 2,
    where "stands" fits the idiom and the sentence says nothing of the unmount;
    the same helper's other caller,
    `removal_completion_head_gone.rs:154`,
    is site 6,
    where the clone is gone.
- So at sites 1 to 5 the sentence says "the clone stands" of a clone that this run,
  or an earlier run whose live intent this run adopts,
  took out of its slot,
  and names neither;
  at site 6 this run unmounted nothing and the clone is gone.
  "No further request was sent" is true at every site (reasoned from the order of each).

### Case 3: the stops-table control (`adc0c8d16a`)

- Face one:
  the table kept this machine's first process and the runner with their state letters,
  and `what_changed_between` compared them whole,
  so the scheduler moving a live process from `R` to `S` read as a change no signal made.
  At the tag the rows are compared as `(number, start time, has exited)` through `as_a_signal_reads_it`
  (`N/worktree_clone_forced_removal/the_stops_the_act_makes_tests.rs:783-844` for the comparison,
  `:846-850` for the helper).
  Face two:
  the table lists this process and the children the control states (`the_table_this_control_reads`,
  `:727-767`) and no longer walks the whole tree,
  so a neighbouring test's child that ends between the two reads is not reported.
  The alpha.65 page described the tree-walk face from the pre-merge file.
  The record page is
  `package/git-policy/cli/doc/a-tables-two-reads-hold-two-facts-a-suite-beside-them-can-move-2026-12-06.md`.
- The release code's rule is unchanged in effect.
  `ProcessRecord::has_exited`
  (`N/worktree_clone_forced_removal/process_session_record.rs:206-208`)
  now returns `a_state_letter_has_exited(self.state)` (`:229-231`),
  which is `state == 'Z' || state == 'X'`,
  the two letters the alpha.65 page read at `:206-208`;
  I read the whole diff of the file.
  The five release uses are the same (`process_session_record.rs:400`,
  `the_path_holders_in_the_commands_namespace.rs:166`,
  `the_tasks_the_act_weighs.rs:393`,
  `the_path_holders_the_command_ends.rs:515`,
  `the_act_the_removal_asks_for.rs:370`),
  and each reads one record and compares no two letters.
- The comment at `the_stops_the_act_makes_tests.rs:659` ("The gate of 2026-12-04 met exactly that:")
  follows the sentence of `:657-658`,
  on a neighbour's end reported by a reader that walked the whole tree,
  so "that" points at the neighbour.
  Its continuation (`:660-663`) describes another incident:
  the control named this machine's first process and the runner took the `SIGTERM`
  (`doc/troubleshooting/a-gate-test-that-signalled-the-first-process-of-its-container.md`,
  read:
  it is that incident).
  The merge's item (d) asked for a mend on main;
  it is not mended at the tag.
  This is test code with no removal,
  commit,
  process or sentence in it,
  so I do not count it.

## What became of the alpha.65 findings of this part

- A65-L1 (the resumed publish stop says a snapshot answer could not be held):
  answered for that stop (case 1);
  the same sentence stays at the sites of L1 here.
- A65-L2 (older removal sentences print the slot bare):
  answered in the removal's two sentence files,
  six sentences (case 1);
  stands at the sites of L4 here.
- A65-L3 to A65-L9:
  stand,
  the files byte-equal (L7 to L13 here,
  in that order).
- The alpha.65 page's case 3 (the stops-table control) is in range and read here.
- Its case 4 (a removed worktree's sweep sends no retire to an older release's service):
  `service_units_of_removed_worktrees.rs` and `worktree_removal_stops_units.rs` are byte-equal,
  so still so.

## What holds

- `b2563ed7f3`,
  "removal_entry_unmount_and_plan.rs lines 363 to 370 now builds PlanUnreadable with BePublished
  and TheCloneIsUnmountedAndItsPlanStands,
  the state the folder step answers at lines 334 to 350":
  true at the alpha.67 tag,
  the same numbers.
- The same merge,
  "No sentence of this stop says the clone stands":
  true (case 1).
- The same merge,
  "the printed refusal now names the plan's file where it named the plans folder":
  true (the nested `refusal.message` now takes the plan's file,
  `removal_force_refusal_sentences.rs:96`).
- The same merge,
  "no exit status,
  claim,
  cancelling step or receipt reads the kind":
  the two kinds' qualified names occur in non-test files only in the producers (`removal_completion.rs`,
  `removal_destruction.rs`,
  `removal_entry.rs`,
  `removal_entry_unmount_and_plan.rs`,
  `removal_resume.rs`) and in `removal_force_refusal_sentences.rs`;
  the stop kind `PlanUnreadable`,
  which the merge moved the resumed publish into,
  is matched by no non-test code either (the High section).
- The same merge,
  "every backticked command that carries a slot prints `quoted_slot` ... and no bare slot placeholder in a command":
  true for the folder,
  with the three `<slot>` words its item (d) names;
  not true of the crate (L4).
- The same merge,
  item (b),
  eight producers:
  true,
  and read here (case 2).
- The same merge,
  "the settling command is quoted with no mark":
  the grammar refuses the mark (case 1).
- `adc0c8d16a`,
  "no cut changes what the tool does",
  for the one release file it touches:
  true (case 3).
- `adc0c8d16a`,
  item (d),
  the comment at line 659:
  true,
  and unmended at the tag (case 3).
- `96625da5c5`,
  "No second parser:
  the new read calls `read_record` at `record_checkout_mode_record_file.rs` line 62":
  true (`N/machine_route_facts/the_checkout_record_read.rs:70` calls it;
  I read the two new non-test files whole and found no parse or file read of their own).
- The same merge,
  "every refusal of the reader becomes the unreadable state ... never the words of the missing state":
  true (`the_checkout_record_read.rs:91-107`;
  the finding's text at `checkout_record_checks.rs:162-166`).
- The same merge,
  "the line sits between service-unit and backup-coverage":
  true (the `CheckReport::new` order in `N/health/doctor_zfs_route/later_checks_report_lines.rs`).
- The same merge,
  "README.md and SPEC.md both name five answering lines and the backup coverage as the one that cannot":
  true (`README.md:3665-3680`,
  `SPEC.md:1026-1045`).
- The same merge,
  the owner look-up:
  partly.
  Both reads compare the file's owner with the caller's effective uid through `read_file_only_root_may_write`
  (`N/foundation/file_only_root_may_write.rs:173-232`),
  but `read_record` also demands that the record's folder be owned by that account with no group or other write bit
  (`N/worktree_clone_mount_handler/record_checkout_mode_record_file.rs:62-72`,
  `:285-320`),
  which the configuration read does not.
  The route section ran as root in the guest run's log (it opened the device and named a path under `/root`),
  where the root-owned folder and file pass both,
  so the conclusion holds for a root run (reasoned).
- The same merge,
  "a record that stands but names another checkout prints as pass;
  the line does not compare":
  true,
  and L5 shows it is the narrowest of the states.
- Who a release ends is unchanged (the signal sites and the diff search in the tags section).
- `PinnedMember::open` pins before it signals (L10).
- The screen locker's list is still one entry,
  `kscreenlocker_g`,
  compared with the kernel's fifteen-character name (`N/worktree/worktree_process_inside.rs:296-357`).

## Not checked

- I ran nothing of the repository,
  not even `--version`;
  every "reasoned" stays unshown.
  No removal,
  no ZFS mount and no guest arm ran,
  and the gates run no guest arm.
- The folders with no changed file are carried,
  not re-read,
  except the lines I name:
  `worktree` (the plain removal and the Git work a removal keeps),
  `subvolume` (the Btrfs removal),
  `lock` beyond `lock_holder_record_reads.rs`,
  `process` beyond the pin,
  `shadow`,
  the boot units,
  the machine route facts beyond the new read,
  the mount handler beyond the files I name,
  the cancel and finish passes,
  the shutdown unmount pass,
  the screen locker beyond its list,
  and the relative-part runtime directory.
  The alpha.63 and alpha.65 reads left the Btrfs removal files,
  the service's removal queue,
  `the_detached_child.rs`,
  `the_childs_act.rs`,
  the forced act's guest arms and `worktree_removal_a_notes_merge_that_stopped.rs` unread,
  and I did not read them either.
- The other reader's ground (`251df3f209`,
  `05aea27e36`,
  the add route's order of steps),
  apart from the search named in the tags section.
- The merge messages' red-by-name logs and the kept logs they cite:
  I opened none.
- Whether `git worktree remove --force -- <slot>` takes the mark:
  it rests on the source guard's recorded measurement (`N/worktree/shell_quote_tests.rs`),
  which I did not run.
- Whether the installed root file accepts the doctor's `<install path> <words> record-checkout ...` spelling
  with the install path first:
  the gate's own refusal prints the words without the path (`mount_path_descendant_mode_refusals.rs:171-177`),
  and no guest arm of this release ran.
- `look_again_at_the_slot`,
  and so the last step of the reasoning that a clone out of its slot is refused (case 1),
  and the forced route over a clone at the staging folder.
- The count of 103 signal lines against the alpha.65 page's 100:
  not reconciled.
- Not decided:
  whether the folders that keep the bare slot can take the delegation the removal's folder uses.
- I did not read the other reader's page.
