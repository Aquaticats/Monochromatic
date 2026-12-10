# The top docs of the folder indexes the move replaced

Unapproved and non-final:
the owner declares completion.

When the folder mover moves a folder whose files go to several target folders,
the folder's one index becomes one index for each of them
(`package/git-policy/cli/doc/the-mover-splits-an-index-into-one-index-for-each-target-folder-2026-12-08.md`).
No new index carries the old one's `What:`/`Why:` paragraph,
because that paragraph speaks of a folder that no longer stands and would be false in each target folder
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 7:
what the index of a target folder opens with,
and what becomes of an old index's top doc").

So the move appends the paragraph here,
in the same commit as the move:
the old folder's path under `src/`,
the commit the move was made on,
and the paragraph's every line whole and unchanged.
Nothing else edits this page.

## The paragraphs

### `candidate/mod.rs`

The commit `refactor(cli): the source folder 'candidate' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Candidate content:
//!  what a commit or push would add,
//!  read from the index or objects,
//!  and the scanner run over it.
//! Why:
//!  Policies judge candidates,
//!  so the readers and the scanner adapter share a folder.
````

### `foundation/mod.rs`

The commit `refactor(cli): the source folder 'foundation' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Small shared building blocks:
//!  private files,
//!  scratch locations,
//!  JSON,
//!  time,
//!  random ids,
//!  paths and bounded parallelism.
//! Why:
//!  Subsystems depend on these and they depend on no subsystem.
````

### `subvolume/mod.rs`

The commit `refactor(cli): the source folder 'subvolume' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Btrfs subvolume worktrees and the filesystem primitives under them.
//! Why:
//!  Platform-specific code is easier to audit in one folder.
````

### `the_zfs_kernel_gate/mod.rs`

The commit `refactor(cli): the source folder 'the_zfs_kernel_gate' moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The start-time ZFS compatibility gate the root-run handler runs before its
//!  first ioctl:
//!  the qualified target,
//!  the device check,
//!  the module's identity read,
//!  the binding's layout comparison,
//!  the second identity read with its one retry,
//!  the verdict remembered per process,
//!  and the words the caller and `doctor` print.
//! Why:
//!  A raw request built for another `zfs_cmd_t` writes another request's bytes
//!  into a kernel that reads them as its own,
//!  so nothing is sent before the loaded module's
//!  declaration matches the one this crate compiles,
//!  and a missing device,
//!  a missing or
//!  unreadable file,
//!  a short read or any difference disables every raw request,
//!  reads
//!  included,
//!  with no force flag and no environment override
//!  (`doc/decision/cli-git-zfs-runtime-layout-checker.md`).
//!  The binding holds the reader,
//!  the expectations and the comparison;
//!  this folder holds the
//!  paths,
//!  the read order,
//!  the module's identity,
//!  the target allowlist,
//!  the per-process
//!  cache and the words,
//!  as the decision record places them.
//!  Nothing about the module's release is a rule:
//!  by the project's answer of
//!  2026-11-19,
//!  "Any version,
//!  layout decides",
//!  the layout comparison and the request
//!  numbers decide,
//!  and the release string is identity and reporting only.
````
