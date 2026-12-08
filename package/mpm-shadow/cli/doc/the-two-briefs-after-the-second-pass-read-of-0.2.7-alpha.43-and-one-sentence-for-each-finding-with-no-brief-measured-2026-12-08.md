# The briefs for releasing `mpm-shadow` again and reading it again

Status:
unapproved and non-final.
This page is the report of a read-only round,
copied into the repository by the coordinating session at 2026-12-08T04:24:22-05:00.
The round ran on the writer pool,
read the second-pass read of `0.2.7-alpha.43` against `main`,
changed no file of the repository,
and wrote two briefs.
Only the owner declares completion.

What the coordinating session did with it:

- The first brief,
  on the refusal a Linux host with no row is told,
  is queued.
  The second,
  on what the documents say of the `musl` rule,
  waits for the first,
  because both change one record page.
- Every finding with no brief has one sentence in the section "The findings with no brief,
  and why",
  with the file it belongs in.
  The session writes those sentences into their files by hand after both briefs have merged,
  so that its edits and the rounds' do not meet in one paragraph,
  and before the release that follows.
- Whether the Zig,
  Android SDK and conda archives start on a `musl` machine stays unmeasured.
  It waits with the question of a `musl` build of the four shadow tools,
  which is the owner's and is asked after the wrapper's split.

Status:
unapproved and non-final.
This round read `main` and wrote two briefs;
it changed no file of the repository,
built nothing,
ran no test,
started no round and no machine.
The owner declares completion.

Base of the round:
`76f7e7f956`,
read at 2026-12-08T03:47:23-05:00 (`date --iso-8601=seconds` in this worktree);
the read the two briefs answer is `1cd11df216` (2026-12-08T03:41:46-05:00).

The briefs are `keep/briefs.json`,
two objects.
The counts of the lock this report cites are in `keep/counts-of-the-lock-at-the-base.txt`.
The checks of this report's and the briefs' quotations are in `keep/quotation-check.log`
(two misses,
both repaired and re-checked in `keep/quotation-check-2.log`),
`keep/line-numbers-check.log` and `keep/report-line-numbers-check.log`.

## The two briefs

- `mpm-shadow-cli-the-refusal-a-linux-host-with-no-row-is-told-names-an-edit-the-plan-cannot-make`,
  kind `driver-host`,
  branch type `fix`,
  files `package/mpm-shadow/cli/src/toolchain/install_support/the_artifact_row_of_this_host.rs`,
  `package/mpm-shadow/cli/src/toolchain/install_support/the_steps_the_refusal_prints_tests.rs`
  and `package/mpm-shadow/cli/doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`.
  Its one thing:
  on a Linux host whose CPU the lock never records,
  the refusal's `os` step stops offering a family list,
  says the plan has no field that leaves out one CPU,
  and names the two ends it has,
  with a `linux-riscv64` fixture red first.
  Sized as the cheapest safe change and one control:
  no run has met the state,
  and an edit made by hand to a tracked plan empties the toolchain for every Linux machine that reads it.
  It waits for nothing.
- `mpm-shadow-cli-the-documents-say-the-musl-rule-is-the-github-resolvers-and-what-the-others-do`,
  kind `driver-host`,
  branch type `docs`,
  files `package/mpm-shadow/cli/README.md`,
  `package/mpm-shadow/cli/doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`
  and `package/mpm-shadow/cli/tests/the_readme_and_the_record_page_state_which_musl_keys_stay.rs`.
  Its one thing:
  the README and the record page say the `musl` rule is the `github:` resolver's
  and what the Zig,
  Android SDK and conda resolvers do for a `musl` platform,
  with their control extended red first.
  Sized as a fix with a control:
  the state is in the lock a real lock step wrote,
  and the control pins the wrong sentences by fixed strings.
  It waits for the first brief,
  because both change `package/mpm-shadow/cli/doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`,
  and no two briefs of one list may share a file.

No file of either brief is listed by the prompt of the cut another round runs
(`~/temp/agent/pi-runs/git-policy-cli-provisioning-the-unit-templates-and-the-unit-writing-guard-are-gone-prompt.md`,
whose paths are all under `package/git-policy/` or the shared rules file it reads,
and none of them `mpm-shadow`).
No file of either is named by the prompt of any `pi-*` unit running now:
the list is `systemctl --user --no-ask-password list-units --type=service --state=running 'pi-*' --no-legend`,
which read 25 units at 2026-12-08T03:47 and 24 at 2026-12-08T04:22 (another round ended between the two readings),
and a `grep` of each prompt for `mpm-shadow` hits this round's own prompt
and the read-only survey of the cargo shadow cleanup,
which writes nothing.

## The findings with no brief, and why

The read (`package/mpm-shadow/cli/doc/second-pass-read-of-0.2.7-alpha.43-of-2026-12-08.md`) raised no High,
three Medium and ten Low.
M-1 and M-2 are the two briefs.
Every other finding stands on `main` as the read words it,
and none is mended on `main`.
A path in a stated sentence below that begins `src/`,
`tests/` or `Cargo.toml` is relative to `package/mpm-shadow/cli/`,
where that sentence goes;
`git log --remotes --not origin/main --no-merges --format='%h %cI %s'` over the four paths of these findings
lists only November commits of another subject,
the cleanup pass and the age rule.

- M-3,
  the `cargo:` form printed for a crate this repository publishes on a recorded `musl` platform
  and the build from a checkout having no control that runs it.
  Not mended by either brief,
  because it is neither the same line nor the same sentence:
  the first brief changes `the_families_of` and the `os` step,
  and this one is the `forms` list at
  `package/mpm-shadow/cli/src/toolchain/install_support/the_artifact_row_of_this_host.rs` lines 501 to 502
  with the line at 544 to 548,
  guarded by `the_rust_target_of`,
  which is a different condition.
  No run has met it and one failed install is lost,
  so it is one stated sentence:
  "On a recorded `musl` platform of a crate this repository publishes,
  the refusal still prints `cargo:<crate>@<version>` with `cargo-binstall` as its first form,
  although such a request runs with compiling switched off (`src/toolchain/install_cargo.rs`,
  lines 130 to 135) and the build jobs name no `musl` target (`.github/workflows/cargo-publish.yml`,
  lines 1341 to 1344);
  the build from a checkout the same arm prints has no control that runs it."
  It belongs in the record page's section "What the sentence says now",
  beside the sentence that lists the forms (lines 102 to 103).
  The sections page already states the same fact at lines 5819 to 5821,
  so a second copy is not needed there.
- L-1,
  a leading `v` is wrong for the eight entries with a `tagPrefix`:
  one stated sentence.
  "The version step's ``or with a leading `v` `` is wrong for the eight entries whose `tagPrefix` ends in `v`:
  `release_of_prefixed_range` asks for the prefix and the range as written
  and only then for `v` and the range (`src/toolchain/update_github/tag_names.rs`,
  lines 160 to 176),
  so a range `v0.1.6` under `monochromatic-lint-v` asks for `...-vv0.1.6`."
  It belongs beside the version step (source lines 430 to 437),
  in the README's or the record page's account of that step.
- L-2,
  "a range" also fits a pin,
  which `update` keeps:
  one stated sentence.
  "`is_exact` is true of every `github:` range but `latest` (`src/toolchain/request.rs`,
  lines 258 to 270),
  and `resolve_origin` keeps such a request with the rows it holds
  (`src/toolchain/update_resolve.rs`,
  lines 258 to 263),
  so `update` keeps a pin the lock already holds and the printed word `range` fits it too."
  It belongs beside the update-alone step,
  in the same account as L-1.
- L-3,
  `go:` on a `musl` platform has no control:
  already stated in the record,
  `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
  lines 5708 to 5712,
  "on a recorded `musl` platform the `go:` form is printed where the plan declares a `go` row with a `musl` artifact,
  and the control that carries it out runs on `linux-arm64`,
  the same code path".
  The one half it does not say is that the control sets `"packageId": "example.com/fd"`
  (test file lines 1850 to 1887,
  the field at line 1877),
  which the sentence never names and the code treats as optional (`observe.rs`,
  lines 108 to 116).
  State that clause in the same paragraph,
  and nothing else.
- L-4,
  the manager-form controls never install the manager through its row,
  and the documents word the condition narrower than the code:
  the condition is already stated in the sections page's correction list,
  lines 5799 to 5805.
  The half it does not say is that the requirement line "A `cargo:` request starts `cargo binstall`,
  so it needs `cargo` and `cargo-binstall` on `PATH`" (source line 559) is held by words alone,
  since the fake runner answers `cargo binstall` whatever the `PATH` (test lines 864 to 865).
  One stated sentence,
  in the record page's account of the forms.
- L-5,
  first half,
  "the next install writes the lock without it" is true of deleting the entry
  and not of the `os` edit:
  mended by the first brief,
  whose step 5 attaches that clause to deleting alone.
  Second half,
  the host label falls back to `linux`:
  the same function,
  and the first brief offers it as a suggestion rather than a requirement,
  because nobody has met a host of a family outside the three.
- L-6,
  the glibc control cannot see one runner move,
  skips what is absent,
  and its docs justify the skips by a packaged-crate run that cannot exist:
  four sub-states,
  none met by a run,
  each losing a stale sentence at most.
  One stated sentence covering them,
  to go in the module doc of
  `package/mpm-shadow/cli/tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs`:
  "The control asserts the runner clause (line 246,
  from `THE_RUNNER` at line 100),
  which `ubuntu-24.04-arm` meets alone,
  skips a sibling README that is absent (line 216),
  and `THE_FLOOR` (line 69) is a substring of `THE_CLAUSES[0]`,
  so its assertion cannot fail alone;
  `Cargo.toml`'s `include` (lines 7 to 19) carries no `tests/` and no `doc/`,
  so neither control is packaged."
- L-7,
  three assertions cannot fail for the regression each names:
  one stated sentence,
  in the module doc of
  `package/mpm-shadow/cli/tests/printed_remedy/a_refusal_for_a_platform_with_no_row_names_a_step_that_works.rs`:
  "The assertion at lines 410 to 413 holds a phrase the program never prints
  (`is dropped from the candidates`),
  the loop at 433 to 441 passes when no line holds the scope word,
  and `the_gpu_and_foreign_tables_are_still_what_the_sentence_calls_them` asserts only that two tables are not empty."
  A real run would have to read a reworded clause to lose anything,
  and none has.
- L-8,
  the documents and their control name the pin `b9829` and nothing ties it to the lock:
  one stated sentence,
  in the module doc of `package/mpm-shadow/cli/tests/the_readme_and_the_record_page_state_which_musl_keys_stay.rs`:
  "The control reads two documents and no lock (lines 171 to 173),
  so a moved pin turns the sentences false while the control stays green,
  and its clauses are single-line substrings,
  so a re-wrap is a false red."
  The second brief forbids widening that control into a reader of the lock,
  because that is this state and a brief of its own.
- L-9,
  the record section understates what the release answers
  and words two bullets without their condition:
  `main` already meets it.
  The dated subsection "What the read of this release corrected in this section" (sections page,
  lines 5779 to 5823,
  added by `1cd11df216`) corrects all three of its points,
  and the section's own sentences stand as written beside it,
  which is the project's practice for a record:
  a later note,
  never a rewritten history.
  No sentence to add.
- L-10,
  two README clauses read against their own meaning:
  mended by the second brief,
  because they are the same sentences,
  and its step 3 names both clauses and requires each to be mended or left with a reason.

## The recorded decisions quoted, and what each is

- `doc/handover/questions-for-the-owner.md`,
  section "Four choices from the read-only rounds of 2026-12-07 on open tasks
  (taken 2026-12-07T11:20:03-05:00,
  veto open)",
  lines 4402 to 4406:
  "`mpm-shadow`'s toolchain plan refuses a `musl` platform when no asset names `musl`,
  and the four shadow tools' READMEs state the glibc floor.
  Not taken:
  the floor sentence alone;
  shipping a `musl` build."
  Both briefs quote it:
  it is the decision the refusal and the documents serve,
  and it leaves a `musl` build untaken.
- The same file,
  section "Wait until the wrapper's split is finished:
  three questions the rounds of the night of 2026-12-07 made ready
  (recorded 2026-12-07T22:52:37-05:00)",
  lines 53 to 67:
  "Whether the four shadow tools ship `musl` builds" is open there,
  and "No run has met a `musl` machine installing these tools."
  The second brief quotes both and may claim no measurement there is not.
- `package/mpm-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
  section "Every step the refusal prints is carried out by a control",
  lines 5686 to 5690:
  "Who is refused is unchanged:
  the loop of `artifact_for_host` that looks the platform's row up is the one `0.2.7-alpha.42` ships."
  and "A step is printed only where a control carries it out,
  and a step no control can carry out is not printed."
  The first brief quotes both;
  the second sentence is why the changed step arrives with its own control.
- `package/mpm-shadow/cli/doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`,
  section "What the sentence says now",
  lines 108 to 112,
  and section "What is not measured",
  lines 196 to 210.
  The first already says what the `os` example does on such a host,
  and the first brief holds the program to it.
  The second is the limit the second brief may not cross.
- The read's own "Smallest repair" paragraphs for M-1 (lines 283 to 287) and M-2 (lines 355 to 357)
  are the sizes this round applies,
  quoted in full in each brief.

## Where a decision is older than the code it speaks of

- The session took the `musl` refusal rule on 2026-12-07T11:20:03-05:00
  (`doc/handover/questions-for-the-owner.md`,
  line 4375),
  and the refusal the briefs are about was rewritten twice after it:
  `4d105e7856` of 2026-12-07T23:47:36-05:00 and `2701256a51` of 2026-12-08T01:08:04-05:00.
  Nothing in the decision is undone by that code and no brief here undoes it:
  both briefs keep the refusal and keep the `musl` build untaken,
  and the first brief is forbidden to change who is refused.
- The sections page's sentence at 5755 to 5756,
  "and the page now says the entry stays only for the hosts whose family that list names",
  describes a paragraph the first brief changes.
  It is a record of commit `88ae7c73fe` and stays as written;
  the dated subsection under it (lines 5779 to 5823) records what the read corrected,
  so no reader is left with the older "now" unamended.
  The brief does not ask for that page to be rewritten.
- `doc/decision/mise-lock-linux-only-stopgap.md` (2026-10-26,
  superseded 2026-10-28) records the four Linux platform ids,
  including the two `musl` ones.
  It is history and nothing here rests on it;
  it explains why a `musl` id exists at all in a lock that records no `musl` build of these tools.

## What I could not judge by reading

- Whether a Linux CPU the lock never records,
  such as `linux-riscv64`,
  can be reached by a copy of `mpm-shadow` built from source on that CPU.
  The briefs state what the code does,
  not that anyone built it:
  a dependency's C code could refuse to build for `riscv64`,
  which this round did not check.
  Nothing in the briefs depends on the answer,
  because the arm is reached by the platform id's string as much as by a build.
- Whether the Zig,
  Android SDK or conda archives start on a `musl` machine.
  Nobody has measured it;
  the record page and the second brief both say so.
- Whether a `prune` removes an installed copy of an entry whose `os` no longer applies to the host.
  The read did not trace it and neither did I;
  it decides how bad the first brief's state is,
  not what the round changes.
- The read page's own gaps stand:
  its test counts,
  its "red by name" statements and its `GLIBC_2.39` reader's check rest on the record.
  No brief here rests on any of them.

## Seen on the way

- The record page's section "The repetition a host the lock never records meets"
  gives its counts as counts of the lock's rows,
  and the same page's command at line 141 is scoped to `github:` requests,
  so a count written without that scope anywhere is wrong
  (the second brief holds its own documents to that).
- The record page calls the machine it is about "record page" in some places and "the page" in others;
  no brief asks for a rename.
