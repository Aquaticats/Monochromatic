# The second-pass read of the Git wrapper's 0.6.1-alpha.62: commits, pushes, merges and the rest

Second pass (same vendor),
not an independent review;
unapproved and non-final FINDINGS:
0 High,
1 Medium,
7 Low

Reader:
a Claude agent of the coordinating session's own vendor,
read-only,
2026-12-06.
Paths are relative to `package/git-policy/cli` unless they start with `doc/`.
Every line number is a line of the file as the tag `monochromatic-git-policy-cli-v0.6.1-alpha.62` holds it,
read from a `git archive` export of that folder (5509 files) in my scratch folder.
"Read" means I opened the lines I cite;
"reasoned" means I derived it from lines I read and did not run it.
Nothing was built,
run,
mounted or committed.
The scratch folder is
`~/temp/agent/wrapper-second-pass-read-of-0.6.1-alpha.62-commits-pushes-merges-and-the-rest-2026-12-06/`;
its `keep/` holds what this page cites:
`merge-branches.txt`,
`merge-messages/<hash>.txt`,
`direct-commits.txt`,
`merges-whose-message-i-opened.txt`,
`merges-whose-message-i-did-not-open.txt`,
`merges-mine-not-read.txt`,
`merges-the-other-readers-not-read.txt`,
`running-draft-of-findings.md`.

## Tags and merges read, and how I know each thing

- Tags:
  `...-v0.6.1-alpha.60` is `02efd3fb62` (2026-12-02T14:16:21Z);
  `...-v0.6.1-alpha.61` is `7ef41e4e31` (2026-12-04T06:16:05Z),
  inside the range and never read before;
  `...-v0.6.1-alpha.62` is `c2a49086ce` (2026-12-06T17:48:16Z).
  I exported alpha.60 too and used it for a few comparisons.
- Size,
  by `git rev-list --count` and `git diff --shortstat` over the package:
  1491 commits,
  151 first-parent merges
  (`git log --merges --first-parent <alpha.60 tag>..<alpha.62 tag> -- package/git-policy/cli`),
  1020 files changed,
  168,492 insertions and 24,326 deletions,
  most of it tests,
  documents and evidence folders.
  I did not open the `*-evidence` folders.
- Direct commits on the first parent,
  29:
  the two release commits change two lines each of `Cargo.toml` and `Cargo.lock` (`git show --stat`,
  read);
  the other 27 are documents,
  tests,
  style and lock updates,
  judged by subject.
- The alpha.60 read of my part
  (`doc/second-pass-read-of-0.6.1-alpha.60-of-2026-12-02-commits-pushes-merges-and-the-rest.md`)
  I read first and used its severity scale.
- Merge messages:
  I opened 34 of the 151,
  in three depths.
  Whole or nearly whole (7):
  `12ec8b3ece`,
  `061feaaa47`,
  `66d4fb8765`,
  `33cf2f3438`,
  `04de0369a3`,
  `edb2f3f2aa`,
  `f769d46832`.
  The opening and the "named,
  not held" part (24):
  `be9e099352`,
  `aee43b4ef1`,
  `f72b34c449`,
  `73dacede9a`,
  `919530577a`,
  `6c89154697`,
  `e04364d80d`,
  `4530203451`,
  `d1b30afe18`,
  `d3b90d0a62`,
  `a1c4355742`,
  `7cf834f9a5`,
  `fc9621ef6a`,
  `9cddf35b82`,
  `531cdf880e`,
  `14838f954b`,
  `80b62f5f1c`,
  `9594600752`,
  `3f0cbe4dad`,
  `d6e6247847`,
  `1c060d6a13`,
  `efe6496e4f`,
  `55d71ab48e`,
  `a11a98677c`.
  The opening only,
  because my extractor returned the heading of the named part (3):
  `874f4a832b`,
  `1e5bf31a0a`,
  `d6560ab943`.
  A "named,
  not held" item I treated as a lead and checked in source before using it.
- Two line-limit splits whose messages I did not open,
  `9b89f90b5b` and `efee6ce894`,
  I checked by comparing their removed code lines with their added ones (`/usr/bin/git diff`,
  trimmed lines,
  comments dropped):
  see "What holds".
- My part by branch name:
  the merge beside an open merge (`12ec8b3ece`,
  `be9e099352`,
  `aee43b4ef1`,
  `f72b34c449`,
  `061feaaa47`,
  all opened),
  the guard (`66d4fb8765`,
  `04de0369a3`,
  `874f4a832b`,
  `a11a98677c`),
  mistyped words
  (`33cf2f3438`),
  the name policy (`55d71ab48e`),
  the reflog (`f769d46832`;
  of the removal code I read only the head of the module that asks Git's own expiry),
  commits,
  pushes,
  the commit service with no manager,
  and the ZFS route's doctor,
  boot units and shutdown unmount.
- Process note.
  The `git` on this machine's PATH is the installed wrapper (it shadows `/usr/bin/git`).
  My first reads (`log`,
  `diff`,
  `show`,
  `archive`,
  `grep`,
  `rev-list`) ran through it before I noticed;
  all were reads.
  After that I used `/usr/bin/git` for Git reads and ran the wrapper for nothing,
  though `gh` may have started it for its own repository lookups.
  A hook refused my one attempt to make a throwaway repository with `/usr/bin/git`;
  it did not run.
  Read-only `/usr/bin/git ls-tree` and `ls-files` ran in this repository (see M1),
  and `man` pages were read.
- Tracker:
  `gh issue list --state all --search` with five queries about my findings,
  all empty;
  a positive control,
  the query `6908`,
  returned issue 6908.
  I did not read issue bodies.

## High

None found.

## Medium

### M1. Three guard reads describe the caller's directory, not the worktree top

What is wrong.
Three reads of the guard that refuses a form writing over work the status cannot name are made from the caller's
directory,
while the checks that use their answers are anchored at the worktree top.

- The tree a forced `checkout`,
  `switch`,
  `reset --hard` or `read-tree` writes is read by `ls-tree -r -z --name-only <rev>` with no `--full-tree`
  (`src/native/repo_read/repository_facts_the_tree_a_form_writes.rs:92`) and no `-C`;
  the metadata Git is started in the caller's directory (no `current_dir` in `src/native/repo_read/git_metadata.rs`).
  Git lists only the entries below that directory,
  named relative to it.
  Each name is then asked as `:(top,literal)<name>` (`src/native/command/rule_worktree_dirty.rs:114` and `:359`),
  anchored at the top,
  so each is looked up at the wrong place and every path outside the caller's directory is never asked.
  The same `ls-tree` shape stood at alpha.60 in `src/native/repo_read/repository_facts_ignored_files.rs:72`;
  this range added two more reads from the caller's directory beside it (the written-path reads and the marks listing).
- A forced `mv` and `checkout-index` take the written paths from the raw command words
  (`src/native/command/command_discard_written_paths.rs:124` to `:151`,
  and `:175`),
  which Git reads relative to the caller's directory;
  they go to the same top-anchored question (`entries_at` in
  `src/native/repo_read/repository_facts_entries_in_the_way.rs`).
- The marks guard lists `ls-files --cached --stage -v -z --full-name` with no pathspec
  (`src/native/repo_read/repository_facts_the_marks_the_index_hides.rs:102` to `:111`),
  which lists only the caller's subtree,
  while `reset --hard` writes the whole worktree.
  The submodule guard takes its list of gitlinks from the same listing (`marked_entries` in that file);
  that it shares the gap is reasoned,
  because I did not read the code that consumes the list.

Evidence for Git's behaviour,
measured read-only in this repository with real Git 2.56.1 (`/usr/bin/git`):
from `package/git-policy/cli/doc`,
`ls-tree -r --name-only <alpha.62 tag>` printed names relative to `doc/` and nothing outside it,
and with `--full-tree` it printed paths from the top (the first line was `.agents/skills/android-emulator/SKILL.md`);
`ls-files --cached --stage -v -z --full-name` printed 215 entries from that
directory and 35,225 from the top (the current working tree,
not the tag;
the rule is Git's).
`man git-ls-tree` says it lists "like what "/bin/ls -a" does in the current working directory" and that the directory
"can be ignored by passing --full-tree".
`SPEC.md:28463` to `:28466` and `:28485` to `:28487` describe the reads as the tree's own paths anchored at the top.
That `reset --hard` writes the whole worktree from any directory I did not look up in a manual.
Every control that exercises the reads runs at the top:
`a_forced_form_never_writes_over_an_entry_git_did_not_put_there`
(`src/native/binary/binary_discard_tests.rs:3685` to `:3760`) runs each form with `linked` as the directory
(`:3729` for `mv`,
`:3748` for `checkout-index`).
The alpha.61 clean control (`:1404` on) shows the round knew the state for `clean`;
it sets `require-root` to `off`.

Reach,
and what the Medium rests on.
`require-root` defaults to `error` and refuses a command typed below the top before the guard runs
(`README.md:147` and `:7194`;
`SPEC.md:6200` and `:20296`),
and this account's repository config does not list it.
The state needs `policies.require-root` at `off` or `warn`,
or the wrapper's own `--no-enforce-require-root`
(`SPEC.md:6203` to `:6207`).
I count that as something unusual,
which is why this is Medium and not High;
I did not reach it by running.

A real run met it:
no record found (the tracker searches named under "Tags and merges read").
Fault count:
none.
What a person loses:
an untracked or ignored file,
a nested repository,
or an edit behind `assume-unchanged` or `skip-worktree` is replaced by the forced form with no refusal and no copy,
where the same form typed at the top is refused.
Smallest mend:
read the tree with `--full-tree`,
ask the marks listing from the top (`-C` the top,
as `hashed` in the same file already does),
turn the `mv` and `checkout-index` words into top-relative paths with the layout's prefix,
and add one control typed below the top.

## Low

### L1. Three sentences say a saved merge is made again unless it would conflict; the code has five more endings

- Sentences:
  `src/native/merge/merge_isolation_open_merge_words.rs:215` to `:219` (printed at the first wait line),
  `README.md:6074` and `:6075`,
  `SPEC.md:12228` to `:12231` ("only where what they typed would conflict there").
  `SPEC.md:12205` and `:12206` add a ref that names nothing and the person's own bytes,
  but not the rest.
- Code (read),
  each ends with the saved commit staying on its side ref and being named
  (`src/native/merge/merge_isolation_recovery_saved_merge_made_again.rs`):
  no typed ref (`:175`),
  the save carried the person's own bytes (`:186`),
  the typed ref is already in the branch (`:215`),
  the branch could fast-forward (`:230`),
  the saved commit carries a signature (`:251`).
  The first is the common one:
  `the_ref_the_person_typed` keeps only a full ref name
  (`src/native/merge/merge_isolation_save_records_the_ref_that_was_typed.rs:55` to `:69`),
  so a merge typed as a commit id,
  as `FETCH_HEAD` or as `feature~2` is never made again.
  Reasoned from `README.md:5896` ("A pull that merges",
  which completes a pull as a merge of `FETCH_HEAD`),
  not traced:
  a pull the wrapper completes beside an open merge is in the same case.
- A real run met it:
  no;
  the owner's own text says no run has met the endings
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:7663`
  to `:7670`).
- What is lost:
  nothing;
  the person is told the branch they typed will be merged again
  and finds the commit on a side ref.
- Smallest mend:
  one clause in the three sentences,
  "or what you typed is not a branch name,
  or the saved commit is signed".

### L2. The forwarded notice gives Git's refusal as the reason for a shape where Git answers a usage error

- `src/native/merge/merge_isolation_open_merge_words.rs:268`:
  the command "reaches Git on the checkout the open merge still holds,
  where Git refuses it because a merge there has not concluded".
  `src/native/merge/merge_options.rs:342` to `:355` reads only the first word,
  so `git merge -q --abort` waits the minute and then Git answers `fatal: --abort expects no arguments`,
  status 129 (`README.md:6064` to `:6067`,
  `SPEC.md:12294`).
- The merge owner of `061feaaa47` named this as "a state nobody has met";
  it stands at alpha.62.
  Lost:
  a minute and a sentence that names the wrong reason;
  nothing else.

### L3. The wait's last line says the merge is saved in the state the README says nothing is saved

- `src/native/merge/merge_isolation_open_merge_words.rs:325` ("its result is saved beside the checkout")
  is written when the wait ends;
  `README.md:6008` to `:6015` says a merge beside an open merge that has staged a path the second merge
  changes then ends on Git's refusal,
  status 128,
  "although the wait's last line has said the merge is saved",
  with nothing saved.
  The README discloses it;
  the printed line still says the opposite of what follows it.
- A real run met it:
  no record.
  Lost:
  nothing;
  the person sees Git's refusal after a line that said saved.

### L4. Two "not saved" sentences name the index lock when an open merge holds the checkout

- `src/native/merge/merge_isolation_apply_save.rs:400`,
  `:404` and `:412` to `:422` call `the_merge_is_not_saved` and
  `a_merge_whose_save_could_not_be_recorded` whatever `hold` is;
  `an_open_merge_stood` (`:366`) is used only at `:383`.
  Their words (`src/native/merge/merge_isolation_apply_findings.rs:227` to `:231` and `:258` to `:262`) say "another
  program holds this repository's index (<git-dir>/index.lock)" and "removing that lock lets a command run".
  With an open merge there is no `index.lock`.
- State:
  an open merge outlasted the wait and then one thing fails:
  the identifier (`:387` to `:401`),
  the side ref
  (`:403` to `:405`) or the record (`:407` to `:423`).
  One fault.
  A real run met it:
  no record.
- Lost:
  nothing;
  the person is sent to remove a lock that is not there while an open merge is the cause and the merge is not saved,
  with status 0.

### L5. The doc says a manager that is slow or refusing costs a command nothing; the code can cost it eleven seconds

- `src/native/service/service_server_start_by_the_wrapper.rs:30` to `:32` ("costs a command nothing") and
  `src/native/service/service_server_start_through_the_manager.rs:11` to `:19` and `:175`
  ("a scope that makes nothing answer costs that one second and never a commit").
- Code (read):
  a probe is waited for `PROBE_WAIT`,
  2 s (`service_server_start_through_the_manager.rs:168`);
  a scope whose leader reported a number is waited for `wait + SCOPE_START_EXTRA`,
  that is `START_WAIT`,
  10 s
  (`src/native/service/service_client_listen_and_ask_to_retire.rs:49`),
  plus 1 s,
  with no pid to see the server end
  (`service_server_start_by_the_wrapper.rs:227` to `:232`,
  `waits_for_a_greeting_of(.., None)`),
  and only then is the scope ended through the pinned handle (`:238` to `:250`) and the plain start run (`:256`).
  The merge owner of `80b62f5f1c` named the same cost:
  "the base's whole wait (10 s) plus 1 s".
- State:
  a manager is present and its scope's server never greets (one fault).
  A real run met it:
  no record.
- Lost:
  up to eleven silent seconds on the first commit of a worktree,
  once per service start.

### L6. The additions carry has no racy test against the real index's date

- `src/native/commit/commit_index_entries_at_named_paths.rs:317` to `:322` copies `entry.stat` from the real index;
  `src/native/commit/commit_carried_additions.rs:198` writes the private index with `publish_unsynced`,
  which passes no times (`src/native/index/index_reset_publish.rs:373`,
  `publish_with(.., None)`),
  so the private index is dated by its write and the later `git add` tests each file against that date,
  not the real index's.
  A file that is staged,
  has its index written,
  and is rewritten to the same size,
  all inside one timestamp tick,
  equals its record and is read as current (reasoned from Git's racy rule;
  not run).
  Git's own rule against the real index's date would have hashed it.
  The explicit-path commit then lands the staged blob where native Git commits the file's bytes.
- This is the alpha.60 L1 class for a new path:
  the landing carry now states its rule and its backstop
  (`src/native/index/index_reset_worktree_stat_carried.rs:37` to `:49`),
  and the additions carry states neither
  (no mention in `commit_carried_additions.rs` or `SPEC.md`).
  That statement rests on the staging index carrying the live index's times (`:40` to `:42`);
  a private index the additions carry has replaced is dated by its write instead (reasoned;
  the landing's reading of it I did not trace).
  The controls age every file by sixty seconds to avoid the case
  (`src/native/commit/commit_staged_additions_tests.rs:548`,
  `:611`,
  `:653`,
  `:692`);
  none plants a same-tick rewrite.
- A real run met it:
  no record;
  the merge owner of `d3b90d0a62` names no racy question.
  Fault count:
  none,
  a tick.
- Lost:
  at worst the last edit of a file staged and edited inside one tick is missing from the commit.
- Smallest mend:
  one sentence in the module doc,
  or the racy test against the real index's date.

### L7. Three sentences say a count, a state or a name the code does not hold

- `src/native/commit/prepare_work_spans.rs:50` says the registry holds ten policies and so thirty names;
  `src/native/policy/policy_registry.rs:152` to `:239` has eleven rows (the merge owner of `55d71ab48e` named it;
  not mended).
  The capacity of 64 still covers 33 names plus the work's fewer than ten.
- `doc/the-states-issue-6383-leaves-free-2026-12-02.md:150` to `:158` says the three states no round on that page mends
  stay open and names R12 (a mistyped word);
  `33cf2f3438` mended R12
  (`src/native/invocation/forwarded_command.rs:463`,
  `src/native/invocation/entry_forward_action_planning.rs:167`).
- `SPEC.md:22310` names `index_in_use`;
  nothing defines it:
  the wire word is `index-in-use` and the type `IndexInUse`
  (`src/native/service/service_protocol_messages_and_name_checks.rs:393`).
  The name stood at alpha.59 and alpha.60 (the alpha.60 read,
  L6);
  this release did not add it.
- A real run met none.
  Lost:
  a reader sent to a name or a state that is not there.

## What holds

Each claim of my part's merges that I checked in source and found true.

- A merge beside an open merge waits first (`12ec8b3ece`,
  `061feaaa47`).
  The open state is `MERGE_HEAD` with none of `CHERRY_PICK_HEAD`,
  `REVERT_HEAD`,
  `rebase-merge`,
  `rebase-apply`,
  `sequencer` (`src/native/merge/merge_isolation_a_merge_that_is_open.rs:50` to `:56` and `:119`).
  The wait ends as soon as `MERGE_HEAD` goes (`src/native/merge/merge_isolation_open_merge.rs:413`) and is bounded by
  `MERGE_LOCK_CEILING`,
  which is `LANDING_LOCK_CEILING`,
  the whole minutes at least five times 8,000 ms,
  so 60 s
  (`src/native/service/wait_ceilings.rs:177`,
  `:181`,
  `:184` to `:188`,
  `:219` and `:455`).
  Every form of `git merge` I enumerated from `src/native/merge/merge_options.rs` reaches the wait or is one of the
  listed first words:
  an unsupported shape waits and is forwarded (`src/native/merge/merge_isolation_round.rs:200` to `:207`),
  a commit word that is not UTF-8 waits (`:209` to `:212`),
  `--abort`,
  `--continue`,
  `--quit`,
  `--help` and `-h` as the first word do not (`merge_options.rs:38` to `:41` and `:342` to `:355`;
  `merge_isolation_round.rs:135` to `:141`),
  and a merge whose paths the open merge holds unmerged is refused with status 2 and nothing written
  (`merge_isolation_round.rs:401` to `:405`).
- The made-again path keeps work.
  It keeps only a full ref name (`merge_isolation_save_records_the_ref_that_was_typed.rs:67`),
  declines for carried bytes,
  a typed ref already in the branch and a signed save (`merge_isolation_recovery_saved_merge_made_again.rs:186`,
  `:215`,
  `:251`),
  checks the person's paths before any byte of the checkout changes (`:322`),
  moves the branch with
  `update-ref` carrying the old value (`src/native/merge/merge_isolation_recovery_complete.rs:117` and `:123`)
  and drops the side ref only after the install (`merge_isolation_recovery_saved_merge_made_again.rs:366` to `:414`).
- A mistyped word never runs a guessed command (`33cf2f3438`):
  `-c help.autocorrect=0` is written after the caller's
  own global options (`src/native/invocation/forwarded_command_without_autocorrection.rs:38` and `:74`),
  and only where nothing defines the word,
  which is the one arm that sets `missing_word`
  (`src/native/invocation/forwarded_command.rs:463`;
  `entry_forward_action_planning.rs:167`).
  That Git runs no autocorrection on an alias expansion I did not look up.
- The marks guard reads the right letters and compares the right bytes.
  A lowercase tag is assume-unchanged and `s` or `S` is skip-worktree
  (`src/native/repo_read/repository_facts_the_marks_the_index_hides.rs:170` and `:171`;
  `man git-ls-files`:
  `-v` uses lowercase for assume-unchanged,
  `S` for skip-worktree).
  The worktree file is hashed by `git hash-object -- <paths>` with `-C` the top (`:402` to `:404`),
  which applies the path's own filters (`man git-hash-object`:
  `--no-filters` is what ignores "any input filter that would have been chosen by the attributes mechanism"),
  and a path it cannot compare is a failure and never a clean answer
  (`:18`,
  `:318`,
  `:420`).
- The private index checks (`73dacede9a`,
  `919530577a`,
  `6c89154697`):
  `the_private_index_or_refuse` stands at `src/native/commit/commit_index_listings.rs:152` and `:231`,
  `src/native/landing/service_prepare.rs:198` and `:335`
  and `src/native/landing/service_native.rs:285`,
  and the replay checks presence before `write-tree`
  (`src/native/landing/service_replay_the_captured_change.rs:306`).
  The clause `6c89154697` named untrue in `SPEC.md` now reads "a sentence of the same shape" (`SPEC.md:25818`).
- The name policy judges only names a command creates and never names that exist
  (`src/native/command/rule_name_description.rs` top doc;
  `src/native/command/command_branch_mode.rs:127`),
  exempts exactly `main` and `changeset-release/main` (`src/native/policy/name_description_verdict.rs:68`),
  and is off
  unless a repository lists it
  (`src/native/policy/policy_registry.rs:186`,
  `off_unless_listed: true`;
  `README.md:7244`).
- Two line-limit splits change no executable line.
  `9b89f90b5b`:
  of 132 removed and 163 added code lines,
  every one unmatched is a `use`,
  an `impl` header or its brace,
  a `#[cfg(test)]`,
  a `mod` declaration,
  or the same line with `pub(super)` in front.
  `efee6ce894`:
  the unmatched lines are `use` lines,
  `pub(super)` prefixes,
  one `mod` declaration and the ledger lines
  that name the moved functions.
- Alpha.60's Lows in my part.
  L1 is now stated with its backstop (`index_reset_worktree_stat_carried.rs:37` to `:49`).
  L2 is mended (`SPEC.md:22776` says the carried record is not always the proof's).
  L3 is measured and bounded (`index_reset_worktree_stat_carried.rs:127`,
  `SPEC.md:22758` to `:22775`).
  L4's sentence file is gone with the provisioning cut.
  L5's control is rewritten on the command's own events (`src/native/binary/binary_support_observation_tests.rs`,
  diff read).
  L6's four control names and `run_coordinated_action` are gone from `SPEC.md`.
- The shutdown unmount round's named false sentences are mended at this tag:
  `src/lib.rs:677`,
  `src/native/worktree_clone_mount_handler/mod.rs:26` to `:34`,
  `src/native/worktree_clone_shutdown_unmount_pass/mod.rs:17` and `shutdown_unmount_request.rs:7`.
- The two release commits change only version lines (`git show --stat`).

## Not checked

- Nothing was run:
  no finding or hold was shown red or green,
  no control body was executed,
  no measurement repeated.
  The ratios and timings of the 6358 rounds (`4530203451`,
  `a1c4355742`,
  `7cf834f9a5`,
  `e44a8d9d4a`) were not repeated.
- Merges in my part by the prompt that I did not read at all,
  message or source (74;
  the copy,
  checkout-migration,
  shadow-tree,
  ZFS route,
  doctor,
  boot-unit,
  gate,
  lint,
  test,
  line-limit and document rounds are among them):
  `f450724577`,
  `0cbbc41348`,
  `fec9e4e9de`,
  `1536588c0d`,
  `191242ba0e`,
  `782d52e4e4`,
  `70cfb45dd6`,
  `f3a66c20ad`,
  `f9b2614c77`,
  `3b8d80e0e7`,
  `d799eb3fd4`,
  `096f5f9524`,
  `f92d7d1353`,
  `94e2bf14c2`,
  `c9bf81662c`,
  `d8c827d231`,
  `2f0b1ec000`,
  `7eca8e5ac0`,
  `8b78ca703c`,
  `6be71ee0eb`,
  `74e96352d3`,
  `bd1ff4847f`,
  `bb01e1228b`,
  `f2b6e6dad4`,
  `ec23df8a15`,
  `d826b09115`,
  `6a2ecdda93`,
  `0265ef615c`,
  `69b90c2f87`,
  `f466922388`,
  `a85a147659`,
  `548a6ecb85`,
  `e44a8d9d4a`,
  `2c049fcbce`,
  `6b957824ed`,
  `4ef964474d`,
  `2a0a2933ec`,
  `0902097df3`,
  `c7a1b17792`,
  `ead116ba5e`,
  `68220dbc1a`,
  `1288637d1f`,
  `046e9552a9`,
  `ff91533e47`,
  `36342e8590`,
  `6fab68a54f`,
  `b5bfa38ec5`,
  `b959010279`,
  `0568321ed2`,
  `c28f6df8a2`,
  `fe12bc9095`,
  `2a1f40461d`,
  `afd6c7c3fe`,
  `4e86bb2917`,
  `334c21e0f2`,
  `13328452d3`,
  `d4af56d369`,
  `a00010eaeb`,
  `dd078d2500`,
  `779f4f29bc`,
  `26ab6378ac`,
  `5f6f1e7ed5`,
  `5103e42a2a`,
  `70788a74b5`,
  `04711674ab`,
  `564015ed76`,
  `70966173a1`,
  `7f9be63c55`,
  `5a25c325fc`,
  `038613341b`,
  `c0f49c2575`,
  `56c1836a61`,
  `fb3bdb6e0f`,
  `e43e442b95`.
  `b3721ef7bf` I know only by the diff of the control it rewrote.
- Boundary merges that I read neither as mine nor as the other reader's,
  so a coordinator must give them an owner:
  `bd111e4764`,
  `4591fdeda4`,
  `3e3b80e4af`,
  `d2324e0d7d`,
  `8f950fd281`,
  `cf7ab47eee`,
  `f3f131f0c9`,
  `8b447cb8f4`.
  `80b62f5f1c` I opened and cite in L5,
  but its pinned-handle end of a service belongs to the other reader's side too.
- Merges by the prompt in the other reader's part (the removal and what ends processes) that I did not read (32):
  `4c248fb9ff`,
  `d4ac995b68`,
  `dd2c082445`,
  `8133ffb5a2`,
  `87f2dad8ac`,
  `f80b731579`,
  `569318daa1`,
  `34fef09111`,
  `bc757c7c5c`,
  `906984403c`,
  `58558a0cfd`,
  `d03aa3428c`,
  `1669113606`,
  `b3cd68a4ea`,
  `ff286a571f`,
  `8b8089ca92`,
  `753a67e7c2`,
  `4149611f48`,
  `1941a401ba`,
  `e9f6f86f2e`,
  `14019ee493`,
  `d6c43b2950`,
  `9baf00624e`,
  `acd0a2884d`,
  `f004b23c0f`,
  `5f9c8b2811`,
  `30dc304e2d`,
  `4252f3f85d`,
  `865295133a`,
  `ef908a82ae`,
  `8833a572a9`,
  `a801fefd75`.
- Source I did not read:
  the bodies of `src/native/repo_read/repository_facts_submodules_with_changes.rs`,
  `src/native/command/rule_submodules_a_form_recurses_into.rs`,
  `command_discard.rs`,
  `command_clean_nested_repositories.rs` and `rule_linked_worktree_target_tree.rs`;
  the name policy's classifier files and
  `src/native/policy/name_description_agreement/verdict-per-name.tsv` against the lint rule;
  the doctor,
  boot-unit,
  shutdown-unmount and route code of the ZFS merges;
  the `merge_isolation_recovery_*` files other than the made-again one;
  the SHA-256 arm of `checksum_of`.
  `git branch -m` is not a judged form (the policy's doc lists creating commands only);
  I did not check whether the owner's answer meant renames.
- Whether a `git pull` the wrapper forwards whole to Git waits for an open merge:
  the only callers of the wait are in `src/native/merge/merge_isolation_round.rs`,
  so I reason it does not,
  and I did not trace the pull path.
- Test bodies:
  I read only the controls named in findings,
  and the forced-form control at `src/native/binary/binary_discard_tests.rs:3685` to `:3760`;
  I did not judge whether each control could fail.
- The tracker:
  five searches and one positive control only;
  the empty results are as strong as that.
- I read `doc/planning/` and `doc/decision/` only for the owner's answers on an open merge,
  the name policy and the durability rule (`SPEC.md:38` to `:92`).
