# The second-pass read of the Git wrapper's 0.6.1-alpha.63: commits, pushes, merges and the rest

Second pass (same vendor),
not an independent review;
unapproved and non-final

FINDINGS:
0 High,
0 Medium,
11 Low

Of the 11 Low,
6 are kept from the alpha.62 read of this part (K1 to K6) and 5 are new in this range (N1 to N5).
Of that read's findings,
M1 and L6 are answered,
and L1 to L5 and L7 stand.
The session's prompt lists L4 of this part among the answered ones;
the source says it stands (see the section on the alpha.62 findings).

Reader:
a Claude agent of the coordinating session's own vendor,
read-only,
2026-12-06.
Paths are relative to `package/git-policy/cli` unless they start with `doc/`.
Every line number is a line of the file as the tag `monochromatic-git-policy-cli-v0.6.1-alpha.63` holds it,
read from a `git archive` export of that folder.
"Read" means I opened the lines I cite;
"reasoned" means I derived it from lines I read and did not run it.
Nothing was built,
run,
mounted or committed.
The scratch folder is `~/temp/agent/wrapper-second-pass-read-of-0.6.1-alpha.63-commits-pushes-merges-and-the-rest-2026-12-06/`.
Its `keep/` holds what this page cites:
`merge-messages/<hash>.txt` (all 22),
`first-parent-all.txt`,
`merge-parents.txt`,
`checkout-index-v2.56.1.c`,
`read-cache-v2.56.1.c`,
`tree-v2.56.1.c`,
`lint-debt-merge-comment-strip-compare.txt`,
`lint-debt-merge-positive-control.txt`,
`spec-word-diff-alpha62-to-alpha63.txt`
and `running-draft-of-findings.md`.
Its `alpha62/` and `alpha63/` hold the two exports.

## Tags and merges read, and how I know each thing

- Tags,
  by `rev-parse <tag>^{commit}`:
  `monochromatic-git-policy-cli-v0.6.1-alpha.62` is `c2a49086ce` (2026-12-06T17:48:16Z);
  `monochromatic-git-policy-cli-v0.6.1-alpha.63` is `375fdc56e3` (2026-12-06T23:08:51Z).
  I exported the folder at both tags with `git archive` (5509 and 5532 files).
  I did not check the three CI runs the prompt names.
- Size,
  by `git diff --shortstat` over the folder:
  236 files changed,
  20,144 insertions and 4,024 deletions,
  192 of the files under `src`.
  The first-parent history of the folder holds 36 commits:
  22 merges and 14 direct commits.
- Direct commits (`git show --stat`,
  read):
  the release commit changes two version lines in each of the crate's and its fuzz sidecar's `Cargo.toml`
  and `Cargo.lock`;
  `6863b3b2ba` changes one TypeScript file;
  the other twelve change documents only.
  `Cargo.toml` also loses its `include` line for `src/native/service/service_units/*`,
  and `git ls-tree` of the tag shows that folder is not there.
- Process note,
  a bound I crossed.
  `command -v git` on this machine names a copy of the installed wrapper in the repository's `.cache`,
  not `/usr/bin/git`.
  My first three shell calls used bare `git` (`tag --list`,
  `log --merges --first-parent`,
  `rev-parse` and `log`),
  so they ran the wrapper,
  on reads only.
  I did not check afterwards whether the wrapper started anything.
  Every later Git call used `/usr/bin/git`,
  and I ran the wrapper for nothing else and never with `--version`.
- Sources outside the repository,
  read only:
  Git 2.56.1's `builtin/checkout-index.c`,
  `read-cache.c` and `tree.c`,
  fetched with `gh api` (copies in `keep/`),
  `man git-mktree`,
  and the standard library's `fs.rs` of the local `nightly-2026-11-29` toolchain.
- Merge messages,
  all 22 saved in `keep/merge-messages/`:
  - Read whole,
    and the source they change read in the diff:
    `0b1eeb1ce7`,
    `72a175c61b`,
    `5efb1ec84a`,
    `d2d1914e27`,
    `944531e595`,
    `f814c247e3`,
    `f2d1327193`,
    `f071b3da5c`,
    `25208ce6de`,
    `f5c05d0d33`.
  - Read in its opening and its "named,
    not held" part,
    with the new files read:
    `5e5ac9f2ce`.
  - Read in its opening and its named part only,
    test or document changes,
    source not read:
    `8d9ae94561`,
    `237a0ebc1f`,
    `1ef5a57414`,
    `9acd8e7afe`,
    `f4531f4a90`,
    `f4b0a34ea6`.
  - Read whole,
    document or trivial:
    `1fe3e401bd`,
    `be3c0a7270` (its one change in the folder is a comment of `bin/native-sidecar-compile-check.ts`),
    `de2a93c2cf` (an auto-push merge of `origin/main`).
  - Boundary with the other reader,
    opening and named part read,
    and the commit-path arm read:
    `f6ab443d08` (`src/native/service/service_commit_starts_the_server.rs:117` to `:150`);
    `service_server_pid_note_of_an_instance.rs`,
    `service_ended_through_a_pinned_handle.rs` and
    `invocation/management_service_stop.rs` are the other reader's and I did not read them;
    `52c011f0c7` (the stop sentences),
    also the other reader's,
    not read.
- Whole-file comparisons by `cmp` between the two exports:
  the eight files that hold K1 to K6 are byte-identical
  (`merge_isolation_open_merge_words.rs`,
  `merge_isolation_apply_save.rs`,
  `merge_isolation_apply_findings.rs`,
  `merge_options.rs`,
  `merge_isolation_round.rs`,
  `service_server_start_through_the_manager.rs`,
  `commit/prepare_work_spans.rs`,
  `policy/policy_registry.rs`),
  and so are the name-policy files,
  the mistyped-word files and `service_messages_of_a_service_that_stopped.rs`.
- The lint-debt merge `f5c05d0d33` against its first parent:
  for each of the 40 Rust files it changes,
  I removed comment markers at line starts and all whitespace and hashed the result;
  all 40 hashes are equal (`keep/lint-debt-merge-comment-strip-compare.txt`).
  The same pipeline on `commit_carried_additions.rs` across `5efb1ec84a` gives different hashes,
  as it must
  (`keep/lint-debt-merge-positive-control.txt`),
  so the method can show a code change.
  It cannot show a change inside a comment,
  a string or a doc test.
- Tracker,
  `gh issue list --state all --search`,
  ten queries;
  the positive control `6931` returned issue 6931,
  closed,
  titled "A commit whose pathspecs name new files out of byte order writes a tree GitHub refuses as treeNotSorted".
  The queries for my findings (`racy index_file_times`,
  `NoCommonVersion systemctl stop`,
  `LOG_COMMAND`,
  `HandedBackTree`,
  `NoActivation LinuxWithoutUserServices`,
  and three on the other findings) returned nothing about them.
  So where I write "no record",
  the evidence is those queries and the merge owners' own sentences,
  and nothing more.

## Findings of the alpha.62 read of this part

- M1 (three guard reads described the caller's directory,
  not the worktree top):
  answered.
  - The tree a forced `checkout`,
    `switch`,
    `reset --hard` or `read-tree` writes is read with `--full-tree`
    (`src/native/repo_read/repository_facts_the_tree_a_form_writes.rs:95` to `:97`).
    All three readers of that tree share it:
    `repository_facts_entries_in_the_way.rs:89` and `:90`,
    `repository_facts_untracked_files.rs:62`,
    `repository_facts_ignored_files.rs:59`.
    `"ls-tree"` appears in no other guard read of `src/native/repo_read` or `src/native/command`.
  - The marks listing runs with `-C` the top,
    and the top is named before the listing is asked,
    with a refusal when it cannot be
    (`repository_facts_the_marks_the_index_hides.rs:107` to `:114` and `:229` to `:239`).
  - A forced `mv` and `checkout-index` read each word from the top:
    `command_discard_written_paths_from_the_top.rs:42` to `:76` (`normalized_below`)
    and `:104` to `:155` (`word_below_the_top`),
    used at `command_discard_written_paths.rs:151` to `:210` and `:239` to `:299`,
    fed with the location answer's prefix and top at `repository_facts_entries_in_the_way.rs:128` to `:150`.
    The prefix is the last line of `rev-parse --show-prefix`,
    which keeps its slash
    (`repository_location.rs:151` to `:182`),
    so joining prefix and word is sound.
  - The index listing for `checkout-index --all` stays in the caller's directory,
    and that is right:
    Git's `checkout_all` skips every entry not under the caller's prefix (`checkout-index.c:170` and `:171`,
    Git 2.56.1,
    copy in `keep/`),
    so the wrapper's list is the set Git writes.
  - A control types each form in a subfolder:
    `src/native/binary/binary_discard_tests.rs:3882` to `:3984`
    (tree writes,
    `mv`,
    `checkout-index`,
    an edit behind `skip-worktree`),
    and a second for absolute words at `:4038`.
    I read the first control's text;
    I did not run either.
- L6 (no racy test against the real index's date):
  answered.
  The private index is written with the times of the index its records came from
  (`src/native/commit/commit_carried_additions.rs:178` to `:223`,
  `src/native/index/index_reset_publish.rs:264` to `:287`),
  the module doc states the rule and cites Git's `is_racy_stat` (`commit_carried_additions.rs:16` to `:28`),
  and a control rewrites a staged file to the same size inside one tick
  (`src/native/binary/binary_commit_tests.rs:1519` to `:1571`).
  Git's rule is as the doc says:
  an entry is racy when the index's time is before the entry's time,
  or equal in seconds and not later in nanoseconds (`read-cache.c:362` to `:375`).
  `SPEC.md` still says nothing of it;
  the module doc does.
- L4 stands,
  and the session's list should not count it as answered.
  `merge_isolation_apply_save.rs` and `merge_isolation_apply_findings.rs` are byte-identical at both tags,
  and no merge of the range touches `src/native/merge/` except one argument of `Cadence::from_environment` at
  `merge_isolation_open_merge.rs:387`.
  The finding the range does answer with a similar word is the removal read's L4 (the pid note),
  by `f6ab443d08`:
  that is the other reader's.
- L1,
  L2,
  L3,
  L5 and L7 stand (K1 to K3,
  K5,
  K6 below).

## The three cases the session asked me to read

### Case 1: `index_file_times` and the arm with no control

- Read.
  `src/native/commit/commit_index_checks.rs:65` to `:83` reads `std::fs::metadata` of `indexes.captured_index` by path and
  returns its access and modification time,
  or `None`.
  The caller at `:228` to `:232` takes `Some(times)` into `write_carried_additions`;
  on `None`,
  or on a write that declines,
  it goes on to `staged_additions_selected` and `carry_additions` at `:237` to `:250`.
- A second reading,
  yes.
  The copy is written once at `commit_index_staging.rs:121` to `:124` from an `IndexBytes`
  that took the live index's times from the
  open file (`commit_index_bytes.rs:73` to `:84`) and sets them on the copy (`:100` to `:107`).
  That struct keeps the times as a `std::fs::FileTimes` (`:132`),
  and `FileTimes` has setters only
  (`fs.rs:2515` to `:2533` of the local standard library),
  so the pair cannot be read back from the struct.
  The landing keeps its own `SystemTime` pair from the open file (`landing/service_land_copy.rs:186`,
  `:236` to `:256`).
- Can the state be reached.
  Reasoned:
  the `None` arm needs `metadata` to fail on a file this command wrote moments before.
  Between the write at `commit_index_staging.rs:123` and the read at `commit_index_checks.rs:228`,
  this process already reads the same path in process (`additions_at_named_paths`,
  `:205` to `:211`),
  so the window is a deletion or a permission change by something else inside one command;
  on Linux `accessed()` and `modified()` are both present.
  The same fallthrough is also taken when the publication cannot set the times (`index_reset_publish.rs:275`).
- What a person meets:
  nothing visible.
  The carry goes through `git update-index --add --cacheinfo` (`commit_staged_additions.rs:191` to `:215`),
  which records no stat data,
  so the `git add` that follows hashes each carried path and the commit holds the bytes native Git commits;
  it is slower,
  and nothing is lost.
- The control gap is as the session says:
  no test file names `index_file_times`,
  and nothing makes the times unreadable.
  The decline of the write itself (empty,
  torn or absent private index) has a unit control
  (`commit_carried_additions_tests.rs:207` to `:260`) and reaches the same fallthrough.
  I count it as a gap in proof and not a finding:
  no state loses anything.

### Case 2: an ordinary add in a repository with no `Cargo.toml` still asks Git for the common directory

- Confirmed,
  and wider than the case says.
  Both callers ask unless the person typed `--no-checkout`:
  `src/native/worktree_copying/worktree_copy_after_lock.rs:124` to `:133` (the copy route,
  once per created folder) and
  `src/native/worktree_clone_add_route/add_route_run_end.rs:84` to `:93` (the clone route).
  The ask is `git rev-parse --path-format=absolute --git-common-dir`
  (`src/native/transaction/the_git_facts_a_package_repair_is_given.rs:221` to `:232`),
  run before the repair starts.
- Nothing reads the answer unless one of two things happens:
  the Cargo repair gets past an empty manifest list and finds `cargo` (`repair/package_repair_cargo.rs:194` to `:196`,
  `:224` to `:236`),
  or a relink tool is needed (`repair/package_repair_relink_hand_over.rs:343` to `:357`).
  So the ask is also unread in a repository that has a `Cargo.toml` when `cargo` is not on the search path.
- At alpha.62 the ask was lazy:
  the same two reads sat after the same checks
  (`package_repair_cargo.rs:194` to `:196` and `:233` to `:235`,
  `package_repair_relink_hand_over.rs:213`,
  alpha.62 export),
  and ran inside the repair's lanes beside the pnpm and toolchain checks.
  At alpha.63 the manifest listing and the common directory run one after the other before the lanes start.
- The merge owner of `5e5ac9f2ce` named this ("every add whose repair needs no common directory ... now runs one it did not run")
  and that no run measured its cost;
  the owner of `72a175c61b` named it again and left it.
- What a person meets:
  one more Git start per add,
  and the loss of the overlap,
  with no visible sign.
  The owner's strace count is that two of an ordinary add's seven Git starts are the repair's asks (not repeated by me).
  The sentences that say otherwise are N2.

### Case 3: does any other path of a commit write a tree from the caller's order

No,
from the source.
Every writer I found,
and where its order comes from:

- The additions carry,
  the one place the caller's order reached an index file.
  `src/native/commit/commit_index_entries_at_named_paths.rs:300` to `:308` now sorts the spelled paths with
  `sort_unstable` and removes repeats before looking any up;
  `with_carried` (`commit_carried_additions.rs:270` to `:303`) merges two sorted lists and relies on that.
  Git's order is `memcmp` of the common length,
  then length (`tree.c:154` to `:165`,
  `read-cache.c:504` to `:513`),
  which is how Rust orders `Vec<u8>`.
  `with_carried` does not check its input,
  and the one producer now guarantees it
  (the struct doc says so at `commit_carried_additions.rs:129` to `:134`).
  The fallback `carry_additions` hands the entries to Git's `update-index --add --cacheinfo`,
  which places each one itself.
- The in-process reset of the private index (`write_index_for_reset`):
  `index/index_reset_tree.rs:279` to `:305` sorts and de-duplicates the caller's names (`:290`,
  `:291`) and the found entries
  (`:303`,
  `:304`);
  `index/index_reset.rs:251` and `:252` inserts each entry at the position `first_at` finds,
  so neither the pathspec order nor the list order reaches the file.
- Every other tree on the commit path is built by Git from an index it keeps in order:
  `write-tree` (`landing/service_replay_the_captured_change.rs:318`,
  `landing/owed_index_repair_the_entries_it_reads.rs:50`),
  `update-index --index-info` (`landing/owed_index_repair_the_commit_index_writes.rs:115`),
  and `mktree`,
  which "normalizes" the order (`man git-mktree`;
  `shadow/replay_subsumption_text.rs:175`,
  `merge/merge_isolation_carry_ref.rs:84`).
- The one other in-process index writer,
  `worktree/worktree_clone_partial_index.rs:216`,
  takes its entries from a tree listing in Git's order and is not on the commit path.
- Two controls hold the shape:
  `src/native/binary/binary_commit_shape_tree_tests.rs:663` and `:702`
  (out-of-order additions give a sorted tree of one name each;
  a path named twice lands once).
  I did not run them.

## High

None found.
I looked,
in the changed code,
for each way a commit,
a forced form,
a merge or a push could lose a person's bytes or end a process:
the guard's word reading and listings,
the carry and its times,
the reset's ordering,
the handed-back tree's removal,
the program link's write,
and the push and merge changes (renames and words only).
Each either keeps what it keeps or fails closed with a sentence,
in the lines cited in this page.

## Medium

None found.
The closest are N3 (printed commands that no longer fit the service) and K4;
I rate them Low and say why in each.

## Low

### K1. Three sentences say a saved merge is made again unless it would conflict;
the code has five more endings (alpha.62 L1)

- Sentences:
  `src/native/merge/merge_isolation_open_merge_words.rs:215` to `:219` (printed at the first wait line),
  `README.md:6072` and `:6073`,
  `SPEC.md:12240`.
- Code,
  file identical at both tags (the alpha.62 read read these lines):
  `src/native/merge/merge_isolation_recovery_saved_merge_made_again.rs:175` (no typed ref,
  the common one),
  `:186`,
  `:215`,
  `:230`,
  `:251`.
- A real run met it:
  no record;
  the owner's text says no run has met the endings.
  A person loses nothing:
  the commit stays on its side ref and is named.

### K2. The forwarded notice gives Git's refusal as the reason for a shape where Git answers a usage error (alpha.62 L2)

- `merge_isolation_open_merge_words.rs:268` and `merge_options.rs:342` to `:355`,
  identical at both tags.
  `git merge -q --abort` waits the minute,
  then Git answers status 129.
- A real run met it:
  no record.
  A person loses a minute and a sentence that names the wrong reason.

### K3. The wait's last line says the merge is saved where the README says nothing is saved (alpha.62 L3)

- `merge_isolation_open_merge_words.rs:325` against `README.md:6012`,
  which discloses that Git then refuses with status 128.
- A real run met it:
  no record.
  A person sees Git's refusal after a line that said "saved".

### K4. Two "not saved" sentences name the index lock when an open merge holds the checkout (alpha.62 L4)

- `merge_isolation_apply_save.rs:400`,
  `:404`,
  `:412` to `:422` call the lock sentences whatever holds the checkout;
  `merge_isolation_apply_findings.rs:227` to `:231` and `:258` to `:262` say "another program holds this repository's index"
  and "removing that lock lets a command run".
  Both files are identical at the two tags.
- State:
  an open merge outlasts the wait,
  then one of three things fails (identifier,
  side ref,
  record).
  One fault.
- A real run met it:
  no record.
  A person is sent to remove a lock that is not there;
  the merge is not saved,
  status 0.
  I keep it Low:
  nothing is lost.

### K5. The doc says a slow or refusing manager costs a command nothing;
the code can cost it eleven seconds (alpha.62 L5)

- `service_server_start_by_the_wrapper.rs:30` to `:32` ("costs a command nothing"),
  `service_server_start_through_the_manager.rs:11` to `:19` and `:175`.
- Code:
  a scope whose leader reported a number is waited for `wait + SCOPE_START_EXTRA`,
  10 s plus 1 s
  (`service_client_listen_and_ask_to_retire.rs:49`,
  `service_server_start_through_the_manager.rs:193`),
  with no pid to watch (`service_server_start_by_the_wrapper.rs:237` to `:250`),
  before the scope is ended and the plain start runs.
  The only change of this range there is a call before it (`:166` to `:182`) that adds no wait.
- A real run met it:
  no record.
  A person loses up to eleven silent seconds on the first commit of a worktree.

### K6. Three sentences say a count, a state or a name the code does not hold (alpha.62 L7)

- `src/native/commit/prepare_work_spans.rs:50` says ten policies and so thirty names;
  the registry holds eleven rows
  (identical at both tags;
  capacity 64 still covers it).
- `doc/the-states-issue-6383-leaves-free-2026-12-02.md:150` to `:158` says R12 (a mistyped word) stays open;
  `33cf2f3438` mended it.
- `SPEC.md:22138` names `index_in_use`;
  the wire word is `index-in-use` (`SPEC.md:26666`).
- A real run met none.
  A reader is sent to a name or a state that is not there.

### N1. The refusal of an absolute word says real Git writes nothing there,
where the module's own note says Git would write

- `src/native/command/command_discard_written_paths_refusals.rs:45` to `:49` ends:
  "Real Git writes nothing at such a word either."
  `command_discard_written_paths_from_the_top.rs:91` to `:97` says the comparison is lexical,
  so a word spelled through a symbolic link
  that names the top is refused "where Git's own `real_path` arm (`setup.c:80-95`)
  would find the top and write inside the worktree",
  and the merge owner of `944531e595` names a top that is the filesystem root as refused where Git would write.
- State:
  a person types a forced `checkout-index` or `mv` in a linked worktree with an absolute path spelled through a link
  to the worktree (a repository reached through a symbolic link to its folder).
  The code reads it as outside;
  the sentence tells them Git agrees.
- A real run met it:
  no record.
  A person loses nothing (the command is refused and the sentence names the word and says to
  write the path from the top),
  but the stated reason is false in that state.
  Smallest mend:
  drop the clause or say "when the word is read as outside".

### N2. The add's doc and comments say the repair's facts are asked only where the repair reads them;
the common directory is not

- `src/native/transaction/the_git_facts_a_package_repair_is_given.rs:15` to `:19` ("A caller asks for a fact only where the repair
  reads it"),
  `worktree_copy_after_lock.rs:111` to `:113`,
  `add_route_run_end.rs:70` to `:72`.
  Case 2 shows the common directory is asked of every checked-out add,
  and read only in the two states listed there.
- A real run met it:
  every ordinary add in such a repository meets it;
  the owners name it and say no run measured it.
- A person loses one Git start per add and the overlap of that start with the pnpm and toolchain checks;
  no work is lost.
  Smallest mend:
  ask for the common directory from inside the two readers (a lazy value),
  or say "the manifest folders" in the three sentences and name the common directory as asked always.

### N3. Failure sentences still name the unit model this release no longer writes,
and two contradict the release's own status words

- Introduced in this range:
  `f071b3da5c` changed `service status` to print the address,
  not the unit:
  `src/native/landing/service_route_what_the_status_answers.rs:209` to `:214` and `:228` (`Its address is ...`);
  no text of the program prints "Its unit is" any more.
  But `src/native/landing/service_messages_of_a_service_that_stopped.rs:145` and `:174` still say the status "names the unit that
  serves it",
  and `:151` and `:180` say the log is `journalctl --user --unit` "and the unit name the status printed".
  These are the steps printed when a service answers nothing (`service_messages.rs:218`,
  `...of_a_service_that_stopped.rs:59`,
  `:74`,
  `:99`,
  `:106`,
  `:121`);
  the file is identical at both tags,
  so what changed is the status and not the steps.
- Stale at both tags,
  left by the same words round (named by its owner only for the first):
  `LOG_COMMAND` is `journalctl --user --unit 'monochromatic-git-policy-cli@*.service'`
  (`service_messages_what_a_failure_gives_a_person.rs:28`) and is printed at `service_messages.rs:109`,
  `:231`,
  `:240`,
  `:264`,
  `:350`,
  `:361` and `service_messages_of_an_interrupted_commit.rs:75`;
  a service started by the command is no such unit (the log goes to its log file,
  `service_server_start_what_a_start_needs.rs:113`,
  and the journal under the identifier the README gives,
  `journalctl --identifier=monochromatic-git-policy-cli`,
  `README.md:1376`).
  The two paths that start the service run it as the command's own child,
  or in a transient scope of the command's own
  (`service_server_start_spawns_a_detached_process.rs:32`,
  `service_server_start_through_the_manager.rs:590`).
- `STOP_COMMAND`,
  `systemctl --user stop 'monochromatic-git-policy-cli@*.service'`,
  is printed for a client older than the service
  (`service_messages.rs:140` to `:143`,
  `NoCommonVersion`);
  its doc says a restart starts the program the manager's unit names
  (`service_messages_what_a_failure_gives_a_person.rs:50` to `:59`).
  The same file's other sentences moved to `service stop` (`:231`,
  `:240`);
  this one did not.
  Reasoned:
  a newer release's service started by that release's command is no unit,
  so the command stops nothing;
  in the account where earlier-release units are still loaded,
  the glob stops every worktree's unit-run service at once,
  which the status words of this very release say a failure must never ask for
  (`service_route_what_the_status_answers.rs:158` to `:166`).
- State:
  a service answering nothing,
  a commit that failed to start the service,
  or a client older than a running service.
  A real run met none:
  no record.
  A person loses a pointer to a log that is empty or a unit that does not exist,
  and in the last state a stop that does nothing,
  so the failure comes back until they update git,
  which the same sentence also offers.
  I rate it Low on the alpha.62 L4 precedent (a sentence that sends a person to remove a lock that is not there);
  the pair in the first bullet is the candidate for Medium if the coordinator weighs "a sentence that would make a person act
  wrongly" over "nothing is lost",
  because a person cannot follow it at all.
  Smallest mend:
  print the README's `journalctl --identifier=monochromatic-git-policy-cli` and the status address,
  and `STOP_THE_SERVICE_COMMAND` in `NoCommonVersion`.
  Mended by the round whose record is
  [`the-failure-sentences-name-the-log-and-the-stop-this-release-has-2026-12-06.md`](the-failure-sentences-name-the-log-and-the-stop-this-release-has-2026-12-06.md),
  which prints the service's own identifier where this read names the command's.

### N4. Two changed printed sentences say more than the code

- `src/native/landing/service_messages_of_a_platform.rs:39` to `:42` now says,
  for a Linux account without user services,
  "a commit needs none ... this machine commits as any other does".
  It is printed after "This computer cannot start the commit service on demand,
  so this commit was not made" (`service_messages.rs:124` to `:127`),
  so the pair contradicts itself.
  Reasoned from a search of release code:
  `Activation::Unsupported(..)`,
  the only source of that failure
  (`service/service_client_reach_service_the_waits_own_steps.rs:152` to `:155`),
  is built in no release file;
  every release `ClientConfig` carries `Activation::Managed`
  (for example `push/auto_push_trigger.rs:223`,
  `landing/service_commit_input_notes_and_embedded_commit.rs:426`).
  So no person meets it;
  the sentence belongs to a state of tests.
- `src/native/push/push_deadline_advice.rs:59` tells a person to run the service stop,
  set the variable "for the command that starts the service",
  and adds "(a variable set in a terminal never reaches the commit service)".
  The service inherits the starting command's whole environment (`service_server_start_spawns_a_detached_process.rs:32`,
  its `execv`),
  so a variable set in the terminal that runs the next command does reach it;
  only one set after the service started does not.
  The top doc of the same file says it right ("set in another terminal",
  `:5` to `:7`).
  `push_failure_notice_words.rs:113` to `:119` has the same slip ("not your terminal's").
- A real run met neither:
  no record.
  A person loses nothing:
  the first is unreachable,
  and in the second the actionable clause is right.

### N5. A commit retry now waits for the removal of the handed-back tree, up to thirty seconds,
and three comments still say "beside"

- `src/native/landing/service_prepare_ready_shapes.rs:156` to `:172`:
  `HandedBackTree::drop` calls `remove_within(.., SCRATCH_REMOVAL_CEILING)` on the command's thread,
  and `remove_within` waits for its thread until the ceiling
  (`foundation/scratch_entry_removal.rs:179` to `:217`,
  ceiling 30 s at `:67`).
  At alpha.62 the drop started a task and did not wait.
  The guard is dropped when the `PrepareAgain` or `Moved` arm ends
  (`landing/service_commit_the_answers_of_the_service.rs:219` to `:236`,
  `:240`),
  before the rebuild starts,
  and these are the retry paths of a commit that raced another.
- The module's own top doc says removals are bounded "so a device
  that stalls cannot hold a command" and quotes the owner's
  "should not take 5s longer" (`scratch_entry_removal.rs:8` to `:12`);
  thirty seconds is not that.
  `Scratch::drop` beside it (`service_prepare_ready_shapes.rs:122` to `:130`) has the same wait at a command's end,
  so this follows a pattern already there;
  the new part is a wait before a retry.
- Three comments still describe the old shape:
  `service_commit_the_answers_of_the_service.rs:239`
  ("released beside the command"),
  `service/service_server_scratch_trees_of_a_group.rs:91`,
  `service/service_scratch_release_removal.rs:23`.
  The merge owner named two of them as true in sense.
- A real run met it:
  no record.
  The owner names the thirty-second case as not verified,
  and no measurement of a retry's added wait exists in the merge message.
  A person loses time on a retry only when the device stalls:
  up to thirty seconds,
  then the commit goes on,
  nothing lost.

## What holds

Each claim of my part's merges that I checked in source and found true.

- `0b1eeb1ce7` (issue 6931):
  the carry sorts and de-duplicates (Case 3);
  the two controls named in its message exist at `binary_commit_shape_tree_tests.rs:663` and `:702`;
  the change in the carry code is two lines of `commit_carried_additions.rs`
  and twelve of `commit_index_entries_at_named_paths.rs`,
  as it says.
- `5efb1ec84a` (racy rule):
  the call is `publish_unsynced(.., Some(times))` and `publish_with` applies the times to the temporary
  file before the rename (`index_reset_publish.rs:264` to `:287`,
  `:300` to `:312`);
  a failed `set_times` removes the temporary and the carry falls back (`:283` to `:285`);
  the unit control checks the published file's modification time (`commit_carried_additions_tests.rs:158` to `:168`);
  the copy of the index the times come from is written once,
  `commit_index_staging.rs:121` to `:124`,
  and no write to it follows in the commit path I read (`commit_index.rs:150` to `:170`:
  the one other write is when the real index is absent).
- `d2d1914e27` and `944531e595` (guard):
  see M1 above.
  Also true:
  the forced `mv` destination and `checkout-index` words keep non-UTF-8 bytes (`as_encoded_bytes`),
  `--` and `-z` handling stay as before,
  `--stdin` and unparsable option words refuse with a sentence
  (`command_discard_written_paths_refusals.rs:62` to `:100`),
  and an absent location answer refuses every absolute word.
- `72a175c61b` and `5e5ac9f2ce` (repair):
  a `--no-checkout` add asks Git for neither fact
  (`worktree_copy_after_lock.rs:114` to `:133`,
  `add_route_run_end.rs:73` to `:93`,
  and the early return at `repair/package_repair.rs:269` to `:279` and `:358` to `:368`);
  the moved readers run the same Git words as at alpha.62
  (`rev-parse --path-format=absolute --git-common-dir`,
  `ls-files -z --full-name -- *Cargo.toml`,
  compared in both exports);
  the repair's folder holds no call of `transaction_git`,
  `run_git_awaiting` or `GitContext` (the owners' search;
  I found the facts file the only reader and `RepairRequest` now carries `git_program`,
  `manifest_directories`,
  `common_directory`).
  The no-runtime fallback skips the Cargo repair silently at both tags (`package_repair_cargo.rs:364` to `:380`).
- `f2d1327193` (program link):
  `the_program_link_a_service_unit_runs.rs:98` to `:196` writes only a link that leads nowhere
  (`std::fs::metadata` follows it,
  `:153` to `:155`),
  makes a new link under a name with this process's number and renames it over the link,
  removes its own temporary on a failed rename,
  and turns a refusal into one warning line;
  `README.md:108` to `:114` and `SPEC.md:15985` to `:15991` now say so (`9043b730d9`).
- `f071b3da5c` (words):
  the push words' claim that the service runs with the environment of the command that started it is
  true of both starts (`service_server_start_spawns_a_detached_process.rs:32`;
  `systemd-run --user --scope` "runs the command as its own child in the caller's environment",
  `service_server_start_through_the_manager.rs:590` and `:591`);
  `README.md` and `SPEC.md` say the same.
  The one `systemctl --user set-environment` remedy of the push words is gone
  from `push_deadline_advice.rs` and `push_failure_notice_words.rs`.
- `f814c247e3` (attempt tree):
  the code change is one `remove_within` call in `HandedBackTree::drop` (`:163` to `:172`),
  the guard is bound to a name,
  not `_`,
  so it lives to the arm's end (`service_commit_the_answers_of_the_service.rs:219`,
  `:240`),
  and `SPEC.md:23533` to `:23537` says the removal is the command's own,
  bounded by the ceiling.
- `25208ce6de` and `f5c05d0d33` (renames and reflow):
  the moved variables keep their values
  (`CLI_GIT_WAIT_NOTICE_SECONDS` at `push/push_deadline_and_patience_settings.rs:43`,
  `CLI_GIT_TEST_ONLY_RUNTIME_PROBE` at `invocation/entry.rs:126`);
  the wire name of the renamed enum variant is unchanged
  (`policy/diagnostics.rs:114`,
  `"policy-incomplete"`);
  no old name (`PolicyIncomplete`,
  `SERVICE_SCAN_BUDGET`,
  `repair_worktree`,
  `cli-git-left-running-step`,
  `cli-git-diagnostic-lines`) remains in Rust,
  TypeScript,
  `README.md` or `SPEC.md`;
  each `Cadence::from_environment` caller passes that constant (`lock/index_holder_wait.rs`,
  `landing/service_hold_retry.rs`,
  `service_index_wait.rs`,
  `service_land_follow.rs`,
  `merge_isolation_open_merge.rs:387`,
  `transaction/transaction_git.rs`);
  the lint-debt reflow changes no code line in 40 Rust files (strip-compare,
  with a positive control).
- The name policy,
  the mistyped words and the open-merge wait are byte-identical to alpha.62,
  so that read's "What holds" for them stands;
  the reflog's surviving names are in the other reader's removal code,
  which changed in this range and which I did not read.
- No new file under `src` is anything but Rust,
  so the `Cargo.toml` `include` list needs nothing for them;
  the new `testing/` files are `#[cfg(test)]` (`src/native/testing/mod.rs:1` to `:3`).

## Not checked

- Nothing was run:
  no finding or hold was shown red or green,
  no control body executed,
  no measurement repeated.
  The merge owners' red logs,
  process counts and timings are theirs;
  I read their messages and not their logs.
- The three CI runs of the release (crate-release,
  cargo-publish,
  dry run) were not looked at.
- Source I did not read:
  the `*_tests.rs` bodies except the controls named in findings;
  the TypeScript of `bin/` and `e2e/` (the watched-home controls of `9acd8e7afe` and `f4531f4a90`,
  the guest arms of `237a0ebc1f`,
  `6863b3b2ba`,
  `e2e/README.md`,
  which names its own false sentence mended by `b882fc014e`);
  `8d9ae94561`'s test reader (its owner names a state nobody has met:
  a record opened in one folder and claimed before the next is listed is counted twice);
  the removal,
  pid-note,
  pinned-handle and stop code of `f6ab443d08`,
  `52c011f0c7` and `f4b0a34ea6` (the other reader's);
  `service_server_earlier_release_units*.rs`,
  so I did not trace whether the earlier release's socket unit is stopped before the
  program link is repaired or after (the code comment at `service_server_start_by_the_wrapper.rs:166` to `:182` says the first connection is
  what asks a manager to start the unit);
  what the merge owner of `f2d1327193` names open:
  a link that leads to another release's program that is still there is left alone.
- A lead I did not check:
  the marks listing now runs `-C <top>` after the caller's global options
  (`repository_facts_the_marks_the_index_hides.rs:107` to `:114`),
  as `hashed` and `held_object` already did.
  A relative `--git-dir` or `--work-tree` typed in a subfolder would then be read from the top;
  I did not read how the caller's global options are collected nor look up Git's order of handling `-C` and `--git-dir`.
  `require-root` refuses a command typed below the top by default,
  so the state needs it off.
- A state nobody has met that I did not size:
  `point_it` (`the_program_link_a_service_unit_runs.rs:172` to `:196`) calls `symlink` for a
  name that carries only a process number;
  a process killed between its `symlink` and `rename`,
  and a later process of the same number,
  would find the name taken and leave the dangling link,
  with one warning line.
  No run has met it,
  and it loses a repair that the next logout clears.
- Whether `index_file_times` reads the same times on a scratch folder whose file system stores coarser times than the live index's:
  I did not read where the scratch folder sits for every layout (the entries a coarser clock rounds down make more entries racy,
  which is the safe direction;
  reasoned).
- `README.md` and `SPEC.md` were read by word-level diff (`keep/spec-word-diff-alpha62-to-alpha63.txt` for `SPEC.md`) and by search for
  the guard,
  the carry and the service words;
  I did not read every changed paragraph of the service rewrite.
- The tracker searches:
  ten queries and one positive control;
  the empty results are as strong as that.
- Seven docs of the range's new pages (`doc/the-guards-reads-describe-the-worktree-from-its-top-2026-12-06.md`
  and its siblings) were not read;
  I used the code and the merge messages.
