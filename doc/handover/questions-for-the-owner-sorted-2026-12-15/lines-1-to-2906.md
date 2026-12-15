# Sorting lines 1 to 2906 of the questions file at d49a2ab2e6

This file sorts lines 1 to 2906 of `doc/handover/questions-for-the-owner.md` as it stands at commit `d49a2ab2e6`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.
It reads that file and does not edit it.
Every entry in the range is given one class,
with the reason and the evidence checked against the repository at `origin/main`.

## Counts

- There are 15 live entries.
- There are 5 answered entries.
- There are 36 overtaken entries.
- There are 362 internal entries.
- There are 0 cannot tell entries.
- There are 418 entries in the range.

Counts are measured by counting the entries under each section that follows.
A heading text shown shortened in an entry heading is the entry's own opening words;
its full text is at the line range named.
A section that is only a list of independently vetoable bullets is counted through its bullets,
so a bullet and its container are not counted twice;
the container prose is read with those bullets.

## Live entries

### Veto open and held questions: wrapper and shadow packages work after the split (lines 56 to 71)

Live:
the entry concerns a public upstream filing about the `oxlint 1.97.0` `**/uses` symlink walk.

Question as the owner would be asked it:
Should the owner file the upstream issue about `oxlint` walking `**/uses` symlinks that config `ignorePatterns` cannot prune?
The public reproduction repository is live with two verified red CI runs,
and only the upstream issue filing awaits explicit approval.
The entry gives no options its text lays out.
The entry recommends no option;
the linked record says whether to file is the poster decision and names the posting risk.

Evidence:
Read at lines 56 to 71.
The owner answer of 2026-12-11 in `doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md` lines 131 to 136 approves the public reproduction repository and keeps filing the upstream issue held pending explicit approval.
That document is present at `origin/main`,
and `doc/troubleshooting/oxlint-walks-uses-symlinks-that-config-ignore-patterns-cannot-prune.md` line 682 records the same hold and that whether to file is the poster decision.

### Remaining Git cost question from 2026-12-07 (lines 224 to 235)

Live:
the question asks whether the wrapper performance cost rule's bound stands for a commit that corrects 20,000 files,
which a user of the wrapper meets as its speed.

Question as the owner would be asked it:
Does the cost rule's bound of three times real Git stand for a commit that corrects 20,000 files?
The measured shape ran at 2.9155,
2.9507 and 2.8689 times real Git after merge `1b06cb8a24`,
inside the bound in each of three rounds and by more than the measurement spread in one of them.
The entry gives no options.
The entry recommends no option;
it records that the ratios stayed inside the bound and leaves whether that settles the 20,000-file case open.

Evidence:
Read at lines 224 to 235.
`package/git-policy/cli/bin/native-perf-judge.ts` lines 25 to 32 still holds `COMMIT_DELTA_NATIVE_FACTOR = 2`,
which with real Git's own time gives the three times real Git bound the entry names.
A search of `doc/decision` and `doc/planning` found no answer to the 20,000-file case;
`doc/planning/cli-git-zfs-worktree-route-what-is-left-between-main-and-a-persons-add-2026-12-04.md` line 1016 only cites issue 6358.

### Three ended rounds each left a rented machine standing (lines 919 to 926)

Live:
the entry deletes rented machines,
which reaches outside this machine and spends money by the second.

Question as the owner would be asked it:
Should the session count and delete rented machines whose prefix no running round names at each wake?
Three ended rounds each left a rented machine standing,
the merge reader found the first,
and the session deleted all three;
the listing afterwards held none of their prefixes.
The entry gives no options.
The entry recommends keeping the rule:
it says that from that point on the session counts and deletes such machines at each wake.

Evidence:
Read at lines 919 to 926.
The standing practice deletes rented machines whose prefix no running round names.
`package/mvm/cli` exists at `origin/main`,
and `doc/handover/cli-git-rust-implementation.md` lines 17 to 21 records the current external-compute policy,
so external machines still cost the owner.

### One round held seven rented machines where every other holds one (lines 1253 to 1257)

Live:
the entry changes how rented machines are ended and named,
which deletes external machines and spends money.

Question as the owner would be asked it:
Should the rented machine tool's destroy end every machine of a round's prefix,
with the guide's sample prefix kept out of allocators?
One round held seven rented machines where every other holds one,
the session told it to end the six it did not use,
and the next listing read one.
The entry gives no options.
The entry recommends the tool's new destroy ending every machine of a round's prefix and keeping sample prefixes out of the allocator.

Evidence:
Read at lines 1253 to 1257.
The tool's destroy now ends every machine of a round's prefix and the session keeps the guide's sample prefix out of its allocator.
`package/mvm/cli` exists at `origin/main`,
and `package/mvm/cli/README.md` line 1215 documents `mvm destroy`.

### The follow-up of the rented machine tool gave the release gate's destroy the round's (lines 1301 to 1303)

Live:
the entry gives the release gate's destroy the round's destroy,
which deletes rented machines and spends money.

Question as the owner would be asked it:
Should the release gate's destroy use the same destroy as the round's rented machine tool?
The entry says the follow-up gave the release gate's destroy the round's destroy beyond the cheaper option its brief offered,
and its reader looks up whether a gate's machine name can share a round's prefix before merging.
The entry names no options it lays out;
it mentions a cheaper option its brief offered without describing it.
The entry recommends the round's destroy,
which it says was given despite the cheaper option.

Evidence:
Read at lines 1301 to 1303.
`package/mvm/cli` exists at `origin/main` and `package/mvm/cli/README.md` documents the destroy command.
The entry itself says the cheaper option its brief offered is not described.

### The rented machine tool's destroy (lines 1396 to 1400)

Live:
the entry changes how rented machines are destroyed and how page samples are chosen,
which deletes external machines and spends money.

Question as the owner would be asked it:
Should the rented machine tool's destroy and the release gate's destroy end every machine of a two-letter prefix,
with page sample prefixes refused by the tool?
The entry records that three ended rounds left machines standing and that the destroy ends every machine of a round's prefix.
The entry gives no options.
The entry recommends this destroy behavior and page samples the tool itself refuses.

Evidence:
Read at lines 1396 to 1400.
The tool and the release gate's destroy end every machine of a two-letter prefix,
page sample prefixes are never handed to a round,
and a round was queued to make page samples tools refuse.
`package/mvm/cli` exists at `origin/main`.

### The rented machine tool's last round merged as `0ea7c09efc`. (lines 1526 to 1532)

Live:
the entry settles two error states of the rented machine tool,
whose destroy ends machines of a prefix and spends money.

Question as the owner would be asked it:
Should the rented machine tool keep the two stated-sentence treatments for a failed step whose listing cannot be read and for a call that ends with stack frames?
On a failed step whose listing cannot be read,
the tool says to run the same call again and names no destroy command,
though that call ends every machine of the prefix;
on a call that ends 1 the closing sentence is followed by stack frames.
The entry gives no options.
The entry recommends giving each state a stated sentence and no round.

Evidence:
Read at lines 1526 to 1532.
The entry names two stated sentences with no round in the rented machine tool's error output.
`package/mvm/cli` exists at `origin/main`;
the cited merge `0ea7c09efc` is an ancestor of `origin/main`.

### A question waits for the owner (lines 1536 to 1542)

Live:
the entry asks for a host AppArmor profile change and reload that need `sudo`,
a host change reserved to the owner and affecting what confined Git children may read.

Question as the owner would be asked it:
Should the owner add `owner @{PROC}/@{pid}/cmdline r,` to the local file of the `git` AppArmor profile and reload it?
A Git hook under that profile cannot read another process's command line today;
the merged control reads `stat` and does not need the line.
The entry gives no options.
The entry recommends no option;
the linked troubleshooting record says the rule would end the refusal at the cost of letting every confined Git child on this machine read every owned process's command line.

Evidence:
Read at lines 1536 to 1542.
`/etc/apparmor.d/local/git` is present and `rg cmdline /etc/apparmor.d/local/git` prints no line,
so the line the entry asks for is not installed.
`doc/troubleshooting/apparmor-git-profile-denies-another-process-command-line.md` lines 60 to 63 and 152 record the denial,
the line and its tradeoff.
No decision record answers the question.

### A landed worktree's folder that a removal left is kept and named once (lines 2046 to 2052)

Live:
the entry is about deleting a leftover folder of a landed worktree,
which deletes a person's files and is the owner's choice.

Question as the owner would be asked it:
Should a leftover folder a worktree removal left be deleted,
or kept and named once?
The session accepted that the folder is kept and named once,
because deleting on a record whose proof of identity is gone is a destructive choice and the owner's;
the question waits with the round's count of such folders.
The entry gives no options it lays out beyond the accepted keep-and-name behavior and the destructive deletion it names.
The entry recommends keeping and naming the folder once,
which the session accepted.

Evidence:
Read at lines 2046 to 2052.
Commit `51bac4ec9d` merged the behavior that a landed worktree's leftover folder is named once and not removed,
and `package/git-policy/cli/README.md` line 1954 documents what a worktree left behind says.
A search of `doc/decision` found no owner answer about removing such folders.

### A landed worktree's leftover folder stays kept and named once (lines 2157 to 2158)

Live:
the entry is about a landed worktree's leftover folder and its count,
which concerns deleting a person's files and is the owner's choice.

Question as the owner would be asked it:
Should a landed worktree's leftover folder stay kept and named once,
and should the round count such folders for the owner?
The entry records that the folder stays kept and named once and its round runs again for the whole library target and a count of such folders.
The entry gives no options.
The entry recommends keeping the folder and naming it once.

Evidence:
Read at lines 2157 to 2158.
Commit `51bac4ec9d` merged the behavior that a landed worktree's leftover folder is named once and not removed,
and `package/git-policy/cli/README.md` line 1954 documents what a worktree left behind says.
A search of `doc/decision` found no owner answer about removing such folders.

### The round on the line of a worktree kept for a hidden process ended with a control (lines 2235 to 2243)

Live:
the entry decides what a notice printed to a person says about processes hidden in a kept worktree,
which a person using the wrapper meets.

Question as the owner would be asked it:
Should the line for a worktree kept for a hidden process name every process that keeps it?
The program names the first hidden process it meets,
which on a rented machine was a login session;
the session decided the line names every one of them,
because a person has to end all of them and a line that names one makes them run the command once for each.
The entry gives no options.
The entry recommends naming every one of them.

Evidence:
Read at lines 2235 to 2243.
The current tests in `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_worktree_removal_held_commit_tests.rs` lines 2426 and 2549 say the line names every process that may be working in the worktree,
and line 2624 says a line that named one would be red there.
The owner answer of 2026-12-11 in `doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md` lines 114 to 118 adds `sshd` to the hidden-process exemption,
which addresses the login-session case but not naming every hidden process.

### The same round read from the code that a worktree kept for a hidden process is never (lines 2244 to 2249)

Live:
the entry asks whether a later command removes a folder that holds no Git work,
which deletes files and is the owner's choice.

Question as the owner would be asked it:
Should a later command look again and remove a leftover folder that holds no Git work?
A worktree kept for a hidden process is never looked at again;
a person is told once and removes it by hand,
and with the folder a removal leaves that is the owner's question,
to go to the owner with the measured count.
The entry gives no options.
The entry recommends no option;
it records the current behavior of telling the person once and asks the owner whether a later command should look again and remove what holds no Git work.

Evidence:
Read at lines 2244 to 2249.
Commit `51bac4ec9d` merged the behavior that a landed worktree's leftover folder is named once and not removed,
and `package/git-policy/cli/README.md` line 1954 documents what a worktree left behind says.
A search of `doc/decision` found no owner answer about removing such folders.

### The measurement for the question about leftover folders is in. (lines 2426 to 2434)

Live:
the entry measures leftover folders that hold about 20 gibibytes and asks what a person wants done with them,
which concerns deleting files and who sees the notice.

Question as the owner would be asked it:
What should be done with the five leftover folders of landed worktrees,
and should a person rather than an agent see the notice about them?
The measurement found five folders with about 20 gibibytes and 213,080 files;
139,751 files are covered by ignore rules,
63,637 hold the bytes `main` holds and 9,692 are neither.
The step that names such a folder once also counts a program as its reader,
so an agent command takes the one notice and a person sees none.
The entry gives no options.
The entry recommends no option;
it says both go to the owner in one question after the split.

Evidence:
Read at lines 2426 to 2434.
Commit `51bac4ec9d` merged the behavior that a landed worktree's leftover folder is named once and not removed,
and `package/git-policy/cli/README.md` line 1954 documents what a worktree left behind says.
A search of `doc/decision` found no owner answer about removing such folders.

### The leftover-folder round is held for two things. (lines 2471 to 2479)

Live:
the entry changes where the leftover-folder sentence is kept so a person can read it,
and says it answers part of the owner's question about those folders.

Question as the owner would be asked it:
Should the leftover-folder sentence be written before its record is taken and kept in the journal,
so a person whose command ran under an agent still has one place to read it?
The round writes the sentence before it takes its record and keeps the sentence in the journal;
the session says this answers part of the question kept for the owner and the owner can undo it.
The entry gives no options.
The entry recommends this pick:
the sentence is written first and kept in the journal.

Evidence:
Read at lines 2471 to 2479.
Commit `51bac4ec9d` merged the behavior that a landed worktree's leftover folder is named once and not removed,
and `package/git-policy/cli/README.md` line 1954 documents what a worktree left behind says.
A search of `doc/decision` found no owner answer about removing such folders.

### The leftover folder of a landed worktree merged as `51bac4ec9d`. (lines 2599 to 2609)

Live:
the entry records a command naming a leftover folder once and removing none,
and leaves what a person wants done with the five folders as the owner's question.

Question as the owner would be asked it:
What does a person want done with the five leftover folders of landed worktrees that stand in that state?
The merged behavior names such a folder once and removes no folder;
the sentence is kept in the journal,
with two named limits:
the journal drops the entry's two fields and the send is not answered.
The entry gives no options.
The entry recommends the current behavior of naming the folder once and removing none,
and leaves what a person wants done with the five folders as the owner's question.

Evidence:
Read at lines 2599 to 2609.
Commit `51bac4ec9d` merged the behavior that a landed worktree's leftover folder is named once and not removed,
and `package/git-policy/cli/README.md` line 1954 documents what a worktree left behind says.
A search of `doc/decision` found no owner answer about removing such folders.

## Answered

### On the split's own path, not asked: whether twelve oversized files may be split (lines 150 to 202)

Answered:
the owner answered this question on 2026-11-26,
and the owner's own answer covers it.
The owner's words,
quoted:
"Keep 300,
split everything",
with "a file whose split would add an allow-list line waits for the loop break that frees it".

Evidence:
Read at lines 150 to 202.
The answer is recorded in `doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md` lines 34 to 35 and 53,
and the file exists at `origin/main`.
At `origin/main` the split is finished at commit `7e55817ade` (its message records `split:left` exit 0 with 13 of 13 done),
and the source layout moved:
commit `783f43efcd` moved the `invocation` source folder,
`package/git-policy/cli/src/invocation` is absent,
and `package/git-policy/cli/src/health` now holds only `doctor_zfs_route`.

### The owner's answers of 2026-11-15 on the libraries govern the split (lines 249 to 252)

Answered:
the owner's answer of 2026-12-11 settles the crates.io publishing part this entry leaves to the owner.
The owner reaffirmed:
"only `rc` and stable releases publish to crates.io,
and `-alpha.N` releases never publish to crates.io",
and "all five lifted crates (`disposable-test-folders`,
`dependent-version-bump-check`,
`fix-packages-after-copying-a-folder`,
`parallel-work-within-a-budget`,
`starting-and-watching-programs`) keep `publish = false`,
and no crates.io release is dispatched for alpha wrapper or shadow packages".

Evidence:
Read at lines 249 to 252.
The answer stands in `doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md` lines 46 to 57.
Checked at `origin/main`:
`package/disposable-test-folders/core-rust/Cargo.toml`,
`package/fix-packages-after-copying-a-folder/core-rust/Cargo.toml`,
`package/parallel-work-within-a-budget/core-rust/Cargo.toml` and `package/starting-and-watching-programs/core-rust/Cargo.toml` carry `publish = false`;
`package/dependent-version-bump-check/core-rust/Cargo.toml` carries no `publish` line (`rg publish` found none).

### Until its lift a library's folders stand under one folder named for it (lines 253 to 255)

Answered:
the owner's answer of 2026-12-11 settles publishing a new crate name to crates.io,
which this entry leaves as the owner's decision.
Quoted:
"only `rc` and stable releases publish to crates.io,
and `-alpha.N` releases never publish to crates.io",
and the five lifted crates "keep `publish = false`".

Evidence:
Read at lines 253 to 255.
The answer stands in `doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md` lines 46 to 57.
The four manifests named in the answer that carry `publish = false` were read at `origin/main`;
the manifest at `package/dependent-version-bump-check/core-rust/Cargo.toml` has no `publish` line.

### Outside the split (lines 277 to 281)

Answered:
the owner's answer of 2026-12-11 settles the unreadable cargo-shadow base lockfile behavior this entry records.
Quoted:
"For issue 6555 the owner chose the existing unreadable-file behavior for both timeouts",
and "An ordinary Cargo invocation warns and runs with `--locked`",
while an explicit `cargo-shadow install --frozen-lockfile` or `cargo-shadow update` fails.

Evidence:
Read at lines 277 to 281.
The answer stands in `doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md` lines 147 to 153.
The other two clauses of this entry,
about the driver's time-to-first-answer output and shadow READMEs,
are session choices about output and documentation.

### The owner asked why the work was slow and whether effort was scaled. (lines 2729 to 2741)

Answered:
the owner's request recorded here was carried out.
Quoted:
"The owner asked for the rule in `AGENTS.md`,
general and in at most three rules."

Evidence:
Read at lines 2729 to 2741.
`AGENTS.md` lines 339 to 363 hold rules `BG1`,
`BG2` and `BG3`,
and `git log` shows commit `aa3757e7cc` is an ancestor of `origin/main`;
the entry itself records those rules in `AGENTS.md` since `aa3757e7cc`.

## Overtaken

### Added 2026-12-10T08:52:00-05:00 after landing Round 7 (`3284e2bb3e`) and lift #5 (lines 116 to 131)

Overtaken:
the entry describes work still owed for Round 9's final loop,
moving `service_warm_request_control_window.rs` and adding logging helpers at the crate root.
The split is finished and the file now stands in one of the target folders.

Evidence:
Read at lines 116 to 131.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done.
The file stands at `package/git-policy/cli/src/names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/service_warm_request_control_window.rs`,
and `service_timing_log_entry.rs` stands at `package/git-policy/cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/log_lines_of_the_commit_service/service_timing_log_entry.rs`.

### `invocation/real_git.rs` loses three helpers to `real_git_candidate.rs` in the round (lines 617 to 618)

Overtaken:
the entry moves helpers out of `invocation/real_git.rs`.
The split moved the `invocation` source folder and no file stands at that path.

Evidence:
Read at lines 617 to 618.
`package/git-policy/cli/src/invocation/real_git.rs` is absent at `origin/main`;
commit `783f43efcd` moved the `invocation` source folder into the folders the placement data names,
and `7e55817ade` records the split finished.

### Two test files that `main` places and the round on the tool that moves source files (lines 682 to 686)

Overtaken:
the entry says two test files at pre-move paths stay refused by the mover.
The split moved the `push` and `testing` source folders,
and both files now stand under target folders.

Evidence:
Read at lines 682 to 686.
`package/git-policy/cli/src/push/push_minimum_rate_socket_tests.rs` and `package/git-policy/cli/src/testing/fixture_root_taking_any_name_of_unit_tests.rs` are absent;
the files stand at `package/git-policy/cli/src/starting_our_own_push_and_clearing_the_locks_before_it/push_minimum_rate_socket_tests.rs` and `package/git-policy/cli/src/the_real_git_and_the_stand_ins_a_control_starts/fixture_root_taking_any_name_of_unit_tests.rs`.
Commits `7aed534464` and `dcea34460e` moved the `push` and `testing` source folders,
and `7e55817ade` records the split finished.

### By the rule on one job in two folders (lines 903 to 911)

Overtaken:
the entry folds `cli/recovering_a_merge_that_was_cut_short` into `cli/merging_without_touching_your_files`.
No source folder of that name stands at `origin/main`.

Evidence:
Read at lines 903 to 911.
`find package/git-policy/cli/src -maxdepth 2 -type d -name '*recovering*'` printed no path;
`package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json` line 1522 records the split from `cli/recovering_a_merge_that_was_cut_short`,
and commit `3284e2bb3e` landed the 71-folder split sweep.

### `lint:types` of `package/mpm-shadow/cli` now checks and lints both arms (lines 1024 to 1028)

Overtaken:
the entry is about `package/mpm-shadow/cli` checking and linting both arms.
`mpm-shadow` was replaced by `chromapm` and the package folder is gone.

Evidence:
Read at lines 1024 to 1028.
`package/mpm-shadow` is absent at `origin/main`,
`package/chromapm` exists,
and `doc/handover/cli-git-rust-implementation.md` lines 32 to 38 say to use only `chromapm`.
Commit `a0f1e99ce6` carries the package and release archive rename to `chromapm`.

### The new source guard of mpm-shadow misses shapes that no file of the crate holds (lines 1029 to 1036)

Overtaken:
the entry is about a source guard of `mpm-shadow`.
`mpm-shadow` was replaced by `chromapm` and the package folder is gone.

Evidence:
Read at lines 1029 to 1036.
`package/mpm-shadow` is absent at `origin/main`,
`package/chromapm` exists,
and `doc/handover/cli-git-rust-implementation.md` lines 32 to 38 say to use only `chromapm`.
Commit `a0f1e99ce6` carries the package and release archive rename to `chromapm`.

### One row of placement data is not written now (lines 1090 to 1094)

Overtaken:
the entry holds back a placement row for `repo_read/the_output_a_captured_query_gives.rs`.
The split moved the `repo_read` source folder and the file stands at a target path.

Evidence:
Read at lines 1090 to 1094.
The old path is absent;
the file stands at `package/git-policy/cli/src/running_the_real_git_program/the_decisions_records_and_answer_of_one_git_step/the_output_a_captured_query_gives.rs`;
commit `276bbf11ff` moved the `repo_read` source folder and `7e55817ade` records the split finished.

### The first lift of the split merged as `50f3eba596` (lines 1318 to 1321)

Overtaken:
the entry records an intermediate status or count of the split's rounds.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 1318 to 1321.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the five lifted packages stand under `package/disposable-test-folders/core-rust`,
`package/dependent-version-bump-check/core-rust`,
`package/fix-packages-after-copying-a-folder/core-rust`,
`package/parallel-work-within-a-budget/core-rust` and `package/starting-and-watching-programs/core-rust`.

### The stricter split command merged as `107da86868` (lines 1322 to 1325)

Overtaken:
the entry records an intermediate status or count of the split's rounds.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 1322 to 1325.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the five lifted packages stand under `package/disposable-test-folders/core-rust`,
`package/dependent-version-bump-check/core-rust`,
`package/fix-packages-after-copying-a-folder/core-rust`,
`package/parallel-work-within-a-budget/core-rust` and `package/starting-and-watching-programs/core-rust`.

### The split's command also prints one loop of 111 target folders. (lines 1466 to 1468)

Overtaken:
the entry records an intermediate state of Round 9 or another split round's loop and pair counts.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 1466 to 1468.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the layout data holds the final target folders under `package/git-policy/cli/layout-placement/`.

### The session told the owner that the count of done rounds moves to six once the lift (lines 1469 to 1473)

Overtaken:
the entry records an intermediate state of Round 9 or another split round's loop and pair counts.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 1469 to 1473.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the layout data holds the final target folders under `package/git-policy/cli/layout-placement/`.

### Recorded at 2026-12-08T17:29:19-05:00 (lines 1546 to 1556)

Overtaken:
the entry records an intermediate state of Round 9 or another split round's loop and pair counts.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 1546 to 1556.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the layout data holds the final target folders under `package/git-policy/cli/layout-placement/`.

### The round of two placement rows merged as `870e83180c`. (lines 1564 to 1565)

Overtaken:
the entry records an intermediate state of Round 9 or another split round's loop and pair counts.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 1564 to 1565.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the layout data holds the final target folders under `package/git-policy/cli/layout-placement/`.

### Recorded at 2026-12-08T18:07:05-05:00 (lines 1641 to 1645)

Overtaken:
the entry records an intermediate state of Round 9 or another split round's loop and pair counts.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 1641 to 1645.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the layout data holds the final target folders under `package/git-policy/cli/layout-placement/`.

### One of the eight rows is kept though it costs round 5 one path. (lines 1646 to 1654)

Overtaken:
the entry keeps a planning row that sent `foundation/standard_error_descriptor.rs` between libraries.
The split moved the `foundation` source folder and the old path is gone.

Evidence:
Read at lines 1646 to 1654.
`package/git-policy/cli/src/foundation/standard_error_descriptor.rs` is absent;
the file stands at `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/standard_error_descriptor.rs`;
commit `681e11f752` moved the `foundation` source folder and `7e55817ade` records the split finished.

### Recorded at 2026-12-08T18:32:29-05:00 (lines 1686 to 1699)

Overtaken:
the entry records an intermediate state of Round 9 or another split round's loop and pair counts.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 1686 to 1699.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the layout data holds the final target folders under `package/git-policy/cli/layout-placement/`.

### A defect of the wrapper was briefed as a round of its own (lines 1737 to 1740)

Overtaken:
the entry briefs a round for a wrapper defect where a landed worktree's removal left its folder standing and later commands print lines about it.
Commit `51bac4ec9d` merged the behavior that names such a folder once and removes no folder.

Evidence:
Read at lines 1737 to 1740.
`git show -s --format=%s 51bac4ec9d` reads that a folder a failed removal left at a landed worktree's path is named once by the next command,
and commit `51bac4ec9d` is an ancestor of `origin/main`.
`package/git-policy/cli/README.md` line 1954 documents the notice.

### Recorded at 2026-12-08T19:04:32-05:00 (lines 1745 to 1753)

Overtaken:
the entry records an intermediate state of Round 9 or another split round's loop and pair counts.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 1745 to 1753.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the layout data holds the final target folders under `package/git-policy/cli/layout-placement/`.

### Recorded at 2026-12-08T19:29:55-05:00 (lines 1837 to 1846)

Overtaken:
the entry records an intermediate state of Round 9 or another split round's loop and pair counts.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 1837 to 1846.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the layout data holds the final target folders under `package/git-policy/cli/layout-placement/`.

### Every path round 5 counts now has a round that ends it. (lines 1847 to 1854)

Overtaken:
the entry reports an intermediate count of paths in round 5 of the split.
The split finished with all thirteen rounds read done.

Evidence:
Read at lines 1847 to 1854.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done,
after commit `b62f43c489` split the final seven oversized files.

### Recorded at 2026-12-08T20:58:51-05:00 (lines 1936 to 1948)

Overtaken:
the entry records an intermediate status or count of the split's rounds.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 1936 to 1948.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the five lifted packages stand under `package/disposable-test-folders/core-rust`,
`package/dependent-version-bump-check/core-rust`,
`package/fix-packages-after-copying-a-folder/core-rust`,
`package/parallel-work-within-a-budget/core-rust` and `package/starting-and-watching-programs/core-rust`.

### The round that moved five items named its new target folder for what it holds (lines 1949 to 1953)

Overtaken:
the session kept the target folder name `cli/the_name_a_worktrees_service_instance_answers_to` for a round's new folder.
No such folder stands at `origin/main`,
and the layout data says it ends with no file and its place is taken by another folder.

Evidence:
Read at lines 1949 to 1953.
`find package/git-policy/cli/src -maxdepth 2 -type d -name '*the_name_a_worktrees*'` printed no path;
`package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json` line 1620 says it takes the files of that folder,
which ends with no file,
and stands where it stood;
`7e55817ade` records the split finished.

### The cause of one red of a whole run is measured and is a defect of the program (lines 2006 to 2009)

Overtaken:
the entry says a command looking at the leavings folder takes another command's unfinished file for a record and removes it,
and that a round is written for it as a fix with a control.
Commit `37198d64e9` merged the fix that takes no staging file another command is still writing and never removes one.

Evidence:
Read at lines 2006 to 2009.
`git show -s --format=%s 37198d64e9` reads that a look at the leavings folder takes no staging file another command is still writing and never removes one,
and commit `37198d64e9` is an ancestor of `origin/main`.

### Recorded at 2026-12-08T21:46:46-05:00 (lines 2062 to 2075)

Overtaken:
the entry records an intermediate status or count of the split's rounds.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 2062 to 2075.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the five lifted packages stand under `package/disposable-test-folders/core-rust`,
`package/dependent-version-bump-check/core-rust`,
`package/fix-packages-after-copying-a-folder/core-rust`,
`package/parallel-work-within-a-budget/core-rust` and `package/starting-and-watching-programs/core-rust`.

### The round that makes the real sweep finish moves 50 of the 70 source folders. (lines 2135 to 2137)

Overtaken:
the entry reports the real sweep still moving 50 of 70 source folders.
The layout move is complete at `origin/main` and the split finished.

Evidence:
Read at lines 2135 to 2137.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done,
and `package/git-policy/cli/src` holds the target folders after commit `3284e2bb3e` landed the 71-folder split sweep.

### Recorded at 2026-12-08T22:14:23-05:00 (lines 2172 to 2179)

Overtaken:
the entry records an intermediate status or count of the split's rounds.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 2172 to 2179.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the five lifted packages stand under `package/disposable-test-folders/core-rust`,
`package/dependent-version-bump-check/core-rust`,
`package/fix-packages-after-copying-a-folder/core-rust`,
`package/parallel-work-within-a-budget/core-rust` and `package/starting-and-watching-programs/core-rust`.

### Recorded at 2026-12-08T22:29:54-05:00 (lines 2293 to 2295)

Overtaken:
the entry reports the split command reading 15 files over the code-line budget after a third split.
The final seven oversized files were split and the split finished.

Evidence:
Read at lines 2293 to 2295.
Commit `b62f43c489` is named "refactor(git-policy-cli):
split the final seven oversized files under 300 code lines",
and commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done.

### Recorded at 2026-12-08T22:49:44-05:00 (lines 2336 to 2343)

Overtaken:
the entry reports the mover mends merged and a real sweep moving 66 folders while the moved tree did not compile yet.
The layout move is complete at `origin/main` and the split finished.

Evidence:
Read at lines 2336 to 2343.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
commit `3284e2bb3e` landed the 71-folder split sweep;
the top-level source folders `native` and `invocation` are gone from `package/git-policy/cli/src`,
which holds the target folders.

### Recorded at 2026-12-08T23:34:59-05:00 (lines 2380 to 2385)

Overtaken:
the entry records an intermediate status or count of the split's rounds.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 2380 to 2385.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the five lifted packages stand under `package/disposable-test-folders/core-rust`,
`package/dependent-version-bump-check/core-rust`,
`package/fix-packages-after-copying-a-folder/core-rust`,
`package/parallel-work-within-a-budget/core-rust` and `package/starting-and-watching-programs/core-rust`.

### These merged as well (lines 2386 to 2394)

Overtaken:
the entry records an intermediate status or count of the split's rounds.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 2386 to 2394.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the five lifted packages stand under `package/disposable-test-folders/core-rust`,
`package/dependent-version-bump-check/core-rust`,
`package/fix-packages-after-copying-a-folder/core-rust`,
`package/parallel-work-within-a-budget/core-rust` and `package/starting-and-watching-programs/core-rust`.

### Recorded at 2026-12-09T00:18:13-05:00 (lines 2505 to 2511)

Overtaken:
the entry reports an intermediate count of paths in round 5 of the split.
The split finished with all thirteen rounds read done.

Evidence:
Read at lines 2505 to 2511.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done,
after commit `b62f43c489` split the final seven oversized files.

### Round 12 reads done on the merged tree of the round that bounds the last test waits. (lines 2512 to 2517)

Overtaken:
the entry records an intermediate status or count of the split's rounds.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 2512 to 2517.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the five lifted packages stand under `package/disposable-test-folders/core-rust`,
`package/dependent-version-bump-check/core-rust`,
`package/fix-packages-after-copying-a-folder/core-rust`,
`package/parallel-work-within-a-budget/core-rust` and `package/starting-and-watching-programs/core-rust`.

### Round 11's second lift starts beside the first (lines 2569 to 2573)

Overtaken:
the entry records an intermediate status or count of the split's rounds.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 2569 to 2573.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the five lifted packages stand under `package/disposable-test-folders/core-rust`,
`package/dependent-version-bump-check/core-rust`,
`package/fix-packages-after-copying-a-folder/core-rust`,
`package/parallel-work-within-a-budget/core-rust` and `package/starting-and-watching-programs/core-rust`.

### The look at the leavings folder merged as `37198d64e9`. (lines 2587 to 2592)

Overtaken:
the entry says the leavings-folder look merged and four other looks of the same shape can remove or move another command's staging file,
with one round written and held.
Commit `37198d64e9` mended the leavings look,
and commit `6cfa4f8739` merged the fix for four directory-reading sites.

Evidence:
Read at lines 2587 to 2592.
`git show -s --format=%s 37198d64e9` names the leavings-folder fix,
and `git show -s --format=%s 6cfa4f8739` reads that it ensures none of four directory-reading sites (`prune_around_begun`,
`finish_interrupted_destroys`,
`read_records_from`,
`take_notices`) removes or claims a staging file another command is still writing;
both commits are ancestors of `origin/main`.

### The notice clock merged as `4a42fed875`. (lines 2596 to 2598)

Overtaken:
the entry reports an intermediate count of paths in round 5 of the split.
The split finished with all thirteen rounds read done.

Evidence:
Read at lines 2596 to 2598.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done,
after commit `b62f43c489` split the final seven oversized files.

### Recorded at 2026-12-09T02:12:07-05:00 (lines 2685 to 2691)

Overtaken:
the entry records an intermediate status or count of the split's rounds.
The split finished at `origin/main` with all thirteen rounds read done.

Evidence:
Read at lines 2685 to 2691.
Commit `7e55817ade` records `split:left` exit 0 with 13 of 13 rounds done;
the five lifted packages stand under `package/disposable-test-folders/core-rust`,
`package/dependent-version-bump-check/core-rust`,
`package/fix-packages-after-copying-a-folder/core-rust`,
`package/parallel-work-within-a-budget/core-rust` and `package/starting-and-watching-programs/core-rust`.

## Internal

### Waits for the owner's review: whether a mutation campaign covers the five lifted (lines 26 to 55)

Internal:
this is a choice about how the lifted crates' guards are scored by mutation testing,
not a choice a person using the tools meets.
The rules every Pi brief carries say mutation campaigns are paused and none may run.

Evidence:
Read at lines 26 to 55.
The record it names,
`package/git-policy/cli/doc/what-the-plants-lost-to-the-five-lifted-libraries-2026-12-10.md`,
exists at `origin/main`,
and the five lifted packages exist under `package/`;
the choice is how guards are checked,
not an effect a tool user meets.

### Waits until the wrapper's split is finished: a rule on work held for a goal (lines 203 to 223)

Internal:
this proposes a rule for how sessions hold work for a goal,
a process choice about how rounds run;
no tool user meets it.
The split finished at `7e55817ade`,
so the wait the entry describes is over,
and `AGENTS.md` holds no such rule.

Evidence:
Read at lines 203 to 222.
`doc/planning/a-hold-placed-for-a-goal-lifts-only-when-a-command-reads-the-goal-as-reached.md` exists at `origin/main`;
`rg "held for a goal" AGENTS.md` printed no match;
commit `7e55817ade` records the split finished.

### On the `safe_file_saving/mod.rs` disagreement that (lines 78 to 84)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 78 to 84 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `48e98e59e9` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two older finished branches are held for withdrawal rather than rebased or merged (lines 85 to 101)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 85 to 101 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `04231482c7`,
`48e98e59e9` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two post-merge mechanical mends were committed directly on `main` as `c2f8978427` (lines 102 to 108)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 102 to 108 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `c2f8978427`,
`8f373a1690`,
`48e98e59e9` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The scratch check helper (lines 109 to 115)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 109 to 115 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Added 2026-12-10T11:41:00-05:00 after `split:left` reached exit 0 (`b62f43c489`) and (lines 132 to 148)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 132 to 148 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `b62f43c489`,
`2c201cc2c0`,
`7e55817ade` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Round 7 runs through one placement table and one tool that moves a folder (lines 244 to 246)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 244 to 246 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The layout allow list takes a line a move writes for a use that stood in the tree (lines 247 to 248)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 247 to 248 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Eight decisions on the uses that keep a library from standing alone (lines 256 to 258)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 256 to 258 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Three decisions on the byte tests (lines 259 to 262)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 259 to 262 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The folder loop is untangled and round 9's measure stays an empty allow list (lines 263 to 268)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 263 to 268 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Placement rows changed by hand (lines 269 to 273)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 269 to 273 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The command that says whether the split is finished is the measure (lines 274 to 276)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 274 to 276 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Five questions of the round that wrote round 5's briefs (lines 286 to 294)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 286 to 294 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The byte tests of round 8 run once the removal of re-exports has merged (lines 295 to 300)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 295 to 300 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The split command's reading of a file's placement is mended in three rounds that run (lines 301 to 304)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 301 to 304 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The red of the fault sweeps (lines 305 to 312)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 305 to 312 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Outside the split (lines 313 to 322)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 313 to 322 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `linux_file_and_disk_calls` (lines 337 to 342)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 337 to 342 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `the_doctor_report_of_your_setup` (lines 343 to 349)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 343 to 349 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `making_and_mounting_a_worktree_clone` (lines 350 to 354)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 350 to 354 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `removing_a_worktree_clone_and_settling_what_it_leaves` (lines 355 to 361)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 355 to 361 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `the_parts_that_run_as_root_and_the_scans_they_make` (lines 362 to 365)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 362 to 365 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `the_programs_a_machine_start_runs_and_the_dataset_it_reads` (lines 366 to 369)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 366 to 369 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `the_link_between_a_worktree_and_its_git_registration` (lines 370 to 373)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 370 to 373 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `running_git_push_until_it_ends_or_stalls` (lines 378 to 382)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 378 to 382 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `uploading_large_files` (lines 383 to 386)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 383 to 386 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `converting_the_main_checkout` (lines 387 to 390)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 387 to 390 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `saving_copies_of_what_a_command_would_throw_away` (lines 391 to 395)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 391 to 395 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `asking_the_commit_service_to_save_a_commit` (lines 396 to 399)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 396 to 399 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `relaying_what_git_writes_while_a_typed_command_runs` (lines 403 to 407)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 403 to 407 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `the_fixtures_and_controls_a_test_of_the_built_program_uses` (lines 408 to 411)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 408 to 411 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `the_real_git_and_the_stand_ins_a_control_starts` (lines 412 to 415)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 412 to 415 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `checking_the_source_tree_against_the_rules` (lines 420 to 422)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 420 to 422 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The lifts of the libraries do not wait for the move of every folder (lines 440 to 447)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 440 to 447 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The version-bump library is lifted beside the test-folders library and not after it (lines 448 to 451)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 448 to 451 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The removal of re-exports (lines 452 to 459)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 452 to 459 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Round 6 is not done after that merge (lines 460 to 467)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 460 to 467 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two placements of test files (lines 468 to 471)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 468 to 471 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The untangling of the loops starts with thirteen rounds side by side (lines 472 to 479)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 472 to 479 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The `native` level of the crate's source tree goes with the third round of the tool (lines 480 to 485)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 480 to 485 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Round 12 runs now (lines 486 to 494)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 486 to 494 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### What the split's command reads once a library has left the crate (lines 495 to 503)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 495 to 503 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### One line of a commit message (lines 504 to 507)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 504 to 507 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Until the commit that takes the `native` level out of the tree has merged (lines 508 to 519)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 508 to 519 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Three briefs of round 5 were started ahead of the brief they waited for (lines 520 to 522)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 520 to 522 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A round of the split's command is sent back when its own rule lets a real defect go (lines 523 to 527)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 523 to 527 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The wording of round 5's line changed with the merge `5bb2503b2f` (lines 528 to 531)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 528 to 531 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `5bb2503b2f` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two unit test files of the package were red on `main` (lines 532 to 534)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 532 to 534 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round of placement rows merged as `ccc389d108` (lines 535 to 543)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 535 to 543 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `ccc389d108` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Round 8 of the split's command reads done at the end state the plan decided for the (lines 544 to 555)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 544 to 555 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Three files that the two readers of the placement data place in different folders (lines 556 to 559)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 556 to 559 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Eight rounds of round 12 were started before the ledger's cut has merged (lines 560 to 565)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 560 to 565 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A round of Rust that ends while the tree-wide commit has not merged gets a first (lines 566 to 573)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 566 to 573 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The package repair keeps the clone of a file when its library is lifted (lines 574 to 579)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 574 to 579 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The briefs for the three other lifts are written (lines 580 to 582)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 580 to 582 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The six rounds that pay the waits of the executable's test folder run side by side (lines 583 to 586)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 583 to 586 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The repair's start directory is read by the program where it builds a repair's (lines 587 to 592)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 587 to 592 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The older named move of `earlier_journals_in_state` is not made (lines 593 to 596)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 593 to 596 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A round of the split's command that a merge reader held for a shape no file of the (lines 597 to 601)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 597 to 601 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The lock repair keeps the fallback the owner chose on 2026-11-07 when its library is (lines 602 to 607)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 602 to 607 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two rounds of the split's libraries each made the package repair wait 600 seconds on (lines 608 to 610)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 608 to 610 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A lifted library keeps its own small copy of a bounded file read (lines 611 to 616)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 611 to 616 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The first lifted library (the test folders) was sent back after its first read with (lines 619 to 634)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 619 to 634 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Round 6's count in the split's command leaves a re-export out only when its walk is (lines 635 to 641)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 635 to 641 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Round 6's count round was merged as it stood after its sixth run (lines 642 to 657)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 642 to 657 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `b54cae0045`,
`eee23d81d0`,
`01b5ad3805`,
`cee5e3ea3a`,
`4c371313aa` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### From that merge on (lines 658 to 666)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 658 to 666 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### One thing round 6's reading does not read is a gate (lines 667 to 671)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 667 to 671 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A round of Rust is merged only when its tip holds the removal of the re-exports (lines 672 to 681)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 672 to 681 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `c1d16c93bf` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The second run of the round on the tool that moves source files was merged as it (lines 687 to 692)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 687 to 692 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `0665434f6f` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that has round 5 read a lifted library's manifest was merged (`5877508815`) (lines 693 to 698)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 693 to 698 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `2a56cf0322`,
`a61bf47fe8`,
`c520c91b68` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### One test of the library target is ruled `main`'s own and not a round's (lines 699 to 705)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 699 to 705 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `3f54963066` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A round of Rust whose only missing run is the format check gets that check from its (lines 706 to 709)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 706 to 709 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Several rounds of Rust each move an item and edit the list of published names. (lines 710 to 713)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 710 to 713 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The fix that makes a launcher of the Pi driver end when its run has ended was sent (lines 714 to 719)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 714 to 719 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that builds `main`'s tip and runs its test targets is counted among the (lines 720 to 721)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 720 to 721 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Stated and not built (lines 722 to 725)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 722 to 725 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Among the tests that kill the service at a system call (lines 726 to 730)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 726 to 730 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T09:02:44-05:00 (lines 731 to 740)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 731 to 740 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `7fe9e39d00` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A held brief whose waits have all merged is queued by a background unit each time (lines 741 to 746)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 741 to 746 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that gives the lifted library's wait two durations was read a second time (lines 747 to 760)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 747 to 760 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### One more control fails only inside a whole run of the library's tests and is (lines 761 to 767)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 761 to 767 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Thirteen rounds of round 12 had ended before the ledger's cut merged (lines 768 to 771)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 768 to 771 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T09:21:23-05:00 (lines 772 to 798)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 772 to 798 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The briefs of the next wave are written while this one runs (lines 799 to 808)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 799 to 808 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `021eaaaff7` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The fix that makes a launcher of the Pi driver end when its run has ended was sent (lines 809 to 818)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 809 to 818 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Every running round of Rust was told at 2026-12-08T09:14:34-05:00 (lines 819 to 826)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 819 to 826 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A check lists every ended round that is neither merged (lines 827 to 832)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 827 to 832 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T09:42:58-05:00 (lines 833 to 839)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 833 to 839 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Rows of the placement data are edited by hand (lines 840 to 843)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 840 to 843 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Of the 77 pairs of folders that the command says a placement row can end (lines 844 to 859)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 844 to 859 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `021eaaaff7` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The brief that traces which process sends the SIGTERM that ends a round's command on (lines 860 to 864)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 860 to 864 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T10:12:49-05:00 (lines 865 to 885)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 865 to 885 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `021eaaaff7` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The pairs that no clean row ends are ended by rule (lines 886 to 902)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 886 to 902 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two rounds change the repair's request (lines 912 to 918)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 912 to 918 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The library of test folders keeps the surface it has. (lines 927 to 932)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 927 to 932 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T10:27:49-05:00 (lines 933 to 940)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 933 to 940 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The moves of single items that end a pair are bundled (lines 941 to 947)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 941 to 947 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The rules for a pair that no clean row ends gained three things. (lines 948 to 954)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 948 to 954 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that makes the mover split an index merged with 145 findings of the (lines 955 to 959)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 955 to 959 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round of nine placement rows merges with one wrong sentence on its page (lines 960 to 963)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 960 to 963 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The number of uses inside a pair that a row ends is no bar for a merge. (lines 964 to 967)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 964 to 967 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T10:51:49-05:00 (lines 968 to 977)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 968 to 977 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A held brief of the mover's tool starts on the pushed branch of the tool round (lines 978 to 981)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 978 to 981 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A round whose tip no longer merges into `main` gets no merge read (lines 982 to 985)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 982 to 985 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `main`'s tip is built and tested whole a second time today (lines 986 to 988)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 986 to 988 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The held brief that would have made a kill test's verdict wait for Git's own upkeep (lines 989 to 991)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 989 to 991 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `7d359cdad2` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T12:04:53-05:00 (lines 992 to 1001)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 992 to 1001 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### One exception to that bar (lines 1002 to 1009)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1002 to 1009 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Everything the folder-moving tool still needs before a real move is one brief of (lines 1010 to 1015)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1010 to 1015 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the push (lines 1016 to 1023)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1016 to 1023 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A test wait converted from `Command::output()` now inherits the test's own standard (lines 1037 to 1040)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1037 to 1040 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A round built on a branch that has not merged gets no merge read while it conflicts (lines 1041 to 1042)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1041 to 1042 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T12:56:23-05:00 (lines 1043 to 1053)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1043 to 1053 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Of 160 runs of wrapper rounds that ended that day by 12:48 (lines 1054 to 1059)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1054 to 1059 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A merge reader's arm that is only read is a plain export of the commit and no (lines 1060 to 1065)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1060 to 1065 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Which commit of `main` a round's tip holds is read from Git by the session and never (lines 1066 to 1069)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1066 to 1069 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that bounds the waits of the ZFS add arms was held for two lines of a (lines 1070 to 1075)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1070 to 1075 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two tests that began to fail in whole runs with merges of that morning get their (lines 1076 to 1081)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1076 to 1081 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The test waits that the fourteen paying rounds of round 12 leave in the ledger (lines 1082 to 1085)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1082 to 1085 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### No control fails when the repair's window for a silent open connection is filled (lines 1086 to 1089)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1086 to 1089 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T12:57:38-05:00 (lines 1095 to 1108)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1095 to 1108 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T13:07:16-05:00 (lines 1109 to 1125)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1109 to 1125 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session withdrew its own rule that a reader's comparison of pairs stands (lines 1126 to 1129)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1126 to 1129 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A row of placement data cannot place a test file that has no source file beside it (lines 1130 to 1134)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1130 to 1134 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T13:37:50-05:00 (lines 1135 to 1144)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1135 to 1144 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `349376b8e8` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### What those fourteen moves measured changes the tool brief before it starts. (lines 1145 to 1149)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1145 to 1149 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The folder rule's allow list grows from 956 entries to 2373 when those fourteen (lines 1150 to 1154)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1150 to 1154 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that moves code out of two indexes merged as `1b61e2b2dd` on the session's (lines 1155 to 1164)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1155 to 1164 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `1b61e2b2dd` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the tracing layer runs again (lines 1165 to 1169)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1165 to 1169 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The first lift runs again to put back two allow-list lines it deleted wrongly. (lines 1170 to 1174)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1170 to 1174 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The three `service_pruned` controls are green on `main` from `04231482c7` on. (lines 1175 to 1177)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1175 to 1177 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `04231482c7` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session removed one stale `uses/` link by hand (`78d52cfc05`) (lines 1178 to 1180)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1178 to 1180 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `78d52cfc05` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T13:51:15-05:00 (lines 1181 to 1188)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1181 to 1188 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session started both killed rounds again and deleted the rented machine one of (lines 1189 to 1193)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1189 to 1193 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two briefs for the driver follow from it. (lines 1194 to 1198)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1194 to 1198 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Until the first of them merges (lines 1199 to 1201)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1199 to 1201 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session started one read-only round on what the mover still gets wrong after a (lines 1202 to 1204)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1202 to 1204 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Ten placement rows merged as `b49d01c4ea` and ended seven pairs. (lines 1205 to 1208)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1205 to 1208 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `b49d01c4ea` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T14:42:53-05:00 (lines 1209 to 1216)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1209 to 1216 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `35e012912b` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session put one unsigned commit on `main` (`349376b8e8`). (lines 1217 to 1224)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1217 to 1224 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `349376b8e8` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The carried tool change merged as `4d944f46bc` on two rulings of the session. (lines 1225 to 1230)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1225 to 1230 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `4d944f46bc` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that read the fourteen moved folders found the mover's largest defect (lines 1231 to 1237)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1231 to 1237 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The split's command can exit 0 on the plan's end state (lines 1238 to 1245)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1238 to 1245 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Which runs a round owes now depends on what it changes. (lines 1246 to 1252)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1246 to 1252 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two things are stated and get no round. (lines 1258 to 1261)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1258 to 1261 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `15ed7db42f` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T15:03:51-05:00 (lines 1262 to 1268)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1262 to 1268 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session ran the driver's install of the plugin rebuild unit after the swap cap (lines 1269 to 1277)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1269 to 1277 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `5519f2a999` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A scope that a round makes for a build sits beside the run's unit (lines 1278 to 1283)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1278 to 1283 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The tracing round stopped merging when the mended diagnostic test landed first (lines 1284 to 1289)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1284 to 1289 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `44c763b158` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that bounds 47 test waits was sent back once for the whole runs it had (lines 1290 to 1294)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1290 to 1294 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### One read-only round finds the cause of every other test that was red in a whole run (lines 1295 to 1300)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1295 to 1300 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two things about the mended diagnostic test are stated and get no round. (lines 1304 to 1307)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1304 to 1307 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T15:22:53-05:00 (lines 1308 to 1317)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1308 to 1317 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Round 3 keeps reading done beside the one index-item entry of the file rule's allow (lines 1326 to 1328)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1326 to 1328 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Round 6 keeps not counting a `pub use` inside a `mod.rs` of the program. (lines 1329 to 1336)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1329 to 1336 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The journal priority of the two service error lines stays (lines 1337 to 1344)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1337 to 1344 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The first round merged under the rule on test files that stand alone (lines 1345 to 1348)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1345 to 1348 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `802d686e18` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session's script for a reader's start printed that no file differed when it had (lines 1349 to 1351)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1349 to 1351 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A corrective comment stands on `89c758b309` (lines 1352 to 1355)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1352 to 1355 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `89c758b309` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T16:00:42-05:00 (lines 1356 to 1366)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1356 to 1366 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session wrote that the held-commit control passes in every whole run on a commit (lines 1367 to 1372)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1367 to 1372 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that bounds 47 test waits merged as `7cb5f75659`. (lines 1373 to 1377)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1373 to 1377 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `7cb5f75659` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round briefed to move twenty-five items and end five folder pairs merged as (lines 1378 to 1382)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1378 to 1382 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `644f3ac218` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Of the 73 pairs (lines 1383 to 1387)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1383 to 1387 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A held brief started when the twenty-five items merged (lines 1388 to 1392)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1388 to 1392 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The first tool round of the move ended with a dry run of every folder that refuses (lines 1393 to 1395)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1393 to 1395 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The plugin rebuild's install no longer leaves the watch stopped (`1c3cfb16e1`). (lines 1401 to 1407)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1401 to 1407 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `1c3cfb16e1` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two briefs of the session named a batch log where a reader's message stands. (lines 1408 to 1410)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1408 to 1410 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T16:26:10-05:00 (lines 1411 to 1416)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1411 to 1416 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Three of that round's rows are dropped. (lines 1417 to 1420)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1417 to 1420 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session asked that round to narrow the tool's widening to real users (lines 1421 to 1432)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1421 to 1432 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The branch scan ended 1 on a merge for one line of the message of commit (lines 1433 to 1436)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1433 to 1436 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the split's command merged as `ad5822378f`. (lines 1437 to 1444)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1437 to 1444 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `ad5822378f` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The survey of tests red only in whole runs found no test where the program is wrong. (lines 1445 to 1449)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1445 to 1449 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The brief on the detached start was sized on a link nobody proved. (lines 1450 to 1455)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1450 to 1455 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the LFS upload's child merged as `c9ea5f6d92` (lines 1456 to 1457)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1456 to 1457 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `c9ea5f6d92` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Of the 73 pairs (lines 1458 to 1465)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1458 to 1465 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the queued-push controls changed one test file and made no whole (lines 1474 to 1477)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1474 to 1477 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session's own queue tool copied a scope paragraph with no swap cap into prompts. (lines 1478 to 1480)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1478 to 1480 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A proposal waits for the owner (lines 1481 to 1484)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1481 to 1484 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `1086f2c2f5` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T17:00:21-05:00 (lines 1485 to 1497)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1485 to 1497 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `5792a15c72` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that continues a run whose unit was killed was read and held. (lines 1498 to 1504)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1498 to 1504 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The second tool round of the move was started on top of the first (lines 1505 to 1507)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1505 to 1507 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Nobody has built a tree the mover made. (lines 1508 to 1512)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1508 to 1512 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that built `main`'s tip ended. (lines 1513 to 1516)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1513 to 1516 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `644f3ac218` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Three rounds that moved items to end pairs of folders have ended (lines 1517 to 1523)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1517 to 1523 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round of two placement rows reports the command reading two pairs fewer. (lines 1524 to 1525)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1524 to 1525 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The driver round on the plugin rebuild's sentences was held for an account name in a (lines 1533 to 1535)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1533 to 1535 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### One unit test of the wrapper's tools has been red on `main` since the first lift. (lines 1543 to 1545)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1543 to 1545 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### That round's six briefs are queued (lines 1557 to 1559)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1557 to 1559 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round of four items into two service files is closed without a merge. (lines 1560 to 1563)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1560 to 1563 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### One of those 70 is not in the code. (lines 1566 to 1573)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1566 to 1573 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `99c6d34038` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The conversion candidate's file is placed with the conversion of the main checkout. (lines 1574 to 1578)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1574 to 1578 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The fix of the branch scan's listing rule was read and sent back. (lines 1579 to 1584)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1579 to 1584 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Three limits of the rule on `main` itself were named and get a round after that merge (lines 1585 to 1588)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1585 to 1588 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The fold of the commit command's folder into the landing's was measured and not made (lines 1589 to 1591)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1589 to 1591 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The trial move that is built once was told to use the second tool round's mends (lines 1592 to 1593)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1592 to 1593 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T17:47:51-05:00 (lines 1594 to 1600)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1594 to 1600 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `b26b71f679` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The count of pairs was never round 9's measure (lines 1601 to 1605)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1601 to 1605 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A question only the owner can answer (lines 1606 to 1610)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1606 to 1610 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The sizing round computed that 93 uses between folders must end before no loop is (lines 1611 to 1614)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1611 to 1614 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Its two briefs are not queued. (lines 1615 to 1617)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1615 to 1617 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Whether the plan's order of groups is kept is not decided. (lines 1618 to 1620)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1618 to 1620 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The command reads 7 of 2,562 release files in a loop between files (lines 1621 to 1624)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1621 to 1624 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The every-folder dry run is no evidence that the move can be made. (lines 1625 to 1631)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1625 to 1631 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The move's gate is now a real sweep on a clone that ends without a stop (lines 1632 to 1635)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1632 to 1635 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that would move the refused thread's sentence found its pair already gone (lines 1636 to 1637)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1636 to 1637 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session's records tool left a refused edit in the file once (lines 1638 to 1640)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1638 to 1640 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### From that row a constraint was sent to the round that computes the placement (lines 1655 to 1657)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1655 to 1657 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The test-folders lift got a fourth run and no reader. (lines 1658 to 1665)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1658 to 1665 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the commit that met the start wait was read and held (lines 1666 to 1675)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1666 to 1675 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The second tool round of the move merged as `f52bdf3421`. (lines 1676 to 1680)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1676 to 1680 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `f52bdf3421` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The sentences of the two conversion folders were briefed as a round of their own (lines 1681 to 1682)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1681 to 1682 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two rounds that ended on top of the unmerged lift got no reader (lines 1683 to 1685)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1683 to 1685 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A rise of uses in a standing pair is a hold only in the direction the pair's own cut (lines 1700 to 1705)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1700 to 1705 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the work item's own words was held and runs again (lines 1706 to 1708)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1706 to 1708 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The second round of eight rows was held and runs again with three of its rows. (lines 1709 to 1713)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1709 to 1713 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The driver's lint round merged as `900324a270` after the session lifted a hold. (lines 1714 to 1720)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1714 to 1720 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `900324a270` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The fix of the branch scan's listing rule was held a second time and runs a third. (lines 1721 to 1727)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1721 to 1727 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two test fixes merged with the program found right both times (lines 1728 to 1734)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1728 to 1734 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `df8083739e`,
`25b59a1a95` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The sentences of the two conversion folders were held and run again (lines 1735 to 1736)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1735 to 1736 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session once changed into that folder by a bare `cd` (lines 1741 to 1744)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1741 to 1744 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The mover's every-folder dry run refused all 70 folders on `main` from 18:22 to (lines 1754 to 1764)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1754 to 1764 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `4674672d9a` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on six controls of Git's own failures was withdrawn at 18:34. (lines 1765 to 1769)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1765 to 1769 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The first computed placement for round 9 is not queued. (lines 1770 to 1776)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1770 to 1776 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A loop between groups of folders is a finding of the linter too (lines 1777 to 1783)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1777 to 1783 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A second placement round runs since 18:42. (lines 1784 to 1790)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1784 to 1790 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The owner's standing question on parallel work was measured at 18:47 (lines 1791 to 1801)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1791 to 1801 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The start-wait round's second run reproduced its red by a plant (lines 1802 to 1809)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1802 to 1809 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on eight controls was held and runs again. (lines 1810 to 1819)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1810 to 1819 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two briefs were written for reds of whole runs that stood on no list. (lines 1820 to 1827)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1820 to 1827 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The fix of the branch scan's listing rule was held a third time and runs a fourth. (lines 1828 to 1832)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1828 to 1832 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the detached start changed no program code. (lines 1833 to 1836)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1833 to 1836 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Four rounds built on that lift were started beside it at 19:29 (lines 1855 to 1859)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1855 to 1859 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The lift's fourth run was sent back without a reader. (lines 1860 to 1865)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1860 to 1865 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Three points of the round 5 list were decided. (lines 1866 to 1873)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1866 to 1873 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on three run records ends its three pairs and opens two. (lines 1874 to 1880)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1874 to 1880 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session told the owner at 18:55 that the client and the control's stand-in were (lines 1881 to 1891)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1881 to 1891 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on five items is read whole while the round it stands on runs. (lines 1892 to 1893)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1892 to 1893 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two states get one sentence and no round. (lines 1894 to 1899)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1894 to 1899 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T19:43:19-05:00 (lines 1900 to 1906)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1900 to 1906 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `27c4c9058f`,
`204003df62` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session ruled against the reader of that fix (lines 1907 to 1917)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1907 to 1917 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Four of the 19 files over the budget of 300 code lines can be split today (lines 1918 to 1923)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1918 to 1923 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two folder indexes over the budget are not freed by the move (lines 1924 to 1931)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1924 to 1931 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The budget of code lines stays on every file (lines 1932 to 1935)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1932 to 1935 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that mends the split command's reader added oxlint findings on lines it (lines 1954 to 1960)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1954 to 1960 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on eight controls that were red only in whole runs merged on two rulings. (lines 1961 to 1966)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1961 to 1966 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the work item's own words merged with two Rust files changed after its (lines 1967 to 1969)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1967 to 1969 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The driver's round on a call written as text ended three times on the defect it (lines 1970 to 1979)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1970 to 1979 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session decided at 20:46 what the driver reads as a call that was not made (lines 1980 to 1987)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1980 to 1987 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that moves three run records out of the entry folder ends three pairs and (lines 1988 to 1993)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1988 to 1993 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the hand-over control was sent back for words only. (lines 1994 to 1998)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1994 to 1998 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Rounds now start beside the unmerged round they wait for (lines 1999 to 2005)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 1999 to 2005 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The follow-up of the branch scan's listing rule merged as `0b1c4d472a`. (lines 2010 to 2018)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2010 to 2018 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `0b1c4d472a` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The lift of the test folders was brought up to `main` seven times today (lines 2019 to 2028)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2019 to 2028 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that makes the move of every folder real ended at 20:49. (lines 2029 to 2040)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2029 to 2040 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two read-only rounds started at 20:50 on the owner's standing question about (lines 2041 to 2045)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2041 to 2045 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### One written brief is retired (lines 2053 to 2056)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2053 to 2056 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The control of a commit held by a hidden process merged as `c079f4207a`. (lines 2057 to 2061)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2057 to 2061 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `c079f4207a` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A correction of what the session recorded at 20:58 about the tool call that stood (lines 2076 to 2086)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2076 to 2086 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The lift of the test folders was read whole by a merge owner while its sixth run (lines 2087 to 2095)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2087 to 2095 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session accepted the placement that ends every loop of folders and of shelves (lines 2096 to 2104)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2096 to 2104 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The placement's first patch of the data was wrong and its round corrected it. (lines 2105 to 2113)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2105 to 2113 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### No naming round starts before three things are measured. (lines 2114 to 2120)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2114 to 2120 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The last round of the split needs one thing beyond the five libraries. (lines 2121 to 2126)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2121 to 2126 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Of the folder rule's 950 tolerated findings that are no loop's (lines 2127 to 2134)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2127 to 2134 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The first round of the chain that ends pairs by code merged as `2809a0f905`. (lines 2138 to 2142)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2138 to 2142 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `2809a0f905` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session ruled against a hold of the control on a linked worktree's index second (lines 2143 to 2149)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2143 to 2149 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `63e76cccf2`,
`d7154b36b8` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The driver now continues a run whose last answer ends in a tool call written as text (lines 2150 to 2156)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2150 to 2156 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Stated sentences with no round. (lines 2159 to 2167)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2159 to 2167 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session lets no change of Rust merge while the lift's merge owner makes the (lines 2168 to 2171)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2168 to 2171 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A second correction of what the session recorded about the tool call that stood for (lines 2180 to 2194)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2180 to 2194 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `6350b246a3` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session ruled that the driver round on a command's input merges with five places (lines 2195 to 2199)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2195 to 2199 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A unit test now runs the mover's data checks on the repository's own planning data. (lines 2200 to 2203)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2200 to 2203 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `3f20c8ca18` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The real sweep of every source folder closed on a clone for the first time. (lines 2204 to 2210)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2204 to 2210 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### One control of `main` was red in 3 of 68 kept whole runs (lines 2211 to 2213)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2211 to 2213 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two rulings for merge owners lower a gate (lines 2214 to 2234)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2214 to 2234 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two rounds were sent back for a short run under the rulings on whole runs (lines 2250 to 2254)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2250 to 2254 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The measurement of the real move against the placement ended. (lines 2255 to 2263)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2255 to 2263 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The same measurement found three defects of the move. (lines 2264 to 2270)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2264 to 2270 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The second split of a file over the budget merged as `fef3c5715c`. (lines 2271 to 2276)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2271 to 2276 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `fef3c5715c` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The driver's answer to a last message that ends in a call written as text merged as (lines 2277 to 2286)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2277 to 2286 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `681bd6041e` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The fix of the split command's reader for round 13 was held by its merge owner and (lines 2287 to 2292)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2287 to 2292 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The rehearsal of one shelf of the placement ended. (lines 2296 to 2308)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2296 to 2308 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The placement was solved again on `main` at `38adc3c7a5` and did not change. (lines 2309 to 2319)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2309 to 2319 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `38adc3c7a5` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The rehearsal met ten things its hand-over lacked. (lines 2320 to 2329)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2320 to 2329 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session ran the driver's whole unit suite once on `main` with both of the (lines 2330 to 2331)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2330 to 2331 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The mover widens an item's reach when another file only holds the same word in a (lines 2332 to 2335)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2332 to 2335 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session holds every merge of Rust since 22:49 (lines 2344 to 2353)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2344 to 2353 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The merge owner of the fix to round 13's reader held it a second time (lines 2354 to 2364)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2354 to 2364 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A unit test of the package's tools was red on `main` and on no list. (lines 2365 to 2369)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2365 to 2369 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The real move changes the path of about 4,400 files at once (lines 2370 to 2376)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2370 to 2376 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### One naming round ended on a provider's error after 77 turns. (lines 2377 to 2379)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2377 to 2379 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The six rounds that stood on the lift caught up with its branch before it merged (lines 2395 to 2398)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2395 to 2398 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Every other round of Rust in flight makes one short run on the new `main`. (lines 2399 to 2405)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2399 to 2405 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The driver round for the stalled tool call is held and not merged. (lines 2406 to 2418)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2406 to 2418 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the line of a kept worktree is read and ready (lines 2419 to 2425)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2419 to 2425 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The second link of round 9's chain was held for two things. (lines 2435 to 2439)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2435 to 2439 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-08T23:57:45-05:00 (lines 2440 to 2449)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2440 to 2449 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The test of the claim lease merged as `8025ca3726` (lines 2450 to 2453)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2450 to 2453 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `8025ca3726` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A ruling that lowers a gate (lines 2454 to 2464)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2454 to 2464 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The notice clock's round took one path to the program out (lines 2465 to 2470)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2465 to 2470 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the logging test is held. (lines 2480 to 2485)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2480 to 2485 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The repair test files' round is held. (lines 2486 to 2490)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2486 to 2490 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The branch scan read a placeholder Rust path in a comment as a network address. (lines 2491 to 2494)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2491 to 2494 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A round is queued for a test that fails now and then on `main`. (lines 2495 to 2498)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2495 to 2498 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The placement was solved again on `main` at `8025ca3726` (lines 2499 to 2504)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2499 to 2504 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `8025ca3726` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the repair's own work is held. (lines 2518 to 2527)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2518 to 2527 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round that makes the moved tree compile ended with 25 compiler errors (lines 2528 to 2533)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2528 to 2533 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A decision on the driver. (lines 2534 to 2546)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2534 to 2546 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The placement of round 9 (lines 2547 to 2553)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2547 to 2553 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A rule of the session that this list lacked until now (lines 2554 to 2557)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2554 to 2557 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `3e19471c0a` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two stated sentences (lines 2558 to 2568)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2558 to 2568 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `b8e90155ec` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Recorded at 2026-12-09T01:20:16-05:00 (lines 2574 to 2579)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2574 to 2579 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `320e473adc` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The kept-line control merged as `77b68f3580` and does not end its red. (lines 2580 to 2581)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2580 to 2581 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `77b68f3580` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The mover of one file merged as `43de65958b`. (lines 2582 to 2586)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2582 to 2586 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `43de65958b` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The control of a routed line merged as `f3479a41cc`. (lines 2593 to 2595)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2593 to 2595 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `f3479a41cc` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The session corrected two lines of its own. (lines 2610 to 2612)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2610 to 2612 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `5af9b50347`,
`00a1826333` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A decision on starts. (lines 2613 to 2627)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2613 to 2627 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A decision on conflicts. (lines 2628 to 2637)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2628 to 2637 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The round on the repair's test files is read in two parts. (lines 2638 to 2643)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2638 to 2643 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The survey of what the real move breaks outside the source folder wrote seven rounds. (lines 2644 to 2654)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2644 to 2654 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The last naming round had ended with the provider's error at 22:46 and nothing (lines 2655 to 2660)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2655 to 2660 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The scanner of held briefs never saw the survey's seven briefs (lines 2661 to 2663)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2661 to 2663 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The owner's standing question on running more at once was answered at 00:50. (lines 2664 to 2674)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2664 to 2674 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Named and given no round while the split runs. (lines 2675 to 2680)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2675 to 2680 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Two small rounds outside the split are at their merge owners. (lines 2681 to 2684)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2681 to 2684 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Merged since the last list (lines 2692 to 2699)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2692 to 2699 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `a453951b06`,
`df5839013d`,
`4102bb42d0`,
`78bee20aa5`,
`1ab45fc2a4`,
`db373a90be`,
`4e3f2eed59` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `4102bb42d0` is unsigned. (lines 2700 to 2704)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2700 to 2704 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `4102bb42d0` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### That conflict's resolution differs from the session's ruling. (lines 2705 to 2707)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2705 to 2707 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Since `df5839013d` a stale path to one of 142 names builds on an older branch and (lines 2708 to 2709)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2708 to 2709 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `df5839013d` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The order of the two repair rounds is reversed. (lines 2710 to 2712)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2710 to 2712 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The first library lift went back for three things. (lines 2713 to 2717)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2713 to 2717 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The second library lift ended its first run in 50 minutes and does not build yet. (lines 2718 to 2723)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2718 to 2723 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The guardrail's editor rule is held. (lines 2724 to 2727)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2724 to 2727 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The automatic starts of a round beside its base now start only after a run that (lines 2728 to 2728)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2728 to 2728 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A decision on reads. (lines 2742 to 2746)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2742 to 2746 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A comment-only change of the lint configuration is no hold. (lines 2747 to 2751)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2747 to 2751 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
Its cited commits `db373a90be` are ancestors of `origin/main` (`git merge-base --is-ancestor`).
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### The owner asked whether `AGENTS.md` reaches the session again after each compaction. (lines 2752 to 2755)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2752 to 2755 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### For the owner after the split. (lines 2756 to 2760)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2756 to 2760 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### For the owner after the split. (lines 2761 to 2763)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2761 to 2763 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### A round that builds `main`'s tip for every target and runs its test targets whole is (lines 2764 to 2765)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2764 to 2765 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### Named and given no round. (lines 2766 to 2768)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2766 to 2768 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `cli/finishing_what_an_earlier_commit_service_left_open` (lines 2786 to 2790)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2786 to 2790 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `cli/moving_kept_files_to_the_new_names` (lines 2791 to 2794)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2791 to 2794 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `cli/names_this_release_and_the_one_before` (lines 2795 to 2798)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2795 to 2798 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `cli/telling_whether_an_earlier_commit_service_still_runs` (lines 2799 to 2803)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2799 to 2803 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `cli/the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record` (lines 2804 to 2809)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2804 to 2809 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `cli/the_facts_of_this_machine_the_zfs_route_report_reads` (lines 2810 to 2818)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2810 to 2818 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `cli/the_fixtures_and_controls_a_test_of_the_built_program_uses` (lines 2819 to 2825)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2819 to 2825 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `cli/the_real_git_and_the_stand_ins_a_control_starts` (lines 2826 to 2830)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2826 to 2830 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `dependent-version-bump-check/planning_version_bumps_of_dependents` (lines 2831 to 2833)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2831 to 2833 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `disposable-test-folders/folders_child_processes_and_sinks_a_test_throws_away` (lines 2834 to 2837)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2834 to 2837 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `fix-packages-after-copying-a-folder/repairing_installed_packages` (lines 2838 to 2842)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2838 to 2842 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `parallel-work-within-a-budget/running_independent_jobs_side_by_side` (lines 2843 to 2846)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2843 to 2846 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `safe-file-saving/saving_files_so_a_crash_leaves_no_half_file` (lines 2847 to 2852)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2847 to 2852 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `talking-to-the-systemd-user-manager/talking_to_the_systemd_user_manager` (lines 2853 to 2856)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2853 to 2856 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `cli/the_settings_file_cli_git_config_jsonc` (lines 2870 to 2878)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2870 to 2878 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `cli/settling_the_records_of_a_zfs_clone` (lines 2879 to 2886)

Internal:
this is a choice about code,
tests,
naming or how a round ran.
No person using the tools meets it.

Evidence:
Read at lines 2879 to 2886 of `git show d49a2ab2e6:doc/handover/questions-for-the-owner.md`.
The entry states a code,
test,
naming or round-running choice and names no effect on a tool user.

### `text-time-and-log-line-formats/lines_printed_for_the_person` (lines 2887 to 2893)

Internal:
this is wording of a target folder's sentence in the placement data,
and the section's closing paragraph asks the owner whether such sentences are glossed.
Both are choices about text inside code and its data,
not an effect a person using the tools meets.

Evidence:
Read at lines 2887 to 2906.
The sentences stand in `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`;
the question whether the sentences are glossed asks for wording changes in that data,
not a change in tool behavior.

## Cannot tell

No entry in this range took this class.
