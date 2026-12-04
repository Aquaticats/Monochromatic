# `main` as it stood after the merges of 2026-12-04, checked once

Unapproved and non-final:
one Pi run made these measurements,
and the owner declares completion.

The merges of 2026-12-04 brought sixteen wrapper rounds into `main` within one night,
each checked on its own branch before it merged,
and no merged tree was built,
so nothing said whether the crate's guards,
its layout lint and its format still hold together.
The last round that ran the whole `source_guard` module on `main` ran it on the tree of `6a2ecdda93`
(`main-as-it-stood-after-the-mend-of-the-three-guards-checked-once.md`),
and every wrapper merge after that one ran the module on its own branch alone.

This page records one run of each check on a tree that holds every wrapper merge up to the round's start,
one more run of each on the tree after the round's own mend,
and the one mend those runs asked for.

## The trees measured

Five commits name the work,
and each check below names the one it ran on:

- `9d4668d8057a092f69a000006a174f83654ef509`,
  whose commit time is `2026-12-04T06:16:24-05:00`,
  was `main`'s own tip when the round's first `git merge origin/main` fast-forwarded to it,
  twenty-eight commits ahead of the branch's start.
  The crate's check,
  its clippy,
  the whole `source_guard` module and the first run of the layout lint ran there.
- `12b1139ac66f5bacdc63c8fd7349f49ceb13d2b3`,
  whose commit time is `2026-12-04T07:36:14-05:00`,
  is the round's one mend.
  It changes no code:
  it moves one entry of a folder's file list,
  as "The one mend" says.
- `3df0393982744fc2cbe6a6df0205789e89141a46`,
  whose commit time is `2026-12-04T07:36:47-05:00`,
  merged `main`'s tip `3fb8987827` into the branch,
  eighty-four commits after `9d4668d805`,
  two of which are wrapper merges.
  The second run of each check ran on that tree,
  and the machine's `sources changed since the last unpack` line names
  `package/git-policy/cli/src/native/subvolume/mod.rs`,
  which is this round's own change.
- `8eaff89cd948599ae5de65050ed5214c2bb90b4d`,
  whose commit time is `2026-12-04T07:51:07-05:00`,
  merged `main`'s tip `ba698c8bf6`,
  which brought one more wrapper merge and five files of this package with it.
  The third and last run of each check ran on that tree.
- `5a99d8afb76ebe5cc2dd128239d88907f16cb9c9` was the branch's tip when this page was written,
  and `git rev-list --count HEAD..origin/main` answered 0 beside it.
  The commit that adds this page follows it and changes no file of the crate.
  Two merges of `main` came after the last runs.
  `git diff --name-only 8eaff89cd9 HEAD -- package/git-policy/cli` prints nothing,
  so the crate's files the runs measured are the ones the branch and `main` both hold.

## The wrapper merges since the last green run

The list is `git log --merges --first-parent --format='%h %cI %s' 6a2ecdda93..origin/main -- package/git-policy/cli`,
whose subjects are cut to one line each here.
Sixteen merges stand on `main`'s tip at this page's writing,
and these are the same merges in the order they merged,
the newest last:

- `919530577a` 2026-12-04T00:21:31-05:00 The commit that Git builds in the shadow refuses when its private index is gone
- `33cf2f3438` 2026-12-04T00:27:56-05:00 A mistyped word is never corrected into a discarding form
- `0265ef615c` 2026-12-04T01:06:06-05:00 Four stated sentences of the routing of open issues are written where their readers meet them
- `12ec8b3ece` 2026-12-04T01:10:38-05:00 A merge asked while another merge is open in the same checkout waits for it
- `69b90c2f87` 2026-12-04T01:45:01-05:00 The kept survey tables,
  gate reads and reports of 2026-12-02 and 2026-12-03
- `d6c43b2950` 2026-12-04T05:16:46-05:00 The pid note names the process and only that process is ever ended
- `3e3b80e4af` 2026-12-04T05:22:26-05:00 A service of a newer release is kept and an older one is replaced
- `1e5bf31a0a` 2026-12-04T05:41:23-05:00 The first commit of a worktree starts its service with no service manager
- `be9e099352` 2026-12-04T05:46:10-05:00 The lines a merge prints beside an open merge say what the next command does
- `4530203451` 2026-12-04T05:54:56-05:00 Issue 6358:
  the three commit shapes outside the rule are brought inside it
- `9baf00624e` 2026-12-04T06:04:44-05:00 The forced removals' three oversized files split by role under the line limit
- `d6560ab943` 2026-12-04T06:09:09-05:00 A push from a bare repository reads its candidates' text attribute and lands
- `acd0a2884d` 2026-12-04T06:13:54-05:00 A removal that takes a nested repository logs its path and the tips of its branches
- `f466922388` 2026-12-04T06:23:51-05:00 Issue 6339:
  an ignored-state copy finishes and keeps the bytes it copied
- `874f4a832b` 2026-12-04T06:28:21-05:00 The guard reads the tree and the directory a discarding form names
- `aee43b4ef1` 2026-12-04T07:48:17-05:00 A merge typed with an option the wrapper passes to Git waits for an open merge first

The first thirteen stood at `9d4668d805`,
the fourteenth and fifteenth are the ones the round's second merge brought at `3df0393982`,
and the sixteenth came with the third at `8eaff89cd9`.

## The checks, and what each printed

Two variables named the backend and the size for every call that reached a machine:
`MVM_BACKEND=ovh` and `MVM_OVH_FLAVOR=c3-16-flex`.
One machine of the round's prefix `bi-` was made,
used and destroyed,
and no file here names it.
Every command ran in a `systemd-run --user --scope --slice=agent-work.slice` of its own,
with a memory cap,
a CPU quota,
a task cap,
an I/O weight and a runtime bound.

### The whole `source_guard` module: 271 of 271, three times

```text
mise run //package/git-policy/cli:native:rented:test -- <the round's machine> source_guard
```

The machine's own counts,
once on each tree:

- on `9d4668d805`:
  `Starting 271 tests across 1 binary (12107 tests skipped)`
  and `Summary [ 21.489s] 271 tests run: 271 passed, 12107 skipped`,
  exit 0;
- on `3df0393982`:
  `271 tests run: 271 passed`,
  `12112 skipped`,
  exit 0;
- on `8eaff89cd9`:
  `271 tests run: 271 passed`,
  `12114 skipped`,
  exit 0.

The skipped count is what the library target grew by under the merges;
the run count is 271 each time,
which is the count the last green run of this module gave as well,
so no guard left the module and none joined it.
Three of the names the last run printed are
`source_guard::test_children_owned_tests::no_test_file_starts_a_child_it_does_not_own`,
`source_guard::blocking_code_off_the_runtime_tests::a_file_with_an_unterminated_literal_is_an_error`
and `source_guard::add_route_issues_no_destroy_tests::every_banned_entry_says_what_it_destroys`.

### The crate's check and its clippy: exit 0, no warning, three times each

The check's cargo line is `cargo check --locked --offline --all-targets`,
and the clippy's is the same line under `cargo clippy` with the crate's `-D warnings`,
which are the words the package's own `mise.toml` gives those tasks.
Each ended 0 on each of the three trees,
and each compiled every target of the crate,
so no target either one reads has a warning.
Neither prints a test name:
what each says is its own `Finished` line and its exit status.

### The format check: exit 0, nothing printed

`mise run //package/git-policy/cli:format:rust -- --check` ran `cargo fmt --check` in the crate,
against the root `rustfmt.toml` and the nightly `rustfmt` `toolchain.lock.json` pins,
and printed nothing at all.
That is the shape the package's guide asks for:
a check that prints nothing has found nothing to rewrite.

### The crate's layout lint: red, and red before these merges too

`mise run //package/git-policy/cli:lint:monochromatic-lint` ended 1,
and its findings,
counted from its own JSON lines,
are:

- `rust/folder-uses-links` 13,
  error;
- `rust/max-lines` 17,
  error;
- `rust/require-rustdoc` 3,
  warn;
- `rust/file-order-in-folder` 1,
  error,
  and 0 after the one mend below;
- `core/processing-failure` 1,
  error;
- `markdown/semantic-line-breaks` 3,812,
  error;
- `markdown/semantic-line-breaks-at-no-boundary` 22,270,
  warn;
- `markdown/no-duplicate-heading` 9,
  error;
- `markdown/single-h1` 5,
  error.

The same command run over the tree of `6a2ecdda93`,
extracted with `git archive` and linted with the same release of the linter,
`monochromatic-lint 0.5.2-alpha.31`,
prints thirteen `rust/folder-uses-links` findings,
one `rust/file-order-in-folder`,
twenty `rust/max-lines`,
three `rust/require-rustdoc`,
one `core/processing-failure` and the same markdown classes within a few hundred.
So the layout lint was not green on that tree either,
and **none of the merges brought a layout finding**:
the set of folder uses is the same one,
and three `rust/max-lines` findings went away while none appeared.

#### The thirteen folder uses no line may record

Each of them says that the file uses a folder,
that both sit inside one loop the allow list tolerates,
that the loop holds the use,
and that no line of the list records it,
so a tolerated loop may only lose uses.
Its help names the two ways forward:
remove the use,
or untangle that loop first,
because an allow-list entry records the findings of the day the rules went on.

Eleven of the thirteen are the ones the handover already names for `main`,
`doc/handover/cli-git-rust-implementation.md`,
from the round that wired the management grammar into the cancel and settle commands.
The other two stood at `6a2ecdda93` as well:

- `src/native/invocation/wrapped_command.rs` uses `src/native/worktree_clone_mount_protocol`,
  which is the forwarded command's own `stat` of the folder of unanswered requests,
  written by `999620a142` on 2026-11-28,
  and the package's `README.md` says that wiring merges with its finding unrecorded;
- `src/native/worktree_clone_forced_removal/the_acts_the_child_makes.rs` uses `src/native/lock`,
  which the split merge `9baf00624e` moved there from `the_acts_shapes_and_endings.rs`,
  where the run over `6a2ecdda93` prints the same use.

By the owner's answer of 2026-11-28,
"Merge red,
untangle later",
no line is added for such a use
(`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`),
and the untangling is the crate split's work.
So this page records them and mends none of them.

#### The seventeen files over the line limit

Twenty files of the crate were over the rule's 300 code lines on `6a2ecdda93`,
and seventeen are on the tree measured here,
so the merges closed three and opened none.
Splitting a file is a change of its shape rather than a line,
a placement or an order,
and the handover records fourteen of the seventeen as known.

#### The closure rule that cannot build

`rust/avoidable-closure could not check this package: cargo dylint exited with 1`,
with cargo's own words beside it,
``error[E0603]: enum `ErrorOutputType` is private`` at `dylint_linting-6.4.0/src/lib.rs:794`.
This is the defect recorded on 2026-11-30 in
`doc/troubleshooting/dylint-linting-does-not-build-against-the-locked-nightly.md`,
whose own symptom is that this task exits nonzero even when every other rule is clean,
and it stood at `6a2ecdda93` as well.

#### The markdown classes

They are the repository's own state rather than this crate's layout:
the hosted lint step runs the linter over the files a change touches,
and over no other file
(`.github/workflows/advisory-core.yml`,
the step that reads `git diff --name-only`).
So a page nobody edits is never linted,
and every count above stands on the tree of `6a2ecdda93` too.

## The one mend

`rust/file-order-in-folder` reported one finding,
on `package/git-policy/cli/src/native/subvolume/subvolume_what_a_deletion_keeps.rs`:
that file uses `crate::subvolume_tree_proof::is_bookkeeping_of_this_program`,
and the top doc of `src/native/subvolume/mod.rs` listed the proof after the file that uses it,
where a file may use only files listed before it.

The mend is that order and nothing else:
the entry of `subvolume_what_a_deletion_keeps.rs` moved after the entry of `subvolume_tree_proof.rs`,
and no other entry of that list moved.
The other direction the rule's help offers would trade this finding for another one,
because `subvolume_tree_proof.rs` uses `crate::subvolume_sync_pass_state_and_checks::PARTIAL_NAME`,
whose entry is listed after the file that uses the proof.

The whole package's lint run after the mend names no `rust/file-order-in-folder` finding at all,
and the thirteen folder uses and the seventeen over-limit files are the same as before it.
The two `markdown/semantic-line-breaks-at-no-boundary` findings that `mod.rs` carried
stand at lines 326 and 512 before and after the mend,
so no finding stands on a line the mend wrote.

## The files this round touched

- `package/git-policy/cli/src/native/subvolume/mod.rs`:
  the one entry moved,
  for the reason above,
  and nothing else of it changed;
- `package/git-policy/cli/doc/main-as-it-stood-after-the-merges-of-2026-12-04-checked-once.md`:
  this page.

No other file of the worktree changed,
and the crate's sources the last runs measured are `main`'s own bytes plus that one doc comment,
because the round made no other change to the crate.

## What was not run, and why

- The library target's other modules and the executable's target,
  because this round changed no code:
  the brief asks for the `source_guard` module,
  and a whole-library run is a different round's work.
- The ZFS controls and the walk's two namespace controls,
  which the package's guide runs on this workstation and not on a rented machine:
  no line of these runs touches what they read.
- The whole release gate,
  which `main` runs for each batch of merges and which no round runs
  (`doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md`).
- The crate's other feature variants of clippy,
  because no line measured here stands behind a feature name.
