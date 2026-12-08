# The second-pass read of the Git wrapper's `0.6.1-alpha.60`: commits, pushes, merges and the rest

Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-02 as the reader wrote it,
with its own line breaks;
what was done about each finding is recorded by the rounds that mend them.
The coordinating session has not checked this page's findings against the source;
nothing here was run.

Second pass (same vendor),
not an independent review;
unapproved and non-final
FINDINGS:
0 High,
0 Medium,
6 Low

## Second-pass read of `monochromatic-git-policy-cli` 0.6.1-alpha.60: commits, pushes, merges and the rest

Reader:
a Claude agent of the coordinating session's own vendor,
read-only,
2026-12-02.
Paths are relative to `package/git-policy/cli` unless they start with `doc/`.
Every line number is a line of the file as the tag `monochromatic-git-policy-cli-v0.6.1-alpha.60` holds it
(exported with `git archive` and read from the export).
Nothing was built,
run,
mounted or started;
the only programs run were `git` (reads),
`rg`,
`sed`,
`gh issue view|list`,
`ls`,
`wc`,
`date`.
"read" below means I opened the lines I cite;
"reasoned" means I derived it and did not run it.

## What I read and how I know each thing

- The tags:
  `monochromatic-git-policy-cli-v0.6.1-alpha.60` (`02efd3fb62`) against `monochromatic-git-policy-cli-v0.6.1-alpha.59`
  (`5ac217d8ba`).
  Both exported;
  the diff over my part is 147 files (72 non-test,
  75 test),
  13,598 insertions and 1,442
  deletions by `git diff --stat`.
- Read whole at the newer tag:
  `src/native/index/index_reset_worktree_stat_carried.rs`,
  `index_reset_worktree_stat_proofs.rs`,
  `index_reset_selection.rs`,
  `index_reset_worktree_stat.rs` and
  `index_reset_worktree_stat_landing.rs` (the last two are not in the diff;
  I read them because the carry stands in front
  of them),
  `index_reset_file_reading.rs` (not in the diff),
  `merge/merge_second_pass_worktree_watch_index.rs`,
  `service/systemd_dbus_session_address.rs` (diff and the functions),
  `landing/service_messages_of_no_service_and_no_manager.rs`,
  `landing/work_item_names_a_writer_writes.rs` (new file,
  whole in the diff),
  `testing/a_copy_journal_a_control_writes.rs`,
  `testing/a_journal_socket_of_a_control.rs`,
  `testing/pid_namespace_controls_that_ran_elsewhere.rs`,
  `foundation/a_line_a_command_printed_once_kept_in_the_journal.rs`,
  `binary/binary_support_whole_tree_limit_controls.rs` (the four new files are whole in their diffs).
- Read through the whole diff of the tags,
  not the whole file:
  every other non-test file of the list "Non-test files of my part"
  at the end (`index_reset_tree.rs`,
  `index_reset.rs`,
  `index_reset_file.rs`,
  `index_reset_file_reset.rs` (the function
  `reset_file` whole,
  lines 78 to 225),
  `landing/*`,
  `merge/*`,
  `push/*`,
  `service/*`,
  `foundation/*`,
  `commit/commit_index.rs`,
  `transaction/*`,
  `testing/*`,
  `source_guard/mod.rs`,
  `source_guard/items_nameable_from_outside_release.txt`).
  The ledger `source_guard/test_waits_not_yet_bounded.txt` I read at its head and by line count (780 to 788) and shape
  (one line per file,
  function and call),
  not line by line.
- Tests:
  only the files and ranges named in "Test files I opened" at the end.
  The other touched test files I did not open.
- Also read:
  the alpha.59 read of my part,
  the page that routes its Low findings
  (`doc/where-each-low-finding-of-the-two-reads-of-0.6.1-alpha.59-went.md`,
  my part's section),
  the guide
  `doc/how-to-write-this-packages-code-and-tests.md` (lines 1 to 420 and 1206 to 1441:
  tests as threads,
  one fixture folder,
  "Show that a guard works",
  "A control that reads another module's source",
  "A guard over part of the tree";
  the sections on
  waits,
  children and the rented gate I did not read),
  the README and SPEC diff (every hunk of my part;
  the hunks about the
  forced removal and the copy's records are the other reader's and I only triaged them),
  and
  `doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md` lines 1671 to 1850,
  2740 to 2765 (the carry's design),
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 4725 to 4780.
- This machine's state:
  `.git/index` is 5,223,496 bytes and `git ls-files` lists 34,036 paths (one sample,
  taken here).
- Tracker:
  `gh issue view` of 6805,
  6806,
  6807,
  6808,
  6809,
  6810,
  6811,
  6812,
  6813,
  6814,
  6815,
  6479,
  6828,
  6833,
  6884 for state and closing words;
  `gh issue list --state all --search` for each Low below (terms named in each).

## Verdict

No High and no Medium found.
I traced the new landing carry of stat data (the one commit-path change of the release) through
its five conditions,
its request and journal plumbing,
its fall-back to the proof,
and the two readers that trust a recorded
entry afterwards (Git against the installed index's date,
and the wrapper's own `stale_stat_data`);
a path that changed
between the staging read and the landing's `lstat` fails the nine-field equality and falls to the proof,
which reads the
file,
finds the bytes are not the landed blob and writes the zero value.
The one hole is the classic same-timestamp-tick
rewrite (L1 below),
which I size Low because Git's own rule against the installed index's date covers every freshly edited
file and only the wrapper's skipped refresh is exposed.
The rewritten tree walk (`index_reset_tree.rs`) and entry selection
(`index_reset_selection.rs`) are equivalent to what they replace by my reading,
and both have a differential control.
The
push-address change keeps retries where a link or an empty mount point could still be filled,
as the owner's decision of
2026-11-13 asks.
The merge pass now writes its lines only for `merge` and `pull`.
Of the sixteen alpha.59 findings,
fifteen are
mended in the code and one (alpha.59 L11) is not (L5 below);
its issue was closed on a statement the code contradicts.
My six Low findings are one design divergence the plan names and nothing records dropping,
two sentences that say more than
the code,
one cost nobody measured,
one control that still has the margin its closed issue says is gone,
and a guard whose
name says every name while it holds four,
with the retired names it was written to catch still standing in SPEC.

## Findings

Sized by the repository's rule:
for each,
whether a real run has met the state (tracker and `doc/`),
what is lost when it is,
and how many faults it needs.
A fault is one thing going wrong outside the tool's own code at the moment it matters.

### High

None.

### Medium

None.

### Low

#### L1. The carry's racy test compares with the landing's own copy; the staging index's own date is read and dropped

- Where (all read):
  `src/native/index/index_reset_worktree_stat_carried.rs:153` (`if asked.stamp.is_racy(&asked.staged)`),
  `:196` (`let Some((index, _stamp)) = read_index(file, format) else {`),
  `src/native/index/index_reset_file_reset.rs:87`
  (`let (mut index, stamp) = read_index(built, ...)`),
  `src/native/landing/service_land_copy.rs:361`
  (`std::io::copy(&mut source, &mut made)`:
  the copy is written fresh and no times are set),
  `src/native/landing/service_land_follow.rs:246`
  and `:254` (the reset runs at `:246`,
  the live times go back at `:254`),
  `src/native/commit/commit_index_bytes.rs:107`
  (`copy.set_times(bytes.times)`:
  the staging index carries the live index's times).
- What the code does:
  `stamp` is the modification time of the private copy at the moment `reset_file` reads it,
  which is the
  landing's own clock.
  "The staged record is older than the index file being written" (`SPEC.md:21729`) is therefore true of
  every staged record that is not newer than now.
  How old the record was against the staging index it came from is never asked,
  and that file's own date (`_stamp`) is thrown away.
  The plan says the opposite is needed:
  "The racy rule has to be applied twice,
  once against the staging index's own time and once against the copy's"
  (`doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md:1815`).
  I found no record that says it was dropped.
  (Applying it against the staging index would refuse every file edited after the last index write,
  because the staging index
  carries that old date,
  and the optimisation would carry almost nothing;
  so the drop may be right,
  but nothing says so.)
- What covers the window between the staging read and the landing:
  the nine-field equality of `carried_stat`
  (`:150`) and a non-zero change-time nanosecond (`:156`).
  A non-zero nanosecond field says the file system stores sub-second
  times;
  it does not say its clock ticks finely (reasoned).
  On a file system whose stamps come from the kernel's coarse clock a
  same-size rewrite inside the tick of the last write keeps all nine fields equal.
- Who then trusts a wrong record (reasoned from the code I read):
  Git,
  against the installed index's date.
  The published copy
  takes the live index's times (`index_reset_file_reset.rs`,
  `publish(..., times)`),
  so every entry as new as that date is racy
  to Git and is hashed;
  the plan page says the same at lines 1210 to 1218.
  The reader with no racy test is the wrapper's own
  `stale_stat_data` (`src/native/commit/commit_index_stat_staleness_worktree_file.rs:172`,
  `matches_recorded`:
  ten fields,
  nothing about the index's date):
  it reads the entry as not stale and does not ask Git to refresh it.
  Git's scratch `git commit`
  remains the backstop.
- Fault count:
  no fault,
  but two writes of one file inside one timestamp tick with the staging hash between them;
  reasoned,
  not run.
- A real run met it:
  no record.
  `gh issue list --state all --search 'racy staging index carried stat'` and
  `'stat data carry landing'` found only 6788,
  which is another state (a fixer changes a file after the landing).
- What is lost:
  nothing found.
  The second edit stays in the file;
  at worst the wrapper skips one refresh that Git's own
  commit makes.
- Smallest mend:
  one sentence in `index_reset_worktree_stat_carried.rs`'s module doc and in the plan page saying that the
  second application was dropped and why,
  or the second application.

#### L2. SPEC says a carried record is the one the proof would have written; the carry records paths the proof refuses

- `SPEC.md:21738`:
  "A carried record is the record the proof would have written for the same file,
  so nothing a person sees
  changes".
  Code (read):
  the proof refuses a path whose bytes hold a carriage return,
  whose attributes may convert them,
  or
  that does not fit what is left of `CONTENT_LIMIT` (`src/native/index/index_reset_worktree_stat_landing.rs:376` to `:395`);
  `carried_stat` (`index_reset_worktree_stat_carried.rs:143` to `:170`) asks none of that,
  so a CRLF file,
  a file under a clean
  filter or a file past the cap gets the staged stat data where the proof would have written zeros.
  That is what the plan says
  the carry buys beyond the proof (`doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md:1777`) and it is what
  Git's own add records,
  so the behaviour is right and the sentence is not.
- Fault count:
  none.
  A real run met it:
  no (`gh issue list --state all --search 'carried record the proof would have written'`
  found nothing).
  Lost:
  nothing;
  a reader of SPEC is told "nothing a person sees changes" and a later `git status` of such
  a path is clean where it was refreshed before.
- Smallest mend:
  SPEC says "the record Git's own add took from that file,
  which the proof refuses for some paths".

#### L3. The carry reads, checksums and parses the whole staging index inside the landing's index lock; no record measures it for a small commit

- Where (read):
  `index_reset_worktree_stat_carried.rs:192` (`staged_entries`:
  `read_index`,
  then a `StagedEntry` with a copied
  path and object name for every stage-0 entry,
  not only for the change list) called from `CarriedStat::new` (`:273`) from
  `index_reset_file_reset.rs:157` on every landing whose request names a staging index (both request builders do:
  `landing/service_commit_requests_and_landing_report.rs:102`,
  `landing/service_amend_replayed.rs:96`).
  `read_index` (`index_reset_file_reading.rs`) verifies the trailing checksum over the whole file and parses it.
- The plan measures the saving (69 ms of a reset on 4,096 paths,
  planning page `:1765`) and lists its costs
  (`:1791` to `:1821`);
  a read of a second whole index is not among them,
  and I found no measurement of it
  (`rg` of the plan page and `doc/` for the staging index's read;
  `gh issue list --state all --search 'staging index read lock'`
  found nothing).
  This repository's index is 5,223,496 bytes with 34,036 paths (measured here).
  A commit of one or two paths
  spends two small file reads in the proof;
  the carry spends one more read,
  checksum and parse of an index of that size for the
  same commit (reasoned,
  not measured:
  I run no build).
- Fault count:
  none;
  a cost.
  A real run met it:
  no record.
  What is lost:
  time the index lock is held,
  which other sessions
  wait behind,
  for the small commits that are most of them.
- Smallest mend:
  measure a one-path landing in this repository with and without a staging index named (the control
  `a_landing_that_names_no_staging_index_keeps_the_proof` is the without arm),
  and if the carry is slower,
  name the staging
  index only when the change list is longer than the figure at which it wins.

#### L4. A printed command carries the program's path bare, and SPEC says every path is quoted

- `src/native/landing/service_messages_of_no_service_and_no_manager.rs:83`:
  "Run `{program} --version`",
  where `program` is
  `program.display().to_string()` (`landing/service_commit_input_notes_and_embedded_commit.rs:462`).
  A path with a space,
  a quote or a `$` pastes as other words;
  a path that is not UTF-8 is printed lossily.
  `SPEC.md:17809` says "every path is
  quoted for a shell".
  The guard that holds the class (`source_guard/every_printed_command_ends_its_options_first_tests.rs`,
  top doc) reads only a backticked segment whose first word is in its `PROGRAMS` list;
  a segment that opens with a
  placeholder is not read,
  and its doc says so.
- Fault count:
  none (the account's own install path with such a character).
  A real run met it:
  no
  (`gh issue list --state all --search 'program --version printed unquoted'` found nothing).
  Lost:
  nothing;
  a command that does
  not run,
  or that runs a different word with `--version`.
- Smallest mend:
  print `{program}` through `crate::shell_quote::shell_quote` of its bytes,
  and add the placeholder-first
  shape to the guard.

#### L5. Alpha.59 L11 is not mended, and issue 6479 was closed on a statement the code contradicts

- `src/native/binary/binary_support_observation_tests.rs` is identical at the two tags (`git diff --stat` over it is empty).
  `a_bound_counts_from_the_commands_own_start` (`:366`) holds its command `spent_bound() + STILL_TO_RUN` = 4 s + 1.8 s = 5.8 s
  (`:371`,
  `:135`,
  `:152`),
  sleeps 4.2 s (`:385`,
  `:387`) and only then calls the wait.
  A control thread delayed more than 1.6 s
  between spawn and the call sees the command end by itself and the assertion at `:404` fails on correct code.
- Issue 6479's closing comment (2026-12-02T10:48Z) says "The margin the second pass read of `0.6.1-alpha.59` reported ...
  (4.2 s of a 5.8 s command,
  1.6 s of slack) is gone with the clock".
  What went was a clock read in the assertion;
  the margin is still the sleep against the hold,
  in the code at the tag.
- Fault count:
  one:
  the host delays the control's thread beyond 1.6 s (normal here;
  a test that fails under contention is a
  defect of the test).
  A real run met it:
  6479 lists this control's earlier failure ("19.8 s",
  a different message).
  Lost:
  nothing;
  a false red.
- Smallest mend:
  let the command wait on a release the control gives after it has entered the wait,
  as `service_work_items_side_by_side_tests.rs` does,
  and reopen 6479 or file the one line.

#### L6. The document-name guard says "every word" and holds four; SPEC still names retired functions and controls

- `src/native/source_guard/a_name_a_document_names_is_one_a_release_file_defines_tests.rs:276`
  (`every_word_a_document_points_a_reader_at_is_one_a_release_file_defines`) loops over `THE_WORDS_THE_DOCUMENTS_POINT_AT`,
  four entries,
  and the second control over two retired names.
  It was written for issue 6822 (finding L7 of the other alpha.59
  read) to stop a document naming a function nothing defines.
  My measurement:
  of the 382 backticked names with three or more
  `_`-joined words in `README.md` and `SPEC.md`,
  20 appear (by `rg --fixed-strings`) in no `.rs`,
  `.ts`,
  `.toml` or `.txt` under
  `src`,
  `bin` or `mise.toml`;
  thirteen of them are Git's own C functions or a failure code spelled as a name.
  The other seven
  are names of this program:
  five stand in my part's passages,
  `SPEC.md:15833` `integrate_and_push_awaiting` (the file it names
  holds `reconcile_divergent_push_awaiting` and `enter_the_runtime`;
  `integrate_and_push` is in `push/auto_push_reconcile.rs:177`)
  and `SPEC.md:15353` to `:15356` four control names no control bears
  (`two_releases_write_one_unit_text_naming_the_link`,
  `a_release_change_moves_the_link_and_asks_the_manager_nothing`,
  `an_installation_whose_link_names_another_program_is_not_in_place`,
  `a_link_naming_a_removed_program_is_pointed_at_this_program`),
  and two stand in the other reader's passages,
  `SPEC.md:8288` `run_coordinated_action` and `README.md:1100`
  `zfs_bclone_wait_dirty`.
  The six I checked for presence at alpha.59 (`a_link_naming_a_removed_program_is_pointed_at_this_program`,
  `commit_staged_changes`,
  `index_in_use`,
  `integrate_and_push_awaiting`,
  `run_coordinated_action`,
  `zfs_bclone_wait_dirty`) were absent there too,
  so this release did not introduce them.
- Fault count:
  none.
  A real run met it:
  issue 6822 is the finding this guard answers (the same class).
  Lost:
  a reader sent
  to a name nothing holds.
- Smallest mend:
  fix the five names,
  and either read every backticked name that is followed by a path in `README.md` and
  `SPEC.md` or name the control for what it holds (a list).

### Named once, not counted

- Accepted by decision:
  the abort a hair above the smallest address-space limit a commit lands under (`README.md:7877` to
  `:7881`,
  issue 6884):
  closed as a stated limit by the owner's decision of 2026-12-02
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  its last section),
  with `README.md` stating it.
  I read the sentence and the control's doc;
  I did not run the sweep.
- A shape the project already uses:
  the four PID-namespace controls return at once,
  passing,
  when the image sets
  `CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE` (`src/native/testing/pid_namespace_controls_that_ran_elsewhere.rs:229` to
  `:290`);
  the image sets it for every run (`bin/native-test-containerfile.ts:134`),
  so what makes them real is the gate's
  separate step and its log line `PID NAMESPACE CONTROLS RAN: 4 of 4` (`README.md:9196` to `:9203`),
  which is the other
  reader's `bin/` file and which I did not read.
  Likewise `binary/binary_support_whole_tree_limit_controls.rs` makes a control
  return,
  printing a line,
  on a file system the decision exempts;
  at least one arm of each pair runs on any file system.
- Outside my part,
  for the coordinator and the other reader,
  not counted:
  `src/native/clone_holder_scan/holder_scan_text.rs:273` to `:287` (`escape_field`) still pushes `char::from(byte)` for each byte of
  the lossy text,
  which is the Latin-1 mojibake issue 6807 mended in `service/` only;
  its output is decoded by `unescape_path`
  in the holder scan's parent (`holder_scan_parse_line_fields.rs:51`,
  `:52`),
  so a non-ASCII mount point or task path would
  decode as other bytes.
  I did not trace what the removal does with a mismatched path,
  and no issue covers it
  (`gh issue list --state all --search 'holder scan non-ASCII path'` found nothing).
  The doc of
  `service_provision_the_line_a_program_that_is_not_the_install_says.rs:166` to `:169` and `SPEC.md:15067` say the two files
  write one spelling,
  which is no longer true for a non-ASCII character.

## Judged: what this release does differently in a commit, a push and a merge

- Commit,
  the stat carry (read;
  reasoned where marked).
  What proves a path's stat data may be carried (`carried_stat`,
  `index_reset_worktree_stat_carried.rs:143` to `:170`):
  the staged object name equals the landed one (`:144`),
  the staged mode equals the mode written (`:147`),
  the file's
  `lstat` taken by path from the worktree root equals the staged record in all nine fields (`:150`;
  `:311` and `:322`),
  the staged record is not as new as the copy (`:153`,
  see L1),
  and the change-time nanosecond is non-zero (`:156`).
  Anything else keeps the proof (`:343` to `:346`):
  no staging index,
  a staging index that is gone or whose checksum fails
  (`staged_entries` answers an empty list,
  `:196`),
  a path the index does not hold,
  a staged entry of another stage,
  a replay whose landed blob differs.
  A path that changed between the two reads:
  the `lstat` differs from the staged record,
  so `carried` answers nothing;
  the proof then
  reads the file inside the lock,
  hashes it,
  finds it is not the landed blob and the entry gets the zero value (the control
  `a_path_edited_after_it_was_staged_records_no_carried_stat_data` asserts the zero entry and ` M a` in `git status`;
  it ages the
  mtime so it does not depend on a tick).
  A replay with other bytes for the path:
  refused by the object-name test with the
  worktree file untouched (the control `a_path_whose_landed_object_differs_from_the_staged_one_records_no_carried_stat_data`).
  Lost work:
  none found,
  at no fault and at one fault.
  At one fault:
  the service is killed after the journal names the
  staging index:
  the restarted service finishes from the journaled path (`Intent.staging_index`,
  `service/service_journal_intent_text_and_parse.rs`),
  the file is read only through `open_regular_file`,
  which refuses a link
  and a pipe and is bounded (`foundation/a_record_read_with_the_reason_it_was_refused.rs`,
  read),
  and a removed scratch tree
  means the proof.
  The staging index is never written or removed here.
  Written twice:
  no.
  Landed in a state Git would not make:
  the entry equals what Git's own add records for the file;
  the one difference from Git is
  L1's window.
  The request check:
  `service/service_protocol_decode_lines_to_messages.rs:369` accepts only `commit.index` directly inside the
  request's own scratch tree,
  and both builders derive it from the same value as `scratch` (`landing/service_prepare_what_it_reads.rs:204`
  from the `Scratch` the request's `scratch` field is read from),
  so a correct request is never refused.
  Across releases,
  the
  alpha.59 `decode_client` and `parse_intent` look keys up by name and ignore an unknown `staging` (read in the alpha.59 export),
  so an older service or a journal of the older release loses nothing and keeps the proof.
- Commit,
  selection and tree walk (read,
  reasoned equivalent).
  `selected_paths` (`index_reset_selection.rs:185`) takes the
  paths equal to a name and the run from `name/` up to `name0`,
  which is exactly "equal,
  or below as a directory";
  the reset
  already depended on the index's byte order.
  `entries_below` (`index_reset_tree.rs:175`) answers every name from one read of each
  tree;
  its three binary searches are monotone over the sorted names and it descends only for names below a tree entry.
  The controls compare both with the old rule over drawn paths with a byte below `/`
  (`index_reset_selection_tests.rs:365`;
  `the_selection_asks_the_entries_logarithm...` counts the questions).
- Push (read).
  `the_filesystem_proves_no_try_can_reach_it` (`push/push_address_that_cannot_be_a_remote.rs:506`) reads every part
  of the name below the worktree with `symlink_metadata`,
  answers "not proved" for a link (`:533`),
  for a part that is not a
  directory or cannot be read,
  and for `..`,
  a root or a prefix,
  then asks `prove` about the place;
  only `Proof::Gone` ends the plan
  (`:572`).
  So a link whose target is absent and an empty mount point keep their retries,
  the word `DISABLED` still ends its
  plan.
  The printed push,
  merge and `update-ref` commands now end their options (`push/auto_push_destination_by_push_default.rs`,
  `auto_push_destination_by_refspecs.rs`,
  `push_failure_notice_words.rs`,
  `auto_push_reconcile_run.rs:426`,
  `merge/merge_isolation_apply_findings.rs:188`,
  `:219`,
  `merge_isolation_apply_record.rs:153`).
  That Git accepts the mark for
  `push` and `update-ref` is measured in `doc/printed-commands-end-their-options-2026-12-01.md:100` to `:113`;
  the same page does
  not list `git merge -- <ref>` or `git merge --ff-only -- <ref>` among the measured forms,
  and the two sentences are asserted as
  text (`push/auto_push_reconcile_tests.rs:1365`).
  I reasoned they are accepted and did not run them (not counted).
  The push-record readings:
  see alpha.59 L1.
  A push written twice or work lost by this release's push code:
  none found.
- Merge (read).
  `a_merge_is_waiting(git_dir, operation)` (`merge/merge_second_pass_message.rs:324`) answers for `merge` and
  `pull` only (`:90`),
  `MERGE_HEAD` first,
  then a rebase's state rules a squash out (`:104`),
  then `SQUASH_MSG`;
  the one caller passes
  `forward.command.word()` (`merge/merge_second_pass_worktree.rs:323`).
  A cherry-pick,
  a revert or a rebase gains no lines
  from a stale `SQUASH_MSG`.
  The index named by `GIT_INDEX_FILE` is read through a window
  (`merge/merge_second_pass_worktree_watch_index.rs:493`),
  opened with `open_regular_file` (`:505`),
  refusing every shape it
  cannot take (`false`,
  which leaves the pass-off notice unsaid),
  held to the whole-file parse by
  `the_answer_is_the_one_the_whole_file_parse_gives` (`merge_second_pass_worktree_watch_tests.rs:727`,
  name only).
  A wrong answer
  there changes one notice and nothing of the person's work.
- What a person is told (read):
  the lines of my part that changed are the push words (notice for a plan that ends,
  `push_failure_notice_words.rs`),
  the no-service sentence,
  the push-waiting sentence,
  the line about a program that is not this install,
  and the printed commands
  above.
  Each is set against the code in "README and SPEC" below;
  the false-or-overstated ones are L2 and L4.

## Findings of the alpha.59 read in my part: is each mended here

The alpha.59 read is the page `doc/second-pass-read-of-0.6.1-alpha.59-of-2026-12-01-commits-pushes-merges-and-the-rest.md`
(3 Medium,
13 Low).
Several of its files are in the other reader's folders now;
I opened the code each names.

- M1 (the look at a freed name deletes whatever stands there):
  mended.
  `worktree/worktree_removal_the_folder_a_removal_left.rs:472` to `:511` (`a_record_shows_our_writer_left_this`:
  every name standing in the
  folder must be one the record's writer writes at the top of that worktree;
  an empty or unlistable folder is kept),
  used at `:599`
  to `:603` before the walk at `:611`;
  the names come from `landing/work_item_names_a_writer_writes.rs:92`,
  `:113`;
  the plan names only a
  registered directory (`worktree/worktree_remove_plan.rs:121` to `:125`).
  Residual,
  reasoned,
  not counted:
  the listing at `:489` and the
  walk at `:611` are two steps with no re-check,
  so a name created between them is taken;
  it needs a concurrent writer inside that gap,
  and no real run has met it.
- M2 (a kill between the ceiling's record and the journal's removal leaves a record that outlives the copy):
  mended.
  The record is named after the journal (`worktree_copying/worktree_copy_synchronize.rs:133` to `:158`,
  `pending.path`),
  the installation
  forgets the record named after the journal it read (`worktree_copy_transaction.rs:362`),
  and a record an earlier attempt left under the
  claim's name is forgotten on `Outcome::Installed` (`worktree_copy_synchronize.rs:308`).
- M3 (a printed `--force` removal command prints the operand bare):
  mended.
  `worktree/worktree_removal_goes_around_a_foreign_volume_reports.rs:209` builds `operand_part` through
  `operand_after_the_end_of_options` and all four sentences use it (`:225` to `:245`).
- L1 (a command's reading of a push record claims what the service holds):
  mended in the code.
  `landing/push_record_waiting_for_its_programs.rs:175` (`reading_in_the_service`,
  asks the service's memory) and `:209`
  (`reading_in_a_command`,
  `waits` is only "the command is not proven gone");
  `waiting_records` (`:295`) uses the second and
  `landing/work_item_claim_taking.rs` the first;
  the sentence (`:328`) no longer says the programs have not been handed over.
  The new claim
  that a running service looks again within `LOOK_AGAIN_AFTER` holds:
  `landing/service_claim_watch.rs:201` is 5 s.
  Issue 6805 is
  still open on purpose:
  its own control cannot pass while SPEC says such a record is named as waiting,
  so closing it is the owner's
  (the round's comment of 2026-12-01T20:57Z).
- L2 (a push address below the worktree,
  a link whose target is absent):
  mended.
  `push/push_address_that_cannot_be_a_remote.rs:506` to
  `:573`,
  controls `a_link_below_the_worktree_whose_target_is_absent_keeps_the_retries_a_later_mount_would_serve` (`:416`) and
  `a_mount_point_whose_drive_is_away_keeps_the_retries` (`:524`),
  names read.
- L3 (a non-ASCII path printed as Latin-1 mojibake in the install line):
  mended in the file the finding names:
  `service/service_provision_the_line_a_program_that_is_not_the_install_says.rs:194` to `:251` writes each character,
  escaping
  control characters and the direction and line separators (`:269`).
  The same defect stands unmended one folder over (see "Named once").
- L4 (`$'...'` in a printed command,
  fish):
  mended by a different form:
  `worktree/shell_quote.rs` (module doc,
  lines 1 to 140,
  read)
  now writes `"$(printf '\ooo...')"` and says it was measured in bash,
  zsh,
  ksh and fish;
  the owner's veto stays open
  (`doc/handover/questions-for-the-owner.md`,
  per the routing page).
  I did not read the quoter's body or run a shell.
- L5 (limits without a measurement):
  mended or decided,
  with one issue still open on the owner's answer.
  `LOOKS` cites the owner's answer of 2026-12-02T00:06:48-05:00 (`worktree/worktree_removal_the_folder_a_removal_left.rs:160` to `:183`);
  `LEFT_OUT_RECORD_LIMIT` cites a recorded reason (`worktree_copying/worktree_copy_stage_left_out.rs:88` to `:104`);
  the comm bound is
  now `PROCESS_NAME_FILE_LIMIT` (`worktree/worktree_process_inside.rs:431`),
  and issue 6828 is closed.
  Issue 6808 is open although the
  `LOOKS` doc says the owner answered what it was open for.
- L6 (the wait guard proves proximity,
  not a bound):
  mended for the finding's red.
  The scan reads the argument list the wait is given
  and the argument list of the call that takes the wait as an argument,
  plus a `let` ceiling on the line above that the call names
  (`source_guard/every_test_wait_is_bounded_scan_tests.rs:510` to `:577`);
  a `Duration` beside the wait no longer excuses it
  (control `a_planted_wait_with_a_duration_beside_it_that_it_is_not_given_is_reported`,
  `every_test_wait_is_bounded_tests.rs:917`,
  found at
  lines 2 and 9 of the planted file);
  the ledger names file,
  function and call,
  counted for the place (`test_waits_not_yet_bounded.txt`
  head;
  control `a_wait_in_another_function_of_a_listed_file_is_reported`,
  `:1049`).
  Residual,
  reasoned,
  not counted:
  a bound word in
  any other argument of the enclosing call (`assert_eq!(child.wait()..., Duration::ZERO)`) still excuses the wait,
  because the scan reads
  that a bound word is in the list,
  not that the call applies it.
- L7 (which record a line about a second attempt shows):
  mended.
  `worktree_copying/worktree_copy_unfilled_record_second_attempts.rs:154`
  to `:170` chooses the earliest by the moment each record's file holds,
  and keeps record-name order only for equal moments.
- L8 (a stale `SQUASH_MSG` makes a pick gain the merge's lines):
  mended,
  `merge/merge_second_pass_message.rs:324` and
  `merge/merge_second_pass_worktree.rs:323`;
  control `a_pick_told_no_commit_beside_a_squash_message_gains_no_line`
  (`merge_second_pass_message_tests.rs:585`,
  name only).
- L9 (the whole `GIT_INDEX_FILE` read after a failed command):
  mended,
  `merge/merge_second_pass_worktree_watch.rs:140` and
  `merge_second_pass_worktree_watch_index.rs:493`;
  the value of the bound now cites the SPEC passage that records it (`:176` to `:193`).
- L10 (one spelling of the system bus socket):
  mended,
  `service/systemd_dbus_session_address.rs:70` and `:96`:
  equal text,
  equal canonical path,
  or equal device and inode answer as the one socket;
  control `every_name_that_leads_to_one_socket_answers_as_that_socket` (`systemd_dbus_tests.rs:1485`,
  name only).
- L11 (a control that sleeps most of its command's life):
  not mended;
  see L5 above.
  Issue 6479 is closed.
- L12 (a README bullet and a control's doc against the code):
  mended.
  The overlay bullet is gone from the left-out list
  (`README.md`,
  hunk at the old line 8288);
  `landing/service_index_prestage_making_control_window.rs` now says the call stands
  in the release and the read of the variable does not (diff,
  read).
- L13 (the no-service sentence leads with a hypothesis the state makes unlikely):
  mended.
  `landing/service_messages_of_no_service_and_no_manager.rs:76` to `:91` leads with the account's own way to a manager and names
  the program and the two limits after it;
  the route reaches it only where no bus socket exists (`landing/service_route.rs:342`).
  The bare `{program}` in it is L4.

Summary:
fifteen mended in the code (M1 to M3,
L1 to L10,
L12,
L13;
L4 by another form,
with the owner's veto still open),
one not mended (L11).

## README and SPEC: every changed sentence of my part against the code

Read against the code I cite;
the hunks of the forced removal,
the copy's records and the rented gate are the other reader's and
were triaged only.

- Push address (`README.md` old 4764 to 4777,
  `SPEC.md` old 11990 to 12025,
  15980):
  "a name below the worktree keeps that same
  retry where the filesystem cannot prove no drive will fill it:
  a symbolic link among the name's parts or a place whose nearest
  existing directory holds nothing";
  code `push_address_that_cannot_be_a_remote.rs:506` to `:573`:
  correct,
  and the code also keeps the
  retry where a part cannot be read or the nearest directory cannot be listed,
  which "cannot prove" covers.
  "The word `DISABLED` ... is
  neither,
  so its plan still ends":
  true while the worktree holds other entries (`unreachable_git_dir_proven_gone.rs:513` to `:521`).
- Push record and the push-waiting sentence (`SPEC.md` old 18538,
  19969 to 19972):
  matches `reading_in_the_service` and
  `reading_in_a_command`;
  "within `LOOK_AGAIN_AFTER`" matches `service_claim_watch.rs:201`.
- Merge pass (`README.md` old 5634,
  `SPEC.md` old 24100):
  matches `a_merge_is_waiting`;
  "Git still reads that file at the commit"
  is Git's behaviour,
  which the page measured (2026-12-01,
  Git 2.56.1);
  I did not repeat it.
- Merge index read (`SPEC.md` old 23715):
  "both of those reads take the worktree's own index whole,
  up to a gigabyte;
  the index a
  command line names is ... walked a window at a time":
  matches `merge_second_pass_worktree_watch_index.rs:493`.
- No service and no manager (`README.md` old 6013 to 6019,
  `SPEC.md` old 21547):
  matches the sentence at
  `service_messages_of_no_service_and_no_manager.rs:76` to `:91`;
  "a manager this command can ask is the one thing the state lacks"
  is what `choose_route_or_reason` establishes (`landing/service_route.rs:332` to `:345`:
  no bus socket and no listener).
- Home folder's length decides nothing (`README.md` old 6013):
  the socket is built from the runtime directory
  (`landing/service_route.rs:314`,
  `socket_address_of(runtime_dir, ...)`):
  matches.
- Install line,
  paths (`README.md` old 10496,
  `SPEC.md` old 14710 to 14724):
  "written as the characters its name holds,
  a letter outside ASCII among
  them;
  a space is `\040` and a backslash is `\134`;
  a control character or one that would move or split the line in octal":
  matches `service_provision_the_line_a_program_that_is_not_the_install_says.rs:194` to `:280`.
  "In the spelling
  `clone_holder_scan/holder_scan_text.rs` reads back" is not true of a non-ASCII character (see "Named once").
- Stat carry (`SPEC.md` old 21290 and 21311 to 21355):
  the five conditions,
  the `staging` field,
  "accepts only the `commit.index`
  inside the request's own scratch tree",
  the journal path and "one whose index is gone keeps the proof" all match the code
  (`service_protocol_decode_lines_to_messages.rs:369`,
  `service_journal_intent_text_and_parse.rs`,
  `carried.rs`).
  The sentence
  "The staged record is older than the index file being written,
  by the same comparison the proof makes" is true as arithmetic
  and says nothing of what it is older than (L1);
  "A carried record is the record the proof would have written" is L2.
- Printed words (`SPEC.md` old 3582,
  17439,
  20250,
  21597):
  "`"$(printf '\ooo...')"` for a control byte or a byte
  that is not UTF-8",
  "`\'` for a quote and `\\` for a backslash,
  spelled outside them":
  match the quoter's module doc
  (`worktree/shell_quote.rs:1` to `:140`,
  read).
  `SPEC.md:17809` "every path is quoted for a shell" is overstated (L4).
- Overlay bullet (`README.md` old 8051):
  removed;
  the code copies it (`worktree_copy_other_file_systems.rs`,
  `decide`;
  named in the
  alpha.59 read,
  and the control `a_file_of_the_checkouts_own_overlay_is_copied_though_it_answers_a_layers_device`).
- Memory band (`README.md` old 7680):
  "can end by aborting where it should report,
  with no commit landed ... is a stated limit":
  matches the control's doc (`binary/binary_fault_limits_tests.rs`,
  the sweep's doc,
  read) and the owner's decision above.
- `SPEC.md` old 15833 and 15353 to 15356 (unchanged lines) are L6.

## What I did not verify

- Nothing was run,
  so no finding was shown red or green.
  The red runs the round's `scratch:` commits record for the carry's five
  conditions (`865b1682b3`,
  `025ff8b552`,
  `5657c4d224`,
  `7fb98546d1`,
  `e0ac00a381`,
  `85127eb5ca`,
  each followed by a revert) I did
  not reproduce or read the results of.
  The measurements the release cites (the 69 ms,
  the ratios,
  the rented machine's counts)
  were not repeated.
  This machine's state above (index size,
  path count) is one sample.
- The quoter's body (`worktree/shell_quote.rs` below line 140) and the claim that four shells read its form the same;
  the removal,
  its acts and the holder scan beyond the seams in my folders;
  the gate's programs in `bin/`;
  the guide's sections on waits,
  children,
  the rented gate and the size budget;
  the SPEC passage "Where the service listens".
- That Git accepts `git merge -- <ref>` and `git merge --ff-only -- <ref>` (reasoned,
  not measured;
  see above).
- Which file systems this machine's fixtures run on,
  so which kernel timestamp clock the carry meets (L1 is reasoned from the
  generic case).
- What the removal does with the mismatched path of `holder_scan_text.rs` (outside my part).
- The `source_guard/test_waits_not_yet_bounded.txt` ledger beyond its head,
  its line count (780 to 788) and its shape.

A note of 2026-12-08 records that the ledger is a folder of files now,
`source_guard/test_waits_not_yet_bounded/`,
one `.txt` file for each source folder,
so the file this page names stood where the folder stands
(see `doc/the-ledger-of-unbounded-test-waits-is-one-file-for-each-source-folder-2026-12-08.md`).

### Non-test files of my part (72 touched): read through the diff of the tags, or whole, as listed in "What I read"

`binary/binary_support.rs`,
`binary/binary_support_whole_tree_limit_controls.rs`,
`commit/commit_index.rs`,
`foundation/a_line_a_command_printed_once_kept_in_the_journal.rs`,
`foundation/mod.rs`,
`foundation/ref_name.rs`,
`foundation/the_build_of_the_process_runtime.rs`,
`foundation/the_holders_a_forced_removal_hands_over.rs`,
`index/index_reset_file_reset.rs`,
`index/index_reset_file.rs`,
`index/index_reset.rs`,
`index/index_reset_selection.rs`,
`index/index_reset_support_landing.rs`,
`index/index_reset_support.rs`,
`index/index_reset_tree.rs`,
`index/index_reset_worktree_stat_carried.rs`,
`index/index_reset_worktree_stat_proofs.rs`,
`index/mod.rs`,
`landing/mod.rs`,
`landing/push_record_waiting_for_its_programs.rs`,
`landing/service_amend_replayed.rs`,
`landing/service_commit_input_notes_and_embedded_commit.rs`,
`landing/service_commit_requests_and_landing_report.rs`,
`landing/service_handoff_push_notices.rs`,
`landing/service_index_prestage_making_control_window.rs`,
`landing/service_index_reclaim.rs`,
`landing/service_land_finish_after_the_move.rs`,
`landing/service_land_follow.rs`,
`landing/service_land_record_the_batch.rs`,
`landing/service_messages_of_no_service_and_no_manager.rs`,
`landing/service_messages.rs`,
`landing/service_prepare_what_it_reads.rs`,
`landing/service_route.rs`,
`landing/service_work_handlers_and_verdicts.rs`,
`landing/service_work_pushes.rs`,
`landing/work_item_claim_taking.rs`,
`landing/work_item_names_a_writer_writes.rs`,
`landing/work_item.rs`,
`merge/merge_isolation_apply_findings.rs`,
`merge/merge_isolation_apply_record.rs`,
`merge/merge_second_pass_message.rs`,
`merge/merge_second_pass_worktree.rs`,
`merge/merge_second_pass_worktree_watch_index.rs`,
`merge/merge_second_pass_worktree_watch.rs`,
`merge/mod.rs`,
`push/auto_push_destination_by_push_default.rs`,
`push/auto_push_destination_by_refspecs.rs`,
`push/auto_push_reconcile_run.rs`,
`push/mod.rs`,
`push/push_address_that_cannot_be_a_remote.rs`,
`push/push_failure_notice_record_text.rs`,
`push/push_failure_notice.rs`,
`push/push_failure_notice_words.rs`,
`service/service_journal_intent_text_and_parse.rs`,
`service/service_protocol_decode_lines_to_messages.rs`,
`service/service_protocol_encode_the_commit_line.rs`,
`service/service_protocol_messages_and_name_checks.rs`,
`service/service_provision_the_line_a_program_that_is_not_the_install_says.rs`,
`service/service_warm_request_control_window.rs`,
`service/systemd_dbus_session_address.rs`,
`service/wait_ceilings.rs`,
`source_guard/items_nameable_from_outside_release.txt`,
`source_guard/mod.rs`,
`source_guard/test_waits_not_yet_bounded.txt` (head only),
`testing/a_copy_journal_a_control_writes.rs`,
`testing/a_journal_socket_of_a_control.rs`,
`testing/an_arm_that_ends_nothing.rs`,
`testing/a_printed_command_and_its_words.rs`,
`testing/mod.rs`,
`testing/pid_namespace_controls_that_ran_elsewhere.rs`,
`transaction/mod.rs`,
`transaction/transaction_phase.rs`.
Files of my folders the diff does not touch and that I did not open:
all of them except the ones I name here and under "Read whole"
(`index_reset_worktree_stat.rs`,
`index_reset_worktree_stat_landing.rs`,
`index_reset_file_reading.rs`,
`landing/unreachable_git_dir_proven_gone.rs` lines 280 to 563,
`landing/service_land_copy.rs` lines 150 to 380,
`foundation/a_record_read_with_the_reason_it_was_refused.rs` lines 100 to 215,
`commit/commit_index_stat_staleness_worktree_file.rs`
the function `matches_recorded`,
and `binary/binary_support_observation_tests.rs` lines 120 to 420).

### Test files I opened (of the 75 touched), and the part I opened

- `index/index_reset_worktree_stat_carried_tests.rs`:
  lines 1 to 779 of 942 (all conditions' controls,
  the proof-keeps controls);
  lines 780 to 942
  (the gone-staging-index control and the equal-in-every-field control) not opened.
- `source_guard/every_test_wait_is_bounded_scan_tests.rs`:
  the whole diff.
  `source_guard/every_test_wait_is_bounded_tests.rs`:
  lines 780 to 1109.
  `source_guard/a_name_a_document_names_is_one_a_release_file_defines_tests.rs`:
  lines 1 to 163 and 270 to 353.
  `source_guard/every_printed_command_ends_its_options_first_tests.rs`:
  lines 1 to 120 and the names of its controls.
- `binary/binary_commit_when_the_service_stops_tests.rs`:
  the whole diff.
  `binary/binary_fault_trace_tests.rs`:
  lines 1340 to 1600.
- By control names only:
  `push/push_address_that_cannot_be_a_remote_tests.rs`,
  `merge/merge_second_pass_message_tests.rs`,
  `service/systemd_dbus_tests.rs`,
  `index/index_reset_selection_tests.rs`,
  `merge/merge_second_pass_worktree_watch_tests.rs`,
  `landing/push_record_waiting_for_its_programs_tests.rs`,
  `landing/work_item_names_a_writer_writes_tests.rs`,
  `source_guard/no_document_says_a_marker_is_compiled_into_the_release_tests.rs` (and its names show a planted-sentence control
  and an anchor);
  I did not read their bodies,
  so I did not judge whether each could fail.

### Touched test files I did not open at all (60 of the 75)

`binary/binary_fault_limits_tests.rs`,
`binary/binary_fault_trace_owed_copy_tests.rs`,
`binary/binary_push_failure_tests.rs`,
`binary/binary_reconcile_report_shown_once_tests.rs`, 
`binary/binary_service_commit_tests.rs`,
`binary/binary_service_finished_record_retention_tests.rs`,
`binary/binary_service_heartbeat_tests.rs`, 
`binary/binary_service_landing_lock_tests.rs`,
`binary/binary_service_lane_tests.rs`,
`binary/binary_service_tests.rs`,
`binary/binary_service_withdraw_tests.rs`, 
`binary/binary_ssh_terminal_tests.rs`,
`binary/binary_subvolume_tests.rs`,
`binary/binary_tests.rs`,
`binary/binary_worktree_checkout_workers_tests.rs`, 
`binary/binary_worktree_clone_tests.rs`,
`binary/binary_worktree_removal_around_a_volume_tests.rs`,
`binary/binary_zfs_removal_force_guest_holders_tests.rs`,
`foundation/ref_name_tests.rs`, 
`index/index_reset_fallback_tests.rs`,
`index/index_reset_file_tests.rs`,
`landing/held_commit_record_tests.rs`,
`landing/held_commit_settle_tests.rs`, 
`landing/service_commit_looking_for_what_landed_tests.rs`,
`landing/service_index_machine_tests.rs`,
`landing/service_land_finish_awaiting_tests.rs`, 
`landing/service_land_finish_git_failure_tests.rs`,
`landing/service_land_finish_held_settlement_tests.rs`,
`landing/service_land_follow_tests.rs`, 
`landing/service_land_git_steps_awaiting_tests.rs`,
`landing/service_land_hold_a_batch_tests.rs`,
`landing/service_land_objects_of_batch_tests.rs`, 
`landing/service_land_owed_push_tests.rs`,
`landing/service_land_take_index_lock_tests.rs`,
`landing/service_land_tests.rs`, 
`landing/service_messages_of_no_service_and_no_manager_tests.rs`,
`landing/service_pruned_tests.rs`,
`landing/service_push_retry_tests.rs`,
`landing/service_route_tests.rs`, 
`landing/service_scratch_ref_awaiting_tests.rs`,
`merge/merge_isolation_apply_tests.rs`,
`merge/merge_second_pass_worktree_a_named_repository_tests.rs`,
`push/auto_push_reconcile_tests.rs`, 
`push/auto_push_tests.rs`,
`push/push_failure_notice_tests.rs`,
`service/service_busy_tests.rs`,
`service/service_client_tests.rs`,
`service/service_files_of_a_stopped_instance_tests.rs`, 
`service/service_journal_tests.rs`,
`service/service_protocol_tests.rs`,
`service/service_provision_the_line_a_program_that_is_not_the_install_says_tests.rs`, 
`service/service_push_programs_held_in_memory_tests.rs`,
`service/service_server_beats_while_recovering_tests.rs`,
`service/service_server_connection_handling_tests.rs`, 
`service/service_server_greets_before_the_journal_is_restored_tests.rs`,
`service/service_server_landing_one_group_tests.rs`,
`service/service_server_tests.rs`, 
`testing/a_journal_socket_of_a_control_tests.rs`,
`testing/a_printed_command_and_its_words_tests.rs`,
`testing/pid_namespace_controls_that_ran_elsewhere_tests.rs`


(`binary/binary_fault_limits_tests.rs` and `binary/binary_commit_when_the_service_stops_tests.rs` I saw as diff hunks only:
the first only the sweep's doc comment quoted under the accepted memory band,
the second whole as a diff and listed above.)
A scan of the added lines of the 75 touched test files (grep,
not a read) found no `#[ignore]`,
one `thread::sleep` (the wait for the
clock's second in `binary/binary_fault_trace_tests.rs:1430`,
bounded at 30 s by `CLOCK_SECOND_WAIT`),
and fourteen added early
`return;`:
the PID-namespace statement (`binary/binary_service_commit_tests.rs`),
`on_btrfs_or_acknowledged`
(`binary/binary_subvolume_tests.rs`),
nine skip arms of `binary/binary_worktree_clone_tests.rs` on the reflink,
whole-tree-limit,
mean-file and changed-path conditions (the helpers print a "NOT RUN" line;
`binary/binary_support_whole_tree_limit_controls.rs`),
and three fixture helpers of `merge/merge_second_pass_message_tests.rs` that are not skips.
The skip arms are the shape named once
under "Named once,
not counted";
I did not read the nine arms to see that each has a sibling arm that runs where it skips.
