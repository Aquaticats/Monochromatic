# The lint debt this package still carries on 2026-12-06, and what blocks each family

Status:
**unapproved and non-final**.
A Pi round wrote it on 2026-12-06 while clearing the repository linter's error findings for this package.
It records what that round measured,
what it cleared,
and what it could not clear,
with the record that decides each blocker.

## What was measured, and with which command

The command is the one the round's brief names,
run from the worktree's root:

```sh
# package/git-policy/cli, from the repository's root
mise exec -- monochromatic-lint package/git-policy/cli
```

On `main` at `94613c2fc1` it printed 192 error findings and 22,296 warnings.
The errors,
by rule:

- `markdown/semantic-line-breaks` 125,
  in 42 Rust sources' doc comments;
- `rust/folder-uses-links` 38;
- `rust/max-lines` 14;
- `markdown/no-duplicate-heading` 9,
  all in one page;
- `markdown/single-h1` 5,
  in four pages;
- `core/processing-failure` 1,
  which says `rust/avoidable-closure` could not run at all.

After the two commits this round made,
the same command prints 53 error findings and 22,248 warnings:
the 38 `rust/folder-uses-links`,
the 14 `rust/max-lines`,
and the one `core/processing-failure`.

## What this round cleared

- `8fccba34c0` reflowed the doc prose of 42 sources,
  which is the whitespace fix of `markdown/semantic-line-breaks`,
  and a word comparison of every file before and after finds no word moved.
- `a4fb085c9e` gave each of four record pages one top-level heading and deleted a block
  of issue 6821's record that `324d747c1e` had appended twice,
  the second copy carrying `(to be written)` where the first holds the sentences.
  pandoc renders each page before and after,
  and the rendered text is the same for the four heading changes
  and the arithmetic of the deletion for the fifth.

## The 38 `rust/folder-uses-links` findings: a use that may not be recorded

Each of the 38 is one use of one folder by another where both sit inside a loop the allow list already tolerates,
and no line of `layout-allow-list/folder-rule.txt` records that use.
The linter's own sentence for it
(`package/linter/monochromatic-lint/src/layout_folder_links_tolerated_uses.rs`,
`use_joining_a_tolerated_loop`) names the two remedies and adds:

> Remove the use,
> or untangle that loop first:
> an allow-list entry records today's findings and a round never adds one.

Both halves of that sentence are decisions here,
not the linter's taste:

- the list may only shrink,
  and a round adds no line to it
  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`,
  "Decision" and "Wiring uses merge with their findings unrecorded",
  the owner's answer of 2026-11-28,
  "Merge red,
  untangle later");
- the untangling is the crate split's work
  (`doc/planning/cli-git-source-layout.md`,
  step 3 of `doc/planning/cli-git-source-layout-target-tree.md`,
  "one commit per loop,
  folder by folder from the bottom,
  with the allow-list lines deleted as each use goes").

Every one of the 38 is on the list the handover keeps of exactly these findings,
read on `main` at `b9761aef43`
(`doc/handover/cli-git-rust-implementation.md`,
"The layout findings `main` prints,
which no line records"),
so none of them is a new tangle:
they came with pieces of the ZFS route that the project merged red on purpose.
By the folder whose code uses:

- `src/native/machine_route_facts` 10 uses
  (`foundation`,
  `health/doctor_zfs_route`,
  `subvolume`,
  `worktree_clone_add_route`,
  `worktree_clone_mount`,
  `worktree_clone_mount_handler`,
  `worktree_clone_mount_protocol`,
  `worktree_clone_removal_cancel`,
  `worktree_clone_unmount`,
  `zfs_mounted_dataset`);
- `src/native/worktree_clone_shutdown_unmount_pass` 8
  (`clone_holder_scan`,
  `foundation`,
  `mount_namespace_scan`,
  `subvolume`,
  `worktree_clone_mount`,
  `worktree_clone_mount_protocol`,
  `worktree_clone_unmount`,
  `zfs_mounted_dataset`);
- `src/native/worktree_clone_cancel_and_settle_commands` 8
  (`repo_read`,
  `worktree`,
  `worktree_clone_mount_handler`,
  `worktree_clone_mount_protocol`,
  `worktree_clone_record_settling`,
  `worktree_clone_removal_cancel`,
  `worktree_clone_removal_proof_and_plan`,
  `zfs_mounted_dataset`);
- `src/native/checkout_propagation` 3
  (`foundation`,
  `subvolume`,
  `worktree_clone_mount_protocol`);
- `src/native/invocation` 4
  (`worktree_clone_cancel_and_settle_commands`,
  `worktree_clone_mount_protocol`,
  `worktree_clone_record_settling`,
  `worktree_clone_removal_cancel`);
- `src/native/health` 1 (`machine_route_facts`);
- `src/native/worktree_clone_add_route` 1 (`worktree_clone_watch_rebinding`);
- `src/native/worktree_clone_forced_removal` 1 (`lock`);
- `src/native/worktree_clone_mount_handler` 2 (`checkout_propagation`,
  and the loop with `worktree_clone_shutdown_unmount_pass`).

A round of this package cannot remove such a use one at a time without moving code
between folders of a 400,000-line crate,
which is what the crate split's step 3 does folder by folder from the bottom:
the two folders of each pair are in one strongly connected set,
so moving the named item down to a folder the user already uses trades one unrecorded use for another,
and the smallest move this round tried,
breaking the two-folder loop between the mount handler and the shutdown unmount pass,
turns the loop finding into a use finding because neither direction is recorded.

## The 14 `rust/max-lines` findings: twelve need a line the list may not take

Twelve of the 14 files sit in the crate's two group folders
(`src/native/invocation` 10,
`src/native/health` 2),
and a group folder may hold only its child folders and its `mod.rs`
(`package/linter/monochromatic-lint/src/layout_group_folders.rs`,
`shelf_findings`).
Today 52 `group-file` lines of `layout-allow-list/folder-rule.txt` tolerate
`src/native/invocation`'s files and 10 tolerate `src/native/health`'s,
and a file a split adds needs a line of its own.
Measured on 2026-12-06 in this worktree,
by planting a module the index declares and a file for it:

```text
src/native/invocation holds the file probe_of_the_group_rule.rs, but a group folder holds only its child folders and its mod.rs.
```

The finding carries the key `group-file src/native/invocation probe_of_the_group_rule.rs`,
so the only thing that would quiet it is that line,
which is what the linter's own help says in other words:
"Move the file into a child folder named for what it does."

That move is what two records hold back:

- the note of 2026-11-26T20:03:52-05:00
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  item 2's note) says a split round for a group folder runs after the crate's move,
  not before it,
  or the owner grants an exception for the `group-file` lines it needs,
  and a child folder per split file is blocked as well:
  a use by that child which joins a tolerated loop cannot be recorded,
  and the child owes the group's summary links.
  The note ends "the note records what a brief for that round has to say";
- the question the owner has not answered,
  "The wrapper:
  one more line in the folder rule's allow list,
  and two more files over the line budget" (`doc/handover/questions-for-the-owner.md`),
  which says of itself "Nothing is built either way until the owner says".

The count of these files fell from 20 on 2026-12-03 to 14 today,
and the ones left are the twelve the 2026-12-03 brief round named as blocked
(`doc/briefs-written-for-splitting-the-wrappers-source-files-over-the-line-limit-report-2026-12-03.md`,
"What got no brief,
and why").

The other two have no item to split:

- `src/native/worktree/mod.rs` is 367 code lines,
  and every one of them is a `mod` line or a `#[cfg]` line:
  the file is the folder's module tree,
  so a `mod` line written in a child folder would rename the module's path
  for every caller.
  Fewer direct modules is the crate split's move,
  not a split of this file.
- `src/native/worktree_clone_forced_removal/mod.rs` is 309 code lines,
  53 of them `mod` and `#[cfg]` lines and 245 of them 31 `pub use` blocks,
  which the crate split's step 6 deletes once it rewrites every caller to name the folder
  (`refactor/git-policy-cli-split-flat-re-exports`).
  A file that round deletes is no file to split here.

## The one `core/processing-failure`: the closure rule cannot run, measured

The finding says `rust/avoidable-closure could not check this package: cargo dylint exited with 1`,
and its own sentence is that the run cannot be trusted for that rule.
Measured on 2026-12-06,
the rule fails on two routes and for two different reasons:

- `mise exec -- monochromatic-lint package/git-policy/cli`:
  the Dylint driver is not warm,
  so `cargo dylint` builds it,
  and that build's link step runs `dylint-link`,
  which needs `RUSTUP_TOOLCHAIN` in its own environment and ends
  `Error: environment variable not found: RUSTUP_TOOLCHAIN`.
  `mise exec --` does set that variable for the linter
  (`printenv RUSTUP_TOOLCHAIN` answers `nightly-2026-12-06`),
  and `env -u RUSTUP_TOOLCHAIN dylint-link --version` answers the same sentence,
  so the variable is set,
  and one of the processes the driver build starts does not inherit it.
- `mise run lint:monochromatic-lint -- package/git-policy/cli`,
  which warms the driver with the network,
  builds it no further than the library it borrows:
  `error[E0603]: enum ErrorOutputType is private`,
  from `dylint_linting` calling `rustc_session::config::ErrorOutputType`,
  and then `error: could not compile dylint_linting (lib) due to 1 previous error`.

The toolchain itself is not missing:
`rustup component list --toolchain nightly-2026-12-06 --installed` lists `rust-src`,
`rustc-dev`,
`clippy`,
`rustfmt` and `llvm-tools`,
and `cargo dylint --version` answers `cargo-dylint 6.4.0`.
So this is the linter package's own state,
`package/linter/monochromatic-lint` and its closure library,
which a round for that package owns,
and it is why every count in this file is complete for every rule but that one.

## What a later round needs

- The owner's answer on the `group-file` exception,
  or the crate split's rounds 7 and 6.
- The crate split's round 3,
  which untangles the folder loops from the bottom.
- A linter round that makes the closure rule's driver build work again,
  against the toolchain `toolchain.lock.json` pins.

Nothing here is approved or final:
the owner declares completion.
