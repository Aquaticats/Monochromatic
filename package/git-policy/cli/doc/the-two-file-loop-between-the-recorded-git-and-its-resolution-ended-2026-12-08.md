# The loop between the recorded real Git and the resolution that finds it

Unapproved and non-final.
The owner declares completion.

This page records one round of the git wrapper's split:
the two-file loop `mise run //package/git-policy/cli:split:loops` printed between
`native/invocation/real_git.rs` and `native/invocation/real_git_resolution.rs`,
the change that ends it,
and what was run to prove it.
It serves `AGENTS.md` rule `LYF`
("Files inside one folder never use each other in a loop")
and the plan's decision that a loop between files is ended by a change of code,
one commit per loop edge
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 9's real size:
the folder loop,
and the group level the move must create").

This round's branch:
`refactor/git-policy-cli-the-two-file-loop-between-the-recorded-git-and-its-resolution-is-gone`,
made from `main` at `6e6aee414c`.
Every command below ran in that worktree,
or on a rented machine the worktree's snapshot was pushed to.

## The loop at the base

The command is `mise run //package/git-policy/cli:split:loops`
(`package/git-policy/cli/bin/the-crate-split-loops-from-the-tree.ts`).
On `main` at `6e6aee414c` it exited 1,
and its eighth loop of the twelve is this one:

```text
  file loop 8: 2 files and 5 uses; native/invocation/real_git.rs, native/invocation/real_git_resolution.rs
```

The whole reading on that tree:

- 4569 source files read,
  2572 of them compiled by the build and 1997 reached only by a test-gated declaration;
- 29882 paths written and 24727 uses followed to the file that defines the item,
  with 8 uses it could not follow,
  each printed with its reason;
- 12 loops between files,
  holding 103 of the 2572 release files,
  the largest holding 47 files and the smallest 2;
- one loop between target folders,
  of 110 of the 126 folders;
- one loop between groups,
  of 34 of the 40 groups;
- 121 pairs of target folders that use each other,
  79 ended by a change of code and 42 by a placement row.

The reading as data (`-- --json`) holds the five uses between the two files of this loop:
one from `real_git.rs` to `real_git_resolution.rs`,
written `crate::invocation::real_git_resolution::RecordedGit`,
and four the other way,
which are `RealGitNotFound`,
`ResolutionInputs`,
`SearchedCandidate`,
and `search_path_for_real_git`.

## The one name the cut moved

`RecordedGit` is the record of a real Git a worktree's commit service was set up with,
read back from a file,
with the verdict the `PATH` candidate checks gave that path.
It is a published struct of two fields,
`record_file: PathBuf` and `candidate: SearchedCandidate`.

Before the change it stood in `native/invocation/real_git_resolution.rs`:

- its definition at line 72,
  with its doc block at lines 59 to 70;
- its only write at line 336,
  `not_found.recorded = Some(RecordedGit {`,
  inside `resolve_real_git`,
  which stores a refused record on the failure;
- its declaration as a field of the failure at `real_git.rs:186`,
  `pub recorded: Option<RecordedGit>,`;
- the one use the command counted,
  at `real_git.rs:28`,
  `use crate::invocation::real_git_resolution::RecordedGit;`;
- the two places the fallback controls make one,
  at `real_git_fallback_tests.rs:292` and at `:336`.

Nothing else in the crate names it.

## The change, and the command's reading after it

`75afc2a2c3` moves the type and nothing else.
It now stands in `native/invocation/real_git.rs`,
between `SearchedCandidate` and `RealGitNotFound`,
where the failure that stores one stands.
That file already named four items of `real_git_resolution.rs`,
so the move adds no direction of use,
and it takes the one that made the loop.
The fallback controls name the type through `super::` now,
because the failure they read it out of is `real_git`'s.

The command's reading at `75afc2a2c3`,
by word:

- 4569 source files read and 2572 compiled,
  which are the two counts the base gave,
  because the change adds no file;
- 11 loops between files,
  holding 101 of the 2572 release files,
  and none of the eleven names either file of this loop;
- comparing the two readings as data by their file lists gives one loop gone,
  which is this one,
  and none added;
- the loop between target folders and the loop between groups are the same,
  of the same 110 folders and the same 34 groups;
- of the 121 pairs of target folders that use each other,
  one changes the word that ends it.
  The pair `cli/converting_a_linked_worktree` with `cli/finding_the_real_git_program`,
  read `CODE` at the base,
  because this loop held it,
  and reads `ROW` now,
  ended by moving `native/worktree/worktree_convert_candidate.rs`.
  That is a placement decision for a later round,
  and it is no loop;
- the command still exits 1,
  because eleven loops between files,
  the folder loop and the group loop stand in other rounds' places.

## The ledger line, red then green

`RecordedGit` is a name the library publishes,
so `src/native/source_guard/items_nameable_from_outside_release.txt` holds three lines for it,
and those lines move with it.
The move was committed first,
so the surface control was red by name at `75afc2a2c3`:

```text
FAIL [ 2.104s] (1/1) monochromatic-git-policy-cli source_guard::nothing_becomes_nameable_from_outside_tests::the_list_of_published_names_holds_every_published_name_and_no_other
Summary [ 2.118s] 1 test run: 0 passed, 1 failed, 12638 skipped
```

Its own message names both halves of the disagreement:
`NAMEABLE BUT NOT LISTED: invocation::real_git struct RecordedGit`,
with the two field lines beside it,
and `LISTED BUT NOT NAMEABLE: invocation::real_git_resolution struct RecordedGit`,
with its two field lines.
`ae865cbce3` moves the three lines into that module's block,
with every other line of the file left byte for byte,
and the same control reads:

```text
PASS [ 1.784s] (1/1) monochromatic-git-policy-cli source_guard::nothing_becomes_nameable_from_outside_tests::the_list_of_published_names_holds_every_published_name_and_no_other
Summary [ 1.796s] 1 test run: 1 passed, 12638 skipped
```

## What ran on the rented machine

Every build of this crate,
its lint and its tests ran on a rented machine
(`MVM_BACKEND=ovh` and `MVM_OVH_FLAVOR=c3-16-flex`),
never on this workstation,
and the machine was destroyed before the round ended.
Each call ran in its own `systemd-run --user --scope --slice=agent-work.slice`,
with a memory cap,
a CPU quota,
a task cap,
`IOWeight=1` and a runtime bound.

- `native:rented:check` at `75afc2a2c3`,
  exit 0,
  whose cargo line ended `Finished` `dev` in 49.85 seconds,
  and whose machine had 6183 MiB in use at its highest;
- `native:rented:clippy` at `75afc2a2c3`,
  exit 0,
  whose cargo line ended `Finished` `dev` in 1m 33s,
  with 6308 MiB at its highest.
  Both of these read the tree of `75afc2a2c3`.
  `main`'s later merges brought 19 `.rs` paths of other rounds,
  which this round's check and clippy never compiled.
  The tip's whole library run compiled and passed them instead,
  and no clippy ran on the tip;
- `native:rented:test` with the filter `invocation::real_git::`,
  at `ae865cbce3`,
  exit 0,
  `17 tests run: 17 passed, 12622 skipped`,
  which are 17 tests of the module this round changed:
  nine of them in `invocation::real_git::tests`,
  and eight in `invocation::real_git::fallback_tests`;
- `native:rented:test` with the filter `source_guard::` at `ae865cbce3`,
  exit 0,
  `287 tests run: 287 passed, 12352 skipped`;
- `native:rented:test` with no filter at `0fb0ffd04e`,
  which is the branch on `main`'s `be3f05f9f3`,
  `12585 tests run: 12584 passed (1 slow), 1 failed, 61 skipped`.
  The one red is
  `worktree::worktree_removal_leavings_a_command_queues_again::tests::eight_commands_at_once_with_one_attempt_left_queue_the_delete_once`,
  which panicked at `src/native/worktree/worktree_removal_leavings_a_command_queues_again_tests.rs:507`,
  with `owner=1:ended` and `tries=2`.
  It is nobody's file of this round:
  the same whole run on `main`'s tip `2970f733fa` passed it,
  and so did a second whole run of this branch at `0ae5070065`,
  both `12585 tests run: 12585 passed (1 slow), 61 skipped`.
  So it is a control that alternates under a suite of this size,
  and its own module is where that state is explained;
- `native:rented:test:binary` with no filter at `0ae5070065`,
  `1557 tests run: 1554 passed (4 slow), 3 failed, 4 skipped`.
  The three reds are three of the six the round's brief names as red on `main`:
  `service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref`,
  `service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again`,
  and `service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again`.
  The other three the brief names passed in that run.

## The lines added and removed outside test files

`75afc2a2c3` adds 29 lines and removes 28 outside test files,
of which six added and six removed are code as the linter counts code,
the rest being the doc block that travels with the type.
What the added code says:
`#[derive(Clone, Debug, Eq, PartialEq)]`,
`pub struct RecordedGit {`,
its two field lines,
its closing brace,
and `RecordedGit,` in the `super::{...}` list of the fallback controls.
What the removed code says:
`use crate::invocation::real_git_resolution::RecordedGit;`,
the same five lines of the definition from the file it left,
and the `RecordedGit,` of the `real_git_resolution` import there.

`ae865cbce3` adds three lines and removes three,
which are the three ledger lines and nothing else.

No line of this round adds a `pub(crate) use` or a `pub(super) use`,
and no such re-export stands outside an index file.
No item gains a wider reach:
`RecordedGit` keeps its bare `pub`,
and the `pub mod` chain that publishes it is unchanged.

## Every file this round touched, and why

- `src/native/invocation/real_git.rs`,
  where the type arrives beside the failure that stores one;
- `src/native/invocation/real_git_resolution.rs`,
  which now names the type from the module that owns it;
- `src/native/invocation/real_git_fallback_tests.rs`,
  whose two controls reach the type through `super::`;
- `src/native/source_guard/items_nameable_from_outside_release.txt`,
  whose three lines move with the name they name;
- this page.

No placement row is written,
because no file is added:
`doc/planning/cli-git-source-layout-groups.json` is as `main` has it,
and so is `layout-placement/`.

## What this round chose that the brief did not decide

The brief says the type moves to `real_git.rs`.
Paying for that move inside the linter's line budget was this round's own call,
and the way taken is to leave the count alone and report it.

- `real_git.rs` read 304 code lines against the linter's limit of 300,
  before this round,
  and reads 308 after it.
  That `rust/max-lines` finding is `main`'s,
  and it stays in the repository linter's output,
  four code lines larger than `main` had it.
- The way not taken is a split of that file into a sibling,
  which the folder rule refuses.
  `native/invocation` holds a child folder (`typed_network_command_relay`),
  so `rust/folder-uses-links` reads it as a group folder,
  and a group folder holds only child folders and its `mod.rs`.
  The measurement is a sibling added,
  with the repository linter run on the files it touches,
  which answered
  `src/native/invocation holds the file real_git_path_spelling.rs, but a group folder holds only its child folders and its mod.rs`.
  Its 52 module files are 52 lines of `layout-allow-list/folder-rule.txt`,
  and a round may neither add one of those nor grow a tolerated loop.
  The sibling was removed before the first commit.
- The second way not taken is a move of three path-spelling helpers,
  those of `real_git.rs` into `real_git_candidate.rs`,
  which holds `same_file` and the identity checks today.
  That brings `real_git.rs` to 291 code lines,
  adds no use and changes no published name,
  and it is a split of another file,
  which the round's brief does not ask for.
  It is named here for the session rather than done.

## What this round did not do, and what stands

- The loop between target folders and the loop between groups stand,
  as do eleven loops between files,
  which are other rounds' places.
- `rust/max-lines` on `real_git.rs` stands,
  four code lines larger than `main` had it,
  as the section above says.
- The repository linter's folder findings,
  its index-item findings and its dead allow-list entries stand as `main` has them.
  This round's files add no finding of either rule,
  and the semantic-line-break warnings on `real_git.rs` are the same sixteen `main` wrote,
  at the same texts.
- No file of the executable's test target changed,
  and its three reds are three of the six the brief names.
- The label of the rented machine this round used is not written here:
  a label may be written only after `mvm destroy` answered done,
  and `mise exec -- mvm --backend ovh list --prefix if-` answered
  `no VM begins this round's prefix` after that destroy.

## The reading at the branch's tip, after the last merge of `main`

The last merge is `a9b183e238`.
It brought 16 commits of `main`.
All of them are TypeScript under `bin/` or pages under `doc/`,
and none is a `.rs` file.

- 4572 source files read,
  2574 of them compiled by the build.
  The base gave two fewer,
  because those commits added two release files elsewhere.
- 11 loops between files,
  holding 101 of the 2574 release files,
  and this loop is in none of them.
- Comparing the two readings as data by their file lists finds one loop gone,
  which is this one,
  and none added.
- The loop between target folders is the same,
  of the same 110 folders.
- The loop between groups is the same,
  of the same 34 groups.
- 121 pairs of target folders use each other,
  78 ended by a change of code and 43 by a placement row.
- The command exits 1,
  as it does while any loop of any kind stands.

Because those 16 commits touch no Rust file,
the runs recorded above read the same crate sources the tip holds,
and no file under `package/git-policy/cli/src` or `bin` differs between them.

## The runs after the last merge, at the branch's tip

A second machine ran the three selections that read the files this round changed.
It ran them on the tip `21af9d2ff8`,
which is the last merge of `main` and this page.

- `native:rented:test` with the filter `invocation::real_git::`,
  exit 0,
  `17 tests run: 17 passed, 12629 skipped`.
- `native:rented:test` with the filter of the surface control,
  exit 0,
  `1 test run: 1 passed, 12645 skipped`,
  and its PASS line names `the_list_of_published_names_holds_every_published_name_and_no_other`.
- `native:rented:test` with no filter,
  exit 0,
  `12585 tests run: 12585 passed (1 slow), 61 skipped`,
  so the whole library is green on this tip,
  and the alternating control of the section above passed here too.

That machine was destroyed after them.
`mise exec -- mvm --backend ovh list --prefix if-` answered `no VM begins this round's prefix`.
No `.rs` file differs between that tip and the branch's tip.
The last merge of `main` after it is `1b562afa09`,
and it brought pages,
two TypeScript files of the split's command,
and the handover's questions,
which are nothing the crate compiles.
