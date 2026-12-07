# The second-pass read of the Git wrapper's 0.6.1-alpha.65: commits, pushes, merges and the rest

Second pass (same vendor),
not an independent review;
unapproved and non-final

FINDINGS:
0 High,
0 Medium,
2 Low

Coverage:
partial.
I read the four cases,
the open-merge words and the failure-sentence round.
I did not read the push words,
the guard,
the name policy,
the mistyped words,
the reflog names or the commit shapes.

Reader:
a Claude agent of the coordinating session's own vendor,
read-only,
2026-12-07.
Paths are relative to `package/git-policy/cli` unless they start with `doc/`.
Line numbers are lines of the file as the alpha.65 tag holds it,
read from a `git archive` export.
"Read" means I opened the lines cited.
"Reasoned" means I derived it from lines I read and did not run it.
I built nothing,
ran no test,
and ran no binary of this repository,
not even with `--version`.
I called Git only as `/usr/bin/git`.
I also ran system tools for reads:
`man`,
`id`,
`ls`,
`getfacl` and `journalctl`.
The `journalctl` calls printed only line counts.

## Tags and merges read, and how I know each thing

- Tags,
  by `rev-parse <tag>^{commit}`:
  - alpha.63 is `375fdc56e3`.
  - alpha.64 is `acc14c01ab`.
  - alpha.65 is `0b2d264621`.
- Size,
  by `git diff --shortstat` from the alpha.63 tag to the alpha.65 tag over the package folder:
  144 files,
  11292 insertions and 1286 deletions.
- `git log --merges --first-parent <alpha.63>..<alpha.65> -- package/git-policy/cli` lists these merges.
  The list is in `keep/merges-first-parent-list.txt`,
  and every message is in `keep/merge-messages/<hash>.txt`.
  - `1b44f1dc32` (the busy folder).
  - `49a4604549` (a plan-write stop).
  - `3c0d391087` (gate unit cases).
  - `42ed65b594` (the common directory).
  - `33268f27f8` (the rented gate verdict).
  - `bf03b05834` (the interrupted read).
  - `94ac1a3d58` (the failure sentences).
  - `936d42cf95` (removal and service sentences).
  - `c5af055fa7` (commit,
    merge and push sentences).
  - `158bd616a1` (the container suite's hook fixture).
- Messages I read whole:
  - `1b44f1dc32`
  - `42ed65b594`
  - `bf03b05834`
  - `94ac1a3d58`
  - `c5af055fa7`
- Messages I saved and did not read:
  - `936d42cf95` and `49a4604549`,
    which are the removal reader's.
  - `158bd616a1`,
    `33268f27f8` and `3c0d391087`,
    which are rented-gate and TypeScript test work.
- I read the alpha.63 read of this part whole (`doc/second-pass-read-of-0.6.1-alpha.63-of-2026-12-06-commits-pushes-merges-and-the-rest.md`).
  I use its severity scale.
- Evidence kept in `keep/`:
  the merge list,
  the ten merge messages,
  and `case4-journalctl-probe.txt`.
  The two exports are in `alpha63/` and `alpha65/` of the scratch folder.

## Findings of the alpha.63 read of this part

Answered,
because I read the new code or words:

- K1 (the five more endings of a saved merge made again) is answered.
  - The sentence now lists the endings and closes with "or another reason the command finds".
    It stands in `src/native/merge/merge_isolation_open_merge_words.rs` (the hunk at `:181` to `:230`) and in `src/native/merge/merge_isolation_apply_findings.rs` (`a_save_behind_an_open_merge`).
  - `README.md:6074` to `:6090` and `SPEC.md:12213` and `:12250` to `:12262` say the same.
  - I read the decision function of the recovery (`src/native/merge/merge_isolation_recovery_saved_merge_made_again.rs`,
    `:140` to `:275`).
    Its endings are:
    - no typed ref;
    - the person's carried bytes;
    - a ref that names nothing;
    - a branch already in the head;
    - a fast-forward;
    - a saved commit that is unreadable or signed;
    - a conflict.
    The sentence's list and its closing clause cover all of them.
  - I did not compare that file with alpha.63 byte for byte.
    My `cmp` named a wrong path.
- K2 (the forwarded notice gave Git's refusal as the reason) is answered as to the sentence.
  - The hunk at `merge_isolation_open_merge_words.rs:277` to `:281` and the one at `:377` to `:382` now say Git refuses "in its own words".
    They add that a person should run the command again only "where those words name the open merge".
  - The minute of waiting stands.
    `README.md:6066` to `:6069` says so (status 129 for `--abort` beside another word).
  - I did not re-read `merge_options.rs`.
- K3 (the wait's last line said "saved") is answered.
  - `the_open_merge_outlasted_a_completed_merges_wait` now says "finished beside the checkout".
    It adds "saved on a side reference and this command exits 0;
    where it is not saved,
    or is refused instead,
    the lines after this one say why".
  - `README.md:6016` to `:6018` says that Git's refusal can follow.
- K4 (two "not saved" sentences named the index lock when an open merge held the checkout) is answered.
  - `what_stood_in_the_way`,
    `when_the_bytes_come_back` and `how_a_person_ends_it` are new at `merge_isolation_apply_findings.rs:163` to `:237`.
  - The `open_merge` binding sits at `merge_isolation_apply_save.rs:355` to `:374`.
  - It is passed at three call sites (hunks at `:411` and `:441`).
  - I did not read the control the merge owner names (`merge_isolation_apply_tests.rs:249` to `:321`).
- N2 (the add's doc said every fact is asked only where read) is answered;
  see Case 2.
- N3 is answered in part.
  - `LOG_COMMAND` is now `journalctl --identifier=monochromatic-git-policy-cli-service`.
    The constant follows the doc block ending at `src/native/landing/service_messages_what_a_failure_gives_a_person.rs:33`.
  - `STOP_THE_SERVICE_COMMAND` is declared in the same file.
  - `service_messages_of_a_service_that_stopped.rs` changed by 8 lines,
    and I did not read them.

Status not determined by me:

- K5 is probably unchanged.
  - Neither `service_server_start_by_the_wrapper.rs` nor `service_server_start_through_the_manager.rs` appears in the numstat list I printed.
  - That list was cut to 100 lines,
    so a deletion-only change could be missing.
- K6,
  N1,
  N4 and N5:
  the files that hold them changed in the range.
  - `commit/prepare_work_spans.rs`
  - `command/command_discard_written_paths_refusals.rs`
  - `landing/service_messages_of_a_platform.rs`
  - `push/push_deadline_advice.rs`
  - `push/push_failure_notice_words.rs`
  - `service/service_scratch_release_removal.rs`
  - I did not read the changes,
    so I cannot say which findings are answered.

## The four cases

### Case 1: the busy folder made again, and whether a second service can share one journal

- Read.
  - `LandingBoard` keeps `directory` as `journal.join("busy")`.
  - `decide` (hunk `@@ -337,12 +376,41 @@` of `src/native/service/service_busy.rs`) publishes the decision first.
    On `NotFound` it calls `make_the_directory` (`:284`,
    `create_dir_all`) and publishes once more.
  - `publish_the_decision` is the one publish used twice.
    A name another writer took gives `AlreadyExists`,
    and the loser reads the winner's text.
  - A folder that cannot be made returns its error through `decide`.
    The admission record is still written before any landing,
    as the module doc says.
  - `LandingBoard::new` already ran `create_dir_all` on this folder at alpha.63 (`:315` at alpha.65).
    `service_main.rs:349` makes the journal folder itself at the service's start.
    So making a missing journal folder along with `busy` is not new;
    what is new is making it again at the time of one write.
- Can a second service share a journal.
  - Reasoned:
    the repair does not start a service or choose a journal.
  - What keeps two services of one worktree apart is the bind of one address:
    `service_server_socket_binding.rs:68`,
    `bind_path` at `:163`,
    and a takeover only when the kernel refuses a connection (`:190`).
  - A journal is per instance and per state folder (`journal_of` in `service_journal_folder_of_an_instance.rs`).
    Two services can share one only if they have the same instance and state folder but different addresses,
    for example different runtime folders.
  - The code expects that state:
    - `service_journal.rs:158`:
      "Services that share a journal count from clock readings".
    - `service_server_land_group.rs:171`:
      "another service of the same journal may count".
    - `landing/service_index_staging.rs:49`:
      "two services in different namespaces can share a Git directory".
    - `claim_batch` (`service_journal.rs:185`) takes each batch number with `create_new`.
  - So the remade folder opens no new way to share a journal.
  - A second board's start already cleared `busy` at alpha.63,
    and still does.
  - The only change is that a first service whose folder was cleared now remakes it for its next write.
    At alpha.63 that write answered `unavailable`.
- A real run met it:
  no record.
  The merge owner names the same question as unchecked,
  and loses nothing by it.
- What a person meets:
  nothing in the shared-journal state.
  The merge owner's other point holds in source.
  The `NotFound` arm writes no log line,
  so a later absence leaves no trace.
  The make's failure is returned and the person is told.
- Not read:
  `begin_group`,
  how request ids are formed,
  and what a sweep or stop does with a journal folder that holds only `busy`.
  Not a finding.

### Case 2: the common directory is asked only when the repair reads it

- Read.
  - `CommonDirectoryAskedAtMostOnce` (`src/native/repair/package_repair_request.rs`) holds one boxed ask and a `tokio::sync::OnceCell<Result<PathBuf, String>>`.
  - A failed ask is cached like an answer,
    so the second lane meets the same text and starts no second Git.
  - Both callers write the ask and hand it in:
    - `src/native/worktree_copying/worktree_copy_after_lock.rs:128` to `:152`.
    - `src/native/worktree_clone_add_route/add_route_run_end.rs:88` to `:115`.
  - Exactly two readers remain:
    - the Cargo lane (`src/native/repair/package_repair_cargo.rs:234`);
    - the relink hand-over (`src/native/repair/package_repair_relink_hand_over.rs:212`).
  - The Cargo lane returns before the ask on four states:
    - manifests given as `None`;
    - manifests that failed to list;
    - an empty manifest list;
    - no `cargo` on the search path.
    An unnamed directory leaves the two places unnamed,
      as an unread answer did.
  - The relink reader turns an `Err` into `NotTaken`,
    so the add relinks the worktree itself.
  - The caller still lists manifests with Git for every add that is not `--no-checkout` (`worktree_copy_after_lock.rs:116` to `:125`).
    So an ordinary add keeps one Git start in series.
  - The synchronous common-directory face is gone:
    `the_git_facts_a_package_repair_is_given.rs:223` is the only `common_directory*` function there.
  - The top doc (`:1` to `:21`) and the two `transaction/mod.rs` doc blocks (`:54` to `:56` and `:78` to `:80`) say the caller hands in the ask.
    The merge owner's neighbouring-sentence point (g) is mended.
- Can the state be reached,
  and what a person meets:
  - An ordinary add starts one Git process fewer.
    The owner measured 7 to 6;
    I did not repeat it.
  - An add that reads the directory in both lanes asks once.
  - Nothing is lost in any state.
- The comment at `worktree_copy_after_lock.rs:112` to `:114` ends "so an ordinary add whose repair reads none pays no Git process at all".
  It follows a sentence that says the manifests are listed with Git there.
  It reads as "for the common directory",
  and I did not count it as a finding.

### Case 3: the interrupted read, and the beat against a one-place budget

- The interrupted read.
  - `listen_within` (`src/native/service/service_client_listen_and_ask_to_retire.rs`,
    `:267` to `:380`) takes `ErrorKind::Interrupted` as no close.
    It records `note_a_close` (`:309`) and `continue`s.
  - The loop's first step recomputes `left` from the fixed `until` (`:262` to `:268`),
    so the bound is the same.
    The partial `line` is kept outside the loop.
  - `listen_one_line` has the same arm (`:444`).
    The merge owner says std's `read_line` already retries `Interrupted`.
    I did not look that up.
    The arm only reads again,
    so it is harmless either way.
  - Every other `Heard::Closed` return now names its reason (`:282`,
    `:322`,
    `:347`,
    `:354`,
    `:375`).
  - The ledger is compiled into test builds only (`service_step_instants.rs`:
    `kept` under `#[cfg(test)]`).
    A release build's `step` binds its arguments and returns.
  - Release builds do format a string on the error arms (`:309`,
    `:322`,
    `:375`,
    and `service_reply.rs:161`).
    The module doc's "computes nothing and allocates nothing" holds for the calls on the ordinary path.
- The beat.
  - `write_until_answered_noting` (`src/native/service/service_reply.rs:269` to `:299`) works in this order:
    1. Wait one beat for a message.
    2. Write the heartbeat.
    3. Wait one beat for `note.note()` (`:291`).
  - `HEARTBEAT_EVERY` is 1 s (`service_protocol_messages_and_name_checks.rs:75`).
  - A note that did not answer in its beat stays in `still_reading` and is awaited again at the next beat.
    `StuckNotice::note` clears it only after the await (`service_server_connection_handling_the_note_of_a_stuck_landing.rs`,
    the `impl NoteSource`).
  - Nothing wakes the task when the kept read answers.
    An answer that comes just after the wait gave up is written one beat later,
    after another `messages.recv()` wait.
- The one-place bound.
  - The note's read uses `run_blocking_job` (`src/native/foundation/blocking_job.rs:111` to `:129`).
    That is plain `spawn_blocking`,
    with no place taken from the budget semaphore (`blocking_jobs_within_the_budget.rs:233`).
  - The bound it meets is the runtime's blocking pool.
    `plan_with_workers` sets `blocking_threads: workers`,
    and the build applies it (`the_build_of_the_process_runtime.rs:127` and `:128`).
  - One thread results where the host reports one CPU (`HostResources::read` fails closed to one thread).
    A cgroup CPU quota below two CPUs gives that.
  - The merge message's phrase "a place in the blocking budget" is imprecise:
    the note takes no budget place.
    The effect,
    a read that waits for a pool thread,
    is the same.
- Findings:
  L1 below.
- A real run met it:
  - The owner's counts are the queued test red in 10 of 26 capped threaded runs after the mend,
    and a measured read 18.5 ms behind the wait.
  - Their figures for the last two instants are a next beat at 5143.1 ms and a client ceiling at 5145.2 ms.
    The words say the beat came after the ceiling,
    and the figures put it 2.1 ms before.
    I did not read the log.
  - I know of no record of a real account meeting it.
- Not read:
  where the landing's Git child is waited for (a dedicated thread or a pool thread).
  So I cannot say whether a stuck write itself holds the one pool thread.

### Case 4: `LOG_COMMAND` with no `--user`

- The printed command is `journalctl --identifier=monochromatic-git-policy-cli-service`,
  with no `--user` and no unit.
  - Its doc says a service the wrapper starts is no unit (`service_messages_what_a_failure_gives_a_person.rs:31` to `:33`).
  - `README.md:12235` and `:12237` say the reads carry no `--user`.
    Their reason is that the plain form shows "all messages that the user can see",
    and `--user` "only works if persistent logging is enabled".
- Probe on this account (a member of one journal group;
  persistent journal;
  `keep/case4-journalctl-probe.txt`):
  - The plain form and `--user` each give 186309 lines for the service identifier,
    and `--system` gives 0.
  - The service's lines sit in the account's own `user-1000.journal`.
    That file's ACL gives the account read access (`user:<account>:r--`),
    and the system journal has no entry for it.
  - `man journalctl` says:
    "All users are granted access to their private per-user journals."
    Only root and members of `systemd-journal`,
    `adm` and `wheel` read the system journal and other users' journals.
  - `man journald.conf` (`SplitMode=`) says splitting by user is available "only for journals stored persistently".
    On volatile storage "only a single journal file is used".
- Answer.
  - With persistent storage and the default split,
    both the plain form and `--user` show the service's lines to a person in no journal group.
    The plain form shows everything `--user` shows,
    so omitting `--user` loses nothing.
  - `--system` shows none of them.
  - With volatile storage,
    neither form shows them to a person in no journal group (reasoned from the man pages).
  - I did not run either form as a non-member.
- Finding:
  L2 below.
- The merge owner's point (b) says the claim was measured only as a group member.
  My probe is also as a member;
  the non-member state rests on the file ACL and the man pages.

## High

None found in what I read.

## Medium

None found in what I read.

## Low

### L1. The doc says the stuck-write note's words are written as soon as the read answers;
the code writes them at the next beat

- `src/native/service/service_reply.rs:261` to `:263` says:
  "its words are written as soon as it answers".
- The code is `:276` to `:296`,
  as in Case 3.
  The note is next looked at after the following idle `messages.recv()` wait of one beat.
  A read that answers right after its wait gave up is written up to one beat late.
- The merge owner of `bf03b05834` names this as the unmended second cause.
  No control exists for it.
- A real run met it in capped threaded test runs only,
  by the owner's count.
  I know of no real account that met it.
- What a person loses (reasoned):
  - The note first appears at 60 s (`wait_ceilings.rs:715`) and the answer ceiling is 20 minutes (`:34`).
  - A delay of a beat can change only which whole minute the queued commit's error names.
  - Nothing is lost.
- Smallest mend:
  say "at the next beat after it answers",
  or write the note when the read answers.

### L2. The printed log command and the README do not say that a person in no journal group on a volatile journal sees nothing

- Evidence:
  the doc at `service_messages_what_a_failure_gives_a_person.rs:31` to `:33` and `README.md:12232` to `:12237`.
  I found no sentence in those lines that names the groups or the storage condition.
- State:
  an account in none of `adm`,
  `wheel` or `systemd-journal`,
  on a machine whose journal is volatile.
  Neither form shows the service's lines there (Case 4,
  reasoned from the man pages).
- A real run met it:
  no record.
  The merge owner names the unmeasured non-member state.
- What a person loses:
  a command the failure sentence tells them to run that prints nothing,
  with no reason from the wrapper.
  Nothing else is lost.
- Smallest mend:
  one clause naming the group and persistent-storage condition.

## What holds

- `1b44f1dc32`.
  - `LandingBoard::new` reads both answers and writes a `service_warn!` line for a failed removal or a failed make (`service_busy.rs:298` to `:323`).
  - `decide` remakes the folder only on `NotFound` and makes one more publish through the same exclusive path.
  - A failed make returns its own error.
  - No commit retry and no bound changed in what I read.
- `42ed65b594`.
  - Both callers hand the repair one ask.
  - The cell asks once for two lanes.
  - No synchronous face remains.
  - A `--no-checkout` add lists no manifest (`manifest_directories: None` in both callers).
  - `repair_copied_folder_awaiting` returns first for `--no-checkout` (`package_repair.rs`,
    `:280` to `:296`).
  - The no-runtime fallback still skips the Cargo repair silently (`package_repair_cargo.rs`,
    the `repair_cargo` function).
  - `transaction/mod.rs` and the facts file's top doc are mended.
- `bf03b05834`.
  - The interrupted arm reads again under the same bound and keeps the partial line (Case 3).
- `94ac1a3d58`.
  - `LOG_COMMAND` has no `--user` and no unit,
    as the merge message says.
  - The identifier in it names real entries:
    186309 lines in this account's journal.
  - The README's reads that name the service use `--identifier=monochromatic-git-policy-cli-service` (`:1562`,
    `:1580`,
    `:12242`,
    `:12251`).
  - The client entries use `monochromatic-git-policy-cli` (`:1376`,
    `:3290`,
    `:6495`,
    `:10590`).
- `c5af055fa7`.
  - K1 to K4 words,
    README and SPEC agree with the code I read (the alpha.63 findings section above).
  - The open-merge branch of `apply` still hands the merge to `save_behind_an_open_merge` (`merge_isolation_apply.rs:162` to `:164`).

## Not checked

- The parts of my assignment I did not read:
  - pushes (`push_deadline_advice.rs`,
    `push_failure_notice_words.rs` changed;
    unread);
  - the guard and what its status cannot name (`command_discard_written_paths_*` changed;
    unread;
    no `repo_read` diff read);
  - the name policy;
  - the mistyped words;
  - the reflog's surviving names;
  - the commit shapes,
    the staging index's stat data and issue 6358.
- The status of alpha.63 K5,
  K6,
  N1,
  N4 and N5,
  and the unread lines of N3 (see the section on the alpha.63 findings).
- The TypeScript of `bin/` and `e2e/` (the rented gate,
  the stand-ins and the new unit tests),
  most of the range's added lines.
- The five merge messages I saved and did not read.
- All control bodies and test names.
  Nothing was run,
  so nothing was shown red or green.
- `begin_group`,
  how request ids are made,
  what a sweep or stop does with a remade journal folder,
  and where the landing's Git child is waited for.
- The `IDENTIFIER` constants of the journal entries,
  the std documentation on `read_line` and `Interrupted`,
  and the three CI runs of the release.
- `README.md` and `SPEC.md` beyond the lines cited.
- The gate page after alpha.65.
- The tracker:
  I ran no `gh issue` queries,
  so "no record" in this page means the merge owners' own sentences.
- The numstat list I printed was cut to 100 lines.
