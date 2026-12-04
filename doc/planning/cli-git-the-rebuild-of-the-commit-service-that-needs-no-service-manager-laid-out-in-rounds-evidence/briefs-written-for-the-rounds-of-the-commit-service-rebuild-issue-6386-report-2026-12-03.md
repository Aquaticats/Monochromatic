# The briefs for the rounds of the commit service rebuild (issue 6386): report

Unapproved and non-final.
A Pi run on DeepSeek wrote this report and `keep/briefs.json` beside it.
The coordinating session declares completion.

What this run did:
read the plan,
the second reader's check of it,
the records the rounds rest on,
and the unmerged branch's specification files;
checked every one of the reader's corrections against `main` with file and line;
settled the list of rounds;
and wrote fifteen briefs.
What it did not do:
change any file of the repository,
commit,
push,
build,
run a test,
run a container,
start a guest,
or start a round.
It ran no `cargo`,
no `mise run` and no `systemd-run`.

The base.
The worktree came at `main`'s `02d37940fd`.
`origin/main` moved three times while this run read,
and each time the run merged it with plain `git merge origin/main` and re-checked every citation:
`4c273dcfbc`,
then `d5f5826598`,
then `b3cd68a4ea`.
Every line cited in `briefs.json` was read at `b3cd68a4ea`.
No commit of this run exists,
because the task writes only into its scratch folder.

The rounds are named by the plan's letters and this run adds `A0`.
`A0` is the round its second reader's correction to `A1` adds,
and `D2` is two rounds,
`D2a` and `D2b`,
as that reader splits it.

## The rounds after the corrections

- `A0`,
  `git-policy-cli-one-taker-of-a-stale-service-address-wins-and-the-other-leaves-the-winner-alone`.
  Waits for nothing.
  Can start today.
- `A1`,
  `git-policy-cli-the-first-commit-of-a-worktree-starts-its-service-with-no-service-manager`.
  Waits for `A0`.
  Can start once `A0` is merged.
- `A2`,
  `git-policy-cli-the-services-log-file-has-a-cap-and-the-journal-keeps-the-same-lines-beside-it`.
  Waits for `A1`.
- `A3`,
  `git-policy-cli-the-pid-note-names-the-process-and-only-that-process-is-ever-ended`.
  Waits for `A1`.
- `A4`,
  `git-policy-cli-service-stop-asks-this-worktrees-service-to-leave-and-ends-a-wedged-one`.
  Waits for `A1` and `A3`.
- `A5`,
  `git-policy-cli-a-commit-whose-service-is-frozen-is-served-by-a-fresh-service-at-most-once`.
  Waits for `A1`,
  `A3`,
  `A4` and `B2`.
- `A7`,
  `git-policy-cli-the-real-git-the-service-runs-is-recorded-beside-its-own-socket`.
  Waits for `A1`.
- `B1`,
  `git-policy-cli-the-sweep-and-the-is-it-gone-question-read-the-services-own-records`.
  Waits for `A3`.
- `B2`,
  `git-policy-cli-a-service-of-a-newer-release-is-kept-and-an-older-one-is-replaced`.
  Waits for `A3`.
- `B3` gets no brief:
  one stated sentence,
  for the reason under "The rounds that got no brief".
- `C1`,
  `git-policy-cli-the-manager-is-an-enhancement-that-never-holds-up-the-commands-own-start`.
  Waits for `A1`,
  `A3` and `B2`.
- `C2`,
  `git-policy-cli-an-earlier-releases-units-are-retired-without-provisioning-anything`.
  Waits for `A1` and `C1`.
- `D1`,
  `git-policy-cli-every-path-that-provisioned-now-asks-the-commands-own-start`.
  Waits for `A1`,
  `A5`,
  `A7`,
  `B1`,
  `B2` and `C2`.
- `D2a`,
  `git-policy-cli-provisioning-the-unit-templates-and-the-unit-writing-guard-are-gone`.
  Waits for `A1`,
  `A3`,
  `A7`,
  `B2`,
  `C1`,
  `C2`,
  `D1`,
  and the branch `test/git-policy-cli-issue-6286-the-reload-proof-plants-one-reload-on-one-machine-and-meets-an-earlier-releases-unit-text`.
- `D2b`,
  `git-policy-cli-the-dbus-client-keeps-only-what-the-forced-removal-and-the-route-read`.
  Waits for `D2a`.
- `E1`,
  `git-policy-cli-the-packages-words-say-what-the-build-does-after-the-rebuild`.
  Waits for every round above,
  for the branch named under `D2a`,
  and for the branch `feat/git-policy-cli-a-handed-on-removal-that-finished-with-something-left-to-do-is-told-at-the-three-commands-that-name-its-slot`.

`A6` gets no brief and no round:
its fallback folder is built inside `A1`,
which is the reader's correction 3.

One round does not wait for the base in substance and waits for it anyway:
`B2`,
the release order.
Its state needs nothing of `A0` to `A4`,
but it adds a release file to `service/mod.rs` and so does `A3`,
so the two are put one after the other rather than beside each other.
That is the only place where this run's order is stricter than the state's own needs.

The waits that come from a live round,
each read from the round's own prompt and branch:

- `D2a` and `E1` wait for the round on issue 6286,
  whose branch changes `package/git-policy/cli/mise.toml`,
  `package/git-policy/cli/bin/service-manager-proof.ts` and `package/git-policy/cli/README.md` (measured:
  `git diff --name-only 68ab81084d <branch>` answers eleven files,
  eight of them under those two folders plus the README).
- `E1` waits for the round whose branch is `feat/git-policy-cli-a-handed-on-removal-...`,
  whose prompt tells it to make `package/git-policy/cli/README.md` and `SPEC.md` true,
  and which is live in this repository's worktrees but has pushed no branch yet.
- No round waits for the round on issue 6426:
  it merged on `main` as `9cddf35b82` while this run read,
  and its merge brought `service/service_server.rs`'s exit changes and eleven README and SPEC sentences with it.
  The collision the second reader saw between that round and `A3` is therefore gone.

Two checks this run ran over its own list,
with their results:

- no two briefs name one file unless one of the two waits,
  directly or through other rounds,
  for the other:
  no unordered pair among the fifteen.
- every quoted line of every brief is copied from its record and found there word for word:
  seventy-five quoted lines,
  none unmatched,
  against the eight records named under "Every recorded decision" below.

## Each of the second reader's corrections, checked against `main`

"Read" below names the file and line this run opened at `b3cd68a4ea`.

### Findings for the whole plan

- Drift withdrawn by the reader itself,
  and this run found the same:
  no line the plan cites moved after its last re-read at the plan's own base.
  Where a line has moved since,
  the drift is the plan's own age and not the reader's finding,
  and each is named in "What I added beyond the reader's corrections".
- The reader says the plan's section on "the five details the earlier draft left for the owner" is wrong that the earlier draft "stands in no repository record":
  three of the five stand in `doc/handover/questions-for-the-owner.md:4527` to `:4545` (read:
  the grace period after `START_WAIT`,
  the claim file's name,
  the shorter bound for an alive-but-stopped service),
  and the two others stand in issue 6386's second comment.
  **Holds in part**:
  the plan is right about the draft and wrong to imply its questions are unrecorded.
  Nothing in the briefs rests on that sentence.
- The three parts of the file-sharing finding.
  (a) `landing/mod.rs` changes in `A1`,
  because `A1` deletes two `landing/` files whose lines are there (`landing/mod.rs:218` and `:969` hold them).
  **Holds**,
  and `A1` lists it.
  (b) `source_guard/items_nameable_from_outside_release.txt` is read by `source_guard/nothing_becomes_nameable_from_outside_tests.rs:53`,
  so a round whose binary control names a `git_policy_cli::` path adds a line to it.
  **Holds**:
  the branch's `binary/binary_service_starts_tests.rs:21` names `git_policy_cli::service_server_start_by_the_wrapper::{...}`.
  The briefs carry the ledger under `files` in `A1` and `D2a` only,
  so no two briefs share it;
  the rounds whose binary controls might need a line are told in their own body to add it and report it.
  (c) `A1` needs the guard exception.
  **Holds**,
  and the owner's answer of 2026-12-02 decides it,
  so the brief builds it.
- The two order faults:
  `A3`'s wait for `A7` while both stood in one wave,
  and `A5`'s wait for `A4` while both stood in one wave (`doc/planning/cli-git-the-rebuild-of-the-commit-service-that-needs-no-service-manager-laid-out-in-rounds.md`,
  the wave lists and each round's "Waits for").
  **Holds**:
  `A3` waits only for `A1` here,
  and `A5` is its own wave after `A4`.

### The plan's round A1: the first commit starts the service

- Its controls cannot carry over unchanged,
  because the branch's binary control asserts the pid note and the Git record that other rounds own:
  read `git show 7683cdd75f:package/git-policy/cli/src/native/binary/binary_service_starts_tests.rs` at `:83` to `:85`,
  `:89` to `:90`,
  `:105` to `:112` and `:145` to `:147`.
  **Holds**,
  and the brief says which identifications belong to `A3` and `A7`.
- The branch's start file's `PID_NOTE_ENDING` at `:34`,
  `pid_note()` at `:142`,
  and `end_the_service` at `:308` inside `if scope_asked` at `:301` to `:313` (read in `service_server_start_by_the_wrapper.rs` on the branch).
  **Holds**,
  and the brief leaves all three to `A3` and `C1`.
- `read_a_regular_file` at the branch's `:659` is branch-only:
  `rg --line-number 'read_a_regular_file'` over `package/git-policy/cli/src/native` answers nothing,
  and `foundation/plain_file.rs` exists.
  **Holds**,
  and the brief forbids adding a second reader.
- Detail 2 struck,
  and a round of its own for the takeover claim.
  Read `service/service_server_socket_binding.rs:147` to `:150` ("Two services started on one path at the same moment are the caller's to avoid") and `:171` to `:172` (`remove_file` then `bind`,
  two steps),
  and the branch's `service_address_takeover_claim.rs` top doc,
  which records that "the review of `76a08c9fac` reproduced it with the built binary".
  **Holds**:
  a real run met it on the branch and it loses work,
  so it gets a fix with a control and a round of its own (`A0`),
  which lands before `A1` makes the state reachable.
- `A6`'s fallback belongs in `A1`:
  `binary/binary_service_no_manager_tests.rs:91` removes `XDG_RUNTIME_DIR`,
  `landing/service_route.rs:305` answers `NoRoute::NoRuntimeDirectory` without one,
  and the decision's Alpine proof leaves it unset.
  **Holds**,
  folded into `A1`.
  One qualification the reader did not make:
  the plan's `A1` "Runs" line already says the proof leaves `XDG_RUNTIME_DIR` unset,
  so the plan contradicted itself and did not only order `A6` wrongly.
- The self-invocation guard,
  the record and the planning page:
  `source_guard/no_self_invocation_rules_tests.rs:129` is the `ALLOWED` list with four entries,
  and `doc/planning/cli-git-no-self-invocation.md:49` to `:61` is the rule as built.
  **Holds.**
  This run adds one thing the reader did not:
  the branch's start file matches none of the guard's present rules,
  because it forks and calls `execv` instead of `current_exe` or `Command::new(`,
  so the one `ALLOWED` entry would be a no-op unless a rule names the act.
  The brief requires a rule that names it and one entry that excuses the one file,
  and says the rule's text is the round's own choice.
- The printed-program quoting that `main` added to the deleted landing files:
  read `95233498af`,
  whose diff of `landing/service_messages_of_no_service_and_no_manager.rs` adds `crate::shell_quote::shell_quote`.
  **Holds**,
  and the brief says the quoting goes with the file.
- `HOM`:
  the fallback folder derives from the injected home.
  **Holds** as a rule application,
  and the brief says it.

### The plan's round A2: the log's cap

- The cap is a shipped limit under `LQM`:
  the branch's `LOG_BYTES_KEPT: u64 = 4 * 1024 * 1024` at `service_server_log_file_of_an_instance.rs:41`,
  and `AGENTS.md` rule `LQM`.
  **Holds**,
  and the brief makes the cap conditional on a measurement or the owner's decision.
- The journal files have no other round:
  the twenty-two live prompts name none of them,
  searched for every file name of this run's rounds.
  **Holds.**

### The plan's round A3: the pid note

- Remove `A7` from `A3`'s waits:
  the two share no file.
  **Holds**,
  and `A3` waits only for `A1`.
- Decide which pieces `A1` carries.
  **Holds**,
  decided in `A1`'s brief as above.
- `service/service_server.rs` is cited by the round on issue 6426.
  **Held when the reader wrote it and no longer holds**:
  that round merged as `9cddf35b82`,
  and `main` now carries its exit changes.
- Any `pub` item a binary control names needs a line in the ledger.
  **Holds**,
  and `A3`'s brief says so.
- A pid-reuse kill could lose another process,
  and the eight controls are in proportion.
  **Accepted**,
  with one addition:
  `main` already holds the pinning the note needs,
  `process/process_tree.rs:42` to `:48` and `process/member_signalled_through_its_pidfd.rs` with `PinnedMember`,
  `signal`,
  `signal_through` and `has_ended`,
  so the brief suggests reusing it rather than adding the branch's second wrapper.
  That is a suggestion in the brief,
  because no record decides it.

### The plan's round A4: `service stop`

- The file the plan calls `landing/service_client_listen_and_ask_to_retire.rs` is `service/service_client_listen_and_ask_to_retire.rs`:
  `rg --files` finds no `landing/` file of that name.
  **Holds**,
  and the brief has the right path.
- `A4` is wave three and `A5` follows it.
  **Holds**,
  and `A5` waits for `A4` here.

### The plan's round A5: the frozen service

- `A5` must follow `A4`.
  **Holds.**
- `restart_unit` and `manager_watch_for(&ProvisionHost)` live in one file,
  and no round named the second:
  read `service/service_client_settings_and_watches.rs:20`,
  `:266`,
  `:273`,
  `:286` and `:295`.
  **Holds**,
  and `D1` removes `manager_watch_for` while `A5` removes the restart.
- The two sentences for the silent service and for the bounds.
  **Accepted**,
  both are `E1`'s.

### The plan's round A6: the fallback folder

- Do not start it as a round;
  fold it into `A1`.
  **Holds**,
  applied,
  and `A1`'s brief carries the two controls and the `HOM` rule.

### The plan's round A7: the real Git's record

- Move the unit-text reader's removal to `D2a` and keep the reader in `A7`.
  Read `invocation/real_git_record.rs:45` (imports `service_provision`),
  `:79`,
  `:113`,
  `:180`,
  and `invocation/real_git_resolution.rs:46` for its one caller.
  **Holds**,
  and `A7` keeps the reader while `D2a` deletes it.

### The plan's round B1: the sweep and the "is it gone" question

- Three release files import what `D2a` deletes:
  read `service/service_files_of_a_stopped_instance_note_beside_socket.rs:26` and `:27`,
  `service/service_instances_with_units_and_their_survey.rs:30`,
  and `service/service_own_socket_of_a_retire_that_served_nothing.rs:33` and `:34`.
  **Holds**,
  and `B1` mends the three while `D2a` checks every referrer its search answers.
- The claim file `B1`'s controls name:
  settled by `A0`.
  **Holds.**
- Which client stops a unit after `D2a`:
  named,
  and it is the one stop `C2` asks of the manager's own client under a bound,
  with `D2a`'s guard naming that file.
  **Holds**,
  and `B1`'s brief says so.

### The plan's round B2: the release order

- The server's "one ask per life" is not where the plan put it.
  Read `service/service_server_connection_handling_one_message.rs:176` to `:179`:
  that is where `main` queues a retire for every ask.
  **Holds**,
  and it is that file and not `service_server.rs`.
  This run found one more thing the reader did not:
  the client's comparison must go into `service/service_client_reach_service.rs`,
  which `A5` also changes,
  so `A5` waits for `B2` here.
- "It can start now".
  **Does not hold in this list**:
  `B2` and `A3` both add a line to `service/mod.rs`,
  so `B2` waits for `A3`.

### The plan's round B3: `service status`

- One sentence,
  not a round.
  Read `landing/service_route_what_the_status_answers.rs:80` ("a connection another account's process took is no service of this command") and `:86` to `:90`,
  where a foreign holder becomes `Answered::Nothing`,
  and searched `doc/troubleshooting/` and `package/git-policy/cli/doc/` for a recorded run that met a foreign holder:
  none.
  **Holds**,
  so no brief was written.

### The plan's round C1: the enhancement

- The wait for the owner can be dropped:
  read the record's `:124` to `:131`,
  where the transient unit is named as the very question left for the owner,
  and `:132` to `:143`,
  where the owner's "Progressively enhance."
  answered it before it was asked,
  with the session's reading recorded and the veto open.
  **Holds**,
  so the round is briefed without that wait,
  and its brief says what it rests on.
- Add `A3` to its waits:
  the branch's `service_server_start_by_the_wrapper.rs:308` calls the ending inside the scope path,
  and its control at `:305` needs the note.
  **Holds**,
  and `C1` waits for `A3`.
- `LQM` on the two bounds.
  **Holds**,
  and the brief requires a measurement or says the value is not shipped.
- The plan's claim that a transient unit "has no file anywhere" was not checked by the reader.
  This run read the installed systemd 262.2 documentation,
  `/usr/share/man/man5/org.freedesktop.systemd1.5.gz`,
  whose `StartTransientUnit()` paragraph at lines 1486 to 1487 says a transient unit "will be released as soon as it is not running or referenced anymore or the system is rebooted".
  It does not say nothing is written anywhere,
  and the brief states the document's words and no more.

### The plan's round C2: the earlier release's units

- The one control that must stay green lives in a file `D2a` deletes:
  read `binary/binary_service_upgrade_tests.rs:139`.
  **Holds**,
  and `C2` moves it into a binary test file of its own and says what the old file keeps.
- The guard must name the one allowed stop rather than be dodged by spelling:
  read the branch's `service_server_earlier_release_units.rs:44` (`STOP_PROGRAM`),
  and `main`'s guard at `source_guard/no_start_at_login_tests.rs:205` with its controls at `:504` and `:594`,
  which read `Command::new("systemctl` and follow a name that is brought in.
  **Holds**,
  and `C2`'s brief forbids the spelling dodge.

### The plan's round D1: the paths that provisioned

- The callers the plan's list leaves out:
  read `repair/package_repair_prewarm.rs:42`,
  `repair/package_repair_relink.rs:68` and `:277`,
  `service/service_client_settings_and_watches.rs:20` and `:286`,
  `landing/service_route.rs:53`,
  `landing/service_commit_attempt_values.rs:43`,
  `landing/service_commit_input_notes_and_embedded_commit.rs:46` and `:47`,
  and `invocation/real_git_record.rs:45`.
  **Holds**,
  and this run adds four the reader did not name:
  `landing/service_commit_attempt_values.rs`,
  `landing/service_commit_input_notes_and_embedded_commit.rs`,
  the two `repair/` files and the route's `ProvisionHost` field.
- Add `A5` and `B1` to its waits.
  **Holds**,
  applied.
- The referrer count:
  the reader's `rg` answered 88 files at its base;
  this run's `rg --files-with-matches 'service_provision|systemd_dbus' package/git-policy/cli/src/native` answers 112 at `b3cd68a4ea`,
  and the brief has the round measure it rather than carry a number.

### The plan's round D2: provisioning and the D-Bus client

- The forced removal keeps its manager calls,
  so `service/systemd_dbus*` and `zbus` stay and the round splits.
  Read `process/a_service_unit_stopped_through_the_accounts_manager.rs:40`,
  `:398`,
  `:461`,
  `:808` and `:884`;
  the owner's answer of 2026-11-23 at `doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:51` to `:76`;
  and the design it accepted at `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:2272` to `:2302`.
  **Holds**,
  and the plan's "both `zbus` rows go" is wrong for the tree as it stands.
- A live round names `package/git-policy/cli/mise.toml`,
  `bin/service-manager-proof.ts` and the README's proof section.
  **Holds** (read that round's prompt at lines 12 and 26,
  and its branch's diff).
- The 4,770-line count,
  the nineteen release files and the eight test files:
  re-measured by this run at `b3cd68a4ea`,
  and every figure holds.

### The plan's round E1: the pages

- The sentence at `SPEC.md` "the wrapper that starts its own service itself is another change" needs the owner's answer before it can be rewritten either way:
  the answer exists now,
  and the sentence stands at `SPEC.md:15702`,
  where the reader's `:15562` was.
  **Holds**,
  and `E1`'s brief quotes it at the line it has.
- Add the self-invocation page,
  the README sentence and the sentences that say the wrapper names no manager.
  **Holds**,
  with one change:
  the self-invocation page is corrected by `A1`,
  which the decision names,
  so `E1` does not touch it and no two briefs name it.

## The briefs, two lines each

- `git-policy-cli-one-taker-of-a-stale-service-address-wins-and-the-other-leaves-the-winner-alone` One thing:
  two servers that meet one stale socket file end with one of them holding the address.
  Sized as a fix with a control:
  a real run met it on the branch and two writers for one worktree lose work.
- `git-policy-cli-the-first-commit-of-a-worktree-starts-its-service-with-no-service-manager` One thing:
  a commit whose worktree has no service starts the service itself,
  with no manager in the path.
  Sized as a fix with a control:
  `main`'s own control asserts the refusal,
  and the commit is lost.
- `git-policy-cli-the-services-log-file-has-a-cap-and-the-journal-keeps-the-same-lines-beside-it` One thing:
  the instance's log holds the lines the journal takes,
  the exit line among them,
  under a cap it can name.
  Sized as a fix with a control:
  a real run lost the exit line,
  and the cap is conditional on a measurement or the owner's decision.
- `git-policy-cli-the-pid-note-names-the-process-and-only-that-process-is-ever-ended` One thing:
  a note beside the address names the process,
  and an ending signals that process and no other.
  Sized as a fix with a control:
  the frozen-service state is met,
  and the identity check is the cheapest safe change for the reused number nobody has met.
- `git-policy-cli-service-stop-asks-this-worktrees-service-to-leave-and-ends-a-wedged-one` One thing:
  `service stop` asks this worktree's service to leave and ends one that will not.
  Sized as a fix with a control:
  a person whose service is wedged has only the manager's command today.
- `git-policy-cli-a-service-of-a-newer-release-is-kept-and-an-older-one-is-replaced` One thing:
  a client keeps a service at least as new as itself,
  asks an older one to retire,
  and the service queues one retire per life.
  Sized as a fix with a control:
  a real run met it and a changeover spent a commit.
- `git-policy-cli-the-real-git-the-service-runs-is-recorded-beside-its-own-socket` One thing:
  the real Git is recorded beside the socket and read back where `PATH` has none.
  Sized as the cheapest safe change and one control:
  nobody has met it and it becomes reachable at `D1`.
- `git-policy-cli-the-sweep-and-the-is-it-gone-question-read-the-services-own-records` One thing:
  both questions are answered by the service's own note and address,
  not by the manager.
  Sized as a fix with a control:
  a killed service's leftovers are met by real runs.
- `git-policy-cli-a-commit-whose-service-is-frozen-is-served-by-a-fresh-service-at-most-once` One thing:
  a frozen service is ended through its note and a fresh one serves the commit,
  once.
  Sized as a fix with a control:
  issue 6386's own comment records 10,164 ms and a failure on `main`.
- `git-policy-cli-the-manager-is-an-enhancement-that-never-holds-up-the-commands-own-start` One thing:
  where a manager answers the service gets a cgroup of its own,
  and no manager holds the command up.
  Sized as a fix with a control:
  the memory kill of 2026-11-12 is met and the record of it is on disk.
- `git-policy-cli-an-earlier-releases-units-are-retired-without-provisioning-anything` One thing:
  at the first service of another release,
  this program's own files go and the socket is stopped once.
  Sized as a fix with a control:
  `main`'s own upgrade control proves the state today.
- `git-policy-cli-every-path-that-provisioned-now-asks-the-commands-own-start` One thing:
  every path that provisioned asks the command's own start,
  so no path writes a unit file.
  Sized as a fix with a control:
  each path's refusal on a machine with no manager is met,
  and this round is what makes `D2a` safe.
- `git-policy-cli-provisioning-the-unit-templates-and-the-unit-writing-guard-are-gone` One thing:
  no release file writes a unit file or starts a manager for the commit service,
  and a guard holds it.
  Sized as a fix with a control:
  the decision's own removal,
  red for a whole file's existence before it.
- `git-policy-cli-the-dbus-client-keeps-only-what-the-forced-removal-and-the-route-read` One thing:
  the client keeps only what the forced removal,
  the removal's own stop and the session bus's path read,
  and the guard allows exactly those.
  Sized as the cheapest safe change and one control:
  nobody has met a loss here and what is bought is lines and a guard's shape.
- `git-policy-cli-the-packages-words-say-what-the-build-does-after-the-rebuild` One thing:
  the two pages and the planning page say what the tree does after the rebuild.
  Sized as the cheapest safe change and one control:
  a page is not code,
  so the controls are a rendered read and one search per removed remedy.

## The rounds that got no brief

- `B3`,
  `service status` naming another account's address.
  One stated sentence,
  for the file's doc and for `SPEC.md` through `E1`:
  "`service status` reports an address that another account's process holds as one nothing answers at."
  No recorded run met it,
  the loss is a status word,
  and the code already says it at `landing/service_route_what_the_status_answers.rs:80` and `:89` to `:90`.
- `A6`,
  the fallback folder.
  Folded into `A1`,
  so it has no brief and no name of its own.

## Every recorded decision the briefs quote

Each was read at `b3cd68a4ea`,
and each quoted line is checked against its file by the script this run ran over `briefs.json`.

- `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`
  `:21` to `:22` (the owner's "Remove systemd as a hard dependency.
  Bazel doesn't need it."),
  quoted by `A1` and `D2a`.
  `:94` to `:100` (the service is started,
  found,
  replaced and stopped by the wrapper itself),
  quoted by `A0`,
  `A1`,
  `A3`,
  `A4`,
  `A5`,
  `A7`,
  `B1`,
  `B2`,
  `C2`,
  `D1` and `E1`.
  `:116` to `:121` (nobody restarts it but the next command,
  and its logs need a bounded home),
  quoted by `A2` and `B1`.
  `:124` to `:131` (the transient unit,
  named as the question left for the owner),
  quoted by `A1`,
  `C1` and `D2b`.
  `:134` to `:143` ("Progressively enhance ... no enhancement writes a unit file or asks for a reload"),
  quoted by `A1`,
  `A3`,
  `A5`,
  `A7`,
  `B1`,
  `C1`,
  `C2`,
  `D1`,
  `D2a`,
  `D2b` and `E1`.
  `:180` to `:187` ("a manager is asked where there is one,
  as an enhancement"),
  quoted by `A1`,
  `B1`,
  `C1`,
  `C2` and `D2b`.
- `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
  `:7387` onward,
  section "Issue 6386:
  the commit server is the one exception to the rule on a program starting itself",
  including "The rule of 2026-11-03 stands for every other file,
  and the exception is this one start and nothing wider:
  the allowed list of the guard gains the one entry the option names",
  quoted by `A0`,
  `A1`,
  `D2a` and `E1`.
  `:6020` and `:6025` ("Don't we already have the service?"
  and "the rule that the wrapper never starts itself stands as it is"),
  quoted by `A1` and marked there as older than the answer of 2026-12-02 for this one start.
- `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:34` to `:35` ("I said to not hard depend on systemd,
  and graceful enhancement and graceful degration."),
  quoted by `C1`.
- `doc/decision/cli-git-zfs-one-program-only-the-root-modes-join-the-wrapper.md:47` and `:58` ("One program only,
  ever"),
  quoted by `A1`.
- `doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:51` to `:76` ("A holder whose copy is locked (V10)",
  "Stop that unit (Recommended)"),
  quoted by `B1`,
  `D2a` and `D2b`.
- `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:2272` to `:2302` ("The locked holder,
  and the unit the wrapper may stop"),
  quoted by `D2a` and `D2b`.
- `doc/planning/cli-git-no-self-invocation.md:49` to `:61` (the rule the exception is written beside),
  quoted by `A1`.
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  section "The size budget,
  and cutting as you go",
  whose owner's words "cut and clean as you go" and whose report requirement every brief repeats;
  and `AGENTS.md` rules `LQM`,
  `HOM` and `GFP`,
  each named where a brief applies it.

One external document is quoted and is not a project record:
the installed systemd 262.2 documentation at `/usr/share/man/man5/org.freedesktop.systemd1.5.gz:1486` to `:1487`,
in `C1`.

## What I added beyond the reader's corrections

1. `A3` reuses the pidfd pinning `main` already holds (`process/member_signalled_through_its_pidfd.rs`,
   `process/process_tree.rs:42` to `:48`) instead of adding the branch's second wrapper.
   A suggestion in the brief,
   because no record decides it,
   and the round may keep the branch's file.
2. The self-invocation guard's rules do not match the fork-and-`execv` shape at all,
   so `A1` must add a rule as well as the one `ALLOWED` entry,
   or the ban would not stand for the other files.
3. The client's release comparison lands in `service/service_client_reach_service.rs`,
   which `A5` also changes,
   so `A5` waits for `B2`.
   The reader named the server side and missed this one.
4. The server's one-ask rule is in `service_server_connection_handling_one_message.rs`,
   not `service_server.rs`.
5. `D1`'s referrer set is 112 files at `b3cd68a4ea`,
   and the four callers the reader did not name are `landing/service_commit_attempt_values.rs`,
   `landing/service_commit_input_notes_and_embedded_commit.rs`,
   the two `repair/` files and the route's `ProvisionHost` field.
6. The plan's line citations that moved under it,
   each corrected in the briefs by re-reading:
   the frozen service's control at `binary/binary_commit_when_the_service_stops_tests.rs:466` (the plan's `:465`) and its "restart" assertion at `:517` (the plan's `:499`);
   the manager's state read at `service/service_is_gone_after_a_stop.rs:53` (the plan's `:46`);
   the words for a manager's restart at `landing/service_messages_what_a_failure_gives_a_person.rs:35` and `:71`;
   and `SPEC.md:20375`,
   `:15702` and `:22438` with `README.md:6502`,
   `:6584` and `:11352`,
   all matched by text and read at their new lines.
7. Every brief says in so many words that it keeps no closing line for an issue,
   and why:
   issue 6386's own "What would count as done" is the unmerged branch reviewed and merged,
   which no round of this rebuild does.

## What I could not judge by reading

- Whether the branch's claim file's reproduction ("the review of `76a08c9fac` reproduced it with the built binary") is accurate.
  The review is not in the repository;
  the record is the branch module's own doc,
  and what would settle it is that review,
  or one run of the branch's built binary with two takers.
- Whether any round's change compiles or its controls pass.
  No build,
  no test and no container ran.
- Whether the Alpine container the decision asks for builds a musl wrapper inside a rented machine's bounds.
  The plan says the branch's run took fifteen minutes and twenty-seven seconds;
  nothing of mine ran it.
- Whether `test:service-manager` can be rewritten to prove the enhancement and the retirement rather than a reload.
  Its shape is the tree's,
  and `D2a` owns the rewrite and its own run would settle it.
- Whether the 6286 round and the handed-on-removal round will merge,
  and exactly which lines of `SPEC.md` and `README.md` they will hold when they do.
  Their prompts name the files;
  the second of them has pushed no branch yet,
  so its diff cannot be read.
- Whether a transient scope leaves a file anywhere.
  The installed documentation says when the unit is released and not what is written;
  systemd's source at the version the plan cites would settle it,
  and this run read the installed manual instead.
- How many of the 112 referrers of `service_provision|systemd_dbus` `D2a` and `D1` must mend,
  and which,
  file by file:
  the round's own search at its base settles it,
  and its brief has the command.

The reader's own list of what it could not check was read,
and this run answered what it could:
the file-list check output (recomputed for this run's own list,
and the plan's two evidence files are still not in the repository),
the transient unit's file (answered above,
in part),
the branch's controls by line (read where a brief rests on one),
the 4,770 lines (re-measured),
the README sentences of `E1` (read and quoted at their new lines),
whether `B2`'s one-ask rule is server side (it is,
in the one-message file),
and whether another running round changes a file under a different spelling (searched again over the live prompts for every file name in this run's rounds).

## Seen on the way

- `source_guard/no_start_at_login_tests.rs`'s module doc still says "Systemd units are fine."
  and describes the service as started by a runtime unit's socket activation,
  which `D2a`'s guard rewrite has to correct.
- `landing/service_route_what_the_status_answers.rs:86` to `:90` already answers a foreign holder of the address as `Answered::Nothing`,
  so the sentence for `service status` is a documentation change and nothing more.

## The files this run wrote

`keep/briefs.json` holds the fifteen briefs,
and the repository's linter finds nothing in it.
`keep/report.md` is this report,
and the linter finds nothing in it either,
after its own whitespace fixer ran.
The bodies inside `briefs.json` are prompts and not repository pages,
and they are written in the line style the two finished prompts this task names are written in:
the same linter reports `markdown/semantic-line-breaks` on those two prompts,
355 times between them,
and on the bodies for the same reason.
A body is read as a prompt by the agent that runs the round,
and by the coordinating session as Markdown;
both were rendered once with `pandoc --from=gfm --to=html5` and read.

## The state of the machine

No process,
unit,
container or guest of this run is left.
This run started no container,
no guest and no `systemd-run`,
ran no `sudo`,
and ran no long-lived command:
every shell call it made ended before the next began.
`podman ps` lists nothing of this run's,
and the `systemd-run` scopes that `systemctl --user list-units` shows in a failed state belong to other rounds' worktrees,
named in their units,
and were left alone.
No machine was rented,
no provider's API was called,
and no ZFS or mount command ran.
